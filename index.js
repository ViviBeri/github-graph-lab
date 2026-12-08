
import fs from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";
import moment from "moment";
import jsonfile from "jsonfile";
import { simpleGit } from "simple-git";

// ============================================================
// CONFIGURATION — EDIT THESE VALUES
// ============================================================

const CONFIG = {
  defaultBranch: "main",

  // Start on Sunday and finish on Saturday for a 53-week grid.
  // This example covers 23 Nov 2025 through 28 Nov 2026.
  startDate: "2025-12-07",
  endDate: "2026-12-12",

  // Commits for each marked square.
  commitsPerSquare: 1,

  // Skip Saturday and Sunday.
  skipWeekends: false,

  // Keep false. CLI flags control execution and pushing.
  // --execute creates local commits.
  // --push additionally pushes them to origin.
};

const git = simpleGit();
const DATA_FILE = "data.json";
const DATA_PATH = path.resolve(DATA_FILE);

const args = process.argv.slice(2);
const execute = args.includes("--execute");
const pushRequested = args.includes("--push");
const dryRun = !execute;

if (pushRequested && !execute) {
  throw new Error("--push requires --execute.");
}

if (!Number.isInteger(CONFIG.commitsPerSquare) ||
    CONFIG.commitsPerSquare < 1) {
  throw new Error("commitsPerSquare must be a positive integer.");
}

const start = moment(CONFIG.startDate, "YYYY-MM-DD", true).startOf("day");
const end = moment(CONFIG.endDate, "YYYY-MM-DD", true).endOf("day");

if (!start.isValid() || !end.isValid() || end.isBefore(start)) {
  throw new Error("Invalid configured date range.");
}

if (start.day() !== 0 || end.day() !== 6) {
  throw new Error("Use a Sunday startDate and Saturday endDate.");
}

if (end.diff(start, "days") !== 370) {
  throw new Error("The configured range must cover exactly 53 weeks.");
}

// ============================================================
// SAFETY CHECKS
// ============================================================

async function assertSafeRepository() {
  const branch = (await git.revparse(["--abbrev-ref", "HEAD"])).trim();

  if (branch !== CONFIG.defaultBranch) {
    throw new Error(
      `Wrong branch: ${branch}. Switch to ${CONFIG.defaultBranch}.`
    );
  }

  const remotes = await git.getRemotes(true);

  if (!remotes.some((remote) => remote.name === "origin")) {
    throw new Error("Remote 'origin' is not configured.");
  }

  const status = await git.status();

  // Block staged changes and modifications to tracked files.
  // Untracked setup files such as package.json are allowed.
  const unsafeFiles = status.files.filter((file) => {
    const staged = file.index !== " " && file.index !== "?";
    const modifiedTracked =
      file.working_dir !== " " && file.working_dir !== "?";

    return staged || modifiedTracked;
  });

  if (unsafeFiles.length > 0) {
    throw new Error(
      "Tracked or staged changes exist. Commit or stash them first: " +
      unsafeFiles.map((file) => file.path).join(", ")
    );
  }

  console.log(`Safety checks passed on ${branch}.`);
}

// ============================================================
// DATE AND GRID HELPERS
// x = week 0..52
// y = Sunday 0 .. Saturday 6
// ============================================================

function getDateForSquare(x, y) {
  if (!Number.isInteger(x) || x < 0 || x > 52) {
    throw new Error("x must be an integer from 0 to 52.");
  }

  if (!Number.isInteger(y) || y < 0 || y > 6) {
    throw new Error("y must be an integer from 0 to 6.");
  }

  if (CONFIG.skipWeekends && (y === 0 || y === 6)) {
    throw new Error("This square is a weekend and weekends are disabled.");
  }

  const date = start.clone().add(x * 7 + y, "days");

  if (date.isAfter(end)) {
    throw new Error("Square is outside the configured date range.");
  }

  return date;
}

function randomInt(min, max) {
  return Math.floor(Math.random() * (max - min + 1)) + min;
}

function getCoordinates(date) {
  const dayOffset = date.diff(start, "days");

  return {
    x: Math.floor(dayOffset / 7),
    y: date.day(),
  };
}

// ============================================================
// DATA FILE
// Only data.json is modified and staged.
// ============================================================

async function updateDataFile(date, x, y) {
  let data = {};

  try {
    data = await jsonfile.readFile(DATA_PATH);
  } catch (error) {
    if (error.code !== "ENOENT") {
      throw error;
    }
  }

  if (
    typeof data !== "object" ||
    data === null ||
    Array.isArray(data)
  ) {
    throw new Error("data.json must contain a JSON object.");
  }

  const key = date.format("YYYY-MM-DD");
  const previous = data[key];

  const previousCount =
    previous && Number.isInteger(previous.count) ? previous.count : 0;

  data[key] = {
    x,
    y,
    count: previousCount + 1,
    updatedAt: new Date().toISOString(),
  };

  await jsonfile.writeFile(DATA_PATH, data, { spaces: 2 });
}

// ============================================================
// COMMIT ONE SQUARE
// ============================================================

