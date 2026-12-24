import type { Stability } from "../../wasm/js/stability.js";
import { StabilityError, STATUS } from "../../wasm/js/stability.js";

/** The Excel error codes that a custom function throws. */
export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";

/** Make the error of an Excel error code with a message (part 4 passes `CustomFunctions.Error`). */
export type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;

let current: Stability | undefined;

const defaultFactory: ErrorFactory = (code, message) => new Error(`${code} ${message}`);
let factory: ErrorFactory = defaultFactory;

/** Set the loaded wasm module for all functions. */
export function setEngine(value: Stability): void {
  current = value;
}

/** The loaded module; throws before `setEngine`. */
export function engine(): Stability {
  if (current === undefined) {
    throw new Error("STABILITY engine is not loaded: call setEngine first");
  }
  return current;
}

/** Replace the error factory. */
export function setErrorFactory(value: ErrorFactory): void {
  factory = value;
}

function mapError(error: StabilityError): Error {
  const named = error.input === "" ? "" : ` input ${error.input}`;
  const text = `${error.code}${named}: ${error.reason}`;
  const kind = error.status & 255;
  const numeric =
    kind === STATUS.INVALID_INPUT || kind === STATUS.NOT_FINITE || kind === STATUS.NOT_CONVERGED;
  return factory(numeric ? "#NUM!" : "#VALUE!", text);
}

/** An error value for one cell of a result matrix. */
export function cellError(code: ExcelErrorCode, message: string): Error {
  return factory(code, message);
}

/** Run a wrapper call and map a `StabilityError` to an Excel error; other exceptions pass. */
export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error) {
    if (error instanceof StabilityError) {
      throw mapError(error);
    }
    throw error;
  }
}
