"""Generate the frozen initial MATLAB binding from the C header, without dependencies."""

from __future__ import annotations

import argparse
import difflib
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
DEST = ROOT / "matlab/generated"
COPYRIGHT = "% Copyright (c) 2026 Kevin J. Rice\n"


def generate() -> dict[str, str]:
    """Parse the initial header section; later appended exports are outside this row."""
    header = (ROOT / "capi/include/ricemath_stability.h").read_text().split(
        "int32_t rm_stability_error_kind("
    )[0]
    functions = re.findall(r"int32_t rm_stability_(\w+)\(([^;]+)\);", header)
    files = {"miss_hit.cfg": "enable: false\n"}
    table, entries = [], []
    for name, signature in functions:
        if name.endswith("_f32"):
            continue
        args = re.findall(r"double (\w+)", signature)
        outs = re.findall(r"double \*(\w+)", signature)
        for suffix, ctype in (("", "double"), ("_f32", "float")):
            if (name + suffix, signature.replace("double", ctype)) not in functions:
                msg = f"missing or changed precision pair: {name}"
                raise ValueError(msg)
            params = [f"({ctype})a[{i}]" for i in range(len(args))]
            params += [f"&v{i}" for i in range(len(outs))] + ["detail"]
            table += [f"static int32_t call_{name}{suffix}(const double *a, double *out,",
                      "    rm_stability_error_detail *detail) {",
                      f"    {ctype} " + ", ".join(f"v{i} = 0" for i in range(len(outs))) + ";",
                      f"    int32_t code = rm_stability_{name}{suffix}({', '.join(params)});"]
            table += [f"    out[{i}] = (double)v{i};" for i in range(len(outs))]
            table += ["    return code;", "}"]
        fields = ", ".join(f'"{out}"' for out in outs)
        entries += [(f'    {{"{name}", {len(args)}, {len(outs)}, '
                    f'{{{fields}}}, call_{name}, call_{name}_f32}},')]
        usage = ", ".join(args)
        files[f"+ricemath/+stability/{name}.m"] = (
            f"function result = {name}({usage})\n"
            f"    % {name.upper()} Elastic stability calculation through the C library.\n"
            f"    % Usage: result = ricemath.stability.{name}({usage})\n"
            f"    % Inputs: {usage}; consistent units, angles in radians.\n"
            f"    % Outputs: {', '.join(outs)}; input shape with singleton expansion.\n"
            "    % Errors: ricemath:stability:<kind>; single input selects f32.\n"
            f"    {COPYRIGHT}"
            f"    result = ricemath_stability_call('{name}', {usage});\nend\n"
        )
    table += ["static const binding bindings[] = {", *entries, "};", ""]
    files["ricemath_stability_mex_table.h"] = "\n".join(table)
    files["+ricemath/+stability/version.m"] = (
        "function result = version()\n    % VERSION Return the C library version.\n"
        "    % Usage: result = ricemath.stability.version(); no inputs or errors.\n"
        "    % Output: version string.\n"
        f"    {COPYRIGHT}    result = ricemath_stability_mex('version');\nend\n"
    )
    return files


def main() -> int:
    """Write generated files, list calculations, or compare including stale files."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--list", action="store_true")
    options = parser.parse_args()
    files = generate()
    if options.list:
        print("\n".join(pathlib.Path(p).stem for p in files if p.endswith(".m")
                        and not p.endswith("/version.m")))
        return 0
    existing = {p.relative_to(DEST).as_posix(): p.read_text()
                for p in DEST.rglob("*") if p.is_file()}
    bad = False
    for name in sorted(files.keys() | existing.keys()):
        expected, actual = files.get(name, ""), existing.get(name, "")
        if options.check:
            if expected != actual or name not in files:
                bad = True
                print(f"generated file differs: {name}")
                sys.stdout.writelines(difflib.unified_diff(
                    actual.splitlines(keepends=True), expected.splitlines(keepends=True),
                    name, name + " (generated)"))
        elif name in files:
            path = DEST / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(expected)
        else:
            (DEST / name).unlink()
    return int(bad)


if __name__ == "__main__":
    sys.exit(main())
