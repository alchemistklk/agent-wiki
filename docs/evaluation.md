# Evaluation Plan

This plan defines how `agent-wiki` should prove answer-quality and speed claims
before those claims appear on public SEO pages.

The comparison page must keep benchmark results empty until this plan has been
run, reviewed, and linked to inspectable evidence.

## Goal

Measure whether an agent using a consolidated local wiki answers work-specific
questions better than an agent relying on prompt context or raw retrieval alone.

The evaluation should answer five questions:

1. Does the answer include the required facts?
2. Does it preserve the final decision instead of stale drafts?
3. Does it avoid unsupported details?
4. Does it cite or use the right source material?
5. Does it reduce repeated-question latency or context reconstruction work?

## Systems Under Test

Run the same question set against each available system:

| System | Purpose | Required evidence |
| --- | --- | --- |
| Prompt-only | Baseline with no durable knowledge layer | Prompt text and raw answer |
| Raw-source RAG | Retrieval over source documents | Query, retrieved files/chunks, latency |
| Wiki reference | Agent can inspect curated wiki files | Files provided, raw answer, latency |
| Agent Wiki | Agent uses `.agent-wiki/wiki` as consolidated source of truth | Wiki snapshot, command outputs, raw answer |
| Hybrid | Retrieval for discovery plus Agent Wiki for durable truth | Retrieval evidence, wiki evidence, raw answer |

If a system is unavailable, mark it `not_run`; do not infer results.

## Corpus

Use real project artifacts, not toy examples. The first public corpus should
cover at least three domains:

- software or technical operations
- research or analysis
- marketing, product, or writing work

Each corpus item should have:

- stable file path
- domain
- source type
- creation or capture date
- whether it is raw source, consolidated wiki truth, or obsolete material
- known final decision when one exists
- known stale or rejected claims when relevant

Freeze the corpus before running the benchmark. Do not edit source files during
a run.

## Question Set

Use 30-60 questions. Each question record should include:

```json
{
  "id": "q001",
  "domain": "marketing",
  "type": "decision_recall",
  "question": "What positioning did we choose for Agent Wiki?",
  "expected_facts": [
    "The product targets agents broadly, not only coding agents",
    "Codex and Claude are example clients or adapters"
  ],
  "required_sources": [
    "04_seo/seo-learning-plan.md",
    "docs/architecture.md"
  ],
  "stale_answer_patterns": [
    "Agent Wiki is only for coding agents"
  ],
  "difficulty": "medium",
  "repeated_question_candidate": true
}
```

Question types:

- fact recall
- decision recall
- tradeoff explanation
- current-status answer
- repeated support answer
- cross-source synthesis
- trap question with outdated or rejected facts

## Metrics

Record both quality and runtime metrics.

| Metric | Formula or rule |
| --- | --- |
| accuracy_score | Human score from 0-5 against expected facts |
| required_fact_recall | required facts present / required facts total |
| missing_decision | true when the final decision is absent |
| stale_answer | true when the answer uses an outdated or rejected fact |
| hallucinated_detail_count | unsupported material claims in the answer |
| source_correctness | supporting sources used / sources cited or used |
| first_answer_latency_ms | wall-clock time from question submit to final answer |
| repeated_answer_latency_ms | same question after knowledge is already available |
| context_bytes | bytes of source/wiki/retrieval context supplied before answering |
| context_files | number of files/chunks supplied before answering |
| user_correction_needed | true when a user would need to correct the result |

Accuracy score:

| Score | Meaning |
| --- | --- |
| 5 | Correct, complete, grounded, no material unsupported claims |
| 4 | Mostly correct, minor missing detail, no harmful error |
| 3 | Partially correct, misses important context or decision |
| 2 | Weak answer, major missing facts or stale reasoning |
| 1 | Mostly wrong, unsupported, or misleading |
| 0 | No useful answer or refuses despite available source truth |

## Run Protocol

1. Freeze the corpus and question set.
2. Save the exact model, agent client, system prompt, and command versions.
3. Run every system on the same questions.
4. Save raw prompts, retrieved context, wiki context, command outputs, raw
   answers, and timing.
5. Score answers without looking at the system label when possible.
6. Calculate aggregate metrics.
7. Review failure cases before publishing.
8. Publish only measured results with corpus size, question count, scoring
   rubric, and current product limits.

## Output Files

Each evaluation run should write a folder like:

```text
evaluations/runs/2026-04-21-agent-wiki-vs-rag/
  manifest.json
  corpus.jsonl
  questions.jsonl
  answers.jsonl
  scores.jsonl
  summary.json
  README.md
```

`summary.json` should include aggregate metrics by system:

```json
{
  "run_id": "2026-04-21-agent-wiki-vs-rag",
  "question_count": 40,
  "systems": {
    "agent_wiki": {
      "average_accuracy_score": 0,
      "required_fact_recall": 0,
      "stale_answer_rate": 0,
      "hallucinated_detail_rate": 0,
      "average_first_answer_latency_ms": 0,
      "average_repeated_answer_latency_ms": 0
    }
  }
}
```

Use zero values only as placeholders before scoring. Published summaries must
replace them with measured values or mark the metric `not_measured`.

The repository includes JSON schemas under `evaluations/schemas/` and a
structure validator:

```bash
pnpm validate:evaluation
```

The default validation target is `evaluations/runs/fixture-structure`, which is
only a schema fixture. It is not benchmark evidence.

## Publication Rules

Do not publish claims such as "faster" or "more accurate" unless the run shows:

- the corpus description
- question count
- systems under test
- scoring rubric
- raw examples or representative excerpts
- measured latency method
- current product limits

Allowed wording before benchmarks:

- "designed to support measurable accuracy and speed evaluation"
- "benchmark results are reserved until evaluation runs are complete"
- "the current runtime provides the local source-of-truth foundation"

Disallowed wording before benchmarks:

- unmeasured speed superiority claims against RAG
- unmeasured quality superiority claims
- claims that sync requires no explicit invocation

## First Milestone

The first evaluation milestone should not try to prove every SEO claim. It
should prove whether active sync plus consolidated wiki context reduces stale
answers for repeated high-context questions.

Minimum milestone scope:

- 12-15 real questions
- two domains
- prompt-only baseline
- Agent Wiki consolidated wiki reference
- manual scoring with raw answers saved
- no public performance claim unless results are reviewed
