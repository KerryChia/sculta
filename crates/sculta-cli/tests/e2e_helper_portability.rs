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

#[test]
fn e2e_binary_finders_use_windows_exe_suffix() {
    let Some(python) = python() else {
        if cfg!(windows) {
            eprintln!("skipping Python E2E helper check: Python is not installed");
            return;
        }
        panic!("Python 3 is required for the E2E helper portability test");
    };

    // Simulate Windows path lookup on Linux CI, where Cargo would normally
    // produce extensionless binaries and accidentally hide a missing .exe suffix.
    let script = r#"
import os
import pathlib
import sys
import tempfile

sys.path.insert(0, "tests/e2e")
import helpers

for key in ("SCULTA_BIN", "SCULTA_MCP_BIN", "SCULTA_PRINT_BIN"):
    os.environ.pop(key, None)

with tempfile.TemporaryDirectory() as tmp:
    root = pathlib.Path(tmp)
    release = root / "target" / "release"
    release.mkdir(parents=True)
    expected = {}
    for name in ("sculta", "sculta-mcp", "sculta-print"):
        path = release / f"{name}.exe"
        path.write_bytes(b"")
        expected[name] = path

    helpers.REPO_ROOT = root
    helpers.CRATES_DIR = root / "crates"
    helpers._SCULTA_PRINT_BUILT = None
    old_platform = sys.platform
    sys.platform = "win32"
    try:
        assert helpers.find_sculta_bin() == expected["sculta"]
        assert helpers.find_sculta_mcp_bin() == expected["sculta-mcp"]
        assert helpers.find_sculta_print_bin() == expected["sculta-print"]
    finally:
        sys.platform = old_platform
"#;
    let output = Command::new(python)
        .args(["-c", script])
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
        .output()
        .expect("run Python E2E Windows binary lookup check");
    assert!(
        output.status.success(),
        "Python E2E binary lookup failed for Windows .exe files:\n{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn mcp_client_reads_pipes_without_select() {
    let Some(python) = python() else {
        if cfg!(windows) {
            eprintln!("skipping Python E2E helper check: Python is not installed");
            return;
        }
        panic!("Python 3 is required for the E2E helper portability test");
    };

    // Windows select() only supports sockets, not subprocess pipes. Make any
    // select call fail so Linux CI exercises the same portable reader path.
    let script = r#"
import json
import pathlib
import select
import sys
import tempfile

sys.path.insert(0, "tests/e2e")
import helpers

def forbidden_select(*args, **kwargs):
    raise OSError("select() does not support subprocess pipes on Windows")

select.select = forbidden_select

with tempfile.TemporaryDirectory() as tmp:
    server = pathlib.Path(tmp) / "fake_mcp.py"
    server.write_text(
        "import json, sys\n"
        "for line in sys.stdin:\n"
        "    req = json.loads(line)\n"
        "    if 'id' in req:\n"
        "        print(json.dumps({'jsonrpc': '2.0', 'id': req['id'], 'result': {'ok': True}}), flush=True)\n",
        encoding="utf-8",
    )
    with helpers.McpClient([sys.executable, "-u", str(server)]) as client:
        response = client.request("ping")
        assert response["id"] == 1
        assert response["result"] == {"ok": True}
"#;
    let output = Command::new(python)
        .args(["-c", script])
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
        .output()
        .expect("run Python MCP pipe portability check");
    assert!(
        output.status.success(),
        "Python MCP client failed without select():\n{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn e2e_uses_current_python_interpreter() {
    let Some(python) = python() else {
        if cfg!(windows) {
            eprintln!("skipping Python E2E helper check: Python is not installed");
            return;
        }
        panic!("Python 3 is required for the E2E helper portability test");
    };

    let script = r#"
import pathlib
import sys

sys.path.insert(0, "tests/e2e")
import helpers

assert helpers.PYTHON == sys.executable
for path in pathlib.Path("tests/e2e").glob("test_tier*.py"):
    assert '["python3",' not in path.read_text(encoding="utf-8"), path
"#;
    let output = Command::new(python)
        .args(["-c", script])
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
        .output()
        .expect("run Python interpreter portability check");
    assert!(
        output.status.success(),
        "Python E2E interpreter check failed:\n{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn fake_blender_fixture_supports_success_and_failure() {
    let dir = std::env::temp_dir().join(format!("sculta-fake-blender-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create fake Blender temp dir");
    let executable = dir.join(if cfg!(windows) {
        "fake-blender.exe"
    } else {
        "fake-blender"
    });
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/fake_blender.rs");
    let compiled = Command::new("rustc")
        .args(["--edition=2021", "-O"])
        .arg(source)
        .arg("-o")
        .arg(&executable)
        .output()
        .expect("compile fake Blender fixture");
    assert!(
        compiled.status.success(),
        "rustc failed:\n{}",
        String::from_utf8_lossy(&compiled.stderr)
    );

    let output = dir.join("output with spaces.blend");
    let python = format!(
        "import bpy; bpy.ops.wm.save_as_mainfile(filepath={:?})",
        output.to_string_lossy()
    );
    let success = Command::new(&executable)
        .args(["--python-expr", &python])
        .env_remove("SCULTA_TEST_BLENDER_FAIL")
        .output()
        .expect("run fake Blender success path");
    assert!(
        success.status.success(),
        "{}",
        String::from_utf8_lossy(&success.stderr)
    );
    assert_eq!(std::fs::read_to_string(&output).unwrap(), "BLEND");

    let failed_output = dir.join("failed.blend");
    let failed_python = format!(
        "import bpy; bpy.ops.wm.save_as_mainfile(filepath={:?})",
        failed_output.to_string_lossy()
    );
    let failure = Command::new(&executable)
        .args(["--python-expr", &failed_python])
        .env("SCULTA_TEST_BLENDER_FAIL", "1")
        .output()
        .expect("run fake Blender failure path");
    assert!(!failure.status.success());
    assert!(String::from_utf8_lossy(&failure.stderr).contains("Simulated Blender Python exception"));
    assert!(!failed_output.exists());

    std::fs::remove_dir_all(dir).expect("remove fake Blender temp dir");
}

#[test]
fn e2e_artifact_bounds_accept_platform_variation() {
    let Some(python) = python() else {
        if cfg!(windows) {
            eprintln!("skipping Python E2E helper check: Python is not installed");
            return;
        }
        panic!("Python 3 is required for the E2E helper portability test");
    };

    let script = r#"
import sys

sys.path.insert(0, "tests/e2e")
import helpers

assert helpers.artifact_size_is_valid("sculta", 4_577_280)
assert helpers.artifact_size_is_valid("sculta-mcp", 4_616_192)
assert helpers.artifact_size_is_valid("wasm", 1_907_742)
assert not helpers.artifact_size_is_valid("sculta", 0)
assert not helpers.artifact_size_is_valid("sculta", 9 * 1024 * 1024)
assert not helpers.artifact_size_is_valid("wasm", 4 * 1024 * 1024)
"#;
    let output = Command::new(python)
        .args(["-c", script])
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
        .output()
        .expect("run Python artifact bounds check");
    assert!(
        output.status.success(),
        "Python artifact bounds check failed:\n{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
