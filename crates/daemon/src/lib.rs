use std::collections::hash_map::DefaultHasher;
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{RecvTimeoutError, channel};
use std::time::{Duration, Instant, SystemTime};

use anyhow::{Context, Result};
use notify::{RecursiveMode, Watcher};
use workspace_format::WorkspacePaths;

use agent_wiki_core::{SourceScanSummary, refresh_workspace};

const DEFAULT_DEBOUNCE: Duration = Duration::from_millis(200);
const DEFAULT_STABILITY_WINDOW: Duration = Duration::from_millis(200);
const DEFAULT_RETRY_DELAY: Duration = Duration::from_millis(500);
const DEFAULT_IDLE_POLL: Duration = Duration::from_millis(250);

#[derive(Debug, Clone, Copy)]
struct WatchConfig {
    debounce: Duration,
    stability_window: Duration,
    retry_delay: Duration,
    idle_poll: Duration,
}

impl Default for WatchConfig {
    fn default() -> Self {
        Self {
            debounce: DEFAULT_DEBOUNCE,
            stability_window: DEFAULT_STABILITY_WINDOW,
            retry_delay: DEFAULT_RETRY_DELAY,
            idle_poll: DEFAULT_IDLE_POLL,
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct WatchLoopControl {
    max_completed_refreshes: Option<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct StabilityCandidate {
    token: u64,
    observed_at: Instant,
}

#[derive(Debug, Clone)]
struct WatchState {
    config: WatchConfig,
    pending_refresh: bool,
    next_check_at: Option<Instant>,
    stability_candidate: Option<StabilityCandidate>,
}

impl WatchState {
    fn new(config: WatchConfig) -> Self {
        Self {
            config,
            pending_refresh: false,
            next_check_at: None,
            stability_candidate: None,
        }
    }

    fn queue_initial_refresh(&mut self, now: Instant) {
        self.pending_refresh = true;
        self.next_check_at = Some(now);
        self.stability_candidate = None;
    }

    fn on_source_event(&mut self, now: Instant) {
        self.pending_refresh = true;
        self.next_check_at = Some(now + self.config.debounce);
        self.stability_candidate = None;
    }

    fn on_refresh_error(&mut self, now: Instant) {
        self.pending_refresh = true;
        self.next_check_at = Some(now + self.config.retry_delay);
        self.stability_candidate = None;
    }

    fn recv_timeout(&self, now: Instant) -> Duration {
        match self.next_check_at {
            Some(deadline) if deadline > now => deadline.saturating_duration_since(now),
            Some(_) => Duration::ZERO,
            None => self.config.idle_poll,
        }
    }

    fn due_for_snapshot(&self, now: Instant) -> bool {
        self.pending_refresh
            && self
                .next_check_at
                .map(|deadline| deadline <= now)
                .unwrap_or(false)
    }

    fn observe_snapshot(&mut self, now: Instant, token: u64) -> bool {
        if !self.due_for_snapshot(now) {
            return false;
        }

        match self.stability_candidate {
            Some(candidate)
                if candidate.token == token
                    && now.duration_since(candidate.observed_at)
                        >= self.config.stability_window =>
            {
                self.pending_refresh = false;
                self.next_check_at = None;
                self.stability_candidate = None;
                true
            }
            _ => {
                self.stability_candidate = Some(StabilityCandidate {
                    token,
                    observed_at: now,
                });
                self.next_check_at = Some(now + self.config.stability_window);
                false
            }
        }
    }
}

pub fn run_refresh_once(root: &Path) -> Result<SourceScanSummary> {
    refresh_workspace(root)
}

pub fn run_watch_loop(root: PathBuf) -> Result<()> {
    run_watch_loop_with_control(root, WatchLoopControl::default())
}

pub fn run_watch_loop_until(root: PathBuf, completed_refreshes: usize) -> Result<()> {
    run_watch_loop_with_control(
        root,
        WatchLoopControl {
            max_completed_refreshes: Some(completed_refreshes),
        },
    )
}

fn run_watch_loop_with_control(root: PathBuf, control: WatchLoopControl) -> Result<()> {
    let paths = WorkspacePaths::new(&root);
    let (tx, rx) = channel();
    let mut watcher = notify::recommended_watcher(move |result| {
        let _ = tx.send(result);
    })?;

    watcher.watch(&paths.sources_inbox, RecursiveMode::Recursive)?;
    watcher.watch(&paths.config_root, RecursiveMode::Recursive)?;

    let mut state = WatchState::new(WatchConfig::default());
    state.queue_initial_refresh(Instant::now());
    let mut completed_refreshes = 0_usize;

    loop {
        let now = Instant::now();
        match rx.recv_timeout(state.recv_timeout(now)) {
            Ok(Ok(_event)) => state.on_source_event(Instant::now()),
            Ok(Err(error)) => {
                eprintln!("daemon watch error: {error}");
                state.on_source_event(Instant::now());
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }

        if let Some(outcome) = maybe_run_refresh(&mut state, Instant::now(), &paths.sources_inbox)?
        {
            match outcome {
                RefreshOutcome::Completed(summary) => {
                    println!(
                        "daemon refresh complete: examined={}, created_sources={}, created_jobs={}",
                        summary.examined, summary.created_sources, summary.created_jobs
                    );
                    completed_refreshes += 1;
                    if control
                        .max_completed_refreshes
                        .map(|limit| completed_refreshes >= limit)
                        .unwrap_or(false)
                    {
                        break;
                    }
                }
                RefreshOutcome::RecoverableError(error) => {
                    eprintln!("daemon refresh failed: {error:#}");
                }
            }
        }
    }

    Ok(())
}

#[derive(Debug)]
enum RefreshOutcome {
    Completed(SourceScanSummary),
    RecoverableError(anyhow::Error),
}

fn maybe_run_refresh(
    state: &mut WatchState,
    now: Instant,
    inbox: &Path,
) -> Result<Option<RefreshOutcome>> {
    maybe_run_refresh_with(
        state,
        now,
        || source_tree_stability_token(inbox),
        || {
            run_refresh_once(
                inbox
                    .parent()
                    .and_then(Path::parent)
                    .context("missing workspace root")?,
            )
        },
    )
}

fn maybe_run_refresh_with<SToken, SRefresh>(
    state: &mut WatchState,
    now: Instant,
    token: SToken,
    refresh: SRefresh,
) -> Result<Option<RefreshOutcome>>
where
    SToken: FnOnce() -> Result<u64>,
    SRefresh: FnOnce() -> Result<SourceScanSummary>,
{
    if !state.due_for_snapshot(now) {
        return Ok(None);
    }

    let snapshot_token = match token() {
        Ok(token) => token,
        Err(error) => {
            state.on_refresh_error(now);
            return Ok(Some(RefreshOutcome::RecoverableError(error)));
        }
    };

    if !state.observe_snapshot(now, snapshot_token) {
        return Ok(None);
    }

    match refresh() {
        Ok(summary) => Ok(Some(RefreshOutcome::Completed(summary))),
        Err(error) => {
            state.on_refresh_error(now);
            Ok(Some(RefreshOutcome::RecoverableError(error)))
        }
    }
}

fn source_tree_stability_token(inbox: &Path) -> Result<u64> {
    let mut entries: Vec<(PathBuf, u64, u128)> = fs::read_dir(inbox)?
        .map(|entry| -> Result<Option<(PathBuf, u64, u128)>> {
            let entry = entry?;
            let path = entry.path();
            if !path.is_file() {
                return Ok(None);
            }
            let metadata = entry.metadata()?;
            let modified = metadata.modified().unwrap_or(SystemTime::UNIX_EPOCH);
            let modified_nanos = modified
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos();
            Ok(Some((path, metadata.len(), modified_nanos)))
        })
        .collect::<Result<Vec<_>>>()?
        .into_iter()
        .flatten()
        .collect();
    entries.sort();

    let mut hasher = DefaultHasher::new();
    entries.hash(&mut hasher);
    Ok(hasher.finish())
}

#[cfg(test)]
mod tests {
    use super::{
        RefreshOutcome, SourceScanSummary, WatchConfig, WatchState, maybe_run_refresh_with,
    };
    use anyhow::anyhow;
    use std::time::{Duration, Instant};

    #[test]
    fn watch_state_debounces_until_snapshot_is_stable() {
        let base = Instant::now();
        let mut state = WatchState::new(WatchConfig {
            debounce: Duration::from_millis(100),
            stability_window: Duration::from_millis(100),
            retry_delay: Duration::from_millis(100),
            idle_poll: Duration::from_millis(50),
        });

        state.on_source_event(base);
        state.on_source_event(base + Duration::from_millis(30));

        let first_check = maybe_run_refresh_with(
            &mut state,
            base + Duration::from_millis(130),
            || Ok(1),
            || Ok(SourceScanSummary::default()),
        )
        .unwrap();
        assert!(first_check.is_none());

        state.on_source_event(base + Duration::from_millis(150));

        let second_check = maybe_run_refresh_with(
            &mut state,
            base + Duration::from_millis(250),
            || Ok(2),
            || Ok(SourceScanSummary::default()),
        )
        .unwrap();
        assert!(second_check.is_none());

        let refresh = maybe_run_refresh_with(
            &mut state,
            base + Duration::from_millis(350),
            || Ok(2),
            || {
                Ok(SourceScanSummary {
                    examined: 1,
                    created_sources: 1,
                    created_jobs: 1,
                })
            },
        )
        .unwrap();

        match refresh {
            Some(RefreshOutcome::Completed(summary)) => {
                assert_eq!(summary.created_jobs, 1);
            }
            other => panic!("expected completed refresh, got {other:?}"),
        }
    }

    #[test]
    fn watch_state_retries_after_recoverable_refresh_failure() {
        let base = Instant::now();
        let mut state = WatchState::new(WatchConfig {
            debounce: Duration::from_millis(50),
            stability_window: Duration::from_millis(50),
            retry_delay: Duration::from_millis(75),
            idle_poll: Duration::from_millis(50),
        });
        state.queue_initial_refresh(base);

        let first_snapshot = maybe_run_refresh_with(
            &mut state,
            base,
            || Ok(7),
            || Ok(SourceScanSummary::default()),
        )
        .unwrap();
        assert!(first_snapshot.is_none());

        let failure = maybe_run_refresh_with(
            &mut state,
            base + Duration::from_millis(50),
            || Ok(7),
            || Err(anyhow!("transient db lock")),
        )
        .unwrap();
        match failure {
            Some(RefreshOutcome::RecoverableError(error)) => {
                assert!(error.to_string().contains("transient db lock"));
            }
            other => panic!("expected recoverable error, got {other:?}"),
        }

        let too_early = maybe_run_refresh_with(
            &mut state,
            base + Duration::from_millis(100),
            || Ok(7),
            || Ok(SourceScanSummary::default()),
        )
        .unwrap();
        assert!(too_early.is_none());

        let retry_snapshot = maybe_run_refresh_with(
            &mut state,
            base + Duration::from_millis(125),
            || Ok(7),
            || Ok(SourceScanSummary::default()),
        )
        .unwrap();
        assert!(retry_snapshot.is_none());

        let retry_refresh = maybe_run_refresh_with(
            &mut state,
            base + Duration::from_millis(175),
            || Ok(7),
            || {
                Ok(SourceScanSummary {
                    examined: 1,
                    created_sources: 0,
                    created_jobs: 0,
                })
            },
        )
        .unwrap();

        match retry_refresh {
            Some(RefreshOutcome::Completed(summary)) => {
                assert_eq!(summary.examined, 1);
            }
            other => panic!("expected retry to complete, got {other:?}"),
        }
    }
}
