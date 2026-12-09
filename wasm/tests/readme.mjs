// Test of the npm page wasm/js/README.md (node --test wasm/tests/readme.mjs, under 1 minute).
// It checks the section order, the links, the old repository name and the function table. It runs the first
// Node example on the packed package, installed in a temporary node_modules as in package.mjs.
// A comment `// prints: <text>` in the example gives one expected output line. Nothing is published.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { after, test } from 'node:test';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../..', import.meta.url));
const pkgDir = join(root, 'wasm', 'js');
const readme = readFileSync(join(pkgDir, 'README.md'), 'utf8');
const work = mkdtempSync(join(tmpdir(), 'rm-stability-readme-'));

after(() => rmSync(work, { recursive: true, force: true }));

const SECTIONS = ['# @ricemath/stability', '## Install', '## Example (Node)', '## Example (browser)', '## Functions',
  '## Errors', '## Numbers and accuracy', '## Documentation', '## Licence'];
const OLD_NAME = 'ricemath-stability-rust';

/** The heading lines of levels 1 and 2 outside the code blocks. */
function headings(text) {
  let fenced = false;
  return text.split('\n').filter((line) => {
    if (line.startsWith('```')) fenced = !fenced;
    return !fenced && /^##? /.test(line);
  });
}

/** The targets of all links: inline links, reference definitions, angle links and bare addresses. */
function links(text) {
  const patterns = [/\]\(\s*<?([^)\s>]*)/g, /^\s*\[[^\]]+\]:\s*<?([^\s>]+)/gm, /<([a-z][a-z0-9+.-]*:[^\s>]*)>/gi,
    /(?:href|src)=["']([^"']*)/gi, /\b(http:\/\/[^\s)>"'`]*)/g];
  return patterns.flatMap((pattern) => [...text.matchAll(pattern)].map((match) => match[1]));
}

/** Fail with the number and the text of each line that names the old repository. */
function checkOldName(text) {
  const bad = text.split('\n').flatMap((line, i) => (line.includes(OLD_NAME) ? [`line ${i + 1}: ${line}`] : []));
  assert.deepEqual(bad, [], `wasm/js/README.md names ${OLD_NAME}:\n${bad.join('\n')}`);
}

/** The text of one `##` section. */
function section(title) {
  const start = readme.indexOf(`\n${title}\n`);
  assert.ok(start >= 0, `section ${title}`);
  const end = readme.indexOf('\n## ', start + title.length + 2);
  return readme.slice(start, end < 0 ? readme.length : end);
}

test('the sections are in the order of the npm page', () => {
  assert.deepEqual(headings(readme), SECTIONS);
});

test('every link starts with https://', () => {
  const found = links(readme);
  assert.ok(found.includes('https://github.com/ricemath/ricemath-stability/blob/HEAD/docs/wasm.md'));
  assert.deepEqual(found.filter((link) => !link.startsWith('https://')), []);
});

test('no line names the old repository', () => {
  checkOldName(readme);
});

test('a line that names the old repository fails and is named', () => {
  const line = `See https://github.com/ricemath/${OLD_NAME} here.`;
  const number = readme.split('\n').length + 1;
  assert.throws(() => checkOldName(`${readme}\n${line}`), (error) => error.message.includes(`line ${number}: ${line}`));
});

test('the function table names every export of stability.d.ts', () => {
  const types = readFileSync(join(pkgDir, 'stability.d.ts'), 'utf8');
  const body = /export interface Functions \{\n([\s\S]*?)\n\}/.exec(types)?.[1] ?? '';
  const members = [...body.matchAll(/^ {2}(\w+)\((.*?)\):/gm)]
    .map((m) => `${m[1]}(${m[2].replaceAll(': number', '')})`);
  assert.equal(members.length, 40);
  const table = section('## Functions');
  const names = [...members, 'load(source)', 'STATUS', 'StabilityError', 'call(name, args)'];
  assert.deepEqual(names.filter((name) => !table.includes(`\`${name}\``)), []);
});

test('the first Node example runs on the packed package and prints the output of its comments', () => {
  const code = /```js\n([\s\S]*?)\n```/.exec(section('## Example (Node)'))?.[1];
  assert.ok(code, 'a js code block in ## Example (Node)');
  const expected = [...code.matchAll(/\/\/ prints: (.*)$/gm)].map((match) => match[1]);
  assert.ok(expected.length > 0, 'the example has "// prints:" comments');
  execFileSync('bash', [join(root, 'wasm', 'build-npm.sh'), '--offline', '--quiet'], { cwd: root, stdio: 'inherit' });
  const out = execFileSync('npm', ['pack', '--json', '--pack-destination', work], { cwd: pkgDir, encoding: 'utf8' });
  const install = join(work, 'app', 'node_modules', '@ricemath', 'stability');
  mkdirSync(install, { recursive: true });
  execFileSync('tar', ['-xzf', join(work, JSON.parse(out)[0].filename), '-C', install, '--strip-components=1']);
  writeFileSync(join(work, 'app', 'example.mjs'), code);
  const actual = execFileSync(process.execPath, ['example.mjs'], { cwd: join(work, 'app'), encoding: 'utf8' });
  assert.deepEqual(actual.trimEnd().split('\n'), expected);
});
