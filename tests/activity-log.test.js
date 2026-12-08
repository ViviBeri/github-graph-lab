import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import {
  createActivityEntry,
  parseActivityLog,
  appendActivityEntry,
} from "../scripts/activity-log.js";

const fixedDate = new Date("2026-12-08T10:30:00.000Z");
const summary = "Implemented automated repository validation.";

test("creates an activity entry using UTC date", () => {
  const entry = createActivityEntry(summary, "ViviBeri", fixedDate);
  assert.equal(entry.date, "2026-12-08");
  assert.equal(entry.source, "workflow_dispatch");
  assert.equal(entry.actor, "ViviBeri");
});

test("rejects short descriptions", () => {
  assert.throws(() => createActivityEntry("Too short", "ViviBeri", fixedDate), /20–500/);
});

test("rejects descriptions over 500 characters", () => {
  assert.throws(() => createActivityEntry("A".repeat(501), "ViviBeri", fixedDate), /20–500/);
});

test("rejects a missing actor", () => {
  assert.throws(() => createActivityEntry(summary, "", fixedDate), /actor/);
});

test("parses valid activity records", () => {
  const entry = createActivityEntry(summary, "ViviBeri", fixedDate);
  assert.deepEqual(parseActivityLog(JSON.stringify(entry)), [entry]);
});

test("rejects inconsistent record dates", () => {
  const entry = createActivityEntry(summary, "ViviBeri", fixedDate);
  entry.date = "2025-01-01";
  assert.throws(() => parseActivityLog(JSON.stringify(entry)), /inconsistent date/);
});

test("rejects synthetic records", () => {
  const entry = createActivityEntry(summary, "ViviBeri", fixedDate);
  entry.source = "synthetic";
  assert.throws(() => parseActivityLog(JSON.stringify(entry)), /Invalid activity record/);
});

test("appends records without overwriting previous activity", () => {
  const directory = fs.mkdtempSync(path.join(os.tmpdir(), "graph-lab-"));
  try {
    const file = path.join(directory, "activity-log.jsonl");
    appendActivityEntry(file, summary, "ViviBeri", fixedDate);
    appendActivityEntry(file, "Added regression coverage for activity logging.", "ViviBeri", fixedDate);
    assert.equal(parseActivityLog(fs.readFileSync(file, "utf8")).length, 2);
  } finally {
    fs.rmSync(directory, { recursive: true, force: true });
  }
});
