// Tests of the gate check tools/version-check/python-version.mjs. Run: node --test tools/version-check/
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { compareVersions, tableVersion } from './python-version.mjs';

const script = fileURLToPath(new URL('./python-version.mjs', import.meta.url));
const cargo = (version) => `[package]\nname = "c"\nversion = "${version}"\n\n[dependencies]\nlibm = { version = "0.2" }\n`;
const pyproject = (version) => `[build-system]\nrequires = ["maturin"]\n\n[project]\nname = "p"\nversion = "${version}"\n`;

test('equal versions pass', () => {
  assert.equal(compareVersions(cargo('0.1.1'), pyproject('0.1.1')), null);
});

test('different versions fail and name both versions', () => {
  const error = compareVersions(cargo('0.1.1'), pyproject('0.1.0'));
  assert.match(error, /0\.1\.0 differs from Cargo\.toml version 0\.1\.1/);
});

test('a missing version fails', () => {
  assert.match(compareVersions('[package]\nname = "c"\n', pyproject('0.1.1')), /Cargo\.toml/);
  assert.match(compareVersions(cargo('0.1.1'), '[project]\nname = "p"\n'), /pyproject/);
});

test('only the version of the named table counts', () => {
  const text = '[workspace]\nversion = "9.9.9"\n[package]\nversion = "0.1.1"\n';
  assert.equal(tableVersion(text, 'package'), '0.1.1');
  assert.equal(tableVersion('[dependencies]\nversion = "1"\n', 'package'), null);
});

test('the command exits 1 on a pyproject version that differs, and 0 on equal versions', () => {
  const dir = mkdtempSync(join(tmpdir(), 'python-version-'));
  writeFileSync(join(dir, 'Cargo.toml'), cargo('0.1.1'));
  writeFileSync(join(dir, 'pyproject.toml'), pyproject('0.1.0'));
  assert.throws(
    () => execFileSync('node', [script, join(dir, 'Cargo.toml'), join(dir, 'pyproject.toml')], { stdio: 'pipe' }),
    (error) => error.status === 1,
  );
  writeFileSync(join(dir, 'pyproject.toml'), pyproject('0.1.1'));
  execFileSync('node', [script, join(dir, 'Cargo.toml'), join(dir, 'pyproject.toml')], { stdio: 'pipe' });
});

test('the repository head has equal versions', () => {
  const root = fileURLToPath(new URL('../../', import.meta.url));
  const error = compareVersions(
    readFileSync(join(root, 'Cargo.toml'), 'utf8'),
    readFileSync(join(root, 'python/pyproject.toml'), 'utf8'),
  );
  assert.equal(error, null);
});
