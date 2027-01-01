use std::fs;
use std::path::Path;
use std::process::Command;

fn tmpf() -> Command {
    Command::new(env!("CARGO_BIN_EXE_tmpf"))
}

#[test]
fn keep_prints_and_preserves_path() {
    let output = tmpf()
        .arg("--keep")
        .arg("--suffix")
        .arg(".csv")
        .output()
        .expect("run tmpf");
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("utf8 path");
    let path = stdout.trim();
    assert!(path.ends_with(".csv"));
    assert!(Path::new(path).exists());
    fs::remove_file(path).expect("remove kept file");
}

#[test]
fn command_reads_content() {
    let output = tmpf()
        .arg("--content")
        .arg("id,amount\n1,42\n")
        .arg("--command")
        .arg("cat")
        .output()
        .expect("run tmpf");
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("utf8 output");
    assert_eq!(stdout, "id,amount\n1,42\n");
}

#[test]
fn keep_with_command_reports_path() {
    let output = tmpf()
        .arg("--keep")
        .arg("--content")
        .arg("x")
        .arg("--command")
        .arg("cat")
        .output()
        .expect("run tmpf");
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("utf8 output");
    assert_eq!(stdout, "x");
    let stderr = String::from_utf8(output.stderr).expect("utf8 path");
    let path = stderr.trim().strip_prefix("kept: ").expect("kept path");
    assert!(Path::new(path).exists());
    fs::remove_file(path).expect("remove kept file");
}
