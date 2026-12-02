import test from "node:test";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";

const source = await readFile(new URL("../index.js", import.meta.url), "utf8");

test("the contribution grid is configured for exactly 53 weeks", () => {
  assert.match(source, /startDate:\s*"2025-11-23"/);
  assert.match(source, /endDate:\s*"2026-11-28"/);
  assert.match(source, /end\.diff\(start,\s*"days"\) !== 370/);
  assert.match(source, /start\.day\(\) !== 0 \|\| end\.day\(\) !== 6/);
});

test("square coordinates are bounded to 53 weeks and seven weekdays", () => {
  const helper = source.match(/function getDateForSquare\(x, y\) \{[\s\S]*?\n\}/);
  assert.ok(helper, "getDateForSquare must exist");
  assert.match(helper[0], /x < 0 \|\| x > 52/);
  assert.match(helper[0], /y < 0 \|\| y > 6/);
  assert.match(helper[0], /CONFIG\.skipWeekends && \(y === 0 \|\| y === 6\)/);
});

test("the program stages only data.json and requires explicit execution before pushing", () => {
  assert.match(source, /const dryRun = !execute/);
  assert.match(source, /if \(pushRequested && !execute\)/);
  assert.match(source, /git\.add\(\["--", DATA_FILE\]\)/);
  assert.doesNotMatch(source, /git\.add\(\s*["']\.["']\s*\)/);
});
