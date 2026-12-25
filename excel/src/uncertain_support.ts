import type {
  Measured,
  Uncertain,
  UncertainOutput,
  UncertainPair,
} from "../../wasm/js/stability.js";
import { cellError } from "./engine.ts";

/** One input with its standard deviation; an empty or missing standard deviation counts as 0. */
export function measured(value: number, stdDev: number | undefined): Measured {
  const empty = stdDev === undefined || (stdDev as unknown) === "" || (stdDev as unknown) === null;
  return { value, stdDev: empty ? 0 : stdDev };
}

function note(warnings: Uncertain["warnings"]): string {
  return warnings.map((w) => `near_limit: ${w.input}`).join("; ");
}

/** Rows value, std_dev, note for a result; an unavailable output has #N/A and its reason. */
export function cells(result: Uncertain | UncertainPair): (number | string | Error)[][] {
  const outputs: readonly (UncertainOutput | null)[] = Array.isArray(result)
    ? (result as UncertainPair)
    : [result as UncertainOutput];
  const text = note(result.warnings);
  return outputs.map((out, index): (number | string | Error)[] => {
    if (out === null) {
      const reason = result.unavailable.find((u) => u.output === index)?.reason ?? "unavailable";
      return [cellError("#N/A", reason), cellError("#N/A", reason), reason];
    }
    return [out.value, out.stdDev, text];
  });
}
