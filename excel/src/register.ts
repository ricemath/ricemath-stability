import { load } from "../../wasm/js/stability.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import type { ExcelErrorCode } from "./engine.ts";
import * as functions from "./functions.ts";
import * as uncertain from "./uncertain.ts";

// Ambient declarations of the few host objects used here (no typings package).
declare const Office: { onReady(callback: () => void): unknown };
declare const CustomFunctions: {
  associate(id: string, implementation: (...args: never[]) => unknown): void;
  Error: new (code: string, message?: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};

interface Fetched {
  readonly ok: boolean;
  arrayBuffer(): Promise<ArrayBuffer>;
}
type Fetch = (url: string) => Promise<Fetched>;

/** The one map from function id (the function name in `functions.json`) to its implementation. */
export const table: Readonly<Record<string, (...args: never[]) => unknown>> = {
  ...functions,
  ...uncertain,
};

/** The module file, a relative URL: next to the page. */
const MODULE_URL = "ricemath_stability_wasm.wasm";

function errorCodeOf(code: ExcelErrorCode): string {
  switch (code) {
    case "#NUM!":
      return CustomFunctions.ErrorCode.invalidNumber;
    case "#N/A":
      return CustomFunctions.ErrorCode.notAvailable;
    case "#VALUE!":
      return CustomFunctions.ErrorCode.invalidValue;
  }
}

async function start(): Promise<void> {
  const host = globalThis as unknown as { fetch: Fetch };
  const response = await host.fetch(MODULE_URL);
  if (!response.ok) {
    throw new Error("the WebAssembly module could not be fetched");
  }
  setEngine(await load(await response.arrayBuffer()));
  setErrorFactory((code, message) => new CustomFunctions.Error(errorCodeOf(code), message));
  for (const [id, implementation] of Object.entries(table)) {
    CustomFunctions.associate(id, implementation);
  }
}

// Only inside Excel: under Node there is no `Office`.
if (typeof Office !== "undefined") {
  Office.onReady(() => {
    void start();
  });
}
