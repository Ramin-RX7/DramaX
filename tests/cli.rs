use std::process::Command;

#[test]
fn help_reports_usage() {
    let output = Command::new(env!("CARGO_BIN_EXE_dramax"))
        .arg("--help")
        .output()
        .expect("run dramax");

    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("Usage: dramax"));
    assert!(output.stderr.is_empty());
}

#[test]
fn invalid_option_reports_usage_error() {
    let output = Command::new(env!("CARGO_BIN_EXE_dramax"))
        .arg("--unknown")
        .output()
        .expect("run dramax");

    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("dramax --help"));
    assert!(output.stdout.is_empty());
}
