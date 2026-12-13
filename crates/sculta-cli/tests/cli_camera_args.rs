use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

fn run_sculta(cwd: &std::path::Path, args: &[&str], stdin_data: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_sculta"))
        .current_dir(cwd)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn sculta binary");
    if let Err(e) = child
        .stdin
        .as_mut()
        .expect("test setup")
        .write_all(stdin_data.as_bytes())
    {
        assert_eq!(e.kind(), std::io::ErrorKind::BrokenPipe, "{e}");
    }
    child.wait_with_output().expect("wait for sculta binary")
}

fn test_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "sculta_cli_camera_args_{tag}_{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create test directory");
    dir
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn empty_camera_value_is_a_usage_error_and_writes_nothing() {
    let dir = test_dir("empty_camera");
    for value in ["", "   "] {
        let output = run_sculta(
            &dir,
            &["render", "--camera", value, "--out", "preview.png", "-"],
            "part = box(1,1,1)\n",
        );
        assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
        assert!(
            stderr(&output).contains("--camera requires a JSON file"),
            "{}",
            stderr(&output)
        );
        assert!(!dir.join("preview.png").exists());
    }
    std::fs::remove_dir_all(dir).expect("remove test directory");
}

#[test]
fn empty_render_and_draw_output_values_are_usage_errors() {
    let dir = test_dir("empty_output_values");
    for (args, expected) in [
        (
            &["eval", "--render", "", "-"][..],
            "--render requires PNG path",
        ),
        (
            &["eval", "--draw", "   ", "-"][..],
            "--draw requires SVG path",
        ),
        (&["render", "--out", "", "-"][..], "--out requires path"),
        (&["draw", "--out", "   ", "-"][..], "--out requires path"),
    ] {
        let output = run_sculta(&dir, args, "part = box(1,1,1)\n");
        assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
        assert!(stderr(&output).contains(expected), "{}", stderr(&output));
    }
    assert!(!dir.join("preview.png").exists());
    assert!(!dir.join("drawing.svg").exists());
    std::fs::remove_dir_all(dir).expect("remove test directory");
}

#[test]
fn missing_camera_file_remains_an_operational_error() {
    let dir = test_dir("missing_camera");
    let output = run_sculta(
        &dir,
        &[
            "render",
            "--camera",
            "missing.json",
            "--out",
            "preview.png",
            "-",
        ],
        "part = box(1,1,1)\n",
    );
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("read missing.json"),
        "{}",
        stderr(&output)
    );
    assert!(!dir.join("preview.png").exists());
    std::fs::remove_dir_all(dir).expect("remove test directory");
}

#[test]
fn valid_camera_file_still_renders() {
    let dir = test_dir("valid_camera");
    let camera = dir.join("camera.json");
    std::fs::write(
        &camera,
        r#"{"eye":[3,-4,3],"target":[0,0,0],"up":[0,0,1],"width":128,"height":128,"ortho_height":4,"fov_y_degrees":null}"#,
    )
    .expect("write camera fixture");
    let output = run_sculta(
        &dir,
        &[
            "render",
            "--camera",
            "camera.json",
            "--out",
            "preview.png",
            "-",
        ],
        "part = box(1,1,1)\n",
    );
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let png = std::fs::read(dir.join("preview.png")).expect("read preview");
    assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
    std::fs::remove_dir_all(dir).expect("remove test directory");
}
