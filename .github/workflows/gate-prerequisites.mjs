import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { chmodSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

const gatePath = fileURLToPath(new URL('../../tools/gate.sh', import.meta.url));
const gate = readFileSync(gatePath, 'utf8');
const tools = [
  'c++', 'cargo', 'cc', 'clang-tidy', 'cppcheck', 'g++', 'gcc', 'go',
  'gofumpt', 'goimports', 'golangci-lint', 'mh_lint', 'mh_metric', 'mh_style',
  'mkoctfile', 'node', 'npm', 'octave', 'perl', 'perlcritic', 'perltidy', 'podchecker',
  'prove', 'python3', 'R', 'Rscript', 'ruff', 'rustup', 'staticcheck', 'tsc', 'wine',
  'x86_64-w64-mingw32-gcc', 'gofmt', 'gfortran', 'fpm', 'cobc', 'gprbuild',
  'gnatformat', 'gnatcheck', 'gnatprove', 'qemu-aarch64', 'aarch64-linux-gnu-gcc',
  'java', 'javac', 'javadoc', 'jar', 'dotnet', 'maturin', 'eslint', 'prettier',
  'kotlinc', 'php', 'swift', 'pkg-config',
];
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu', 'aarch64-unknown-linux-gnu'];

function temporary(run) {
  const directory = mkdtempSync(join(tmpdir(), 'gate-prerequisites-'));
  try {
    return run(directory);
  } finally {
    rmSync(directory, { recursive: true, force: true });
  }
}

function runGate({ missingTool, missingTools = [], missingTarget, rustupFails = false, failure } = {}) {
  return temporary((home) => {
    const bin = join(home, 'bin');
    mkdirSync(bin);
    for (const module of ['@types/node', 'typescript-eslint']) {
      mkdirSync(join(home, '.local/share/ricemath-js-tools/node_modules', module), { recursive: true });
    }
    symlinkSync('/usr/bin/dirname', join(bin, 'dirname'));
    for (const tool of tools) {
      if (tool === missingTool || missingTools.includes(tool)) continue;
      let body = 'exit 0';
      if (tool === 'cargo') body = '[ "$2" = --version ] && exit 0\necho "unexpected cargo invocation" >&2\nexit 73';
      if (tool === 'rustup') {
        body = rustupFails ? 'exit 9' : `printf '%s\\n' ${targets.filter((target) => target !== missingTarget).join(' ')}`;
      }
      if (failure?.tool === tool) body = failure.body;
      const path = join(bin, tool);
      writeFileSync(path, `#!/bin/bash\n${body}\n`);
      chmodSync(path, 0o755);
    }
    return spawnSync('/bin/bash', [gatePath], {
      env: { HOME: home, PATH: bin }, encoding: 'utf8', timeout: 5000,
    });
  });
}

function assertFailure(result, message) {
  assert.equal(result.error, undefined);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.ok(result.stderr.includes(`MISSING TOOL: ${message}`), result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
}

test('all missing tools are named together before any checks run', () => {
  const result = runGate({ missingTools: ['gcc', 'node', 'ruff'] });
  assert.equal(result.status, 1);
  for (const tool of ['gcc', 'node', 'ruff']) {
    assert.ok(result.stderr.includes(`MISSING TOOL: ${tool}`), result.stderr);
  }
  assert.doesNotMatch(result.stdout, /==|GATE GREEN/);
});

for (const tool of tools) {
  test(`missing tool ${tool} fails before cargo`, () => {
    assertFailure(runGate({ missingTool: tool }), tool);
  });
}
for (const target of targets) {
  test(`missing target ${target} fails before cargo`, () => {
    assertFailure(runGate({ missingTarget: target }),
      `Rust target ${target}`);
  });
}
test('rustup failure is reported', () => {
  assertFailure(runGate({ rustupFails: true }), 'rustup target list --installed');
});
for (const [tool, argument, message] of [
  ['perl', '-MFFI::Platypus', 'Perl module FFI::Platypus'],
  ['perl', '-MTest2::V0', 'Perl module Test2::V0'],
  ['python3', '-c', 'Python module pytest'],
  ['cargo', 'fmt', 'Rust component fmt'],
  ['cargo', 'clippy', 'Rust component clippy'],
  ['Rscript', '-e', 'R package testthat'],
  ['php', '-r', 'PHP extension ffi'],
]) {
  test(message, () => {
    assertFailure(runGate({ failure: { tool, body: `[ "$1" != '${argument}' ]` } }), message);
  });
}

const workflowStep = 'step "workflow actions are pinned by full commit hash"';
function runWorkflowStep(workflow) {
  const start = gate.indexOf(workflowStep);
  assert.notEqual(start, -1, 'gate must validate workflow actions');
  const end = gate.indexOf('\nstep ', start + workflowStep.length);
  assert.notEqual(end, -1, 'workflow validation must be a separate gate step');
  return temporary((directory) => {
    if (workflow !== undefined) {
      mkdirSync(join(directory, '.github/workflows'), { recursive: true });
      writeFileSync(join(directory, '.github/workflows/ci.yml'), workflow);
    }
    return spawnSync('/bin/bash', ['-c', `set -euo pipefail\nstep() { :; }\n${gate.slice(start, end)}`], {
      cwd: directory, env: { PATH: process.env.PATH }, encoding: 'utf8', timeout: 5000,
    });
  });
}
test('workflow with an unpinned action fails', () => {
  const result = runWorkflowStep('steps:\n  - uses: actions/checkout@v4\n');
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stderr, /uses:.*full commit hash/);
});
test('workflow with a full hash and tag passes', () => {
  const result = runWorkflowStep(`steps:\n  - uses: actions/checkout@${'a'.repeat(40)} # v4\n`);
  assert.equal(result.status, 0, result.stderr);
});
for (const action of [
  `actions/checkout@${'a'.repeat(39)} # v4`,
  `actions/checkout@${'a'.repeat(41)} # v4`,
  `actions/checkout@${'a'.repeat(40)}`,
]) {
  test(`invalid action pin fails: ${action}`, () => {
    const result = runWorkflowStep(`steps:\n  - uses: ${action}\n`);
    assert.equal(result.status, 1, result.stderr);
    assert.match(result.stderr, /uses:.*full commit hash/);
  });
}
for (const runner of ['macos-13', 'macos-14']) {
  test(`workflow naming retired runner ${runner} fails`, () => {
    const result = runWorkflowStep(`jobs:\n  build:\n    runs-on: ${runner}\n`);
    assert.equal(result.status, 1, result.stderr);
    assert.match(result.stderr, new RegExp(`retired macOS runner`));
  });
}
test('workflow naming macos-15 and macos-15-intel passes', () => {
  const result = runWorkflowStep('jobs:\n  a:\n    runs-on: macos-15\n  b:\n    runs-on: macos-15-intel\n');
  assert.equal(result.status, 0, result.stderr);
});
test('action subpath with an uppercase full hash and tag passes', () => {
  const result = runWorkflowStep(`steps:\n  - uses: owner/repo/path@${'A'.repeat(40)} # v1\n`);
  assert.equal(result.status, 0, result.stderr);
});
test('workflow folder may be absent', () => {
  const result = runWorkflowStep();
  assert.equal(result.status, 0, result.stderr);
});

const releaseStep = 'step "release files: CITATION.cff and .zenodo.json"';
const citation = readFileSync(new URL('../../CITATION.cff', import.meta.url), 'utf8');
const zenodoText = readFileSync(new URL('../../.zenodo.json', import.meta.url), 'utf8');
function runReleaseStep(cff, zenodo) {
  const start = gate.indexOf(releaseStep);
  assert.notEqual(start, -1, 'gate must validate release files');
  const end = gate.indexOf('\nstep ', start + releaseStep.length);
  assert.notEqual(end, -1, 'release validation must be a separate gate step');
  return temporary((directory) => {
    writeFileSync(join(directory, 'CITATION.cff'), cff);
    writeFileSync(join(directory, '.zenodo.json'), zenodo);
    return spawnSync('/bin/bash', ['-c', `set -euo pipefail\nstep() { :; }\n${gate.slice(start, end)}`], {
      cwd: directory, env: { PATH: process.env.PATH }, encoding: 'utf8', timeout: 1000,
    });
  });
}

test('real release files pass with blank owner fields', () => {
  const result = runReleaseStep(citation, zenodoText);
  assert.equal(result.error, undefined);
  assert.equal(result.status, 0, result.stderr);
});

for (const file of ['CITATION.cff', '.zenodo.json']) {
  test(`filled doi in ${file} fails release validation`, () => {
    const zenodo = JSON.parse(zenodoText);
    const cff = file === 'CITATION.cff' ? `${citation}\ndoi: "filled"\n` : citation;
    if (file === '.zenodo.json') zenodo.doi = 'filled';
    const result = runReleaseStep(cff, JSON.stringify(zenodo));
    assert.equal(result.error, undefined);
    assert.equal(result.status, 1, result.stderr);
    assert.match(result.stderr, /doi/);
  });
}

for (const field of ['orcid', 'date-released']) {
  test(`filled ${field} in CITATION.cff fails release validation`, () => {
    const result = runReleaseStep(`${citation}\n  ${field}: "filled"\n`, zenodoText);
    assert.equal(result.status, 1, result.stderr);
    assert.match(result.stderr, new RegExp(field));
  });
}
test('explicitly empty citation owner fields pass', () => {
  const result = runReleaseStep(`${citation}\norcid: ""\ndoi: ""\ndate-released: ""\n`, zenodoText);
  assert.equal(result.status, 0, result.stderr);
});
for (const [name, mutate] of [
  ['title mismatch', (value) => { value.title = 'other'; }],
  ['wrong license', (value) => { value.license = 'other'; }],
  ['filled publication_date', (value) => { value.publication_date = 'filled'; }],
  ['filled creator orcid', (value) => { value.creators[0].orcid = 'filled'; }],
  ['missing creator orcid', (value) => { delete value.creators[0].orcid; }],
  ['empty creators', (value) => { value.creators = []; }],
]) {
  test(`Zenodo ${name} fails release validation`, () => {
    const value = JSON.parse(zenodoText);
    mutate(value);
    const result = runReleaseStep(citation, JSON.stringify(value));
    assert.equal(result.status, 1, result.stderr);
  });
}
for (const [name, cff, json] of [
  ['wrong CFF version', citation.replace('cff-version: 1.2.0', 'cff-version: 1.1.0'), zenodoText],
  ['missing CFF title', citation.replace(/^title:.*\n/m, ''), zenodoText],
  ['wrong CFF license', citation.replace('license: "MIT OR Apache-2.0"', 'license: "other"'), zenodoText],
  ['invalid JSON', citation, '{'],
]) {
  test(`${name} fails release validation`, () => {
    const result = runReleaseStep(cff, json);
    assert.equal(result.status, 1, result.stderr);
  });
}

const packageStep = 'step "crates.io package: file list and size"';
const repositoryRoot = fileURLToPath(new URL('../../', import.meta.url));
const packageList = spawnSync('cargo', ['package', '--list', '--allow-dirty', '--offline'], {
  cwd: repositoryRoot, encoding: 'utf8', timeout: 30000,
});
function runPackageStep(cargoBody) {
  const start = gate.indexOf(packageStep);
  assert.notEqual(start, -1, 'gate must check the crates.io package');
  const end = gate.indexOf('\nstep ', start + packageStep.length);
  assert.notEqual(end, -1, 'the package check must be a separate gate step');
  return temporary((directory) => {
    const bin = join(directory, 'bin');
    mkdirSync(bin);
    writeFileSync(join(bin, 'cargo'), `#!/bin/bash\n${cargoBody}\n`);
    chmodSync(join(bin, 'cargo'), 0o755);
    writeFileSync(join(directory, 'list.txt'), listText);
    return spawnSync('/bin/bash', ['-c', `set -euo pipefail\nstep() { :; }\n${gate.slice(start, end)}`], {
      cwd: directory, env: { PATH: `${bin}:${process.env.PATH}` }, encoding: 'utf8', timeout: 5000,
    });
  });
}
let listText = '';
function runPackageList(list) {
  listText = list;
  return runPackageStep('cat list.txt');
}
test('package list of this repository passes', () => {
  assert.equal(packageList.status, 0, packageList.stderr);
  const result = runPackageList(packageList.stdout);
  assert.equal(result.status, 0, result.stderr);
  assert.match(result.stdout, /^crates\.io package: \d+ files, archive \d+ bytes$/m);
});
test('package list with an extra path fails and names it', () => {
  const result = runPackageList(`${packageList.stdout}tools/gate.sh\n`);
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stderr, /tools\/gate\.sh/);
});
test('package list without LICENSE-MIT fails', () => {
  const result = runPackageList(packageList.stdout.split('\n').filter((line) => line !== 'LICENSE-MIT').join('\n'));
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stderr, /LICENSE-MIT/);
});
test('failing cargo package fails the package step', () => {
  const result = runPackageStep('exit 1');
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stderr, /cargo package --list failed/);
});
function checkReleaseWorkflow(workflow) {
  assert.match(workflow, /^name: release$/m);
  assert.match(workflow, /^on:\n  push:\n    tags: \["v\*"\]\n  workflow_dispatch:$/m);
  assert.match(workflow, /^permissions:\n  contents: read$/m);
  assert.doesNotMatch(workflow, /pull_request|schedule|branches/);
  assert.doesNotMatch(workflow, /secrets\./);
  assert.equal(workflow.match(/CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}/g)?.length, 1);
  const checkJob = workflow.split('\n  publish-crate:')[0].split('\n  check:')[1];
  assert.ok(checkJob, 'check job must exist');
  assert.doesNotMatch(checkJob, /id-token|tools\/gate\.sh/);
  const publish = workflow.split('\n  publish-crate:')[1];
  assert.ok(publish, 'publish-crate job must exist');
  assert.ok(workflow.indexOf('\n  check:') < workflow.indexOf('\n  publish-crate:'));
  assert.match(publish, /^    needs: check$/m);
  assert.match(publish, /^    if: startsWith\(github\.ref, 'refs\/tags\/v'\)$/m);
  assert.match(publish, /^    environment: crates-io$/m);
  assert.equal(workflow.match(/id-token: write/g)?.length, 1);
  assert.match(publish, /^      id-token: write$/m);
  assert.match(publish, /id: exists/);
  assert.match(publish, /id: auth/);
  const publishSteps = publish.split(/^      - /m).slice(1);
  const cargoSteps = publishSteps.filter((step) => /^run: cargo publish --locked\n/.test(step));
  assert.equal(cargoSteps.length, 1, 'exactly one cargo publish step is required');
  assert.match(cargoSteps[0], /^run: cargo publish --locked\n        if: steps\.exists\.outputs\.found == 'false'\n        env:\n          CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}\s*$/);
  assert.match(workflow, /test "\$\{GITHUB_REF_NAME\}" = "v\$\{v\}"/);
  assert.match(workflow, /cargo package --locked/);
  for (const line of workflow.split('\n').filter((text) => /^\s*(?:-\s*)?uses:/.test(text))) {
    assert.match(line, /@[0-9a-f]{40} # \S+$/);
  }
}
const releaseWorkflow = readFileSync(new URL('./release.yml', import.meta.url), 'utf8');
test('release workflow publishes with trusted publishing from a tag only', () => {
  checkReleaseWorkflow(releaseWorkflow);
  const result = runWorkflowStep(releaseWorkflow);
  assert.equal(result.status, 0, result.stderr);
});
test('release workflow rejects a stored token, id-token in the check job, a gate run, or no environment', () => {
  const tokenLine = '          CARGO_REGISTRY_TOKEN: ${{ steps.auth.outputs.token }}\n';
  assert.ok(releaseWorkflow.includes(tokenLine));
  const storedToken = releaseWorkflow.replace(tokenLine, '          CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n');
  const idInCheck = releaseWorkflow.replace('  check:\n    runs-on: ubuntu-24.04\n',
    '  check:\n    runs-on: ubuntu-24.04\n    permissions:\n      id-token: write\n');
  const gateRun = releaseWorkflow.replace('      - run: cargo package --locked\n',
    '      - run: tools/gate.sh\n      - run: cargo package --locked\n');
  const noEnvironment = releaseWorkflow.replace('    environment: crates-io\n', '');
  for (const workflow of [storedToken, idInCheck, gateRun, noEnvironment]) {
    assert.notEqual(workflow, releaseWorkflow);
    assert.throws(() => checkReleaseWorkflow(workflow), assert.AssertionError);
  }
});


