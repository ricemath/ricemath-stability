"""Check GitHub workflow action pins (standard library only, no network).

Fails when a workflow pins the known-bad pypa/gh-action-pypi-publish commit,
or when a `uses: owner/repo@<ref>` line has a ref that is not 40 lowercase hex.
"""

import pathlib
import re
import sys
from typing import List

BAD_PIN = "pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
USES = re.compile(r"^\s*(?:-\s+)?uses:\s*([^\s#]+)")
SHA = re.compile(r"^[0-9a-f]{40}$")


def check_text(name: str, text: str) -> List[str]:
    """Return a list of problem strings for one workflow file's text."""
    problems = []
    for number, line in enumerate(text.splitlines(), 1):
        if BAD_PIN in line:
            problems.append(f"{name}:{number}: pins {BAD_PIN} (commit does not exist)")
            continue
        match = USES.match(line)
        if not match or "@" not in match.group(1):
            continue
        action = match.group(1)
        if action.startswith(("./", "docker://")):
            continue
        ref = action.rsplit("@", 1)[1]
        if not SHA.match(ref):
            problems.append(f"{name}:{number}: uses {action} is not a 40 lowercase hex sha")
    return problems


def self_test() -> None:
    """Assert the bad pin, a short sha and a correct file behave as specified."""
    bad = "      - uses: " + BAD_PIN + " # v1.14.3\n"
    short = "      - uses: actions/checkout@11bd719 # v4\n"
    good = "      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2\n"
    assert check_text("bad.yml", bad), "bad pin must fail"
    assert check_text("short.yml", short), "short sha must fail"
    assert not check_text("good.yml", good), "correct file must pass"
    print("check_action_pins self-test: ok")


def main(argv: List[str]) -> int:
    """Run the self-test or check every workflow file under .github/workflows."""
    if "--self-test" in argv:
        self_test()
        return 0
    root = pathlib.Path(__file__).resolve().parent.parent
    problems = []
    for path in sorted((root / ".github" / "workflows").glob("*.yml")):
        problems += check_text(path.relative_to(root).as_posix(), path.read_text(encoding="utf-8"))
    for problem in problems:
        print(problem, file=sys.stderr)
    if problems:
        return 1
    print("action pins: every uses line pins a 40-hex sha")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
