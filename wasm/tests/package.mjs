// Test of the npm package @ricemath/stability (node --test wasm/tests/package.mjs, under 1 minute).
// It runs wasm/build-npm.sh, packs wasm/js with npm pack, extracts the tarball into a temporary
// node_modules, imports @ricemath/stability from there and replays one recorded fixture row through
// load() with no argument and through load(bytes). Nothing is published.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, statSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { after, before, test } from 'node:test';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../..', import.meta.url));
const pkgDir = join(root, 'wasm', 'js');
const manifest = JSON.parse(readFileSync(join(pkgDir, 'package.json'), 'utf8'));
const work = mkdtempSync(join(tmpdir(), 'rm-stability-npm-'));
/** @type {{path: string}[]} */
let packed = [];
let tarball = '';

before(() => {
  execFileSync('bash', [join(root, 'wasm', 'build-npm.sh'), '--offline', '--quiet'], { cwd: root, stdio: 'inherit' });
  const out = execFileSync('npm', ['pack', '--json', '--pack-destination', work], {
    cwd: pkgDir,
    encoding: 'utf8',
  });
  const info = JSON.parse(out)[0];
  packed = info.files;
  tarball = join(work, info.filename);
});

after(() => rmSync(work, { recursive: true, force: true }));

test('build-npm.sh puts the module and the licence files into wasm/js', () => {
  for (const f of ['stability.wasm', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    assert.ok(existsSync(join(pkgDir, f)), `${f} missing`);
  }
  for (const f of ['LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    assert.deepEqual(readFileSync(join(pkgDir, f)), readFileSync(join(root, f)), `${f} differs from root`);
  }
  const ignored = execFileSync('git', ['check-ignore', 'wasm/js/stability.wasm', 'wasm/js/LICENSE-MIT',
    'wasm/js/LICENSE-APACHE', 'wasm/js/NOTICE'], { cwd: root, encoding: 'utf8' });
  assert.equal(ignored.trim().split('\n').length, 4, 'copied files are git-ignored');
});

test('package.json is publishable and matches the root Cargo.toml', () => {
  assert.equal(Object.hasOwn(manifest, 'private'), false);
  const cargo = readFileSync(join(root, 'Cargo.toml'), 'utf8');
  assert.equal(manifest.version, /^version = "([^"]+)"/m.exec(cargo)?.[1]);
  assert.equal(manifest.name, '@ricemath/stability');
  assert.deepEqual(manifest.publishConfig, { access: 'public' });
  assert.equal(manifest.repository.directory, 'wasm/js');
  assert.ok(manifest.repository.url.includes(/^repository = "https:\/\/([^"]+)"/m.exec(cargo)?.[1]));
  for (const f of ['stability.wasm', 'stability.js', 'stability.d.ts', 'README.md', 'LICENSE-MIT',
    'LICENSE-APACHE', 'NOTICE']) {
    assert.ok(manifest.files.includes(f), `files lists ${f}`);
  }
});

// STAB-NPM-PACKAGE-METADATA: npm checks the repository of a package published with provenance.
test('package.json names the GitHub repository in repository, homepage and bugs', () => {
  const cargo = readFileSync(join(root, 'Cargo.toml'), 'utf8');
  const repository = /^repository = "([^"]+)"/m.exec(cargo)?.[1];
  assert.ok(repository, 'root Cargo.toml has a repository field');
  assert.equal(manifest.repository?.url, `git+${repository}.git`, 'repository.url must equal "git+" + the Cargo.toml repository + ".git"');
  assert.equal(manifest.repository?.directory, 'wasm/js', 'repository.directory must be "wasm/js"');
  assert.ok(typeof manifest.homepage === 'string' && manifest.homepage.startsWith(repository), 'homepage must start with the Cargo.toml repository');
  assert.ok(typeof manifest.bugs?.url === 'string' && manifest.bugs.url.startsWith(repository), 'bugs.url must start with the Cargo.toml repository');
});