const ciWorkflow = readFileSync(new URL('./ci.yml', import.meta.url), 'utf8');
const gateImage = 'ghcr.io/ricemath/ricemath-gate@sha256:ad930e5e98f76171649eafdd00cad7a1fdb547d96f7a3e5f65a85d20c2404bc9';
const checkoutPin = 'actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1';
test('CI runs setup, prerequisite tests, and the gate in the shared image', () => {
  assert.match(ciWorkflow, /^name: gate$/m);
  assert.match(ciWorkflow, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:\nconcurrency:\n  group: gate-\$\{\{ github\.ref \}\}\n  cancel-in-progress: \$\{\{ !startsWith\(github\.ref, 'refs\/tags\/'\) && !startsWith\(github\.ref, 'refs\/heads\/release\/'\) \}\}$/m);
  assert.match(ciWorkflow, /^permissions:\n  contents: read$/m);
  assert.match(ciWorkflow, /^  gate:$/m);
  assert.match(ciWorkflow, /run: bash \.github\/workflows\/gate-setup\.sh\n\s+- run: node --test \.github\/workflows\/gate-prerequisites\.mjs\n\s+- run: nice -n 10 tools\/gate\.sh\s*$/);
  assert.doesNotMatch(ciWorkflow, /dtolnay\/rust-toolchain|setup-node|setup-go|rustup toolchain install/);
  const result = runWorkflowStep(ciWorkflow);
  assert.equal(result.status, 0, result.stderr);
});
test('CI job uses the shared gate image by its sha256 digest', () => {
  assert.ok(ciWorkflow.includes(`    container:\n      image: ${gateImage}\n`));
  assert.doesNotMatch(ciWorkflow, /ricemath-gate:(?!@)/);
});
test('CI checkout has fetch-depth 0', () => {
  assert.ok(ciWorkflow.includes(`      - uses: ${checkoutPin}\n        with:\n          fetch-depth: 0\n`));
});
test('CI sets safe.directory for the workspace', () => {
  assert.ok(ciWorkflow.includes('- run: git config --global --add safe.directory "$GITHUB_WORKSPACE"\n'));
});
test('a CI job without the image or the checkout depth fails the rules', () => {
  const noImage = ciWorkflow.replace(`    container:\n      image: ${gateImage}\n`, '');
  const shallow = ciWorkflow.replace('          fetch-depth: 0\n', '');
  const noSafe = ciWorkflow.replace('      - run: git config --global --add safe.directory "$GITHUB_WORKSPACE"\n', '');
  const tagImage = ciWorkflow.replace(gateImage, 'ghcr.io/ricemath/ricemath-gate:latest');
  for (const workflow of [noImage, shallow, noSafe, tagImage]) {
    assert.notEqual(workflow, ciWorkflow);
    assert.throws(() => assert.ok(workflow.includes(`image: ${gateImage}`)
      && workflow.includes('fetch-depth: 0')
      && workflow.includes('safe.directory')));
  }
});
const setup = readFileSync(new URL('./gate-setup.sh', import.meta.url), 'utf8');
const gateRoot = fileURLToPath(new URL('../../', import.meta.url));
test('gate-setup.sh installs no tool', () => {
  assert.doesNotMatch(setup, /apt-get|apt |pip3? install|npm install|go install|rustup (toolchain|target|component) (install|add)|cargo install|\bnpm\b|\bgem\b|\bcpanm?\b/);
  assert.doesNotMatch(setup, /sudo/);
});
test('gate-setup.sh fetches every Cargo.lock of the repository', () => {
  const listed = spawnSync('git', ['-C', gateRoot, 'ls-files', '*Cargo.lock'], { encoding: 'utf8' });
  assert.equal(listed.status, 0, listed.stderr);
  const locks = listed.stdout.split('\n').filter(Boolean);
  assert.ok(locks.includes('python/pyo3/Cargo.lock'));
  assert.match(setup, /git ls-files '\*Cargo\.lock'/);
  assert.match(setup, /cargo fetch --locked --manifest-path "\$folder\/Cargo\.toml"/);
});

