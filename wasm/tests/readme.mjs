// Test of the npm page wasm/js/README.md (node --test wasm/tests/readme.mjs, under 1 minute).
// It checks the section order, the links, the old repository name and the function table. It runs every
// js block that a "Prints:" text block follows, on the packed package installed in a temporary node_modules
// as in package.mjs, and compares the output with the text block. A block with no import line is a function
// example: it runs after `const m = await load();`. Nothing is published.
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

const SECTIONS = ['# @ricemath/stability, for JavaScript and TypeScript', '## Install', '## Quick start', '## Functions',
  '## Uncertainty', '## Errors', '## Number types', '## Accuracy', '## Release notes', '## Help', '## Technical notes'];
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
  assert.ok(found.includes('https://github.com/ricemath/ricemath-stability/blob/main/docs/wasm.md'));
  assert.deepEqual(found.filter((link) => !link.startsWith('https://') && !link.startsWith('#')), []);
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
  const body = /export interface Functions extends NumberForms \{\n([\s\S]*?)\n\}/.exec(types)?.[1] ?? '';
  const seen = new Set();
  const members = [...body.matchAll(/^ {2}(\w+)\((.*?)\):/gm)]
    .filter((m) => !seen.has(m[1]) && seen.add(m[1]))
    .map((m) => `${m[1]}(${m[2].replaceAll(': number', '')})`);
  assert.equal(members.length, 40);
  const table = section('## Functions');
  const names = [...members, 'load(source)', 'STATUS', 'StabilityError', 'call(name, args)'];
  const shown = (name) => table.includes(`\`${name}\``) || table.includes(`[\`${name.split('(')[0]}\`]`);
  assert.deepEqual(names.filter((name) => !shown(name)), []);
});

test('every example that has a Prints block runs on the packed package and prints the page text', () => {
  const pairs = [...readme.matchAll(/```js\n((?:(?!```)[\s\S])*?)\n```\n\nPrints:\n\n```text\n([\s\S]*?)\n```/g)];
  assert.ok(pairs.length >= 23, `${pairs.length} examples with output`);
  execFileSync('bash', [join(root, 'wasm', 'build-npm.sh'), '--offline', '--quiet'], { cwd: root, stdio: 'inherit' });
  const out = execFileSync('npm', ['pack', '--json', '--pack-destination', work], { cwd: pkgDir, encoding: 'utf8' });
  const install = join(work, 'app', 'node_modules', '@ricemath', 'stability');
  mkdirSync(install, { recursive: true });
  execFileSync('tar', ['-xzf', join(work, JSON.parse(out)[0].filename), '-C', install, '--strip-components=1']);
  pairs.forEach(([, code, expected], i) => {
    const program = /^import /m.test(code) ? code
      : `import { load } from '@ricemath/stability';\nconst m = await load();\n${code}\n`;
    writeFileSync(join(work, 'app', `example${i}.mjs`), program);
    const actual = execFileSync(process.execPath, [`example${i}.mjs`], { cwd: join(work, 'app'), encoding: 'utf8' });
    assert.equal(actual.trimEnd(), expected, `example ${i}:\n${code}`);
  });
});
