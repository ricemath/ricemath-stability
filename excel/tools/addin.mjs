// Add-in tool: functions-json [--check], check-manifest, build <out>. Standard library only.
import { spawnSync } from "node:child_process";
import {
  copyFileSync,
  existsSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  writeFileSync,
} from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const excel = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const repo = resolve(excel, "..");
const jsonPath = join(excel, "generated", "functions.json");
const manifestPath = join(excel, "manifest.xml");
const WASM = "ricemath_stability_wasm.wasm";
const ORIGIN = "https://localhost:3000/";
// Files the build writes, as paths under the served root.
const SERVED = new Set([
  "excel/src/functions.html",
  "excel/src/register.js",
  `excel/src/${WASM}`,
  "excel/functions.json",
  "excel/manifest.xml",
]);
const BLOCK = /\/\*\*([\s\S]*?)\*\/\s*export function (\w+)\(([^)]*)\)\s*:\s*([^{]+?)\s*\{/g;
const URL_ATTR = /<bt:Url [^>]*DefaultValue="([^"]*)"/g;

function fail(message) {
  process.stderr.write(`addin: ${message}\n`);
  process.exit(1);
}

function parseBlocks(text) {
  const out = [];
  for (const m of text.matchAll(BLOCK)) {
    if (!m[1].includes("@customfunction")) continue;
    const lines = m[1].split("\n").map((l) => l.replace(/^\s*\*? ?/, "").trim());
    const tags = [];
    const desc = [];
    for (const line of lines) {
      if (line.startsWith("@")) tags.push(line);
      else if (tags.length > 0) tags[tags.length - 1] += ` ${line}`;
      else if (line !== "") desc.push(line);
    }
    out.push({ id: m[2], sig: m[3], ret: m[4], desc: desc.join(" ").trim(), tags });
  }
  return out;
}

function describe(block) {
  const name = block.tags
    .find((t) => t.startsWith("@customfunction "))
    ?.slice(16)
    .trim();
  if (!name) fail(`${block.id}: no name after @customfunction`);
  if (block.desc === "") fail(`${name}: block has no description`);
  const docs = new Map();
  for (const t of block.tags.filter((x) => x.startsWith("@param "))) {
    const [, pname, ...rest] = t.split(/\s+/);
    docs.set(pname, rest.join(" ").trim());
  }
  const parameters = [];
  const raws = block.sig.split(",").map((s) => s.trim());
  for (const raw of raws.filter((s) => s !== "")) {
    const [pname, type] = raw.split(":").map((s) => s.trim());
    const text = docs.get(pname);
    if (!text) fail(`${name}: @param ${pname} has no text`);
    const dimensionality = type === "number" ? "scalar" : "matrix";
    parameters.push({ name: pname, description: text, type: "number", dimensionality });
  }
  const dimensionality = block.ret === "number" ? "scalar" : "matrix";
  const result = { type: "number", dimensionality };
  return { id: block.id, name, description: block.desc, parameters, result };
}

function generate() {
  const dir = join(excel, "src");
  const functions = readdirSync(dir)
    .filter((f) => f.endsWith(".ts"))
    .sort()
    .flatMap((f) => parseBlocks(readFileSync(join(dir, f), "utf8")).map(describe));
  return `${JSON.stringify({ functions }, null, 2)}\n`;
}

function functionsJson(check) {
  const next = generate();
  if (!check) {
    mkdirSync(dirname(jsonPath), { recursive: true });
    writeFileSync(jsonPath, next);
    return;
  }
  const have = existsSync(jsonPath) ? readFileSync(jsonPath, "utf8").split("\n") : [];
  const want = next.split("\n");
  for (let i = 0; i < Math.max(have.length, want.length); i += 1) {
    if (have[i] !== want[i]) {
      const got = JSON.stringify(have[i]);
      fail(`functions.json differs at line ${i + 1}: have ${got}, want ${JSON.stringify(want[i])}`);
    }
  }
}

function wellFormed(xml) {
  const stack = [];
  const body = xml.replace(/<\?[\s\S]*?\?>|<!--[\s\S]*?-->/g, "");
  for (const m of body.matchAll(/<(\/?)([\w:]+)[^>]*?(\/?)>/g)) {
    if (m[3] === "/") continue;
    if (m[1] === "") stack.push(m[2]);
    else if (stack.pop() !== m[2]) fail(`manifest: unexpected closing tag ${m[2]}`);
  }
  if (stack.length > 0) fail(`manifest: unclosed tag ${stack.pop()}`);
}

function manifestFiles(xml) {
  return [...xml.matchAll(URL_ATTR)].map((m) => m[1].replace(ORIGIN, ""));
}

function checkManifest() {
  const xml = readFileSync(manifestPath, "utf8");
  wellFormed(xml);
  const id = /<Id>([^<]*)<\/Id>/.exec(xml)?.[1] ?? "";
  const guid = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;
  if (!guid.test(id)) fail(`manifest: Id is not a GUID: ${id}`);
  const ns = /<bt:String id="Functions.Namespace"[^>]*DefaultValue="([^"]*)"/.exec(xml);
  if (ns?.[1] !== "STABILITY") fail("manifest: namespace is not STABILITY");
  const pkg = JSON.parse(readFileSync(join(excel, "package.json"), "utf8"));
  const version = /<Version>([^<]*)<\/Version>/.exec(xml)?.[1];
  if (version !== `${pkg.version}.0`) fail(`manifest: Version ${version} is not ${pkg.version}.0`);
  for (const path of manifestFiles(xml)) {
    if (!SERVED.has(path)) fail(`manifest: resource ${path} is not a file the build writes`);
  }
}

function copy(from, to) {
  mkdirSync(dirname(to), { recursive: true });
  copyFileSync(from, to);
}

function buildAll(out) {
  if (!out) fail("build needs an output directory");
  const dist = resolve(out);
  const args = ["-p", join(excel, "tsconfig.json"), "--noEmit", "false", "--outDir", dist];
  const tsc = spawnSync("tsc", [...args, "--rootDir", repo], { stdio: "inherit" });
  if (tsc.status !== 0) fail("tsc failed");
  copy(join(repo, "wasm/js/stability.js"), join(dist, "wasm/js/stability.js"));
  const wasm = join(repo, "target/wasm", WASM);
  if (existsSync(wasm)) copy(wasm, join(dist, "excel/src", WASM));
  else process.stdout.write(`SKIPPED: ${WASM} is not built; the module is not in the build\n`);
  copy(join(excel, "src/functions.html"), join(dist, "excel/src/functions.html"));
  copy(jsonPath, join(dist, "excel/functions.json"));
  copy(manifestPath, join(dist, "excel/manifest.xml"));
  for (const path of manifestFiles(readFileSync(manifestPath, "utf8"))) {
    if (!existsSync(join(dist, path))) fail(`build: manifest file ${path} is missing`);
  }
}

const [command, arg] = process.argv.slice(2);
if (command === "functions-json") functionsJson(arg === "--check");
else if (command === "check-manifest") checkManifest();
else if (command === "build") buildAll(arg);
else fail("usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
