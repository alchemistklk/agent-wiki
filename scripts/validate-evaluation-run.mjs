#!/usr/bin/env node
import fs from "node:fs";
import path from "node:path";

const requiredFiles = [
  "manifest.json",
  "corpus.jsonl",
  "questions.jsonl",
  "answers.jsonl",
  "scores.jsonl",
  "summary.json",
  "README.md",
];

const requiredFields = {
  "manifest.json": ["version", "run_id", "status", "created_at", "systems", "notes"],
  "summary.json": ["version", "run_id", "question_count", "publication_status", "systems"],
  "corpus.jsonl": ["id", "path", "domain", "source_type", "truth_status"],
  "questions.jsonl": [
    "id",
    "domain",
    "type",
    "question",
    "expected_facts",
    "required_sources",
    "difficulty",
    "repeated_question_candidate",
  ],
  "answers.jsonl": [
    "question_id",
    "system",
    "answer",
    "latency_ms",
    "context_files",
    "context_bytes",
  ],
  "scores.jsonl": [
    "question_id",
    "system",
    "accuracy_score",
    "required_facts_present",
    "required_facts_total",
    "stale_answer",
    "hallucinated_detail_count",
    "source_correctness",
    "user_correction_needed",
  ],
};

const metricFields = [
  "average_accuracy_score",
  "required_fact_recall",
  "stale_answer_rate",
  "hallucinated_detail_rate",
  "source_correctness",
  "average_first_answer_latency_ms",
  "average_repeated_answer_latency_ms",
  "average_context_bytes",
];

function fail(message) {
  console.error(`evaluation validation failed: ${message}`);
  process.exit(1);
}

function readJson(filePath) {
  try {
    return JSON.parse(fs.readFileSync(filePath, "utf8"));
  } catch (error) {
    fail(`${filePath} is not valid JSON: ${error.message}`);
  }
}

function assertFields(record, fields, label) {
  for (const field of fields) {
    if (!(field in record)) {
      fail(`${label} is missing required field: ${field}`);
    }
  }
}

function readJsonl(filePath) {
  const lines = fs
    .readFileSync(filePath, "utf8")
    .split(/\r?\n/)
    .filter((line) => line.trim().length > 0);
  if (lines.length === 0) {
    fail(`${filePath} must contain at least one JSONL record`);
  }

  return lines.map((line, index) => {
    try {
      return JSON.parse(line);
    } catch (error) {
      fail(`${filePath}:${index + 1} is not valid JSON: ${error.message}`);
    }
  });
}

const runDir = process.argv[2];
if (!runDir) {
  fail("usage: node scripts/validate-evaluation-run.mjs <run-dir>");
}

for (const file of requiredFiles) {
  const filePath = path.join(runDir, file);
  if (!fs.existsSync(filePath)) {
    fail(`${runDir} is missing ${file}`);
  }
}

for (const file of ["manifest.json", "summary.json"]) {
  const filePath = path.join(runDir, file);
  const record = readJson(filePath);
  assertFields(record, requiredFields[file], file);
}

for (const file of ["corpus.jsonl", "questions.jsonl", "answers.jsonl", "scores.jsonl"]) {
  const filePath = path.join(runDir, file);
  const records = readJsonl(filePath);
  for (const [index, record] of records.entries()) {
    assertFields(record, requiredFields[file], `${file}:${index + 1}`);
  }
}

const summary = readJson(path.join(runDir, "summary.json"));
for (const [system, metrics] of Object.entries(summary.systems)) {
  assertFields(metrics, metricFields, `summary.json systems.${system}`);
}

console.log(`evaluation run valid: ${runDir}`);
