import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";

export function bits(value: number): string {
  const view = new DataView(new ArrayBuffer(8));
  view.setFloat64(0, value, true);
  return view.getBigUint64(0, true).toString(16).padStart(16, "0");
}

export function numbers(text: string): number[] {
  if (text === "-") return [];
  return text.split(",").map((hex) => {
    assert.match(hex, /^[0-9a-f]{16}$/);
    const view = new DataView(new ArrayBuffer(8));
    view.setBigUint64(0, BigInt(`0x${hex}`), true);
    return view.getFloat64(0, true);
  });
}

export interface ResultRow {
  id: number;
  label: string;
  args: number[];
  expected: string;
  status: number;
  field: string;
}

export function results(path: string): ResultRow[] {
  const lines = readFileSync(path, "utf8").trimEnd().split("\n");
  const end = lines.pop();
  assert.equal(end, `END ${String(lines.length)}`);
  return lines.flatMap((line) => {
    const columns = line.split("\t");
    assert.equal(columns.length, 8);
    const [tag, precision, id, label, args, expected, status, field] = columns;
    assert.equal(tag, "R");
    assert.ok(precision === "f64" || precision === "f32");
    assert.ok(id && label && args && expected && status && field);
    assert.match(id, /^\d+$/);
    assert.match(status, /^\d+$/);
    numbers(expected);
    const row = {
      id: Number(id),
      label,
      args: numbers(args),
      expected,
      status: Number(status),
      field,
    };
    return precision === "f64" ? [row] : [];
  });
}

export function fixtures(): Map<string, string[]> {
  const rows = new Map<string, string[]>();
  for (const folder of ["fixtures", "data"]) {
    const root = new URL(`../../../tests/${folder}/`, import.meta.url);
    for (const file of readdirSync(root).filter(
      // tests/uncertain.rs replays uncertain_reference.tsv.
      (name) => name.endsWith(".tsv") && name !== "uncertain_reference.tsv",
    )) {
      const lines = readFileSync(new URL(file, root), "utf8")
        .trimEnd()
        .split("\n")
        .filter((line) => !line.startsWith("#"));
      assert.equal(lines.shift(), "function\tmethod\tcase\targs\tindex\terror\to\tscale\tk\tx");
      lines.forEach((line, index) => {
        const columns = line.split("\t");
        assert.equal(columns.length, 10);
        rows.set(`${file}:${String(index)}:${columns[2] ?? ""}`, columns);
      });
    }
  }
  return rows;
}
