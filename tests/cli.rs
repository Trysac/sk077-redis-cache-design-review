//! End-to-end tests of the `cachereview` binary.

use std::process::{Command, Output};

fn fixture(name: &str) -> String {
    format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"))
}

fn cachereview(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cachereview"))
        .args(args)
        .output()
        .expect("binary runs")
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[test]
fn dirty_directory_exits_one_in_json() {
    let out = cachereview(&["scan", &fixture("dirty"), "--format", "json"]);
    assert_eq!(out.status.code(), Some(1));
    let body = text(&out.stdout);
    for rule in ["R01", "R02", "R03", "R04", "R05", "R06"] {
        assert!(body.contains(&format!("SK077-{rule}")), "missing {rule}");
    }
}

#[test]
fn dirty_directory_exits_one_in_markdown() {
    let out = cachereview(&["scan", &fixture("dirty"), "--format", "md"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out.stdout).contains("7 findings."));
}

#[test]
fn clean_directory_exits_zero() {
    let out = cachereview(&["scan", &fixture("clean")]);
    assert_eq!(out.status.code(), Some(0));
    assert!(text(&out.stdout).contains("\"findings\":[]"));
}

#[test]
fn usage_errors_exit_two() {
    assert_eq!(cachereview(&[]).status.code(), Some(2));
    assert_eq!(cachereview(&["scan"]).status.code(), Some(2));
    let out = cachereview(&["scan", &fixture("clean"), "--format", "xml"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(text(&out.stderr).contains("usage: cachereview"));
}

#[test]
fn two_runs_are_byte_identical() {
    let dirty = fixture("dirty");
    let first = cachereview(&["scan", &dirty, "--format", "md"]);
    let second = cachereview(&["scan", &dirty, "--format", "md"]);
    assert_eq!(first.stdout, second.stdout);
}
