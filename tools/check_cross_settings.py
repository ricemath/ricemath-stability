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
from pathlib import Path

JOB = "emulated"
NATIVE_TARGETS = ("s390x-unknown-linux-gnu", "powerpc64le-unknown-linux-gnu")
NO_JOB = "job emulated not found in workflow"
JOB_KEY = re.compile(r"^  [A-Za-z0-9_-]+:\s*$")
CROSS_CALL = re.compile(r"\bcross test\b")
CROSS_ENV = re.compile(r"CROSS_CONFIG[=:]")
CROSS_ENV_ENTRY = re.compile(r"^      CROSS_CONFIG:\s*\S")
TARGET_ENTRY = re.compile(r"^          - ([A-Za-z0-9_.-]+)\s*$")
TABLE_HEADER = re.compile(r"^\[target\.([A-Za-z0-9_.-]+)\]$")
KEY_VALUE = re.compile(r'^([A-Za-z_]+)\s*=\s*"([^"]*)"$')


def job_lines(text: str) -> list[str]:
    """Return the lines of job JOB, from its key line up to the next job key."""
    lines = text.splitlines()
    starts = [i for i, line in enumerate(lines) if line == f"  {JOB}:"]
    if not starts:
        raise ValueError(NO_JOB)
    start = starts[0]
    ends = [j for j in range(start + 1, len(lines)) if JOB_KEY.match(lines[j])]
    end = ends[0] if ends else len(lines)
    return lines[start:end]


def matrix_targets(jl: list[str]) -> list[str]:
    """Return the values listed under strategy.matrix.target of the job."""
    targets: list[str] = []
    in_matrix = False
    for line in jl:
        if line == "      matrix:":
            in_matrix = True
        elif in_matrix and line.strip() and not line.startswith("        "):
            in_matrix = False
        elif in_matrix:
            found = TARGET_ENTRY.match(line)
            if found:
                targets.append(found.group(1))
    return targets


def job_env_block(jl: list[str]) -> list[str]:
    """Return the job-level env entries (indent 6 under the job's `    env:` key)."""
    keys = [i for i, line in enumerate(jl) if line == "    env:"]
    if not keys:
        return []
    block: list[str] = []
    for line in jl[keys[0] + 1 :]:
        if not line.startswith("      ") and line.strip():
            break
        block.append(line)
    return block


def step_blocks(jl: list[str]) -> list[tuple[int, list[str]]]:
    """Return (first line index, lines) for each step of the job."""
    starts = [i for i, line in enumerate(jl) if line.startswith("      - ")]
    bounds = [*starts, len(jl)]
    return [(s, jl[s : bounds[k + 1]]) for k, s in enumerate(starts)]


def check_steps(jl: list[str], *, job_has: bool) -> list[str]:
    """Return an error for each cross test step without CROSS_CONFIG."""
    errors: list[str] = []
    for idx, line in enumerate(jl):
        if not CROSS_CALL.search(line):
            continue
        owners = [(s, block) for s, block in step_blocks(jl) if s <= idx]
        if not owners:
            errors.append(f"cross test at job line {idx + 1} is outside any step")
            continue
        _, block = owners[-1]
        if not (job_has or any(CROSS_ENV.search(b) for b in block)):
            errors.append(f"cross test step at job line {idx + 1} has no CROSS_CONFIG")
    return errors


def check_workflow(text: str) -> list[str]:
    """Return the errors of the workflow text for job JOB."""
    try:
        jl = job_lines(text)
    except ValueError as exc:
        return [str(exc)]
    env = job_env_block(jl)
    job_has = any(CROSS_ENV_ENTRY.match(line) for line in env)
    errors: list[str] = []
    if job_has and not any(".github/cross.toml" in line for line in env):
        errors.append("job env CROSS_CONFIG does not name .github/cross.toml")
    errors += check_steps(jl, job_has=job_has)
    cross_idx = [i for i, line in enumerate(jl) if CROSS_CALL.search(line)]
    binfmt_idx = [i for i, line in enumerate(jl) if "tonistiigi/binfmt" in line]
    if not binfmt_idx:
        errors.append("no tonistiigi/binfmt step in job " + JOB)
    elif cross_idx and min(binfmt_idx) > min(cross_idx):
        errors.append("tonistiigi/binfmt step comes after the first cross test")
    return errors


def table_values(toml_text: str) -> dict[str, dict[str, str]]:
    """Return {target: {key: value}} for each [target.X] table of cross.toml."""
    tables: dict[str, dict[str, str]] = {}
    current = ""
    for line in toml_text.splitlines():
        s = line.strip()
        header = TABLE_HEADER.match(s)
        if header:
            current = header.group(1)
            tables[current] = {}
        elif s.startswith("["):
            current = ""
        elif current:
            pair = KEY_VALUE.match(s)
            if pair:
                tables[current][pair.group(1)] = pair.group(2)
    return tables


def check_settings(toml_text: str, targets: list[str]) -> list[str]:
    """Return the errors of cross.toml for the matrix targets."""
    tables = table_values(toml_text)
    errors = [f"cross.toml has no [target.{t}] table" for t in targets if t not in tables]
    errors += [
        f'cross.toml [target.{t}] has no runner = "native"'
        for t in NATIVE_TARGETS
        if t in targets and tables.get(t, {}).get("runner") != "native"
    ]
    return errors


def check(workflow_text: str, toml_text: str) -> list[str]:
    """Return all errors of the workflow and the settings file."""
    try:
        targets = matrix_targets(job_lines(workflow_text))
    except ValueError:
        targets = []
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
    "      - name: Install QEMU handlers and cross\n"
    "        run: |\n"
    "          docker run --privileged --rm tonistiigi/binfmt --install all\n",
    "",
).replace(
    "      - run: cross test --release --target ${{ matrix.target }}\n",
    "      - run: cross test --release --target ${{ matrix.target }}\n"
    "      - run: docker run --privileged --rm tonistiigi/binfmt --install all\n",
)
NO_NATIVE_TOML = GOOD_TOML.replace('runner = "native"', 'runner = "qemu"', 1)
NO_SECOND_TABLE = GOOD_TOML.split("[target.powerpc64le", 1)[0]


def self_test() -> int:
    """Check that good text passes and each old or broken text fails."""
    failures: list[str] = []
    if check(GOOD_WORKFLOW, GOOD_TOML):
        failures.append("good text reported errors")
    if not check(OLD_WORKFLOW, GOOD_TOML):
        failures.append("workflow without CROSS_CONFIG passed")
    if not check(LATE_BINFMT_WORKFLOW, GOOD_TOML):
        failures.append("binfmt after cross test passed")
    if not check(GOOD_WORKFLOW, NO_NATIVE_TOML):
        failures.append("cross.toml without native runner passed")
    if not check(GOOD_WORKFLOW, NO_SECOND_TABLE):
        failures.append("cross.toml without a target table passed")
    for failure in failures:
        print("self-test FAILED: " + failure, file=sys.stderr)
    if failures:
        return 1
    print("self-test OK")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test, or check the workflow and the settings file given."""
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) != 2:
        print(__doc__, file=sys.stderr)
        return 2
    workflow = Path(argv[0]).read_text(encoding="utf-8")
    settings = Path(argv[1]).read_text(encoding="utf-8")
    errors = check(workflow, settings)
    for error in errors:
        print("check_cross_settings: " + error, file=sys.stderr)
    if errors:
        return 1
    print("cross settings OK")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
