# Sculta import-parser fuzzing

This crate is a standalone Cargo workspace so `cargo-fuzz` and its dependencies stay out of the default Sculta build.

## Targets

- `obj` — `read_obj_bytes`
- `stl` — `read_stl_bytes`
- `glb` — `read_glb_bytes`

Every target accepts arbitrary bytes and asserts that the parser either returns a non-empty error or a mesh with finite vertices, at least one face, faces with at least three corners, and in-bounds vertex indices.

## Deterministic seeds

`seeds/` contains small valid and malformed fixtures. They are intentionally tracked so campaigns start from the same coverage on every machine. Runtime corpus directories and crash artifacts are ignored.

## Run

```bash
cargo install cargo-fuzz --locked
cargo fuzz run obj -- fuzz/corpus/obj fuzz/seeds/obj -max_total_time=60
cargo fuzz run stl -- fuzz/corpus/stl fuzz/seeds/stl -max_total_time=60
cargo fuzz run glb -- fuzz/corpus/glb fuzz/seeds/glb -max_total_time=60
```

For a deterministic smoke campaign, replace `-max_total_time=60` with `-runs=10000 -seed=1`.

The checked-in seeds can also be replayed without libFuzzer instrumentation:

```bash
cargo run --manifest-path fuzz/Cargo.toml --example seed_smoke -- obj fuzz/seeds/obj
cargo run --manifest-path fuzz/Cargo.toml --example seed_smoke -- stl fuzz/seeds/stl
cargo run --manifest-path fuzz/Cargo.toml --example seed_smoke -- glb fuzz/seeds/glb
```
