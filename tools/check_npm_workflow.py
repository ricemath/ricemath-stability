"""Check .github/workflows/npm.yml. Standard library only.

Rules:
  1. A step that runs `npm publish` without --dry-run must be in a job that
     runs only on a tag (github.ref_type == 'tag') and has `environment: npm`.
  2. The tag pattern must be npm-v*.
  3. The workflow must check that the tag equals npm-v + the package version.
  4. Every uses: line must pin an action by a full 40-character commit sha.

Usage: check_npm_workflow.py FILE
       check_npm_workflow.py --self-test
Exit 0 when clean, 1 when a rule fails (each failure names the file and line).
"""

import re
import sys

GOOD = """\
name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
permissions:
  contents: read
jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: Check the tag
        run: |
          version=$(node -p "require('./wasm/js/package.json').version")
          test "$REF_NAME" = "npm-v$version"
      - name: Dry run
        if: github.event_name == 'workflow_dispatch'
        working-directory: wasm/js
        run: npm publish --dry-run --access public
  publish:
    needs: build
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: Publish
        working-directory: wasm/js
        run: npm publish --provenance --access public
"""


def jobs_of(lines: list[str]) -> dict[str, list[tuple[int, str]]]:
    """Map each job name to its (line number, text) pairs inside `jobs:`."""
    jobs: dict[str, list[tuple[int, str]]] = {}
    current: str | None = None
    in_jobs = False
    for number, line in enumerate(lines, 1):
        if re.match(r"^jobs:\s*$", line):
            in_jobs = True
            continue
        if re.match(r"^\S", line):
            in_jobs = False
        if not in_jobs:
            continue
        match = re.match(r"^  ([A-Za-z0-9_-]+):\s*$", line)
        if match:
            current = match.group(1)
            jobs[current] = []
            continue
        if current is not None:
            jobs[current].append((number, line))
    return jobs


def tag_errors(lines: list[str], label: str) -> list[str]:
    """Rules 2 and 3: the tag pattern and the tag/version check."""
    errors: list[str] = []
    tag_lines = [(n, s) for n, s in enumerate(lines, 1) if re.match(r"^\s*tags:", s)]
    if not tag_lines:
        errors.append(f"{label}:1: rule tag-pattern: no tags trigger; it must be npm-v*")
    for number, line in tag_lines:
        if "'npm-v*'" not in line and '"npm-v*"' not in line:
            errors.append(f"{label}:{number}: rule tag-pattern: tag pattern is not npm-v*")
    has_check = any("package.json" in s for s in lines) and any(
        "npm-v$version" in s for s in lines
    )
    if not has_check:
        errors.append(
            f"{label}:1: rule tag-version: no check that the tag is "
            "npm-v + package.json version"
        )
    return errors


def publish_errors(lines: list[str], label: str) -> list[str]:
    """Rule 1: a real publish must be gated to a tag job with environment npm."""
    errors: list[str] = []
    for name, body in jobs_of(lines).items():
        job_text = [s for _, s in body]
        if_lines = [s for s in job_text if re.match(r"^    if:", s)]
        gated = any("github.ref_type == 'tag'" in s for s in if_lines)
        has_env = any(re.match(r"^    environment:\s*npm\s*$", s) for s in job_text)
        for number, line in body:
            code = line.split("#", 1)[0]
            if re.search(r"\bnpm publish\b", code) and "--dry-run" not in code:
                if not has_env:
                    errors.append(
                        f"{label}:{number}: rule publish-environment: "
                        f"job {name} publishes without environment: npm"
                    )
                if not gated:
                    errors.append(
                        f"{label}:{number}: rule publish-dispatch: job {name} "
                        "can publish on workflow_dispatch "
                        "(needs if: github.ref_type == 'tag')"
                    )
    return errors


def pin_errors(lines: list[str], label: str) -> list[str]:
    """Rule 4: every uses: line pins a full 40-character commit sha."""
    errors: list[str] = []
    for number, line in enumerate(lines, 1):
        is_uses = re.match(r"^\s*(-\s+)?uses:", line)
        if is_uses and not re.search(r"@[0-9a-fA-F]{40}\b", line):
            errors.append(
                f"{label}:{number}: rule action-pin: "
                "uses: is not pinned by a 40-character sha"
            )
    return errors


def check_text(text: str, label: str) -> list[str]:
    """Return the 'label:line: message' failures for the workflow text."""
    lines = text.split("\n")
    return tag_errors(lines, label) + publish_errors(lines, label) + pin_errors(lines, label)


def self_test() -> int:
    """Run each failure case and the good file. Return 0 when all pass."""
    tag_ok = "npm-v$version"
    cases = {
        "good file": (GOOD, False),
        "publish without dry-run on dispatch (no if)": (
            GOOD.replace(
                "    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n",
                "",
            ),
            True,
        ),
        "publish job without environment npm": (
            GOOD.replace("    environment: npm\n", ""),
            True,
        ),
        "tag pattern not npm-v*": (GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"), True),
        "tag/version check missing": (
            GOOD.replace(tag_ok, "npm-x").replace("package.json", "pkg.json"),
            True,
        ),
        "action not pinned by sha": (
            GOOD.replace("@11bd71901bbe5b1630ceea73d27597364c9af683", "@v4"),
            True,
        ),
    }
    failed = False
    for name, (text, expect_fail) in cases.items():
        errors = check_text(text, "self-test")
        if bool(errors) != expect_fail:
            print(f"self-test FAILED: {name}: {errors}", file=sys.stderr)
            failed = True
        elif expect_fail:
            print(f"self-test ok: {name}: {errors[0]}")
        else:
            print(f"self-test ok: {name}")
    return 1 if failed else 0


def main(argv: list[str]) -> int:
    """Check the file named by argv, or run the self-test."""
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) != 1:
        print("usage: check_npm_workflow.py FILE | --self-test", file=sys.stderr)
        return 2
    path = argv[0]
    with open(path, encoding="utf-8") as handle:
        text = handle.read()
    errors = check_text(text, path)
    for error in errors:
        print(error, file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
