//! The built command, called as cargo and as a shell call it.

use std::process::Command;

/// The exit code and the last line of standard output.
fn gate(args: &[&str]) -> (Option<i32>, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_cargo-gate"))
        .args(args)
        .output()
        .expect("the binary runs");
    let text = String::from_utf8(output.stdout).expect("the output is UTF-8");
    (output.status.code(), text.lines().last().unwrap_or_default().to_owned())
}

#[test]
fn help_succeeds() {
    assert_eq!(gate(&["gate", "--help"]).0, Some(0));
}

#[test]
fn a_command_that_checks_nothing_yet_never_passes() {
    for args in [&["init"][..], &["run"], &["status"], &["selftest"], &["hook", "stop"]] {
        let (code, last) = gate(args);
        assert_eq!(code, Some(2), "{args:?}");
        assert!(last.starts_with("GATE ERROR"), "{args:?}: {last}");
    }
}

#[test]
fn a_misspelt_stage_is_an_error_not_the_default() {
    let (code, last) = gate(&["status", "--stage", "pusj"]);
    assert_eq!(code, Some(2));
    assert!(last.contains("pusj"), "{last}");
}