async function createCommit(date, x, y) {
  if (!dryRun) {
    throw new Error("Synthetic graph simulations are preview-only.");
  }

  const dateString = date.format("YYYY-MM-DD");
  const message = `Graph experiment ${dateString} (${x},${y})`;

  if (dryRun) {
    console.log(`[DRY RUN] ${dateString} — ${message}`);
    return;
  }

  await updateDataFile(date, x, y);

  // Stage exactly one file. Never use git add .
  await git.add(["--", DATA_FILE]);

  // Use a local-time ISO timestamp for the author date.
  const timestamp = date.format("YYYY-MM-DDTHH:mm:ssZ");

  await git.raw([
    "commit",
    `--date=${timestamp}`,
    "-m",
    message,
  ]);

  console.log(`Created local commit: ${dateString}`);
}

// ============================================================
// PUSH ONCE AFTER THE WHOLE BATCH
// ============================================================

async function finishBatch(total) {
  if (total === 0) {
    console.log("No commits were selected.");
    return;
  }

  if (dryRun) {
    console.log(`[DRY RUN] ${total} commits planned. Nothing changed.`);
    return;
  }

  if (pushRequested) {
    await git.push("origin", CONFIG.defaultBranch);
    console.log("Batch pushed to origin.");
  } else {
    console.log("Local commits created. No push requested.");
  }
}

// ============================================================
// 1. MARK ONE SQUARE
// ============================================================

export async function markCommit(x, y) {
  if (!dryRun) {
    await assertSafeRepository();
  }

  const date = getDateForSquare(x, y);

  for (let i = 0; i < CONFIG.commitsPerSquare; i++) {
    await createCommit(date, x, y);
  }

  await finishBatch(CONFIG.commitsPerSquare);
}

// ============================================================
// 2. MAKE N RANDOM COMMITS
// ============================================================

export async function makeCommits(n) {
  if (!Number.isInteger(n) || n < 1) {
    throw new Error("n must be a positive integer.");
  }

  if (!dryRun) {
    await assertSafeRepository();
  }

  const totalDays = end.diff(start, "days");
  let created = 0;
  let attempts = 0;
  const maxAttempts = n * 30;

  while (created < n && attempts < maxAttempts) {
    attempts++;

    const date = start.clone().add(randomInt(0, totalDays), "days");

    if (
      CONFIG.skipWeekends &&
      (date.day() === 0 || date.day() === 6)
    ) {
      continue;
    }

    const { x, y } = getCoordinates(date);

    await createCommit(date, x, y);
    created++;
  }

  if (created !== n) {
    throw new Error(`Could only select ${created} of ${n} dates.`);
  }

  await finishBatch(created);
}

// ============================================================
// 3. DRAW A 7 x 53 PATTERN
// grid[y][x] = number of commit groups for that square.
// Each group creates CONFIG.commitsPerSquare commits.
// ============================================================

export async function drawPattern(grid) {
  if (
    !Array.isArray(grid) ||
    grid.length !== 7 ||
    grid.some((row) => !Array.isArray(row) || row.length !== 53)
  ) {
    throw new Error("Pattern must have 7 rows and 53 columns.");
  }

  for (let y = 0; y < 7; y++) {
    for (let x = 0; x < 53; x++) {
      const value = grid[y][x];

      if (!Number.isInteger(value) || value < 0) {
        throw new Error(`Invalid value at grid[${y}][${x}].`);
      }
    }
  }

  if (!dryRun) {
    await assertSafeRepository();
  }

  let total = 0;

  for (let y = 0; y < 7; y++) {
    for (let x = 0; x < 53; x++) {
      const value = grid[y][x];

      if (value === 0) {
        continue;
      }

      if (CONFIG.skipWeekends && (y === 0 || y === 6)) {
        continue;
      }

      const date = getDateForSquare(x, y);
      const count = value * CONFIG.commitsPerSquare;

      for (let i = 0; i < count; i++) {
        await createCommit(date, x, y);
        total++;
      }
    }
  }

  await finishBatch(total);
}

// ============================================================
// EXAMPLE PATTERN
// ============================================================

function createExamplePattern() {
  const grid = Array.from(
    { length: 7 },
    () => Array(53).fill(0)
  );

  // Draw a simple diagonal.
  for (let i = 0; i < 7; i++) {
    grid[i][i * 2] = 1;
  }

  return grid;
}

// ============================================================
// COMMAND LINE
// ============================================================

async function main() {
  if (execute) {
    throw new Error(
      "Synthetic graph simulations are preview-only. " +
      "Use the genuine activity logging workflow for actual work."
    );
  }

  console.log("Contribution graph experiment");
  console.log(`Mode: ${dryRun ? "DRY RUN" : "EXECUTION"}`);
  console.log(`Date range: ${CONFIG.startDate} to ${CONFIG.endDate}`);

  const markArg = args.find((arg) => arg.startsWith("--mark="));
  const countArg = args.find((arg) => arg.startsWith("--count="));

  if (markArg) {
    const coordinates = markArg.slice("--mark=".length).split(",");
    if (coordinates.length !== 2) {
      throw new Error("Use --mark=x,y.");
    }

    await markCommit(Number(coordinates[0]), Number(coordinates[1]));
    return;
  }

  if (args.includes("--example-pattern")) {
    await drawPattern(createExamplePattern());
    return;
  }

  const count = countArg ? Number(countArg.split("=")[1]) : 5;
  await makeCommits(count);
}

if (process.argv[1] &&
    path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  main().catch((error) => {
    console.error("ERROR:", error.message);
    process.exitCode = 1;
  });
}