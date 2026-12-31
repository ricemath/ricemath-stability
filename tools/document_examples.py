"""Run Python blocks in docs/pages/examples.md and check their shown output."""

import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PAGE = ROOT / "docs/pages/examples.md"


def check(text: str) -> list[str]:
    """Run every Python block and return output or structure faults."""
    blocks = re.findall(r"```python\n(.*?)```", text, flags=re.DOTALL)
    shown = re.findall(r"```text\n(.*?)```", text, flags=re.DOTALL)
    if len(blocks) < 3 or len(shown) != len(blocks):
        return ["expected at least three Python blocks and matching result blocks"]
    environment = os.environ.copy()
    environment["PYTHONPATH"] = str(ROOT / "python")
    faults = []
    for index, (code, expected) in enumerate(zip(blocks, shown, strict=True), start=1):
        try:
            result = subprocess.run(
                [sys.executable, "-c", code],
                cwd=ROOT,
                env=environment,
                check=True,
                capture_output=True,
                text=True,
                timeout=10,
            )
        except (subprocess.CalledProcessError, subprocess.TimeoutExpired) as error:
            faults.append(f"example {index}: program failed: {error.stderr.strip()}")
            continue
        if result.stdout != expected or result.stderr:
            faults.append(
                f"example {index}: expected {expected!r}, got {result.stdout!r}; "
                f"stderr={result.stderr!r}"
            )
    return faults


def main() -> int:
    """Check documented output, or prove that a wrong result fails."""
    text = PAGE.read_text(encoding="utf-8")
    if sys.argv[1:] == ["--self-test"]:
        changed = text.replace("219324.5", "219324.6", 1)
        if changed == text or not check(changed):
            raise SystemExit("worked examples self-test: wrong result was accepted")
        print("worked examples self-test: wrong result rejected")
        return 0
    if sys.argv[1:]:
        raise SystemExit("usage: document_examples.py [--self-test]")
    faults = check(text)
    if faults:
        raise SystemExit("worked examples: " + "; ".join(faults))
    print(f"worked examples: {len(re.findall(chr(96) * 3 + 'python\\n', text))} Python blocks match")
    return 0


if __name__ == "__main__":
    sys.exit(main())
