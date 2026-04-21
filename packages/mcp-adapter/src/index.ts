import {
  ProtocolResponseSchema,
  WorkspaceToolRequestSchema,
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

export function buildSyncStatusCommand(workspace: string): CliCommand {
  const request = WorkspaceToolRequestSchema.parse({ workspace });
  return buildCommand(["sync", "status", request.workspace, "--json"]);
}

export function buildSyncCheckpointCommand(workspace: string): CliCommand {
  const request = WorkspaceToolRequestSchema.parse({ workspace });
  return buildCommand(["sync", "checkpoint", request.workspace, "--json"]);
}
