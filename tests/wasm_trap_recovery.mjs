import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import {
  evalPipe,
  getSpec,
  getSpecTopic,
  loadSculta,
} from "../lib/index.mjs";

const wasmBytes = readFileSync(new URL("../wasm/sculta.wasm", import.meta.url));
const wasmModule = new WebAssembly.Module(wasmBytes);
const code = "a = box(1,1,1)";

function trapSessionCreation(engine) {
  engine.exports = {
    ...engine.exports,
    sculta_session_new() {
      throw new WebAssembly.RuntimeError("injected session creation trap");
    },
  };
}

// ScultaEngine is a documented WasmSource. Once one of its calls traps, the
// one-shot helpers must not keep reusing that same poisoned instance.
const trappedEngine = await loadSculta(wasmModule, { fresh: true });
trapSessionCreation(trappedEngine);
await assert.rejects(evalPipe(code, { wasm: trappedEngine }), WebAssembly.RuntimeError);

const recoveredObservation = await evalPipe(code, { wasm: trappedEngine });
assert.equal(recoveredObservation.ok, true);
assert.equal(recoveredObservation.parts.a.faces, 6);

// Byte and Response loaders must retain the compiled module too.
for (const source of [
  wasmBytes,
  new Response(wasmBytes, { headers: { "content-type": "application/wasm" } }),
]) {
  const engine = await loadSculta(source, { fresh: true });
  trapSessionCreation(engine);
  await assert.rejects(evalPipe(code, { wasm: engine }), WebAssembly.RuntimeError);
  assert.equal((await evalPipe(code, { wasm: engine })).ok, true);
}

// Explicit fresh loading and spec helpers must use the same recovery path.
const explicitlyRecovered = await loadSculta(trappedEngine, { fresh: true });
assert.notEqual(explicitlyRecovered, trappedEngine);
assert.match(explicitlyRecovered.spec(), /Sculta-Pipe/);
assert.match(await getSpec({ wasm: trappedEngine }), /Sculta-Pipe/);
assert.match(await getSpecTopic("deform", { wasm: trappedEngine }), /solidify/);

console.log("PASS: WASM ScultaEngine trap recovery");