test('gate scripts never skip a missing tool', () => {
  assert.doesNotMatch(gate, /\bhave(?:_go|_xll)?\b|rustup target list.*grep/);
  const partFolder = new URL('../../tools/gate.d/', import.meta.url);
  const scripts = [gate,
    ...['kotlin/gate.sh', 'php/gate.sh', 'swift/gate.sh', 'vb/gate.sh',
      'tools/lint.sh', 'tools/python/sdist_install_check.sh', 'r/check.sh',
      'fortran/run.sh', 'cobol/run.sh', 'csharp/pack.sh'].map((path) =>
      readFileSync(new URL(`../../${path}`, import.meta.url), 'utf8')),
    ...readdirSync(partFolder).filter((path) => path.endsWith('.sh')).map((path) =>
      readFileSync(new URL(path, partFolder), 'utf8')),
  ];
  for (const script of scripts) assert.doesNotMatch(script, /SKIPPED/);
});

for (const [language, tool] of [['kotlin', 'kotlinc'], ['php', 'php'], ['swift', 'swift'], ['vb', 'dotnet']]) {
  test(`${language} gate fails when ${tool} is absent`, () => {
    temporary((directory) => {
      symlinkSync('/usr/bin/dirname', join(directory, 'dirname'));
      const script = fileURLToPath(new URL(`../../${language}/gate.sh`, import.meta.url));
      const result = spawnSync('/bin/bash', [script], {
        env: { PATH: directory }, encoding: 'utf8', timeout: 1000,
      });
      assertFailure(result, tool);
    });
  });
}

