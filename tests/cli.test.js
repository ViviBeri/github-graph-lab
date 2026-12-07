import test from "node:test";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const script = path.join(root, "index.js");

function run(args = [], cwd = root) {
  return spawnSync(process.execPath, [script, ...args], {
    cwd,
    encoding: "utf8",
  });
}

test("default invocation is a dry run", () => {
  const result = run();

  assert.equal(result.status, 0, result.stderr);
  assert.match(result.stdout, /Mode: DRY RUN/);
  assert.match(result.stdout, /Nothing changed/);
});

test("valid square selection is previewed", () => {
  const result = run(["--mark=0,0"]);

  assert.equal(result.status, 0, result.stderr);
  assert.match(result.stdout, /2025-12-07/);
  assert.match(result.stdout, /1 commits planned/);
});

test("invalid square coordinates are rejected", () => {
  const result = run(["--mark=53,0"]);

  assert.notEqual(result.status, 0);
  assert.match(result.stderr, /x must be an integer from 0 to 52/);
});

test("--push cannot run without --execute", () => {
  const result = run(["--push"]);

  assert.notEqual(result.status, 0);
  assert.match(result.stderr, /--push requires --execute/);
});


test("dry-run square preview works outside a Git repository", () => {
  const temporaryDirectory = mkdtempSync(path.join(tmpdir(), "github-graph-lab-"));

  try {
    const result = run(["--mark=0,0"], temporaryDirectory);

    assert.equal(result.status, 0, result.stderr);
    assert.match(result.stdout, /Mode: DRY RUN/);
    assert.match(result.stdout, /2025-12-07/);
    assert.match(result.stdout, /Nothing changed/);
  } finally {
    rmSync(temporaryDirectory, { recursive: true, force: true });
  }
});

test("zero commit count is rejected", () => {
  const result = run(["--count=0"]);

  assert.notEqual(result.status, 0);
  assert.match(result.stderr, /n must be a positive integer/);
});

test("non-numeric commit count is rejected", () => {
  const result = run(["--count=invalid"]);

  assert.notEqual(result.status, 0);
  assert.match(result.stderr, /n must be a positive integer/);
});

test("invalid weekday coordinates are rejected", () => {
  const result = run(["--mark=0,7"]);

  assert.notEqual(result.status, 0);
  assert.match(result.stderr, /y must be an integer from 0 to 6/);
});
