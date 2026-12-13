import { spawnSync } from "node:child_process";
import { copyFileSync, mkdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");

function run(command, args, env = process.env) {
  const result = spawnSync(command, args, { cwd: root, env, stdio: "inherit" });
  if (result.error) {
    console.error(`Failed to start ${command}: ${result.error.message}`);
    process.exit(1);
  }
  if (result.status !== 0) process.exit(result.status ?? 1);
}

const home = process.env.HOME || process.env.USERPROFILE || "";
const rustflags = [
  home ? `--remap-path-prefix=${home}=/home` : "",
  "-C target-feature=+simd128",
].filter(Boolean).join(" ");

run("cargo", [
  "build",
  "--locked",
  "--profile",
  "wasm-release",
  "--target",
  "wasm32-unknown-unknown",
  "-p",
  "sculta-wasm",
], { ...process.env, RUSTFLAGS: rustflags });

const source = join(root, "target", "wasm32-unknown-unknown", "wasm-release", "sculta_wasm.wasm");
const output = join(root, "wasm", "sculta.wasm");
mkdirSync(dirname(output), { recursive: true });
copyFileSync(source, output);

const wasmOpt = spawnSync("wasm-opt", ["--version"], { stdio: "ignore" });
if (!wasmOpt.error && wasmOpt.status === 0) {
  run("wasm-opt", [
    "-Oz",
    "--enable-simd",
    "--enable-bulk-memory",
    "--enable-sign-ext",
    "--enable-mutable-globals",
    "--enable-nontrapping-float-to-int",
    output,
    "-o",
    output,
  ]);
} else {
  console.log("wasm-opt not found; skipping optional WASM optimization");
}
