import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { table } from "../src/register.ts";

const excel = new URL("..", import.meta.url).pathname;

/** Copy `excel/` (without tests) to a temporary folder and run the tool there. */
function sandbox(): { dir: string; run: (...args: string[]) => ReturnType<typeof spawnSync> } {
  const dir = mkdtempSync(join(tmpdir(), "addin-"));
  cpSync(excel, dir, { recursive: true, filter: (from) => !from.includes("/tests") });
  const run = (...args: string[]): ReturnType<typeof spawnSync> =>
    spawnSync("node", [join(dir, "tools/addin.mjs"), ...args], { encoding: "utf8" });
  return { dir, run };
}

interface Listed {
  functions: { id: string }[];
}

await test("functions-json --check passes and lists 40 functions and 40 _U twins", () => {
  const { run, dir } = sandbox();
  assert.equal(run("functions-json", "--check").status, 0);
  const listed = JSON.parse(readFileSync(join(dir, "generated/functions.json"), "utf8")) as Listed;
  assert.equal(listed.functions.length, 80);
});

await test("one changed @param makes --check fail and name the function", () => {
  const { run, dir } = sandbox();
  const file = join(dir, "src/functions.ts");
  const text = readFileSync(file, "utf8");
  writeFileSync(file, text.replace("@param lEff Effective length", "@param lEff Changed length"));
  const result = run("functions-json", "--check");
  assert.notEqual(result.status, 0);
  assert.match(String(result.stderr), /differs at line/);
  const bare = readFileSync(file, "utf8").replace(/@param lEff .*\n/, "@param lEff\n");
  writeFileSync(file, bare);
  const missing = run("functions-json", "--check");
  assert.notEqual(missing.status, 0);
  assert.match(String(missing.stderr), /EULER_LOAD/);
});

await test("check-manifest passes, and fails for a wrong namespace or a missing resource", () => {
  const { run, dir } = sandbox();
  assert.equal(run("check-manifest").status, 0);
  const file = join(dir, "manifest.xml");
  const text = readFileSync(file, "utf8");
  const wrong = text.replace(
    'Namespace" DefaultValue="STABILITY"',
    'Namespace" DefaultValue="OTHER"',
  );
  writeFileSync(file, wrong);
  assert.notEqual(run("check-manifest").status, 0);
  writeFileSync(file, text.replace("excel/functions.json", "excel/nothing.json"));
  const result = run("check-manifest");
  assert.notEqual(result.status, 0);
  assert.match(String(result.stderr), /nothing\.json/);
});

await test("the map of register.ts holds every id of functions.json and no other", () => {
  const path = join(excel, "generated/functions.json");
  const listed = JSON.parse(readFileSync(path, "utf8")) as Listed;
  const ids = listed.functions.map((f) => f.id).sort();
  assert.deepEqual(Object.keys(table).sort(), ids);
});
