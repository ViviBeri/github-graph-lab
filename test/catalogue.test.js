import test from "node:test";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";

const app = await readFile(new URL("../site/app.js", import.meta.url), "utf8");
const html = await readFile(new URL("../site/index.html", import.meta.url), "utf8");

test("catalogue exposes search, result count, empty state, and all category filters", () => {
  for (const id of ["card-grid", "search", "result-count", "empty-state"]) {
    assert.ok(html.includes(`id="${id}"`), `missing #${id}`);
  }
  for (const category of ["all", "achievement", "experimental", "historical", "highlight"]) {
    assert.ok(html.includes(`data-filter="${category}"`), `missing ${category} filter`);
  }
});

test("rendering uses safe text insertion and replaces stale result cards", () => {
  assert.ok(app.includes("heading.textContent = entry.name"));
  assert.ok(app.includes("description.textContent = entry.summary"));
  assert.ok(app.includes("status.textContent = entry.status"));
  assert.ok(app.includes("grid.replaceChildren(...filtered.map(createCard))"));
});

test("search covers names, descriptions, status, labels, and keywords", () => {
  assert.ok(app.includes("const haystack = `${entry.name} ${entry.summary} ${entry.status} ${labels[entry.kind]} ${entry.keywords}`"));
  assert.ok(app.includes('search.addEventListener("input", render)'));
});

test("empty search results are announced and the empty state is shown", () => {
  assert.ok(app.includes("count.textContent = `${filtered.length} of ${entries.length} entries`"));
  assert.ok(app.includes("empty.hidden = filtered.length !== 0"));
  assert.ok(app.includes("grid.hidden = filtered.length === 0"));
});
