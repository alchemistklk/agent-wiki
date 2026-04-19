import assert from "node:assert/strict";
import test from "node:test";

import {
  buildJobsNextCommand,
  buildSourcesScanCommand,
  buildWorkspaceStatusCommand,
  buildWikiApplyPatchCommand,
  buildWikiReadContextCommand,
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

test("wiki read context tool maps to the rust cli json command", () => {
  const command = buildWikiReadContextCommand("/tmp/wiki", "job_1");

  assert.equal(command.program, "agent-wiki");
  assert.deepEqual(command.args, [
    "wiki",
    "read-context",
    "/tmp/wiki",
    "job_1",
    "--json",
  ]);
});

test("wiki apply patch tool serializes the patch request for the cli", () => {
  const command = buildWikiApplyPatchCommand("/tmp/wiki", {
    job_id: "job_1",
    allowed_paths: ["wiki/topics/llm.md"],
    changes: [
      {
        path: "wiki/topics/llm.md",
        operation: "replace",
        expected_hash: "sha256:abc",
        content: "updated content",
      },
    ],
  });

  assert.equal(command.program, "agent-wiki");
  assert.deepEqual(command.args, ["wiki", "apply-patch", "/tmp/wiki", "--json"]);
  assert.equal(
    command.input,
    JSON.stringify({
      job_id: "job_1",
      allowed_paths: ["wiki/topics/llm.md"],
      changes: [
        {
          path: "wiki/topics/llm.md",
          operation: "replace",
          expected_hash: "sha256:abc",
          content: "updated content",
        },
      ],
    }),
  );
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
