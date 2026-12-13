use std::path::Path;
use std::process::Command;

fn python() -> Option<String> {
    for candidate in ["python3", "python"] {
        let ok = Command::new(candidate)
            .arg("--version")
            .output()
            .is_ok_and(|output| output.status.success());
        if ok {
            return Some(candidate.to_string());
        }
    }
    None
}

#[test]
fn e2e_helpers_do_not_require_os_uname() {
    let Some(python) = python() else {
        if cfg!(windows) {
            eprintln!("skipping Python E2E helper check: Python is not installed");
            return;
        }
        panic!("Python 3 is required for the E2E helper portability test");
    };

    // Windows has no os.uname(). Remove it on other platforms too so Linux CI
    // exercises the same code path and prevents a Unix-only dependency returning.
    let script = r#"
import os
import sys

if hasattr(os, "uname"):
    del os.uname
sys.path.insert(0, "tests/e2e")
import helpers

helpers.cargo_env()
"#;
    let output = Command::new(python)
        .args(["-c", script])
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
        .output()
        .expect("run Python E2E helper portability check");
    assert!(
        output.status.success(),
        "Python E2E helper failed without os.uname:\n{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
