import { z } from "zod";

const NonEmptyStringSchema = z.string().min(1);

export const ProtocolResponseSchema = z.object({
  version: z.literal("v1"),
  request_id: NonEmptyStringSchema,
  ok: z.boolean(),
  data: z.unknown().nullable(),
  error: z.unknown().nullable(),
});

export const WorkspaceToolRequestSchema = z.object({
  workspace: NonEmptyStringSchema,
});

export const ReadContextFileSchema = z.object({
  path: NonEmptyStringSchema,
  content: z.string(),
});

export const ReadContextResponseSchema = z.object({
  job_id: NonEmptyStringSchema,
  summary: z.string(),
  files: z.array(ReadContextFileSchema),
});

export const PatchChangeSchema = z.object({
  path: NonEmptyStringSchema,
  operation: NonEmptyStringSchema,
  expected_hash: NonEmptyStringSchema,
  content: z.string(),
});

export const PatchRequestSchema = z.object({
  job_id: NonEmptyStringSchema,
  allowed_paths: z.array(NonEmptyStringSchema),
  changes: z.array(PatchChangeSchema),
});

export const WikiReadContextRequestSchema = z.object({
  workspace: NonEmptyStringSchema,
  jobId: NonEmptyStringSchema,
});

export const WikiApplyPatchRequestSchema = z.object({
  workspace: NonEmptyStringSchema,
  request: PatchRequestSchema,
});
