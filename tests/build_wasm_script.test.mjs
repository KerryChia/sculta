import assert from "node:assert/strict";
import { mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import os from "node:os";
import path from "node:path";
import test from "node:test";
import { buildWasm, wasmOptFlags } from "../scripts/build_wasm.mjs";

function fixture(t) {
  const parent = mkdtempSync(path.join(os.tmpdir(), "sculta-wasm-build-"));
  const root = path.join(parent, "checkout with spaces");
  const source = path.join(
    root,
    "target",
    "wasm32-unknown-unknown",
    "wasm-release",
    "sculta_wasm.wasm",
  );
  mkdirSync(path.dirname(source), { recursive: true });
  writeFileSync(source, "raw-wasm");
  t.after(() => rmSync(parent, { recursive: true, force: true }));
  return { root, source };
}

const quiet = { log() {}, warn() {} };

test("build fails before cargo when the required optimizer is unavailable", (t) => {
  const { root } = fixture(t);
  const calls = [];
  assert.throws(
    () =>
      buildWasm({
        root,
        run(command, args) {
          calls.push([command, args]);
          return { error: new Error("ENOENT"), status: null };
        },
        ...quiet,
      }),
    /Install Binaryen.*--skip-optimize/,
  );
  assert.deepEqual(calls, [["wasm-opt", ["--version"]]]);
});

test("build uses encoded flags for paths with spaces and optimizes atomically", (t) => {
  const { root, source } = fixture(t);
  const destination = path.join(root, "wasm", "sculta.wasm");
  mkdirSync(path.dirname(destination), { recursive: true });
  writeFileSync(destination, "previous-release");
  const calls = [];
  buildWasm({
    root,
    env: { RUSTFLAGS: "-C debuginfo=0" },
    run(command, args, options) {
      calls.push({ command, args, options });
      if (command === "wasm-opt" && args[0] === "--version") {
        return { status: 0 };
      }
      if (command === "cargo") {
        return { status: 0 };
      }
      if (command === "wasm-opt") {
        assert.deepEqual(args.slice(0, -3), wasmOptFlags);
        assert.equal(args.at(-3), `${destination}.tmp-${process.pid}`);
        writeFileSync(args.at(-1), "optimized-wasm");
        return { status: 0 };
      }
      throw new Error(`unexpected command: ${command}`);
    },
    ...quiet,
  });

  assert.equal(readFileSync(destination, "utf8"), "optimized-wasm");
  const cargoCall = calls.find((call) => call.command === "cargo");
  assert.deepEqual(cargoCall.args, [
    "build",
    "--locked",
    "--profile",
    "wasm-release",
    "--target",
    "wasm32-unknown-unknown",
    "-p",
    "sculta-wasm",
  ]);
  assert.equal(cargoCall.options.shell, undefined);
  assert.equal(cargoCall.options.env.RUSTFLAGS, undefined);
  assert.deepEqual(
    cargoCall.options.env.CARGO_ENCODED_RUSTFLAGS.split("\x1f"),
    [
      "-C",
      "debuginfo=0",
      `--remap-path-prefix=${root}=/home`,
      "-C",
      "target-feature=+simd128",
    ],
  );
  assert.equal(readFileSync(source, "utf8"), "raw-wasm");
});

test("explicit skip-optimize builds without invoking wasm-opt", (t) => {
  const { root } = fixture(t);
  const calls = [];
  const warnings = [];
  buildWasm({
    root,
    skipOptimize: true,
    run(command, args) {
      calls.push([command, args]);
      return { status: 0 };
    },
    log() {},
    warn(message) {
      warnings.push(message);
    },
  });
  assert.deepEqual(calls.map(([command]) => command), ["cargo"]);
  assert.equal(
    readFileSync(path.join(root, "wasm", "sculta.wasm"), "utf8"),
    "raw-wasm",
  );
  assert.match(warnings.join("\n"), /must not be published/);
});

test("optimizer failure preserves the last good artifact", (t) => {
  const { root } = fixture(t);
  const destination = path.join(root, "wasm", "sculta.wasm");
  mkdirSync(path.dirname(destination), { recursive: true });
  writeFileSync(destination, "last-good");
  assert.throws(
    () =>
      buildWasm({
        root,
        run(command, args) {
          if (command === "wasm-opt" && args[0] === "--version") {
            return { status: 0 };
          }
          if (command === "cargo") {
            return { status: 0 };
          }
          return { status: 1 };
        },
        ...quiet,
      }),
    /wasm-opt failed with exit code 1/,
  );
  assert.equal(readFileSync(destination, "utf8"), "last-good");
});




