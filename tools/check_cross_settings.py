#!/usr/bin/env python3
"""Check that every `cross test` step of the emulated job has the cross settings file.

Standard library only. It reads the workflow text and the settings file as text:
- job `emulated` has CROSS_CONFIG (job env, or the step's own env) naming .github/cross.toml;
- the binfmt step (tonistiigi/binfmt) comes before the first `cross test`;
- .github/cross.toml has one [target.X] table for each matrix target of the job;
- s390x and powerpc64le have runner = "native" in their table.

Usage: check_cross_settings.py WORKFLOW CROSS_TOML
       check_cross_settings.py --self-test
"""
import re
import sys

JOB = "emulated"
NATIVE_TARGETS = ("s390x-unknown-linux-gnu", "powerpc64le-unknown-linux-gnu")


def job_lines(text):
    """Return the lines of job JOB (from its key line up to the next job key)."""
    lines = text.splitlines()
    start = None
    for i, line in enumerate(lines):
        if line == f"  {JOB}:":
            start = i
            break
    if start is None:
        raise ValueError(f"job {JOB} not found in workflow")
    end = len(lines)
    for j in range(start + 1, len(lines)):
        if re.match(r"^  [A-Za-z0-9_-]+:\s*$", lines[j]):
            end = j
            break
    return lines[start:end]


def matrix_targets(jl):
    targets = []
    in_matrix = False
    for line in jl:
        if re.match(r"^      matrix:\s*$", line):
            in_matrix = True
            continue
        if in_matrix:
            m = re.match(r"^          - ([A-Za-z0-9_.-]+)\s*$", line)
            if m:
                targets.append(m.group(1))
            elif line.strip() and not line.startswith("          "):
                in_matrix = False
    return targets


def block_has_key(block, key):
    return any(re.match(rf"^\s*{key}:", line) for line in block)


def check_workflow(text):
    errors = []
    try:
        jl = job_lines(text)
    except ValueError as e:
        return [str(e)]
    # job-level env (indent 4 key "env:", entries at indent 6)
    job_env = []
    for i, line in enumerate(jl):
        if line == "    env:":
            k = i + 1
            while k < len(jl) and (jl[k].startswith("      ") or not jl[k].strip()):
                job_env.append(jl[k])
                k += 1
            break
    job_has = any(re.match(r"^      CROSS_CONFIG:\s*\S", line) for line in job_env)
    job_value = " ".join(job_env)
    # split steps at lines starting with "      - "
    step_starts = [i for i, line in enumerate(jl) if line.startswith("      - ")]
    cross_idx = [i for i, line in enumerate(jl) if re.search(r"\bcross test\b", line)]
    if not cross_idx:
        errors.append(f"job {JOB} has no cross test step")
    for idx in cross_idx:
        step_begin = max([s for s in step_starts if s <= idx], default=None)
        if step_begin is None:
            errors.append(f"cross test at job line {idx + 1} has no step")
            continue
        nxt = [s for s in step_starts if s > step_begin]
        step_end = nxt[0] if nxt else len(jl)
        step_block = jl[step_begin:step_end]
        step_has = any(re.search(r"CROSS_CONFIG=|CROSS_CONFIG:", line) for line in step_block)
        if not (job_has or step_has):
            errors.append(f"cross test step at job line {idx + 1} has no CROSS_CONFIG")
    if job_has and ".github/cross.toml" not in job_value:
        errors.append("job env CROSS_CONFIG does not name .github/cross.toml")
    binfmt = [i for i, line in enumerate(jl) if "tonistiigi/binfmt" in line]
    if not binfmt:
        errors.append("no tonistiigi/binfmt step in job " + JOB)
    elif cross_idx and min(binfmt) > min(cross_idx):
        errors.append("tonistiigi/binfmt step comes after the first cross test")
    return errors


