use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

fn run_sculta(cwd: &Path, args: &[&str], stdin_data: &str) -> Output {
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
        "sculta_cli_output_safety_{tag}_{}",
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
fn duplicate_out_aliases_are_rejected_before_overwriting() {
    let dir = test_dir("duplicate_out");
    let out = dir.join("part.glb");
    std::fs::write(&out, b"previous export").expect("write fixture");

    let output = run_sculta(
        &dir,
        &["eval", "--out", "part.glb", "--out", "./part.glb", "-"],
        "part = box(1,1,1)\n",
    );

    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("duplicate output path"),
        "{}",
        stderr(&output)
    );
    assert_eq!(
        std::fs::read(&out).expect("read preserved fixture"),
        b"previous export"
    );
    std::fs::remove_dir_all(dir).expect("remove test directory");
}

#[test]
fn out_and_render_aliases_are_rejected_before_overwriting() {
    let dir = test_dir("out_render_alias");
    let out = dir.join("preview.png");
    std::fs::write(&out, b"previous preview").expect("write fixture");

    let output = run_sculta(
        &dir,
        &[
            "eval",
            "--out",
            "preview.png",
            "--render",
            "./preview.png",
            "-",
        ],
        "part = box(1,1,1)\n",
    );

    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("duplicate output path"),
        "{}",
        stderr(&output)
    );
    assert_eq!(
        std::fs::read(&out).expect("read preserved fixture"),
        b"previous preview"
    );
    std::fs::remove_dir_all(dir).expect("remove test directory");
}

#[test]
fn out_and_draw_aliases_are_rejected_before_overwriting() {
    let dir = test_dir("out_draw_alias");
    let out = dir.join("drawing.svg");
    std::fs::write(&out, b"previous drawing").expect("write fixture");

    let output = run_sculta(
        &dir,
        &[
            "eval",
            "--out",
            "drawing.svg",
            "--draw",
            "./drawing.svg",
            "-",
        ],
        "part = box(1,1,1)\n",
    );

    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("duplicate output path"),
        "{}",
        stderr(&output)
    );
    assert_eq!(
        std::fs::read(&out).expect("read preserved fixture"),
        b"previous drawing"
    );
    std::fs::remove_dir_all(dir).expect("remove test directory");
}

#[test]
fn repeated_singular_output_flags_are_rejected_before_writing() {
    let dir = test_dir("repeated_singular_outputs");
    let cases: &[(&[&str], &str, &str)] = &[
        (
            &[
                "eval",
                "--render",
                "first.png",
                "--render",
                "second.png",
                "-",
            ],
            "--render",
            "first.png",
        ),
        (
            &["eval", "--draw", "first.svg", "--draw", "second.svg", "-"],
            "--draw",
            "first.svg",
        ),
        (
            &["render", "--out", "first.png", "--out", "second.png", "-"],
            "--out",
            "first.png",
        ),
        (
            &["draw", "--out", "first.svg", "--out", "second.svg", "-"],
            "--out",
            "first.svg",
        ),
        (
            &[
                "render",
                "--out",
                "first.png",
                "--render",
                "second.png",
                "-",
            ],
            "--render",
            "first.png",
        ),
        (
            &["draw", "--out", "first.svg", "--draw", "second.svg", "-"],
            "--draw",
            "first.svg",
        ),
    ];

    for (index, (args, flag, first)) in cases.iter().enumerate() {
        let case_dir = dir.join(format!("case-{index}"));
        std::fs::create_dir(&case_dir).expect("create case directory");
        let output = run_sculta(&case_dir, args, "part = box(1,1,1)\n");
        assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
        assert!(
            stderr(&output).contains(&format!("{flag} may only be specified once")),
            "{}",
            stderr(&output)
        );
        assert!(!case_dir.join(first).exists(), "silently dropped {first}");
        assert!(!case_dir.join("second.png").exists());
        assert!(!case_dir.join("second.svg").exists());
    }
    std::fs::remove_dir_all(dir).expect("remove test directory");
}

#[test]
fn render_view_aliases_remain_accepted() {
    let dir = test_dir("view_aliases");
    for (canonical, alias) in [
        ("quad", "ALL"),
        ("front", "f"),
        ("back", "b"),
        ("right", "r"),
        ("left", "l"),
        ("top", "t"),
        ("iso", "HERO"),
    ] {
        let canonical_path = dir.join(format!("{canonical}.png"));
        let alias_path = dir.join(format!("{canonical}-alias.png"));
        for (view, path) in [(canonical, &canonical_path), (alias, &alias_path)] {
            let output = run_sculta(
                &dir,
                &[
                    "eval",
                    "--render",
                    path.to_str().expect("PNG path"),
                    "--view",
                    view,
                    "--size",
                    "128",
                    "-",
                ],
                "part = box(1,1,1)\n",
            );
            assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        }
        assert_eq!(
            std::fs::read(&canonical_path).expect("read canonical preview"),
            std::fs::read(&alias_path).expect("read aliased preview"),
            "{alias} should match {canonical}"
        );
    }
    std::fs::remove_dir_all(dir).expect("remove test directory");
}

#[test]
fn invalid_later_preview_view_preserves_earlier_output() {
    let dir = test_dir("invalid_later_view");
    let first = dir.join("first.glb");
    let later = dir.join("later.png");
    std::fs::write(&first, b"previous export").expect("write fixture");

    let output = run_sculta(
        &dir,
        &[
            "eval",
            "--out",
            "first.glb",
            "--out",
            "later.png",
            "--view",
            "sideways",
            "-",
        ],
        "part = box(1,1,1)\n",
    );

    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("invalid --view"),
        "{}",
        stderr(&output)
    );
    assert_eq!(
        std::fs::read(&first).expect("read preserved fixture"),
        b"previous export"
    );
    assert!(!later.exists());
    std::fs::remove_dir_all(dir).expect("remove test directory");
}

#[cfg(unix)]
#[test]
fn hard_link_output_aliases_are_rejected_before_overwriting() {
    let dir = test_dir("hard_link_alias");
    let out = dir.join("part.glb");
    let alias = dir.join("alias.glb");
    std::fs::write(&out, b"previous export").expect("write fixture");
    std::fs::hard_link(&out, &alias).expect("create hard link fixture");

    let output = run_sculta(
        &dir,
        &["eval", "--out", "part.glb", "--out", "alias.glb", "-"],
        "part = box(1,1,1)\n",
    );

    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("duplicate output path"),
        "{}",
        stderr(&output)
    );
    assert_eq!(
        std::fs::read(&out).expect("read preserved fixture"),
        b"previous export"
    );
    std::fs::remove_dir_all(dir).expect("remove test directory");
}

#[test]
fn output_matching_input_is_rejected_before_overwriting_script() {
    let dir = test_dir("input_collision");
    let script = dir.join("source.glb");
    let source = b"part = box(1,1,1)\n";
    std::fs::write(&script, source).expect("write fixture");

    let output = run_sculta(&dir, &["eval", "--out", "source.glb", "source.glb"], "");

    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("input path"),
        "{}",
        stderr(&output)
    );
    assert_eq!(
        std::fs::read(&script).expect("read preserved script"),
        source
    );
    std::fs::remove_dir_all(dir).expect("remove test directory");
}
