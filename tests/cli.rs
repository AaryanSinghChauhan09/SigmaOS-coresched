// SPDX-License-Identifier: GPL-3.0-or-later
//! CLI integration tests for sigmaos-coresched.

use std::process::Command;

fn cs(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_sigmaos-coresched"))
        .args(args)
        .output()
        .unwrap()
}

fn stderr(o: &std::process::Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}
fn stdout(o: &std::process::Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

#[test]
fn version_string() {
    let o = cs(&["--version"]);
    assert!(o.status.success());
    assert_eq!(stdout(&o), "coresched from util-linux 2.41.3\n");
}

#[test]
fn help_exits_zero() {
    let o = cs(&["--help"]);
    assert!(o.status.success());
    assert!(stdout(&o).contains("Manage core scheduling cookies"));
    assert!(stdout(&o).contains("coresched(1)"));
}

#[test]
fn get_self_prints_cookie() {
    let o = cs(&["get"]);
    // cookie line format: "cookie of pid N is 0xH"
    let out = stdout(&o);
    if o.status.success() {
        assert!(out.contains("cookie of pid "));
        assert!(out.contains(" is 0x"));
    } else {
        assert!(stderr(&o).contains("Core scheduling is not supported"));
    }
}

#[test]
fn get_source_self() {
    let pid = std::process::id().to_string();
    let o = cs(&["--source", &pid, "get"]);
    assert!(o.status.success() || stderr(&o).contains("not supported"));
}

#[test]
fn bad_pid_syntax() {
    let o = cs(&["-s", "abc", "get"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(stderr(&o).contains("Failed to parse PID for -s/--source: 'abc'"));
}

#[test]
fn bad_pid_range() {
    let o = cs(&["-s", "4294967297", "get"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(stderr(&o).contains("Numerical result out of range"));
}

#[test]
fn bad_scope_type() {
    let o = cs(&["-t", "bogus", "get"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(stderr(&o).contains("Must be one of pid/tgid/pgid"));
    assert!(stderr(&o).contains("Try '"));
}

#[test]
fn unknown_function() {
    let o = cs(&["frobnicate"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(stderr(&o).contains("Unknown function"));
}

#[test]
fn get_rejects_dest() {
    let o = cs(&["--dest", "1", "get"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(stderr(&o).contains("get does not accept the --dest option"));
}

#[test]
fn new_rejects_source() {
    let o = cs(&["new", "--source", "1"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(stderr(&o).contains("new does not accept the --source option"));
}

#[test]
fn new_requires_dest_or_cmd() {
    let o = cs(&["new"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(stderr(&o).contains("new requires either a -d/--dest or a command"));
}

#[test]
fn copy_requires_dest_or_cmd() {
    let o = cs(&["copy"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(stderr(&o).contains("copy requires either a -d/--dest or a command"));
}

#[test]
fn new_dest_nonexistent_pid() {
    let o = cs(&["new", "--dest", "99999999"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(stderr(&o).contains("Failed to create cookie for PID 99999999"));
}

#[test]
fn new_exec_runs_program() {
    let o = cs(&["new", "--", "/bin/echo", "coresched-test"]);
    assert!(o.status.success());
    assert_eq!(stdout(&o).trim(), "coresched-test");
}

#[test]
fn new_exec_missing_rc127() {
    let o = cs(&["new", "--", "/nonexistent_xyz_abc"]);
    assert_eq!(o.status.code(), Some(127));
    assert!(stderr(&o).contains("failed to execute"));
}

#[test]
fn get_with_extra_operand() {
    let o = cs(&["get", "foo"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(stderr(&o).contains("bad usage of the get function"));
}

#[test]
fn invalid_option_tryhelp() {
    let o = cs(&["-z", "get"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(stderr(&o).contains("invalid option"));
    assert!(stderr(&o).contains("Try '"));
}
