import { readFileSync } from "node:fs";
import { STATUS, StabilityError, load } from "../../wasm/js/stability.js";
import { call, setEngine } from "../src/engine.ts";
import * as fn from "../src/functions.ts";

/** One cell: the formula as typed and a function that gives its value. */
interface Cell {
  formula: string;
  value: () => number;
}

const cells: Cell[] = [
  {
    formula: "=STABILITY.EULER_LOAD(200000, 1000000, 3000)",
    value: () => fn.euler_load(200000, 1000000, 3000),
  },
  { formula: "=STABILITY.EULER_STRESS(200000, 80)", value: () => fn.euler_stress(200000, 80) },
  { formula: "=STABILITY.K_BRACED(1, 2)", value: () => fn.k_braced(1, 2) },
  {
    formula: "=STABILITY.JOHNSON_TRANSITION(250, 200000)",
    value: () => fn.johnson_transition(250, 200000),
  },
  { formula: "=STABILITY.K_SWAY(1, 2)", value: () => fn.k_sway(1, 2) },
  {
    formula: "=STABILITY.EULER_LOAD(200000, 1000000, -3000)",
    value: () => fn.euler_load(200000, 1000000, -3000),
  },
  {
    formula: "=STABILITY.EULER_STRESS(200000, NaN)",
    value: () => fn.euler_stress(200000, Number.NaN),
  },
  {
    formula: "=STABILITY.EULER_LOAD(200000, 1000000, 3000) with a wrong call",
    value: () =>
      call(() => {
        const detail = { input: "", reason: "too many values" };
        throw new StabilityError(STATUS.BAD_CALL, "bad_call", detail);
      }),
  },
];

const path = process.argv[2];
if (path === undefined) {
  throw new Error("usage: example.ts <path of the wasm module>");
}
setEngine(await load(readFileSync(path)));

const lines: string[] = [];
for (const cell of cells) {
  try {
    lines.push(`${cell.formula} -> ${cell.value().toPrecision(12)}`);
  } catch (error) {
    lines.push(`${cell.formula} -> ${error instanceof Error ? error.message : String(error)}`);
  }
}
console.log(lines.join("\n"));
