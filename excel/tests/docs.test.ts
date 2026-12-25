import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const root = new URL("../..", import.meta.url).pathname;
const doc = readFileSync(`${root}docs/excel.md`, "utf8");
const marker = "<!-- expected output of excel/examples/example.ts -->";

/** The text of the first fenced block with the given language after the marker. */
function block(text: string, language: string, from: number): string {
  const open = "```" + language + "\n";
  const start = text.indexOf(open, from);
  assert.ok(start >= 0, `no ${language} block`);
  const end = text.indexOf("\n```", start + open.length);
  assert.ok(end >= 0, `${language} block is not closed`);
  return text.slice(start + open.length, end);
}

await test("the example output equals the text block of docs/excel.md, line by line", (): void => {
  const wasm = process.env.RICEMATH_STABILITY_WASM;
  assert.ok(wasm, "RICEMATH_STABILITY_WASM is not set");
  const run = spawnSync(
    "node",
    ["--experimental-strip-types", `${root}excel/examples/example.ts`, wasm],
    { encoding: "utf8" },
  );
  assert.equal(run.status, 0, run.stderr);
  const at = doc.indexOf(marker);
  assert.ok(at >= 0, "the marker line is missing");
  const expected = block(doc, "text", at).split("\n");
  const actual = run.stdout.replace(/\n$/, "").split("\n");
  assert.equal(actual.length, expected.length, "number of output lines");
  actual.forEach((line, index) => {
    assert.equal(line, expected[index], `output line ${String(index + 1)} differs`);
  });
});

await test("the ts block of docs/excel.md equals the source of the example", (): void => {
  const source = readFileSync(`${root}excel/examples/example.ts`, "utf8").replace(/\n$/, "");
  assert.equal(block(doc, "ts", doc.indexOf(marker)), source);
});

await test("docs/excel.md names every function of functions.json and has its sections", (): void => {
  const listed = JSON.parse(readFileSync(`${root}excel/generated/functions.json`, "utf8")) as {
    functions: { id: string; name: string }[];
  };
  assert.ok(listed.functions.length > 0);
  const fields = ["In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"];
  const titles = [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Uncertainty",
    "Release notes",
    "Help",
    "Technical notes",
  ];
  const banned = ["Status", "Why this route", "Lint and tests", "PLAN.md", "dev-0", "mutants"];
  for (const entry of listed.functions.filter((e) => !e.name.endsWith("_U"))) {
    const at = doc.indexOf(`\n### \`STABILITY.${entry.name}\`\n`);
    assert.ok(at >= 0, `section for ${entry.name} is missing`);
    const next = doc.indexOf("\n### ", at + 5);
    const end = next < 0 ? doc.length : next;
    const part = doc.slice(at, end);
    for (const field of fields) {
      assert.ok(part.includes(`**${field}:**`), `${entry.name}: field ${field} is missing`);
    }
  }
  for (const entry of listed.functions.filter((e) => e.name.endsWith("_U"))) {
    assert.ok(doc.includes(`STABILITY.${entry.name}(`), `${entry.name} is not listed`);
  }
  for (const title of titles) {
    assert.ok(doc.includes(`\n## ${title}\n`), `section ${title} is missing`);
  }
  for (const word of banned) {
    assert.ok(
      !doc.includes(`\n## ${word}\n`) && !doc.includes(`\n### ${word}\n`),
      `internal section ${word} is present`,
    );
  }
  assert.ok(doc.includes("<!-- user-page -->"), "user-page marker is missing");
  assert.ok(doc.includes("https://justanyone.com"), "footer is missing");
  assert.ok(!doc.includes("TODO"), "the document has a TODO");
});
