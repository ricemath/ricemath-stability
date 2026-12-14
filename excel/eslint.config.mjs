import { readdirSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const tools =
  process.env.RICEMATH_JS_TOOLS ?? join(process.env.HOME ?? "", ".local/share/ricemath-js-tools");
const require = createRequire(join(tools, "node_modules", "x.js"));
const tseslint = require("typescript-eslint");
const ts = require("typescript");

const root = dirname(fileURLToPath(import.meta.url));
const files = ["src", "tests"].flatMap((dir) =>
  readdirSync(join(root, dir))
    .filter((name) => name.endsWith(".ts"))
    .map((name) => join(root, dir, name)),
);
const config = ts.readConfigFile(join(root, "tsconfig.json"), ts.sys.readFile).config;
const parsed = ts.parseJsonConfigFileContent(config, ts.sys, root);
// One program for sources and tests: the project service has a small limit for default-project files.
const program = ts.createProgram([...files, ...parsed.fileNames], {
  ...parsed.options,
  types: ["node"],
  typeRoots: [join(tools, "node_modules", "@types")],
});

export default tseslint.config({
  files: ["src/**/*.ts", "tests/**/*.ts"],
  extends: [...tseslint.configs.strictTypeChecked, ...tseslint.configs.stylisticTypeChecked],
  languageOptions: { parser: tseslint.parser, parserOptions: { programs: [program] } },
  rules: {
    "no-warning-comments": [
      "error",
      { terms: ["todo", "fixme", "xxx", "hack"], location: "anywhere" },
    ],
    "@typescript-eslint/explicit-function-return-type": "error",
    "max-lines-per-function": ["error", 80],
    complexity: ["error", 20],
  },
});
