import {
  ProtocolResponseSchema,
  WorkspaceToolRequestSchema,
  WikiApplyPatchRequestSchema,
  WikiReadContextRequestSchema,
} from "./schema.js";

export { ProtocolResponseSchema } from "./schema.js";

export interface CliCommand {
  program: string;
  args: string[];
  input?: string;
}

const program = "agent-wiki";

function buildCommand(args: string[], input?: string): CliCommand {
  return input === undefined ? { program, args } : { program, args, input };
}

export function parseProtocolResponse(raw: string) {
  return ProtocolResponseSchema.parse(JSON.parse(raw));
}

export function buildWorkspaceStatusCommand(workspace: string): CliCommand {
  const request = WorkspaceToolRequestSchema.parse({ workspace });
  return buildCommand(["workspace", "status", request.workspace, "--json"]);
}

export function buildSourcesScanCommand(workspace: string): CliCommand {
  const request = WorkspaceToolRequestSchema.parse({ workspace });
  return buildCommand(["sources", "scan", request.workspace, "--json"]);
}

export function buildJobsNextCommand(workspace: string): CliCommand {
  const request = WorkspaceToolRequestSchema.parse({ workspace });
  return buildCommand(["jobs", "next", request.workspace, "--json"]);
}

export function buildWikiReadContextCommand(
  workspace: string,
  jobId: string,
): CliCommand {
  const request = WikiReadContextRequestSchema.parse({ workspace, jobId });
  return buildCommand([
    "wiki",
    "read-context",
    request.workspace,
    request.jobId,
    "--json",
  ]);
}

export function buildWikiApplyPatchCommand(
  workspace: string,
  request: unknown,
): CliCommand {
  const parsed = WikiApplyPatchRequestSchema.parse({ workspace, request });
  return buildCommand(
    ["wiki", "apply-patch", parsed.workspace, "--json"],
    JSON.stringify(parsed.request),
  );
}