def check_settings(toml_text, targets):
    errors = []
    tables = {}
    current = None
    for line in toml_text.splitlines():
        s = line.strip()
        m = re.match(r"^\[target\.([A-Za-z0-9_.-]+)\]$", s)
        if m:
            current = m.group(1)
            tables[current] = {}
            continue
        if s.startswith("["):
            current = None
            continue
        if current is not None:
            m = re.match(r'^([A-Za-z_]+)\s*=\s*"([^"]*)"$', s)
            if m:
                tables[current][m.group(1)] = m.group(2)
    for t in targets:
        if t not in tables:
            errors.append(f"cross.toml has no [target.{t}] table")
    for t in NATIVE_TARGETS:
        if t in targets and tables.get(t, {}).get("runner") != "native":
            errors.append(f'cross.toml [target.{t}] has no runner = "native"')
    return errors


def check(workflow_text, toml_text):
    targets = matrix_targets(job_lines(workflow_text)) if JOB in workflow_text else []
    return check_workflow(workflow_text) + check_settings(toml_text, targets)


GOOD_WORKFLOW = """name: t
env:
  X: 1
jobs:
  emulated:
    runs-on: ubuntu-24.04
    strategy:
      matrix:
        target:
          - s390x-unknown-linux-gnu
          - powerpc64le-unknown-linux-gnu
    env:
      CROSS_CONFIG: ${{ github.workspace }}/.github/cross.toml
    steps:
      - name: Install QEMU handlers and cross
        run: |
          docker run --privileged --rm tonistiigi/binfmt --install all
      - run: cross test --release --target ${{ matrix.target }}
  other:
    runs-on: ubuntu-24.04
    steps:
      - run: echo hi
"""
GOOD_TOML = """[target.s390x-unknown-linux-gnu]
runner = "native"

[target.powerpc64le-unknown-linux-gnu]
runner = "native"
"""
OLD_WORKFLOW = GOOD_WORKFLOW.replace(
    "    env:\n      CROSS_CONFIG: ${{ github.workspace }}/.github/cross.toml\n", ""
)
LATE_BINFMT_WORKFLOW = GOOD_WORKFLOW.replace(
    "      - run: cross test --release --target ${{ matrix.target }}\n",
    "      - run: cross test --release --target ${{ matrix.target }}\n"
    "      - run: docker run --privileged --rm tonistiigi/binfmt --install all\n",
).replace("      - name: Install QEMU handlers and cross\n        run: |\n          docker run --privileged --rm tonistiigi/binfmt --install all\n", "")
NO_NATIVE_TOML = GOOD_TOML.replace('runner = "native"', 'runner = "qemu"', 1)


def self_test():
    failures = []
    if check(GOOD_WORKFLOW, GOOD_TOML):
        failures.append("good text reported errors: " + repr(check(GOOD_WORKFLOW, GOOD_TOML)))
    if not check(OLD_WORKFLOW, GOOD_TOML):
        failures.append("workflow without CROSS_CONFIG passed")
    if not check(LATE_BINFMT_WORKFLOW, GOOD_TOML):
        failures.append("binfmt after cross test passed")
    if not check(GOOD_WORKFLOW, NO_NATIVE_TOML):
        failures.append("cross.toml without native runner passed")
    if not check(GOOD_WORKFLOW, GOOD_TOML.split("[target.powerpc64le")[0]):
        failures.append("cross.toml without a target table passed")
    if failures:
        for f in failures:
            print("self-test FAILED: " + f, file=sys.stderr)
        return 1
    print("self-test OK")
    return 0


def main(argv):
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) != 2:
        print(__doc__, file=sys.stderr)
        return 2
    with open(argv[0], encoding="utf-8") as f:
        wf = f.read()
    with open(argv[1], encoding="utf-8") as f:
        toml = f.read()
    errors = check(wf, toml)
    for e in errors:
        print("check_cross_settings: " + e, file=sys.stderr)
    if errors:
        return 1
    print("cross settings OK")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
