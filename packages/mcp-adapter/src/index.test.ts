import assert from "node:assert/strict";
import test from "node:test";

import {
  buildJobsNextCommand,
  buildSourcesScanCommand,
  buildSyncCheckpointCommand,
  buildSyncStatusCommand,
  buildWorkspaceStatusCommand,
  parseProtocolResponse,
} from "./index.js";

test("workspace status tool maps to the rust cli json command", () => {
  const command = buildWorkspaceStatusCommand("/tmp/wiki");

  assert.equal(command.program, "agent-wiki");
  assert.deepEqual(command.args, [
    "workspace",
    "status",
    "/tmp/wiki",
    "--json",
  ]);
});

test("sources scan tool maps to the rust cli json command", () => {
  const command = buildSourcesScanCommand("/tmp/wiki");

  assert.equal(command.program, "agent-wiki");
  assert.deepEqual(command.args, ["sources", "scan", "/tmp/wiki", "--json"]);
});

test("jobs next tool maps to the rust cli json command", () => {
  const command = buildJobsNextCommand("/tmp/wiki");

  assert.equal(command.program, "agent-wiki");
  assert.deepEqual(command.args, ["jobs", "next", "/tmp/wiki", "--json"]);
});

test("sync status tool maps to the rust cli json command", () => {
  const command = buildSyncStatusCommand("/tmp/wiki");

  assert.equal(command.program, "agent-wiki");
  assert.deepEqual(command.args, ["sync", "status", "/tmp/wiki", "--json"]);
});

test("sync checkpoint tool maps to the rust cli json command", () => {
  const command = buildSyncCheckpointCommand("/tmp/wiki");

  assert.equal(command.program, "agent-wiki");
  assert.deepEqual(command.args, [
    "sync",
    "checkpoint",
    "/tmp/wiki",
    "--json",
  ]);
});

test("protocol responses are parsed through the zod envelope", () => {
  const response = parseProtocolResponse(
    JSON.stringify({
      version: "v1",
      request_id: "cli-1",
      ok: true,
      data: { workspace: "/tmp/wiki" },
      error: null,
    }),
  );

  assert.equal(response.ok, true);
  assert.equal(response.request_id, "cli-1");
});
