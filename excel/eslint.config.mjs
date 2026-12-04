import { createRequire } from "node:module";
import { homedir } from "node:os";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";

const tools = process.env.RICEMATH_JS_TOOLS ?? resolve(homedir(), ".local/share/ricemath-js-tools");
const require = createRequire(resolve(tools, "package.json"));
const tseslint = require("typescript-eslint");
const ts = require("typescript");
const root = fileURLToPath(new URL(".", import.meta.url));
const config = ts.readConfigFile(resolve(root, "tsconfig.json"), ts.sys.readFile);
const parsed = ts.parseJsonConfigFileContent(
  { ...config.config, include: ["src/**/*.ts", "tests/**/*.ts", "../wasm/js/beams.d.ts"] },
  ts.sys,
  root,
  { types: ["node"], typeRoots: [resolve(tools, "node_modules/@types")] },
);

export default tseslint.config({
  files: ["**/*.ts"],
  extends: [...tseslint.configs.strictTypeChecked, ...tseslint.configs.stylisticTypeChecked],
  languageOptions: {
    parserOptions: {
      programs: [ts.createProgram(parsed.fileNames, parsed.options)],
      tsconfigRootDir: root,
    },
  },
  rules: {
    "no-warning-comments": "error",
    "@typescript-eslint/explicit-function-return-type": "error",
    "max-lines-per-function": ["error", 80],
    complexity: ["error", 20],
  },
});
