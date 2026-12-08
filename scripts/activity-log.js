import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

export function validateSummary(value) {
  if (typeof value !== "string") throw new Error("Activity summary must be text.");
  const summary = value.trim();
  if (summary.length < 20 || summary.length > 500) {
    throw new Error("Activity summary must contain 20–500 characters.");
  }
  if (/[\u0000-\u0008\u000B\u000C\u000E-\u001F]/.test(summary)) {
    throw new Error("Activity summary contains invalid control characters.");
  }
  return summary;
}

export function createActivityEntry(summary, actor, now = new Date()) {
  const normalized = validateSummary(summary);
  if (typeof actor !== "string" || !actor.trim()) throw new Error("A valid GitHub actor is required.");
  if (!(now instanceof Date) || Number.isNaN(now.getTime())) throw new Error("Invalid activity timestamp.");
  const timestamp = now.toISOString();
  return {
    date: timestamp.slice(0, 10),
    timestamp,
    actor: actor.trim(),
    summary: normalized,
    source: "workflow_dispatch",
  };
}

export function parseActivityLog(content) {
  if (!content.trim()) return [];
  return content.trimEnd().split("\n").map((line, index) => {
    let entry;
    try {
      entry = JSON.parse(line);
    } catch {
      throw new Error(`Invalid JSON on activity log line ${index + 1}.`);
    }
    if (
      !entry || typeof entry !== "object" || Array.isArray(entry) ||
      entry.source !== "workflow_dispatch" ||
      typeof entry.actor !== "string" || !entry.actor.trim() ||
      typeof entry.timestamp !== "string" || typeof entry.date !== "string"
    ) {
      throw new Error(`Invalid activity record on line ${index + 1}.`);
    }
    const timestamp = new Date(entry.timestamp);
    if (
      Number.isNaN(timestamp.getTime()) ||
      timestamp.toISOString() !== entry.timestamp ||
      entry.date !== entry.timestamp.slice(0, 10)
    ) {
      throw new Error(`Invalid or inconsistent date on line ${index + 1}.`);
    }
    validateSummary(entry.summary);
    return entry;
  });
}

export function appendActivityEntry(filePath, summary, actor, now = new Date()) {
  const existing = fs.existsSync(filePath) ? fs.readFileSync(filePath, "utf8") : "";
  parseActivityLog(existing);
  const entry = createActivityEntry(summary, actor, now);
  fs.mkdirSync(path.dirname(filePath), { recursive: true });
  fs.appendFileSync(filePath, JSON.stringify(entry) + "\n", "utf8");
  return entry;
}

const isMain = process.argv[1] &&
  path.resolve(process.argv[1]) === fileURLToPath(import.meta.url);

if (isMain) {
  try {
    const summary = process.env.ACTIVITY_SUMMARY;
    const actor = process.env.GITHUB_ACTOR;
    if (!summary || !actor) throw new Error("ACTIVITY_SUMMARY and GITHUB_ACTOR are required.");
    const entry = appendActivityEntry(path.resolve("activity-log.jsonl"), summary, actor);
    console.log(`Recorded genuine activity for ${entry.date}.`);
  } catch (error) {
    console.error("Activity logging failed:", error.message);
    process.exitCode = 1;
  }
}