test('fresh binding replay fails when its program is absent', () => {
  const script = fileURLToPath(new URL('../../tools/sverif/fresh_points.py', import.meta.url));
  const result = spawnSync('python3', ['-I', '-c', `
import asyncio, runpy, sys
sys.argv = [${JSON.stringify(script)}, '--bindings']
module = runpy.run_path(sys.argv[0], run_name='gate_test')
asyncio.run(module['run_program'](['missing-gate-regression-program']))
`], { encoding: 'utf8', timeout: 1000 });
  assertFailure(result, 'missing-gate-regression-program');
});

test('XLL and harness link the compiler runtime statically', () => {
  const start = gate.indexOf('XLL_CC=');
  const end = gate.indexOf('step "XLL: clang-tidy and cppcheck"', start);
  assert.ok(start >= 0 && end > start);
  temporary((directory) => {
    const bin = join(directory, 'bin');
    mkdirSync(bin);
    for (const [tool, body] of [
      ['cargo', 'exit 0'],
      ['x86_64-w64-mingw32-gcc', 'case " $* " in *" -static-libgcc "*) ;; *) exit 91;; esac\nwhile [ "$1" != -o ]; do shift; done\n: > "$2"'],
    ]) {
      const path = join(bin, tool);
      writeFileSync(path, `#!/bin/bash\n${body}\n`);
      chmodSync(path, 0o755);
    }
    const result = spawnSync('/bin/bash', ['-c', `set -euo pipefail\nstep() { :; }\nJ="-j 2"\n${gate.slice(start, end)}`], {
      cwd: directory, env: { PATH: `${bin}:${process.env.PATH}` }, encoding: 'utf8', timeout: 1000,
    });
    assert.equal(result.error, undefined);
    assert.equal(result.status, 0, result.stderr);
    for (const file of ['ricemath_stability.xll', 'harness.exe']) {
      assert.equal(readFileSync(join(directory, 'target/xll', file)).length, 0);
    }
  });
});

