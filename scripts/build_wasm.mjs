import { spawnSync } from "node:child_process";
import {
  copyFileSync,
  mkdirSync,
  renameSync,
  rmSync,
} from "node:fs";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const repoRoot = fileURLToPath(new URL("..", import.meta.url));
const target = "wasm32-unknown-unknown";
const profile = "wasm-release";
const wasmOutput = path.join(
  "target",
  target,
  profile,
  "sculta_wasm.wasm",
);

export const wasmOptFlags = [
  "-Oz",
  "--enable-simd",
  "--enable-bulk-memory",
  "--enable-sign-ext",
  "--enable-mutable-globals",
  "--enable-nontrapping-float-to-int",
];

function splitFlags(value) {
  return value ? value.split(/\s+/).filter(Boolean) : [];
}

export function buildWasm({
  root = repoRoot,
  cargo = process.env.CARGO || "cargo",
  wasmOpt = process.env.WASM_OPT || "wasm-opt",
  skipOptimize = false,
  env = process.env,
  run = spawnSync,
  log = console.log,
  warn = console.warn,
} = {}) {
  const absoluteRoot = path.resolve(root);
  const destination = path.join(absoluteRoot, "wasm", "sculta.wasm");
  const source = path.join(absoluteRoot, wasmOutput);

  const inheritedFlags = env.CARGO_ENCODED_RUSTFLAGS
    ? env.CARGO_ENCODED_RUSTFLAGS.split("\x1f").filter(Boolean)
    : splitFlags(env.RUSTFLAGS);
  const rustFlags = [
    ...inheritedFlags,
    `--remap-path-prefix=${absoluteRoot}=/home`,
    "-C",
    "target-feature=+simd128",
  ];
  const buildEnv = {
    ...env,
    CARGO_ENCODED_RUSTFLAGS: rustFlags.join("\x1f"),
  };
  delete buildEnv.RUSTFLAGS;

  if (!skipOptimize) {
    const probe = run(wasmOpt, ["--version"], {
      cwd: absoluteRoot,
      env,
      encoding: "utf8",
    });
    if (probe.error || probe.status !== 0) {
      throw new Error(
        "wasm-opt was not found or failed to run. Install Binaryen " +
          "(https://github.com/WebAssembly/binaryen), or pass " +
          "--skip-optimize for an unoptimized development build.",
      );
    }
  }

  log(`Building ${target} (${profile})...`);
  const build = run(
    cargo,
    [
      "build",
      "--locked",
      "--profile",
      profile,
      "--target",
      target,
      "-p",
      "sculta-wasm",
    ],
    {
      cwd: absoluteRoot,
      env: buildEnv,
      stdio: "inherit",
    },
  );
  if (build.error) {
    throw new Error(`failed to start cargo: ${build.error.message}`);
  }
  if (build.status !== 0) {
    throw new Error(`cargo build failed with exit code ${build.status}`);
  }

  mkdirSync(path.dirname(destination), { recursive: true });
  const rawTemporary = `${destination}.tmp-${process.pid}`;
  const optimizedTemporary = `${destination}.optimized-${process.pid}`;
  try {
    copyFileSync(source, rawTemporary);

    if (skipOptimize) {
      renameSync(rawTemporary, destination);
      warn(
        "Skipping wasm-opt: this artifact is unoptimized and must not be published.",
      );
      return destination;
    }

    log("Optimizing WASM with wasm-opt...");
    const optimized = run(
      wasmOpt,
      [...wasmOptFlags, rawTemporary, "-o", optimizedTemporary],
      {
        cwd: absoluteRoot,
        env,
        stdio: "inherit",
      },
    );
    if (optimized.error) {
      throw new Error(`failed to start wasm-opt: ${optimized.error.message}`);
    }
    if (optimized.status !== 0) {
      throw new Error(`wasm-opt failed with exit code ${optimized.status}`);
    }
    renameSync(optimizedTemporary, destination);
  } finally {
    rmSync(rawTemporary, { force: true });
    rmSync(optimizedTemporary, { force: true });
  }

  log(`Optimized ${path.relative(absoluteRoot, destination)}`);
  return destination;
}

function main() {
  const args = process.argv.slice(2);
  const unknown = args.filter((arg) => arg !== "--skip-optimize");
  if (unknown.length > 0) {
    throw new Error(`unknown argument: ${unknown[0]}`);
  }
  buildWasm({ skipOptimize: args.includes("--skip-optimize") });
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  try {
    main();
  } catch (error) {
    console.error(`build:wasm: ${error.message}`);
    process.exitCode = 1;
  }
}
