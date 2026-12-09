// Gate check: `version` in python/pyproject.toml must equal `version` in the root Cargo.toml.
// The Python package has the version of the crate. Run from the repository root:
//   node tools/version-check/python-version.mjs [Cargo.toml] [python/pyproject.toml]
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

// The `version` key of the first table named `table` in TOML text, or null.
export function tableVersion(text, table) {
  let inTable = false;
  for (const line of text.split('\n')) {
    const header = /^\s*\[([^\]]+)\]\s*(?:#.*)?$/.exec(line);
    if (header) {
      if (inTable) return null;
      inTable = header[1].trim() === table;
      continue;
    }
    if (!inTable) continue;
    const match = /^\s*version\s*=\s*"([^"]*)"\s*(?:#.*)?$/.exec(line);
    if (match) return match[1];
  }
  return null;
}

// An error message, or null when the two versions are present and equal.
export function compareVersions(cargoText, pyprojectText) {
  const crate = tableVersion(cargoText, 'package');
  const python = tableVersion(pyprojectText, 'project');
  if (crate === null) return 'Cargo.toml: no version in [package]';
  if (python === null) return 'python/pyproject.toml: no version in [project]';
  if (crate !== python) {
    return `python/pyproject.toml version ${python} differs from Cargo.toml version ${crate}`;
  }
  return null;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const cargoPath = process.argv[2] ?? 'Cargo.toml';
  const pyprojectPath = process.argv[3] ?? 'python/pyproject.toml';
  const error = compareVersions(readFileSync(cargoPath, 'utf8'), readFileSync(pyprojectPath, 'utf8'));
  if (error !== null) {
    console.error(`gate: ERROR: ${error}`);
    process.exitCode = 1;
  } else {
    console.log(`python version equals crate version ${tableVersion(readFileSync(cargoPath, 'utf8'), 'package')}`);
  }
}