for (const wineStatus of [0, 2]) {
  test(`XLL loader receives the absolute Windows library path and preserves status ${wineStatus}`, () => {
    const start = gate.indexOf('step "XLL: UDF harness under wine"');
    const end = gate.indexOf('JS_TOOLS=', start);
    assert.ok(start >= 0 && end > start);
    temporary((directory) => {
      const checkout = join(directory, 'checkout with spaces');
      mkdirSync(checkout);
      const bin = join(directory, 'bin');
      mkdirSync(bin);
      mkdirSync(join(checkout, 'target/xll'), { recursive: true });
      for (const [tool, body] of [
        ['cargo', 'exit 0'],
        ['wine', '[ "$#" = 4 ] && [ "$2" = "$EXPECTED_DLL" ] || exit 91\nexit "$WINE_STATUS"'],
      ]) {
        const path = join(bin, tool);
        writeFileSync(path, `#!/bin/bash\n${body}\n`);
        chmodSync(path, 0o755);
      }
      const result = spawnSync('/bin/bash', ['-c', `set -euo pipefail\nstep() { :; }\nJ="-j 2"\n${gate.slice(start, end)}\nprintf 'XLL harness complete\\n'`], {
        cwd: checkout,
        env: {
          PATH: bin,
          EXPECTED_DLL: `Z:${join(checkout, 'target/xll/ricemath_stability.xll').replaceAll('/', '\\')}`,
          WINE_STATUS: String(wineStatus),
        },
        encoding: 'utf8', timeout: 1000,
      });
      assert.equal(result.error, undefined);
      assert.equal(result.status, wineStatus, result.stderr);
      if (wineStatus === 0) assert.match(result.stdout, /XLL harness complete/);
      else assert.doesNotMatch(result.stdout, /XLL harness complete/);
    });
  });
}

