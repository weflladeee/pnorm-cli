use std::process::Command;

fn run(args: &[&str]) -> (i32, String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_pnorm"))
        .args(args)
        .output()
        .expect("run pnorm");
    (
        output.status.code().unwrap_or(-1),
        String::from_utf8(output.stdout).expect("stdout utf8"),
        String::from_utf8(output.stderr).expect("stderr utf8"),
    )
}

#[test]
fn normalizes_relative_path() {
    let (code, stdout, stderr) = run(&["./a/../b//c"]);
    assert_eq!(code, 0);
    assert_eq!(stdout.trim(), "b/c");
    assert!(stderr.is_empty());
}

#[test]
fn reduces_to_current_directory() {
    let (code, stdout, stderr) = run(&["a/.."]);
    assert_eq!(code, 0);
    assert_eq!(stdout.trim(), ".");
    assert!(stderr.is_empty());
}

#[test]
fn rejects_relative_traversal() {
    let (code, stdout, stderr) = run(&["a/../../b"]);
    assert_eq!(code, 1);
    assert!(stdout.is_empty());
    assert!(stderr.contains("escapes"));
}

#[test]
fn rejects_empty_argument() {
    let (code, stdout, stderr) = run(&[""]);
    assert_eq!(code, 1);
    assert!(stdout.is_empty());
    assert!(stderr.contains("empty"));
}

#[test]
fn reports_usage_without_argument() {
    let (code, stdout, stderr) = run(&[]);
    assert_eq!(code, 2);
    assert!(stdout.is_empty());
    assert!(stderr.contains("usage"));
}

#[test]
fn reports_extra_arguments() {
    let (code, stdout, stderr) = run(&["a", "b"]);
    assert_eq!(code, 2);
    assert!(stdout.is_empty());
    assert!(stderr.contains("usage"));
}

#[test]
fn collapses_repeated_separators() {
    let (code, stdout, stderr) = run(&["a//b///c/"]);
    assert_eq!(code, 0);
    assert_eq!(stdout.trim(), "a/b/c");
    assert!(stderr.is_empty());
}

#[test]
fn keeps_single_component() {
    let (code, stdout, stderr) = run(&["build"]);
    assert_eq!(code, 0);
    assert_eq!(stdout.trim(), "build");
    assert!(stderr.is_empty());
}

#[test]
fn handles_only_dot_segments() {
    let (code, stdout, stderr) = run(&["./."]);
    assert_eq!(code, 0);
    assert_eq!(stdout.trim(), ".");
    assert!(stderr.is_empty());
}
