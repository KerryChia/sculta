import { spawnSync } from "node:child_process";
import { readdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const tests = readdirSync(join(root, "tests"))
  .filter((name) => name.endsWith(".tear.ts"))
  .sort()
  .map((name) => join("tests", name));
if (tests.length === 0) {
  console.error("No .tear.ts tests found");
  process.exit(1);
}

const cli = join(root, "node_modules", "@anomaly", "tear", "bin", "tear.mjs");
const extra = process.argv.slice(2);
const options = extra.length > 0 ? extra : ["--runs", "100", "--keep-going"];
const result = spawnSync(process.execPath, [cli, "test", ...tests, ...options], {
  cwd: root,
  stdio: "inherit",
});
if (result.error) {
  console.error(`Failed to start tear: ${result.error.message}`);
  process.exit(1);
}
process.exit(result.status ?? 1);
