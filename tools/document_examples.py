"""Run Python blocks in docs/pages/examples.md and check their shown output."""

import os
import re
import subprocess
import sys
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
PAGE = ROOT / "docs/pages/examples.md"


def main() -> int:
    """Run every documented Python example and compare its output block."""
    text = PAGE.read_text(encoding="utf-8")
    blocks = re.findall(r"```python\n(.*?)```", text, flags=re.DOTALL)
    shown = re.findall(r"```text\n(.*?)```", text, flags=re.DOTALL)
    if len(blocks) != 3 or len(shown) != len(blocks):
        raise SystemExit("worked examples: expected three Python and result blocks")
    environment = os.environ.copy()
    environment["PYTHONPATH"] = str(ROOT / "python")
    for index, (code, expected) in enumerate(zip(blocks, shown, strict=True), start=1):
        result = subprocess.run(
            [sys.executable, "-c", code],
            cwd=ROOT,
            env=environment,
            check=True,
            capture_output=True,
            text=True,
            timeout=10,
        )
        if result.stdout != expected or result.stderr:
            raise SystemExit(
                f"worked example {index}: expected {expected!r}, got {result.stdout!r}; "
                f"stderr={result.stderr!r}"
            )
    print("worked examples: 3 Python blocks match")
    return 0


if __name__ == "__main__":
    sys.exit(main())
