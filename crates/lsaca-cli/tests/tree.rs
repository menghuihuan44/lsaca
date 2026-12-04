//! Integration tests for the package dependency tree command.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

fn binary() -> &'static str {
    env!("CARGO_BIN_EXE_lsaca")
}

fn cache_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/cli-test-cache")
}

fn lsaca() -> Command {
    let mut command = std::process::Command::new(binary());
    command.env("LSACA_CACHE_DIR", cache_dir());
    command
}

fn unique_dir(name: &str) -> PathBuf {
    static COUNTER: AtomicUsize = AtomicUsize::new(0);
    let id = COUNTER.fetch_add(1, Ordering::SeqCst);
    let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/cli-test-tmp");
    path.push(format!(
        "lsaca-cli-test-{}-{}-{}",
        std::process::id(),
        name,
        id
    ));
    fs::create_dir_all(&path).expect("could not create the test directory");
    path
}

fn create_package(dir: &Path, manifest: &str, files: &[(&str, &str)]) {
    fs::create_dir_all(dir).expect("could not create the package directory");
    fs::write(dir.join("lsaca.toml"), manifest).expect("could not write lsaca.toml");
    for (relative, contents) in files {
        let path = dir.join(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("could not create a source directory");
        }
        fs::write(&path, contents).expect("could not write a package source file");
    }
}

#[test]
fn tree_prints_shared_dependencies_once() {
    let dir = unique_dir("tree-shared");
    let app = dir.join("app");
    create_package(
        &app,
        r#"[package]
name = "app"
version = "0.1.0"

[dependencies]
util = { path = "../util" }
extra = { path = "../extra" }
"#,
        &[("src/main.ls", "fn main() {}\n")],
    );
    create_package(
        &dir.join("util"),
        r#"[package]
name = "util"
version = "0.1.0"

[dependencies]
core = { path = "../core" }
"#,
        &[("src/lib.ls", "")],
    );
    create_package(
        &dir.join("extra"),
        r#"[package]
name = "extra"
version = "0.1.0"

[dependencies]
core = { path = "../core" }
"#,
        &[("src/lib.ls", "")],
    );
    create_package(
        &dir.join("core"),
        r#"[package]
name = "core"
version = "0.1.0"
"#,
        &[("src/lib.ls", "")],
    );

    let output = lsaca()
        .arg("tree")
        .current_dir(&app)
        .output()
        .expect("could not run lsaca");
    assert_eq!(
        output.status.code(),
        Some(0),
        "lsaca tree failed: {:?}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        output.stderr.is_empty(),
        "lsaca tree wrote to stderr: {:?}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    let expected = r#"app v0.1.0 (.)
+-- util v0.1.0 (../util)
|   \-- core v0.1.0 (../core)
\-- extra v0.1.0 (../extra)
    \-- core v0.1.0 (../core) (*)
"#;
    assert_eq!(stdout, expected);
}

#[test]
fn tree_depth_limits_expansion() {
    let dir = unique_dir("tree-depth");
    let app = dir.join("app");
    create_package(
        &app,
        r#"[package]
name = "app"
version = "0.1.0"

[dependencies]
dep = { path = "../dep" }
"#,
        &[("src/main.ls", "fn main() {}\n")],
    );
    create_package(
        &dir.join("dep"),
        r#"[package]
name = "dep"
version = "0.1.0"

[dependencies]
leaf = { path = "../leaf" }
"#,
        &[("src/lib.ls", "")],
    );
    create_package(
        &dir.join("leaf"),
        r#"[package]
name = "leaf"
version = "0.1.0"
"#,
        &[("src/lib.ls", "")],
    );

    let output = lsaca()
        .args(["tree", "--depth", "0"])
        .current_dir(&app)
        .output()
        .expect("could not run lsaca");
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "app v0.1.0 (.)\n");

    let output = lsaca()
        .args(["tree", "--depth", "1"])
        .current_dir(&app)
        .output()
        .expect("could not run lsaca");
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "app v0.1.0 (.)\n\\-- dep v0.1.0 (../dep)\n"
    );

    let output = lsaca()
        .args(["tree", "--depth=2"])
        .current_dir(&app)
        .output()
        .expect("could not run lsaca");
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "app v0.1.0 (.)\n\\-- dep v0.1.0 (../dep)\n    \\-- leaf v0.1.0 (../leaf)\n"
    );
}

#[test]
fn tree_rejects_invalid_depth() {
    let dir = unique_dir("tree-depth-errors");
    let app = dir.join("app");
    create_package(
        &app,
        r#"[package]
name = "app"
version = "0.1.0"
"#,
        &[("src/main.ls", "fn main() {}\n")],
    );

    for args in [
        vec!["tree", "--depth"],
        vec!["tree", "--depth", "x"],
        vec!["tree", "--depth", "-1"],
        vec!["tree", "--depth", "1", "--depth", "2"],
    ] {
        let output = lsaca()
            .args(&args)
            .current_dir(&app)
            .output()
            .expect("could not run lsaca");
        assert_eq!(output.status.code(), Some(2), "args: {:?}", args);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.contains("--depth"),
            "depth error is missing the option name: {:?}",
            stderr
        );
    }
}

#[test]
fn tree_reports_usage_and_resolution_errors() {
    let dir = unique_dir("tree-errors");
    let app = dir.join("app");
    create_package(
        &app,
        r#"[package]
name = "broken"
version = "0.1.0"

[dependencies]
missing = { path = "../missing" }
"#,
        &[("src/main.ls", "fn main() {}\n")],
    );

    let output = lsaca()
        .arg("tree")
        .current_dir(&app)
        .output()
        .expect("could not run lsaca");
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    for expected in [
        "error[E0001]",
        "dependency ",
        "missing",
        "could not resolve the package graph",
    ] {
        assert!(
            stderr.contains(expected),
            "tree error output is missing {:?}: {:?}",
            expected,
            stderr
        );
    }

    let output = lsaca()
        .args(["tree", "extra"])
        .current_dir(&app)
        .output()
        .expect("could not run lsaca");
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("'lsaca tree' takes only '--depth <N>'"),
        "unexpected argument error: {:?}",
        stderr
    );

    let empty = dir.join("empty");
    fs::create_dir_all(&empty).expect("could not create the empty directory");
    let output = lsaca()
        .arg("tree")
        .current_dir(&empty)
        .output()
        .expect("could not run lsaca");
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("needs a package"),
        "unexpected missing package error: {:?}",
        stderr
    );
}

#[test]
fn tree_help_is_focused() {
    let output = lsaca()
        .args(["tree", "--help"])
        .output()
        .expect("could not run lsaca");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    for expected in [
        "lsaca tree - print the package dependency tree",
        "USAGE:",
        "lsaca tree",
        "path dependencies",
        "EXIT CODES:",
    ] {
        assert!(
            stdout.contains(expected),
            "tree help is missing {:?}: {:?}",
            expected,
            stdout
        );
    }
}
