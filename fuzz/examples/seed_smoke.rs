#[path = "../fuzz_targets/common.rs"]
mod common;

use std::{
    env, fs,
    path::{Path, PathBuf},
};

fn main() {
    let mut args = env::args_os().skip(1);
    let format = args
        .next()
        .expect("usage: seed_smoke <obj|stl|glb> <seed-dir>...");
    let check: fn(&[u8]) = match format.to_str() {
        Some("obj") => common::check_obj,
        Some("stl") => common::check_stl,
        Some("glb") => common::check_glb,
        _ => panic!("unknown format: {}", format.to_string_lossy()),
    };

    let mut files = Vec::new();
    for arg in args {
        collect_files(Path::new(&arg), &mut files);
    }
    files.sort();
    assert!(!files.is_empty(), "no seed files found");
    for path in &files {
        let data = fs::read(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        check(&data);
    }
    println!("seed smoke passed: {} files", files.len());
}

fn collect_files(path: &Path, files: &mut Vec<PathBuf>) {
    if path.is_dir() {
        let mut entries: Vec<_> = fs::read_dir(path)
            .unwrap_or_else(|error| panic!("{}: {error}", path.display()))
            .map(|entry| entry.expect("read seed directory entry").path())
            .collect();
        entries.sort();
        for entry in entries {
            collect_files(&entry, files);
        }
    } else {
        files.push(path.to_owned());
    }
}