// Given missing ARM64 tools, the step fails and cannot end green.
for (const missing of ['target', 'qemu-aarch64', 'aarch64-linux-gnu-gcc', null, 'clippy-fails']) {
  test(`ARM64 NEON gate step: ${missing ?? 'all tools present'}`, () => {
    const start = gate.indexOf('step "ARM64 NEON:');
    assert.ok(start >= 0);
    const end = gate.indexOf('\nstep ', start + 1);
    assert.ok(end > start);
    temporary((directory) => {
      const bin = join(directory, 'bin');
      mkdirSync(bin);
      const scripts = {
        rustup: missing === 'target' ? 'exit 0' : 'echo aarch64-unknown-linux-gnu',
        cargo: missing === 'clippy-fails' ? 'exit 29' : 'echo "cargo $*"',
        'qemu-aarch64': ':',
        'aarch64-linux-gnu-gcc': ':',
      };
      for (const [name, body] of Object.entries(scripts)) {
        if (name === missing) continue;
        const file = join(bin, name);
        writeFileSync(file, `#!/bin/bash\n${body}\n`);
        chmodSync(file, 0o755);
      }
      const script = `set -euo pipefail\nstep() { :; }\nfail() { echo \"$*\" >&2; exit 1; }\nJ='-j 2'\n${gate.slice(start, end)}\necho 'GATE GREEN'`;
      const result = spawnSync('/bin/bash', ['-c', script], {
        env: { PATH: bin }, encoding: 'utf8', timeout: 5000,
      });
      assert.equal(result.error, undefined);
      if (missing === 'clippy-fails') {
        assert.equal(result.status, 29);
        assert.doesNotMatch(result.stdout, /SKIPPED|GATE GREEN/);
      } else if (missing) {
        assert.equal(result.status, 1, result.stderr);
        assert.match(result.stderr, /MISSING TOOL:/);
        assert.doesNotMatch(result.stdout, /SKIPPED|GATE GREEN/);
      } else {
        assert.equal(result.status, 0, result.stderr);
        assert.ok(result.stdout.endsWith('GATE GREEN\n'));
        const commands = result.stdout.split('\n').filter((line) => line.startsWith('cargo '));
        assert.equal(commands.length, missing === 'target' ? 0 : missing ? 2 : 4);
        if (!missing) {
          assert.match(commands[0], /clippy .*--target aarch64-unknown-linux-gnu .*--features simd/);
          assert.match(commands[2], /test .*--test batch -- --test-threads=1/);
          assert.match(commands[3], /--no-default-features --features simd/);
        }
      }
    });
  });
}

test('nuget workflow publishes nothing and uploads the package artifact', () => {
  const workflow = readFileSync(new URL('./nuget.yml', import.meta.url), 'utf8');
  assert.doesNotMatch(workflow, /^  publish:/m);
  assert.doesNotMatch(workflow, /secrets\.|NUGET_API_KEY|environment:|id-token/);
  assert.match(workflow, /name: nuget-package/);
  assert.match(readFileSync(new URL('../../tools/gate.sh', import.meta.url), 'utf8'), /^bash csharp\/pack\.sh$/m);
});