test('package.json has keywords and a version equal to the root Cargo.toml version', () => {
  const cargo = readFileSync(join(root, 'Cargo.toml'), 'utf8');
  const cargoVersion = /^version = "([^"]+)"/m.exec(cargo)?.[1];
  assert.equal(manifest.version, cargoVersion, 'version must equal the root Cargo.toml version');
  assert.ok(Array.isArray(manifest.keywords) && manifest.keywords.length > 0, 'keywords must be a non-empty array');
  assert.ok(manifest.keywords.includes('webassembly') && manifest.keywords.includes('wasm'), 'keywords must include webassembly and wasm');
});

test('no file of the packed tarball contains the text ricemath-stability-rust', () => {
  const extract = join(work, 'text-check');
  mkdirSync(extract, { recursive: true });
  execFileSync('tar', ['-xzf', tarball, '-C', extract]);
  const offenders = [];
  for (const entry of readdirSync(extract, { recursive: true })) {
    const file = join(extract, String(entry));
    if (!statSync(file).isFile()) continue;
    if (readFileSync(file).includes(Buffer.from('ricemath-stability-rust'))) offenders.push(String(entry));
  }
  assert.deepEqual(offenders, [], `the tarball names ricemath-stability-rust in: ${offenders.join(', ')}`);
});

test('the tarball holds the .wasm file and no file outside the "files" list', () => {
  const paths = packed.map((f) => f.path).sort();
  console.log(`npm pack file list: ${paths.join(' ')}`);
  assert.ok(paths.includes('stability.wasm'));
  assert.deepEqual(paths, [...manifest.files, 'package.json'].sort());
  for (const f of ['LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    const packedFile = execFileSync('tar', ['-xOf', tarball, `package/${f}`]);
    assert.deepEqual(packedFile, readFileSync(join(root, f)), `packed ${f} differs from root`);
  }
});

test('load() with no argument and load(bytes) from the installed tarball replay a fixture row', () => {
  const fixtures = execFileSync('cargo', ['run', '--offline', '--quiet', '-p', 'ricemath-stability-wasm',
    '--example', 'fixture_results'], { cwd: root, encoding: 'utf8', maxBuffer: 1 << 28 });
  // Columns: R, type, id, label, argument bits, result bits, status, field. Row id 0 is euler_load.
  const row = fixtures.split('\n').map((l) => l.split('\t'))
    .find((c) => c[0] === 'R' && c[1] === 'f64' && c[2] === '0' && c[6] === '0');
  assert.ok(row, 'a successful f64 euler_load row');
  const install = join(work, 'app', 'node_modules', '@ricemath', 'stability');
  mkdirSync(install, { recursive: true });
  execFileSync('tar', ['-xzf', tarball, '-C', install, '--strip-components=1']);
  const script = `
    import { readFile } from 'node:fs/promises';
    import { load } from '@ricemath/stability';
    const view = new DataView(new ArrayBuffer(8));
    const num = (h) => { view.setBigUint64(0, BigInt('0x' + h), true); return view.getFloat64(0, true); };
    const bits = (v) => { view.setFloat64(0, v, true); return view.getBigUint64(0, true).toString(16).padStart(16, '0'); };
    const args = process.argv[1].split(',').map(num);
    const a = await load();
    const b = await load(await readFile(process.argv[2]));
    console.log(JSON.stringify({ name: a.functionNames[0], noArg: bits(a.f64.call(a.functionNames[0], args)),
      bytes: bits(b.f64.eulerLoad(...args)), version: a.version }));`;
  const out = execFileSync(process.execPath, ['--input-type=module', '-e', script, row[4],
    join(install, 'stability.wasm')], {
    cwd: join(work, 'app'),
    encoding: 'utf8',
  });
  const got = JSON.parse(out);
  assert.equal(got.name, 'euler_load');
  assert.equal(got.noArg, row[5], 'load() result bits equal the recorded fixture result');
  assert.equal(got.bytes, row[5], 'load(bytes) result bits equal the recorded fixture result');
  assert.ok(got.version.includes(manifest.version), `module version ${got.version}`);
});
