//! Integration tests for the lsaca command line tool.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

fn binary() -> &'static str {
    env!("CARGO_BIN_EXE_lsaca")
}

/// Directory used for the build cache of the CLI tests.
///
/// It lives inside the workspace target directory rather than the system
/// temporary directory so that the spawned compiler and CMake processes can
/// write to it in sandboxed build environments.
fn cache_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/cli-test-cache")
}

/// A `lsaca` invocation whose build cache is the test cache directory.
fn lsaca() -> Command {
    let mut command = std::process::Command::new(binary());
    command.env("LSACA_CACHE_DIR", cache_dir());
    command
}

/// A `lsaca` invocation with a private cache directory, so the test always
/// exercises a cold build.
fn lsaca_with_cache(cache: &Path) -> Command {
    let mut command = std::process::Command::new(binary());
    command.env("LSACA_CACHE_DIR", cache);
    command
}

/// Executable file name for a program built on the current platform.
fn executable_name(program_name: &str) -> String {
    if cfg!(windows) {
        format!("{}.exe", program_name)
    } else {
        program_name.to_string()
    }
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

fn write_program(dir: &Path, name: &str, source: &str) -> PathBuf {
    let path = dir.join(name);
    fs::write(&path, source).expect("could not write the test program");
    path
}

#[test]
fn doc_prints_the_documentation_url() {
    let output = lsaca()
        .args(["doc", "--print"])
        .output()
        .expect("could not run lsaca");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(stdout, "https://menghuihuan44.github.io/lsaca/\n");
    assert!(
        output.stderr.is_empty(),
        "doc --print wrote to stderr: {:?}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn doc_help_is_focused() {
    let output = lsaca()
        .args(["doc", "--help"])
        .output()
        .expect("could not run lsaca");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    for expected in [
        "lsaca doc - open the language documentation",
        "lsaca doc [--print]",
        "--print",
        "EXIT CODES:",
    ] {
        assert!(
            stdout.contains(expected),
            "doc help is missing {:?}: {:?}",
            expected,
            stdout
        );
    }
}

#[test]
fn doc_rejects_unknown_arguments() {
    for argument in ["--browse", "somewhere"] {
        let output = lsaca()
            .args(["doc", argument])
            .output()
            .expect("could not run lsaca");
        assert_eq!(
            output.status.code(),
            Some(2),
            "lsaca doc {} was accepted",
            argument
        );
    }
}

#[test]
fn version_is_printed() {
    let output = lsaca()
        .arg("version")
        .output()
        .expect("could not run lsaca");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "version exited with {:?}",
        output.status.code()
    );
    let expected = format!("lsaca {}", env!("CARGO_PKG_VERSION"));
    assert!(
        stdout.contains(&expected),
        "unexpected version output: {:?}",
        stdout
    );
}

#[test]
fn version_and_help_take_no_arguments() {
    for (command, extra) in [("version", "--cmake"), ("help", "--cmake")] {
        let output = lsaca()
            .arg(command)
            .arg(extra)
            .output()
            .expect("could not run lsaca");
        assert_eq!(
            output.status.code(),
            Some(2),
            "lsaca {} {} was accepted",
            command,
            extra
        );
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.contains("unexpected argument '--cmake'"),
            "unexpected diagnostic for lsaca {} {}: {:?}",
            command,
            extra,
            stderr
        );
    }
}

#[test]
fn help_is_printed_without_a_file() {
    let output = lsaca().arg("help").output().expect("could not run lsaca");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success());
    for expected in [
        "USAGE:",
        "run [FILE.ls]",
        "check [FILE.ls]",
        "test [OPTIONS]",
        "new [--lib] <DIR>",
        "init [--lib] [DIR]",
        "add <NAME> --path <DIR>",
        "remove <NAME>",
        "tree",
        "clean",
        "doc",
        "COMMANDS:",
        "EXIT CODES:",
    ] {
        assert!(
            stdout.contains(expected),
            "help output is missing {:?}: {:?}",
            expected,
            stdout
        );
    }
}

#[test]
fn no_arguments_is_a_usage_error() {
    let output = lsaca().output().expect("could not run lsaca");
    assert_eq!(output.status.code(), Some(2));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("USAGE"),
        "expected usage text, got {:?}",
        stdout
    );
}

#[test]
fn unknown_command_is_a_usage_error() {
    let output = lsaca()
        .arg("frobnicate")
        .output()
        .expect("could not run lsaca");
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("unknown command"),
        "expected unknown command error, got {:?}",
        stderr
    );
}

#[test]
fn missing_file_is_an_error() {
    let dir = unique_dir("missing");
    let path = dir.join("does_not_exist.ls");
    let output = lsaca()
        .arg("check")
        .arg(&path)
        .output()
        .expect("could not run lsaca");
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("cannot read"),
        "expected a read error, got {:?}",
        stderr
    );
}

#[test]
fn check_accepts_a_valid_program() {
    let dir = unique_dir("valid");
    let path = write_program(
        &dir,
        "ok.ls",
        "fn main() {\n    let value = 1 + 2;\n    println!(\"{}\", value);\n}\n",
    );
    let output = lsaca()
        .arg("check")
        .arg(&path)
        .output()
        .expect("could not run lsaca");
    let stderr = String::from_utf8_lossy(&output.stderr);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(
        output.status.code(),
        Some(0),
        "check failed: {:?} {:?}",
        stdout,
        stderr
    );
}

#[test]
fn check_reports_type_errors() {
    let dir = unique_dir("invalid");
    let path = write_program(
        &dir,
        "bad.ls",
        "fn main() {\n    let wrong: bool = 42;\n}\n",
    );
    let output = lsaca()
        .arg("check")
        .arg(&path)
        .output()
        .expect("could not run lsaca");
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("error"),
        "expected a type error, got {:?}",
        stderr
    );
    assert!(
        stderr.contains("bad.ls"),
        "the diagnostic should mention the file: {:?}",
        stderr
    );
}

#[test]
fn check_all_targets_checks_package_and_tests() {
    let dir = unique_dir("check-all-targets");
    let package = dir.join("all_targets");
    create_package(
        &package,
        "[package]\nname = \"all_targets\"\nversion = \"0.1.0\"\n",
        &[
            ("src/main.ls", "fn main() {\n    println!(\"root\");\n}\n"),
            ("tests/ok.ls", "fn main() {\n    println!(\"test\");\n}\n"),
        ],
    );
    let output = lsaca()
        .args(["check", "--all-targets"])
        .current_dir(&package)
        .output()
        .expect("could not run lsaca");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        output.status.code(),
        Some(0),
        "check --all-targets failed: {:?}",
        stderr
    );
    for expected in [
        "lsaca: package 'all_targets': ok",
        "lsaca: test 'tests/ok.ls': ok",
        "lsaca: checked 2 targets: ok",
    ] {
        assert!(
            stderr.contains(expected),
            "missing {:?} in {:?}",
            expected,
            stderr
        );
    }
    assert!(
        output.stdout.is_empty(),
        "check --all-targets wrote to stdout: {:?}",
        String::from_utf8_lossy(&output.stdout)
    );
}

#[test]
fn check_all_targets_reports_every_failing_target() {
    let dir = unique_dir("check-all-failing");
    let package = dir.join("broken_package");
    create_package(
        &package,
        "[package]\nname = \"broken_package\"\nversion = \"0.1.0\"\n",
        &[
            ("src/main.ls", "fn main() {\n    println!(\"root\");\n}\n"),
            (
                "tests/bad.ls",
                "fn main() {\n    let wrong: bool = 42;\n}\n",
            ),
            ("tests/ok.ls", "fn main() {\n    println!(\"test\");\n}\n"),
        ],
    );
    let output = lsaca()
        .args(["check", "--all-targets"])
        .current_dir(&package)
        .output()
        .expect("could not run lsaca");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        output.status.code(),
        Some(1),
        "check --all-targets should fail: {:?}",
        stderr
    );
    for expected in [
        "lsaca: package 'broken_package': ok",
        "error[E0308]",
        "lsaca: test 'tests/bad.ls': FAILED",
        "lsaca: test 'tests/ok.ls': ok",
        "lsaca: checked 3 targets: 1 failed",
    ] {
        assert!(
            stderr.contains(expected),
            "missing {:?} in {:?}",
            expected,
            stderr
        );
    }
}

#[test]
fn check_all_targets_without_tests_checks_the_root_only() {
    let dir = unique_dir("check-all-no-tests");
    let package = dir.join("no_tests");
    create_package(
        &package,
        "[package]\nname = \"no_tests\"\nversion = \"0.1.0\"\n",
        &[("src/main.ls", "fn main() {\n    println!(\"root\");\n}\n")],
    );
    let output = lsaca()
        .args(["check", "--all-targets"])
        .current_dir(&package)
        .output()
        .expect("could not run lsaca");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        output.status.code(),
        Some(0),
        "check --all-targets failed: {:?}",
        stderr
    );
    assert!(
        stderr.contains("lsaca: checked 1 target: ok"),
        "unexpected summary: {:?}",
        stderr
    );
}

#[test]
fn check_all_targets_rejects_a_source_file() {
    let dir = unique_dir("check-all-file");
    let path = write_program(
        &dir,
        "single.ls",
        "fn main() {\n    println!(\"hello\");\n}\n",
    );
    let output = lsaca()
        .args(["check", "--all-targets"])
        .arg(&path)
        .output()
        .expect("could not run lsaca");
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("do not pass a source file"),
        "unexpected usage error: {:?}",
        stderr
    );
}

#[test]
fn all_targets_is_rejected_by_other_commands() {
    for command in ["run", "emit-c", "test"] {
        let output = lsaca()
            .args([command, "--all-targets"])
            .output()
            .expect("could not run lsaca");
        assert_eq!(
            output.status.code(),
            Some(2),
            "'{} --all-targets' was accepted",
            command
        );
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.contains(&format!(
                "unknown option '--all-targets' for 'lsaca {}'",
                command
            )),
            "unexpected usage error for {}: {:?}",
            command,
            stderr
        );
    }
}

#[test]
fn build_all_targets_builds_package_and_tests() {
    let dir = unique_dir("build-all-targets");
    let package = dir.join("build_all");
    create_package(
        &package,
        "[package]\nname = \"build_all\"\nversion = \"0.1.0\"\n",
        &[
            ("src/main.ls", "fn main() {\n    println!(\"root\");\n}\n"),
            ("tests/ok.ls", "fn main() {\n    assert_eq!(2 + 2, 4);\n}\n"),
        ],
    );
    let out = dir.join("out");
    let output = lsaca()
        .args(["build", "--all-targets", "-o"])
        .arg(&out)
        .current_dir(&package)
        .output()
        .expect("could not run lsaca");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        output.status.code(),
        Some(0),
        "build --all-targets failed: {:?}",
        stderr
    );
    for expected in [
        "lsaca: built ",
        "lsaca: test 'tests/ok.ls': ok",
        "lsaca: built 2 targets: ok",
    ] {
        assert!(
            stderr.contains(expected),
            "missing {:?} in {:?}",
            expected,
            stderr
        );
    }
    assert!(
        output.stdout.is_empty(),
        "build --all-targets wrote to stdout: {:?}",
        String::from_utf8_lossy(&output.stdout)
    );
    assert!(
        out.join(executable_name("build_all")).is_file(),
        "the package executable was not copied to the output directory"
    );
}

#[test]
fn build_all_targets_reports_every_failing_target() {
    let dir = unique_dir("build-all-failing");
    let package = dir.join("broken_build");
    create_package(
        &package,
        "[package]\nname = \"broken_build\"\nversion = \"0.1.0\"\n",
        &[
            ("src/main.ls", "fn main() {\n    println!(\"root\");\n}\n"),
            (
                "tests/bad.ls",
                "fn main() {\n    let wrong: bool = 42;\n}\n",
            ),
            ("tests/ok.ls", "fn main() {\n    println!(\"test\");\n}\n"),
        ],
    );
    let output = lsaca()
        .args(["build", "--all-targets"])
        .current_dir(&package)
        .output()
        .expect("could not run lsaca");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        output.status.code(),
        Some(1),
        "build --all-targets should fail: {:?}",
        stderr
    );
    for expected in [
        "error[E0308]",
        "lsaca: test 'tests/bad.ls': FAILED",
        "lsaca: test 'tests/ok.ls': ok",
        "lsaca: built 3 targets: 1 failed",
    ] {
        assert!(
            stderr.contains(expected),
            "missing {:?} in {:?}",
            expected,
            stderr
        );
    }
}

#[test]
fn build_all_targets_rejects_a_source_file() {
    let dir = unique_dir("build-all-file");
    let path = write_program(
        &dir,
        "single.ls",
        "fn main() {\n    println!(\"hello\");\n}\n",
    );
    let output = lsaca()
        .args(["build", "--all-targets"])
        .arg(&path)
        .output()
        .expect("could not run lsaca");
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("do not pass a source file"),
        "unexpected usage error: {:?}",
        stderr
    );
}

#[test]
fn build_all_targets_needs_a_binary_package() {
    let dir = unique_dir("build-all-library");
    let package = dir.join("library_build");
    create_package(
        &package,
        "[package]\nname = \"library_build\"\nversion = \"0.1.0\"\n",
        &[
            ("src/lib.ls", "pub fn one() -> i64 {\n    1\n}\n"),
            ("tests/ok.ls", "fn main() {\n    assert_eq!(1, 1);\n}\n"),
        ],
    );
    let output = lsaca()
        .args(["build", "--all-targets"])
        .current_dir(&package)
        .output()
        .expect("could not run lsaca");
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("is a library package"),
        "expected a library-package error, got {:?}",
        stderr
    );
    assert!(
        stderr.contains("'lsaca check' and 'lsaca test' work on a library"),
        "the error should point at the commands that support libraries: {:?}",
        stderr
    );
}

#[test]
fn emit_c_writes_a_cmake_project() {
    let dir = unique_dir("emit");
    let path = write_program(
        &dir,
        "hello.ls",
        "fn main() {\n    println!(\"hello\");\n}\n",
    );
    let out_dir = dir.join("generated");
    let output = lsaca()
        .arg("emit-c")
        .arg(&path)
        .arg("-o")
        .arg(&out_dir)
        .output()
        .expect("could not run lsaca");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(0), "emit-c failed: {:?}", stderr);
    for name in ["main.c", "CMakeLists.txt"] {
        let generated = out_dir.join(name);
        assert!(generated.is_file(), "emit-c did not write {}", name);
    }
    for (name, _) in lsaca::runtime::sources() {
        let generated = out_dir.join(name);
        assert!(generated.is_file(), "emit-c did not write {}", name);
    }
    let cmake = fs::read_to_string(out_dir.join("CMakeLists.txt"))
        .expect("could not read the generated CMakeLists.txt");
    assert!(cmake.contains("main.c"), "CMakeLists.txt must list main.c");
    for (name, _) in lsaca::runtime::sources() {
        if name.ends_with(".c") {
            assert!(
                cmake.contains(name),
                "CMakeLists.txt does not list the runtime file {}",
                name
            );
        }
    }
}

#[test]
fn check_prints_warnings_for_successful_programs() {
    let dir = unique_dir("warn");
    let path = write_program(
        &dir,
        "warn.ls",
        "fn main() {\n    let value = 3;\n    match value {\n        0 => println!(\"zero\"),\n        _ => println!(\"other\"),\n        1 => println!(\"one\"),\n    }\n}\n",
    );
    let output = lsaca()
        .arg("check")
        .arg(&path)
        .output()
        .expect("could not run lsaca");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(0), "check failed: {:?}", stderr);
    assert!(
        stderr.contains("warning"),
        "expected a warning, got {:?}",
        stderr
    );
    assert!(
        stderr.contains("unreachable"),
        "expected an unreachable-pattern warning, got {:?}",
        stderr
    );
    assert!(
        stderr.contains("ok"),
        "a checked file should still report ok: {:?}",
        stderr
    );
}

#[test]
fn run_builds_and_executes_a_program() {
    let dir = unique_dir("run");
    let path = write_program(
        &dir,
        "hello.ls",
        "fn main() {\n    println!(\"hello from run\");\n}\n",
    );
    let output = lsaca()
        .arg("run")
        .arg(&path)
        .output()
        .expect("could not run lsaca");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(0), "run failed: {:?}", stderr);
    assert_eq!(stdout, "hello from run\n");
}

#[test]
fn run_propagates_panic_exit_codes() {
    let dir = unique_dir("panic");
    let path = write_program(
        &dir,
        "boom.ls",
        "fn main() {\n    let zero = 0;\n    println!(\"{}\", 1 / zero);\n}\n",
    );
    let output = lsaca()
        .arg("run")
        .arg(&path)
        .output()
        .expect("could not run lsaca");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        output.status.code(),
        Some(101),
        "expected panic exit code, got {:?} ({:?})",
        output.status.code(),
        stderr
    );
    assert!(
        stderr.contains("panicked"),
        "expected a panic message, got {:?}",
        stderr
    );
    assert!(
        stderr.contains("divide by zero"),
        "expected a division-by-zero message, got {:?}",
        stderr
    );
}

#[test]
fn build_copies_the_executable_to_the_output_directory() {
    let dir = unique_dir("build");
    let path = write_program(
        &dir,
        "built.ls",
        "fn main() {\n    println!(\"built ok\");\n}\n",
    );
    let out_dir = dir.join("out");
    let output = lsaca()
        .arg("build")
        .arg(&path)
        .arg("-o")
        .arg(&out_dir)
        .output()
        .expect("could not run lsaca");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(0), "build failed: {:?}", stderr);
    assert!(
        stderr.contains("built"),
        "expected a build confirmation, got {:?}",
        stderr
    );
    let executable = out_dir.join(if cfg!(windows) { "built.exe" } else { "built" });
    assert!(
        executable.is_file(),
        "the executable was not copied to {}",
        executable.display()
    );
    let executed = Command::new(&executable)
        .output()
        .expect("could not execute the built program");
    assert_eq!(String::from_utf8_lossy(&executed.stdout), "built ok\n");
}

#[test]
fn unusable_cache_directory_is_reported() {
    let dir = unique_dir("bad-cache");
    let blocker = dir.join("blocker");
    fs::write(&blocker, b"this is a file, not a directory").expect("could not write the blocker");
    let path = write_program(
        &dir,
        "hello.ls",
        "fn main() {\n    println!(\"hello\");\n}\n",
    );
    let output = lsaca()
        .env("LSACA_CACHE_DIR", &blocker)
        .arg("build")
        .arg(&path)
        .arg("-o")
        .arg(dir.join("out"))
        .output()
        .expect("could not run lsaca");
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("LSACA_CACHE_DIR"),
        "expected a cache-directory error, got {:?}",
        stderr
    );
    assert!(
        stderr.contains("hello.ls"),
        "expected the source file to be named, got {:?}",
        stderr
    );
}

#[test]
fn default_build_uses_the_direct_compiler() {
    let dir = unique_dir("direct");
    let path = write_program(
        &dir,
        "direct_prog.ls",
        "fn main() {\n    println!(\"direct ok\");\n}\n",
    );
    let out_dir = dir.join("out");
    let output = lsaca_with_cache(&dir.join("cache"))
        .arg("build")
        .arg("-r")
        .arg("-v")
        .arg(&path)
        .arg("-o")
        .arg(&out_dir)
        .output()
        .expect("could not run lsaca");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(0), "build failed: {:?}", stderr);
    assert!(
        stderr.contains("direct compiler backend"),
        "the default build should use the direct C compiler backend: {:?}",
        stderr
    );
    assert!(
        !stderr.contains("cmake configure"),
        "the default build must not configure a CMake project: {:?}",
        stderr
    );
    let executable = out_dir.join(executable_name("direct_prog"));
    let executed = Command::new(&executable)
        .output()
        .expect("could not execute the built program");
    assert_eq!(String::from_utf8_lossy(&executed.stdout), "direct ok\n");
}

#[test]
fn cmake_flag_builds_through_the_generated_project() {
    // CMake spawns a build tool (Ninja) that cannot create child processes
    // under some confined developer sandboxes: the children hang instead of
    // failing. The generated project's CMake path is still covered by the
    // dedicated CI job, so such an environment opts out explicitly.
    if std::env::var_os("LSACA_SKIP_CMAKE_TESTS").is_some() {
        eprintln!("skipping the CMake backend test: LSACA_SKIP_CMAKE_TESTS is set");
        return;
    }
    let dir = unique_dir("cmake-backend");
    let path = write_program(
        &dir,
        "cmake_prog.ls",
        "fn main() {\n    println!(\"cmake ok\");\n}\n",
    );
    let out_dir = dir.join("out");
    let output = lsaca_with_cache(&dir.join("cache"))
        .arg("build")
        .arg("--cmake")
        .arg(&path)
        .arg("-o")
        .arg(&out_dir)
        .output()
        .expect("could not run lsaca");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        output.status.code(),
        Some(0),
        "the --cmake build failed: {:?}",
        stderr
    );
    let executable = out_dir.join(executable_name("cmake_prog"));
    let executed = Command::new(&executable)
        .output()
        .expect("could not execute the built program");
    assert_eq!(String::from_utf8_lossy(&executed.stdout), "cmake ok\n");
}

#[test]
fn invalid_compiler_is_reported() {
    let dir = unique_dir("bad-compiler");
    let path = write_program(
        &dir,
        "hello.ls",
        "fn main() {\n    println!(\"hello\");\n}\n",
    );
    let missing = dir.join("not-a-compiler.exe");
    let output = lsaca_with_cache(&dir.join("cache"))
        .env("LSACA_CC", &missing)
        .arg("build")
        .arg(&path)
        .arg("-o")
        .arg(dir.join("out"))
        .output()
        .expect("could not run lsaca");
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("LSACA_CC"),
        "expected a compiler configuration error, got {:?}",
        stderr
    );
    assert!(
        stderr.contains("not an executable file"),
        "expected an explanatory compiler error, got {:?}",
        stderr
    );
}

/// Create a package directory with a manifest and source files.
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
fn new_creates_a_runnable_binary_package() {
    let dir = unique_dir("new-package");
    let package = dir.join("hello_pkg");
    let output = lsaca()
        .arg("new")
        .arg(&package)
        .output()
        .expect("could not run lsaca");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        output.status.code(),
        Some(0),
        "lsaca new failed: {:?}",
        stderr
    );
    assert!(
        stderr.contains("created binary package"),
        "expected a creation message, got {:?}",
        stderr
    );
    assert!(package.join("lsaca.toml").is_file());
    assert!(package.join("src/main.ls").is_file());
    let run = lsaca()
        .arg("run")
        .current_dir(&package)
        .output()
        .expect("could not run lsaca");
    let stdout = String::from_utf8_lossy(&run.stdout);
    let stderr = String::from_utf8_lossy(&run.stderr);
    assert_eq!(
        run.status.code(),
        Some(0),
        "package run failed: {:?}",
        stderr
    );
    assert_eq!(stdout, "Hello, world!\n");
    // Creating a package in a non-empty directory must fail cleanly.
    let again = lsaca()
        .arg("new")
        .arg(&package)
        .output()
        .expect("could not run lsaca");
    assert_eq!(again.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&again.stderr);
    assert!(
        stderr.contains("not empty"),
        "unexpected error: {:?}",
        stderr
    );
}

#[test]
fn new_lib_creates_a_checked_library_package() {
    let dir = unique_dir("new-lib-package");
    let package = dir.join("hello_lib");
    let output = lsaca()
        .arg("new")
        .arg("--lib")
        .arg(&package)
        .output()
        .expect("could not run lsaca");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        output.status.code(),
        Some(0),
        "lsaca new --lib failed: {:?}",
        stderr
    );
    assert!(
        stderr.contains("created library package 'hello_lib'"),
        "expected a library creation message, got {:?}",
        stderr
    );
    assert!(
        stderr.contains("next: cd") && stderr.contains("lsaca check"),
        "a library should suggest 'lsaca check': {:?}",
        stderr
    );
    assert!(package.join("lsaca.toml").is_file());
    assert!(package.join("src/lib.ls").is_file());
    assert!(
        !package.join("src/main.ls").exists(),
        "a library package must not contain src/main.ls"
    );
    let check = lsaca()
        .arg("check")
        .current_dir(&package)
        .output()
        .expect("could not run lsaca");
    assert_eq!(
        check.status.code(),
        Some(0),
        "library package failed to check: {:?}",
        String::from_utf8_lossy(&check.stderr)
    );
    let run = lsaca()
        .arg("run")
        .current_dir(&package)
        .output()
        .expect("could not run lsaca");
    assert_eq!(run.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&run.stderr).contains("is a library package"),
        "unexpected run error: {:?}",
        String::from_utf8_lossy(&run.stderr)
    );
}

#[test]
fn new_name_overrides_the_directory_name() {
    let dir = unique_dir("new-explicit-name");
    let package = dir.join("renamed-dir");
    let output = lsaca()
        .arg("new")
        .arg("--name")
        .arg("custom_pkg")
        .arg(&package)
        .output()
        .expect("could not run lsaca");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        output.status.code(),
        Some(0),
        "lsaca new --name failed: {:?}",
        stderr
    );
    assert!(
        stderr.contains("created binary package 'custom_pkg'"),
        "the explicit name was not used: {:?}",
        stderr
    );
    let manifest = fs::read_to_string(package.join("lsaca.toml"))
        .expect("could not read the generated manifest");
    assert!(
        manifest.contains("name = \"custom_pkg\""),
        "unexpected manifest: {:?}",
        manifest
    );
    let run = lsaca()
        .arg("run")
        .current_dir(&package)
        .output()
        .expect("could not run lsaca");
    assert_eq!(
        run.status.code(),
        Some(0),
        "package with an explicit name failed to run: {:?}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&run.stdout), "Hello, world!\n");
}

#[test]
fn init_name_overrides_the_directory_name() {
    let dir = unique_dir("init-explicit-name");
    let package = dir.join("renamed-init");
    fs::create_dir_all(&package).expect("could not create the package directory");
    let output = lsaca()
        .arg("init")
        .arg("--name")
        .arg("custom_init")
        .current_dir(&package)
        .output()
        .expect("could not run lsaca");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        output.status.code(),
        Some(0),
        "lsaca init --name failed: {:?}",
        stderr
    );
    assert!(
        stderr.contains("created binary package 'custom_init'"),
        "the explicit name was not used: {:?}",
        stderr
    );
    let manifest = fs::read_to_string(package.join("lsaca.toml"))
        .expect("could not read the generated manifest");
    assert!(
        manifest.contains("name = \"custom_init\""),
        "unexpected manifest: {:?}",
        manifest
    );
    let run = lsaca()
        .arg("run")
        .current_dir(&package)
        .output()
        .expect("could not run lsaca");
    assert_eq!(
        run.status.code(),
        Some(0),
        "initialised package with an explicit name failed to run: {:?}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&run.stdout), "Hello, world!\n");
}

#[test]
fn explicit_package_names_are_not_rewritten() {
    let dir = unique_dir("invalid-explicit-name");
    for (index, (name, expected)) in [
        ("Foo", "invalid package name `Foo`"),
        ("my-app", "invalid package name `my-app`"),
        ("match", "is a keyword and cannot be a package name"),
        (
            "std",
            "reserved for the standard library and cannot be a package name",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let package = dir.join(format!("invalid-{}", index));
        let output = lsaca()
            .arg("new")
            .arg("--name")
            .arg(name)
            .arg(&package)
            .output()
            .expect("could not run lsaca");
        assert_eq!(
            output.status.code(),
            Some(2),
            "--name {} was accepted: {:?}",
            name,
            String::from_utf8_lossy(&output.stderr)
        );
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.contains(expected),
            "unexpected error for --name {}: {:?}",
            name,
            stderr
        );
        assert!(
            !package.exists(),
            "a rejected name must not create {}",
            package.display()
        );
    }

    let package = dir.join("init-invalid");
    fs::create_dir_all(&package).expect("could not create the package directory");
    let output = lsaca()
        .arg("init")
        .arg("--name")
        .arg("NotValid")
        .current_dir(&package)
        .output()
        .expect("could not run lsaca");
    assert_eq!(output.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("invalid package name"),
        "unexpected init error: {:?}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        !package.join("lsaca.toml").exists(),
        "a rejected init must not write lsaca.toml"
    );
}

#[test]
fn package_name_rules_match_the_compiler() {
    fn message_after<'a>(stderr: &'a str, marker: &str) -> &'a str {
        stderr
            .lines()
            .find_map(|line| line.split_once(marker).map(|(_, rest)| rest.trim()))
            .unwrap_or_else(|| panic!("no {:?} in {:?}", marker, stderr))
    }

    let dir = unique_dir("package-name-parity");
    let package = dir.join("parity_pkg");
    create_package(
        &package,
        "[package]\nname = \"parity_pkg\"\nversion = \"0.1.0\"\n",
        &[("src/main.ls", "fn main() {}\n")],
    );
    for (index, name) in ["Foo", "my-app", "match", "std", "_"]
        .into_iter()
        .enumerate()
    {
        fs::write(
            package.join("lsaca.toml"),
            format!("[package]\nname = \"{}\"\nversion = \"0.1.0\"\n", name),
        )
        .expect("could not write the manifest");
        let compiler = lsaca()
            .arg("check")
            .current_dir(&package)
            .output()
            .expect("could not run lsaca");
        assert_eq!(
            compiler.status.code(),
            Some(1),
            "the compiler accepted the package name {:?}",
            name
        );
        let compiler_stderr = String::from_utf8_lossy(&compiler.stderr);
        let compiler_message = message_after(&compiler_stderr, "error[E0001]: ");

        let destination = dir.join(format!("new-{}", index));
        let cli = lsaca()
            .arg("new")
            .arg("--name")
            .arg(name)
            .arg(&destination)
            .output()
            .expect("could not run lsaca");
        assert_eq!(
            cli.status.code(),
            Some(2),
            "'lsaca new --name {}' was accepted: {:?}",
            name,
            String::from_utf8_lossy(&cli.stderr)
        );
        let cli_stderr = String::from_utf8_lossy(&cli.stderr);
        let cli_message = message_after(&cli_stderr, "lsaca: ");
        assert_eq!(
            cli_message, compiler_message,
            "the CLI and compiler disagree about the package name {:?}",
            name
        );
        assert!(
            !destination.exists(),
            "a rejected name must not create {}",
            destination.display()
        );
    }
}

#[test]
fn name_option_requires_a_value_and_is_documented() {
    for command in ["new", "init"] {
        let output = lsaca()
            .arg(command)
            .arg("--name")
            .output()
            .expect("could not run lsaca");
        assert_eq!(
            output.status.code(),
            Some(2),
            "'lsaca {} --name' without a value was accepted",
            command
        );
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("option '--name' requires a value"),
            "unexpected missing-value error: {:?}",
            String::from_utf8_lossy(&output.stderr)
        );
        let help = lsaca()
            .arg("help")
            .arg(command)
            .output()
            .expect("could not run lsaca");
        assert!(help.status.success());
        assert!(
            String::from_utf8_lossy(&help.stdout).contains("--name <NAME>"),
            "'lsaca help {}' does not document --name",
            command
        );
    }
}

#[test]
fn missing_manifest_is_a_usage_error() {
    let dir = unique_dir("no-manifest");
    let output = lsaca()
        .arg("check")
        .current_dir(&dir)
        .output()
        .expect("could not run lsaca");
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("no lsaca.toml found"),
        "expected a manifest discovery error, got {:?}",
        stderr
    );
}

#[test]
fn library_packages_check_but_do_not_run() {
    let dir = unique_dir("library-package");
    let package = dir.join("util_lib");
    create_package(
        &package,
        "[package]\nname = \"util_lib\"\nversion = \"0.1.0\"\n",
        &[("src/lib.ls", "pub fn answer() -> i64 { 42 }\n")],
    );
    let check = lsaca()
        .arg("check")
        .current_dir(&package)
        .output()
        .expect("could not run lsaca");
    let stderr = String::from_utf8_lossy(&check.stderr);
    assert_eq!(
        check.status.code(),
        Some(0),
        "a library package should type check: {:?}",
        stderr
    );
    let run = lsaca()
        .arg("run")
        .current_dir(&package)
        .output()
        .expect("could not run lsaca");
    let stderr = String::from_utf8_lossy(&run.stderr);
    assert_eq!(run.status.code(), Some(1));
    assert!(
        stderr.contains("library package"),
        "expected a library-package error, got {:?}",
        stderr
    );
    // emit-c and build need an entry point too: a library would otherwise
    // produce a C executable rooted at an arbitrary exported function.
    for command in ["build", "emit-c"] {
        let output = lsaca()
            .arg(command)
            .current_dir(&package)
            .output()
            .expect("could not run lsaca");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(
            output.status.code(),
            Some(1),
            "expected '{}' to reject a library package: {:?}",
            command,
            stderr
        );
        assert!(
            stderr.contains("library package"),
            "expected a library-package error for '{}', got {:?}",
            command,
            stderr
        );
    }
}

#[test]
fn binary_packages_without_main_get_a_specific_error() {
    let dir = unique_dir("missing-main-package");
    let package = dir.join("no_main");
    create_package(
        &package,
        "[package]\nname = \"no_main\"\nversion = \"0.1.0\"\n",
        &[("src/main.ls", "pub fn helper() -> i64 { 1 }\n")],
    );
    let run = lsaca()
        .arg("run")
        .current_dir(&package)
        .output()
        .expect("could not run lsaca");
    assert_eq!(run.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&run.stderr);
    assert!(
        stderr.contains("no fn main()"),
        "expected a missing-main error, got {:?}",
        stderr
    );
    // Type checking reports the missing entry point as a diagnostic.
    let check = lsaca()
        .arg("check")
        .current_dir(&package)
        .output()
        .expect("could not run lsaca");
    assert_eq!(check.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&check.stderr);
    assert!(
        stderr.contains("main"),
        "expected a missing-main diagnostic, got {:?}",
        stderr
    );
}

#[test]
fn package_dependencies_are_built_together() {
    let dir = unique_dir("package-dependency");
    let dependency = dir.join("greeting");
    create_package(
        &dependency,
        "[package]\nname = \"greeting\"\nversion = \"0.1.0\"\n",
        &[(
            "src/lib.ls",
            "pub fn greet(name: String) -> String {\n    String::from(\"hello, \") + &name\n}\n",
        )],
    );
    let app = dir.join("app");
    create_package(
        &app,
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\n\n[dependencies]\ngreeting = { path = \"../greeting\" }\n",
        &[(
            "src/main.ls",
            "use greeting::greet;\n\nfn main() {\n    println!(\"{}\", greet(String::from(\"package\")));\n}\n",
        )],
    );
    let output = lsaca()
        .arg("run")
        .current_dir(&app)
        .output()
        .expect("could not run lsaca");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        output.status.code(),
        Some(0),
        "package run failed: {:?}",
        stderr
    );
    assert_eq!(stdout, "hello, package\n");
}

#[test]
fn fmt_rewrites_indentation_and_line_endings() {
    let dir = unique_dir("fmt-rewrite");
    let file = write_program(
        &dir,
        "unformatted.ls",
        "fn main() {  \r\nlet x = 1;\r\nif x > 0 {\r\nprintln!(\"{}\", x);\r\n}\r\n}\r\n",
    );
    let output = lsaca()
        .arg("fmt")
        .arg(&file)
        .output()
        .expect("could not run lsaca");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(0), "fmt failed: {:?}", stderr);
    assert!(output.stdout.is_empty(), "fmt must not print to stdout");
    let formatted = fs::read_to_string(&file).expect("could not read the formatted file");
    let expected =
        "fn main() {\n    let x = 1;\n    if x > 0 {\n        println!(\"{}\", x);\n    }\n}\n";
    assert_eq!(formatted, expected);
    // A second run reports the file as already formatted.
    let check = lsaca()
        .arg("fmt")
        .arg("--check")
        .arg(&file)
        .output()
        .expect("could not run lsaca");
    assert_eq!(check.status.code(), Some(0));
    assert!(check.stdout.is_empty());
    assert!(check.stderr.is_empty());
}

#[test]
fn fmt_check_reports_but_does_not_modify() {
    let dir = unique_dir("fmt-check");
    let original = "fn main() {\nlet x = 1;\n}\n";
    let file = write_program(&dir, "messy.ls", original);
    let output = lsaca()
        .arg("fmt")
        .arg("--check")
        .arg(&file)
        .output()
        .expect("could not run lsaca");
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("would format"),
        "unexpected fmt --check output: {:?}",
        stderr
    );
    let unchanged = fs::read_to_string(&file).expect("could not read the file");
    assert_eq!(unchanged, original);
}

#[test]
fn fmt_stdout_prints_without_modifying() {
    let dir = unique_dir("fmt-stdout");
    let original = "fn main() {\nlet x = 1;\n}\n";
    let file = write_program(&dir, "inline.ls", original);
    let output = lsaca()
        .arg("fmt")
        .arg("--stdout")
        .arg(&file)
        .output()
        .expect("could not run lsaca");
    assert_eq!(output.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(stdout, "fn main() {\n    let x = 1;\n}\n");
    let unchanged = fs::read_to_string(&file).expect("could not read the file");
    assert_eq!(unchanged, original);
}

#[test]
fn fmt_refuses_files_with_syntax_errors() {
    let dir = unique_dir("fmt-syntax-error");
    let original = "fn main( {\n";
    let file = write_program(&dir, "broken.ls", original);
    let output = lsaca()
        .arg("fmt")
        .arg(&file)
        .output()
        .expect("could not run lsaca");
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("error"),
        "expected a diagnostic, got {:?}",
        stderr
    );
    let unchanged = fs::read_to_string(&file).expect("could not read the file");
    assert_eq!(unchanged, original);
}

#[test]
fn fmt_validates_its_command_line() {
    let output = lsaca().arg("fmt").output().expect("could not run lsaca");
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("needs a file"),
        "unexpected usage error: {:?}",
        stderr
    );
    let dir = unique_dir("fmt-usage");
    let file = write_program(&dir, "ok.ls", "fn main() {}\n");
    let both = lsaca()
        .arg("fmt")
        .arg("--check")
        .arg("--stdout")
        .arg(&file)
        .output()
        .expect("could not run lsaca");
    assert_eq!(both.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&both.stderr);
    assert!(
        stderr.contains("not both"),
        "unexpected usage error: {:?}",
        stderr
    );
    let unknown = lsaca()
        .arg("fmt")
        .arg("--frobnicate")
        .arg(&file)
        .output()
        .expect("could not run lsaca");
    assert_eq!(unknown.status.code(), Some(2));
}

#[test]
fn fmt_formats_every_module_of_a_package() {
    let dir = unique_dir("fmt-package");
    let package = dir.join("app");
    let source_root = package.join("src");
    fs::create_dir_all(source_root.join("sub")).expect("could not create the package tree");
    fs::write(
        package.join("lsaca.toml"),
        "[package]\nname = \"fmt_app\"\nversion = \"0.1.0\"\n",
    )
    .expect("could not write the manifest");
    fs::write(
        source_root.join("main.ls"),
        "fn main() {\nlet x = 1;\nprintln!(\"{}\", x);\n}\n",
    )
    .expect("could not write main.ls");
    fs::write(
        source_root.join("util.ls"),
        "pub fn double(value: i64) -> i64 {\nvalue * 2\n}\n",
    )
    .expect("could not write util.ls");
    fs::write(
        source_root.join("sub").join("mod.ls"),
        "pub fn triple(value: i64) -> i64 {\nvalue * 3\n}\n",
    )
    .expect("could not write sub/mod.ls");

    let check = lsaca()
        .arg("fmt")
        .arg("--check")
        .arg(&package)
        .output()
        .expect("could not run lsaca");
    assert_eq!(
        check.status.code(),
        Some(1),
        "fmt --check should report files to format"
    );
    let stderr = String::from_utf8_lossy(&check.stderr);
    assert!(
        stderr.contains("would format"),
        "unexpected output: {:?}",
        stderr
    );
    assert!(
        stderr.contains("main.ls"),
        "main.ls was not reported: {:?}",
        stderr
    );
    assert!(
        stderr.contains("sub/mod.ls"),
        "sub/mod.ls was not reported: {:?}",
        stderr
    );

    let formatted = lsaca()
        .arg("fmt")
        .arg(&package)
        .output()
        .expect("could not run lsaca");
    assert_eq!(
        formatted.status.code(),
        Some(0),
        "fmt failed: {:?}",
        String::from_utf8_lossy(&formatted.stderr)
    );
    let stderr = String::from_utf8_lossy(&formatted.stderr);
    assert!(
        stderr.contains("formatted 3 files"),
        "unexpected summary: {:?}",
        stderr
    );
    let main_text =
        fs::read_to_string(source_root.join("main.ls")).expect("could not read main.ls");
    assert_eq!(
        main_text,
        "fn main() {\n    let x = 1;\n    println!(\"{}\", x);\n}\n"
    );
    let module_text = fs::read_to_string(source_root.join("sub").join("mod.ls"))
        .expect("could not read sub/mod.ls");
    assert_eq!(
        module_text,
        "pub fn triple(value: i64) -> i64 {\n    value * 3\n}\n"
    );

    let clean = lsaca()
        .arg("fmt")
        .arg("--check")
        .arg(&package)
        .output()
        .expect("could not run lsaca");
    assert_eq!(clean.status.code(), Some(0));
    assert!(clean.stdout.is_empty());
    assert!(
        clean.stderr.is_empty(),
        "second check was not quiet: {:?}",
        String::from_utf8_lossy(&clean.stderr)
    );

    let stdout_mode = lsaca()
        .arg("fmt")
        .arg("--stdout")
        .arg(&package)
        .output()
        .expect("could not run lsaca");
    assert_eq!(stdout_mode.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&stdout_mode.stderr);
    assert!(
        stderr.contains("whole package"),
        "unexpected usage error: {:?}",
        stderr
    );
}
#[test]
fn per_command_help_pages_are_focused() {
    for command in [
        "run", "build", "emit-c", "check", "test", "fmt", "new", "init", "add", "remove", "tree",
        "clean", "version", "help",
    ] {
        let output = lsaca()
            .arg(command)
            .arg("--help")
            .output()
            .expect("could not run lsaca");
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            output.status.success(),
            "'lsaca {} --help' failed: {:?}",
            command,
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(
            stdout.contains("USAGE:"),
            "'lsaca {} --help' is missing USAGE: {:?}",
            command,
            stdout
        );
        assert!(
            stdout.contains(&format!("lsaca {}", command)),
            "'lsaca {} --help' does not name the command: {:?}",
            command,
            stdout
        );
    }

    let overview = lsaca().arg("help").output().expect("could not run lsaca");
    assert!(overview.status.success());
    let overview_stdout = String::from_utf8_lossy(&overview.stdout);
    assert!(overview_stdout.contains("COMMANDS:"));
    assert!(
        !overview_stdout.contains("lsaca run - compile"),
        "plain 'help' should print the overview, not a command page: {:?}",
        overview_stdout
    );

    let run_page = lsaca()
        .arg("help")
        .arg("run")
        .output()
        .expect("could not run lsaca");
    assert!(run_page.status.success());
    let via_help = String::from_utf8_lossy(&run_page.stdout);
    let via_flag = lsaca()
        .arg("run")
        .arg("--help")
        .output()
        .expect("could not run lsaca");
    assert!(via_flag.status.success());
    assert_eq!(
        via_help,
        String::from_utf8_lossy(&via_flag.stdout),
        "'help run' and 'run --help' should print the same page"
    );

    let unknown = lsaca()
        .arg("help")
        .arg("frobnicate")
        .output()
        .expect("could not run lsaca");
    assert_eq!(unknown.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&unknown.stderr);
    assert!(
        stderr.contains("unknown command 'frobnicate'"),
        "unexpected error: {:?}",
        stderr
    );
}

#[test]
fn init_creates_a_runnable_package_in_an_existing_directory() {
    let dir = unique_dir("init-package");
    let package = dir.join("hello_init");
    fs::create_dir_all(&package).expect("could not create the package directory");
    let output = lsaca()
        .arg("init")
        .current_dir(&package)
        .output()
        .expect("could not run lsaca");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        output.status.code(),
        Some(0),
        "lsaca init failed: {:?}",
        stderr
    );
    assert!(
        stderr.contains("created binary package 'hello_init'"),
        "expected a creation message, got {:?}",
        stderr
    );
    assert!(
        stderr.contains("next: lsaca run"),
        "init inside the package directory should suggest 'lsaca run': {:?}",
        stderr
    );
    let manifest = fs::read_to_string(package.join("lsaca.toml"))
        .expect("could not read the generated manifest");
    assert!(
        manifest.contains("name = \"hello_init\""),
        "unexpected manifest: {:?}",
        manifest
    );
    assert!(package.join("src/main.ls").is_file());

    let run = lsaca()
        .arg("run")
        .current_dir(&package)
        .output()
        .expect("could not run lsaca");
    assert_eq!(
        run.status.code(),
        Some(0),
        "initialised package failed to run: {:?}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&run.stdout), "Hello, world!\n");

    let again = lsaca()
        .arg("init")
        .current_dir(&package)
        .output()
        .expect("could not run lsaca");
    assert_eq!(again.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&again.stderr);
    assert!(
        stderr.contains("already exists"),
        "unexpected second-init error: {:?}",
        stderr
    );
}

#[test]
fn init_lib_creates_a_checked_library_package() {
    let dir = unique_dir("init-lib-package");
    let package = dir.join("hello_init_lib");
    fs::create_dir_all(&package).expect("could not create the package directory");
    let output = lsaca()
        .arg("init")
        .arg("--lib")
        .current_dir(&package)
        .output()
        .expect("could not run lsaca");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        output.status.code(),
        Some(0),
        "lsaca init --lib failed: {:?}",
        stderr
    );
    assert!(
        stderr.contains("created library package 'hello_init_lib'"),
        "expected a library creation message, got {:?}",
        stderr
    );
    assert!(
        stderr.contains("next: lsaca check"),
        "init inside the package directory should suggest 'lsaca check': {:?}",
        stderr
    );
    assert!(package.join("lsaca.toml").is_file());
    assert!(package.join("src/lib.ls").is_file());
    assert!(!package.join("src/main.ls").exists());
    let check = lsaca()
        .arg("check")
        .current_dir(&package)
        .output()
        .expect("could not run lsaca");
    assert_eq!(
        check.status.code(),
        Some(0),
        "initialised library package failed to check: {:?}",
        String::from_utf8_lossy(&check.stderr)
    );
}

#[test]
fn init_refuses_a_directory_with_source_or_manifest() {
    let dir = unique_dir("init-refuse");
    let with_manifest = dir.join("with_manifest");
    fs::create_dir_all(&with_manifest).expect("could not create the package directory");
    fs::write(
        with_manifest.join("lsaca.toml"),
        "[package]\nname = \"existing\"\nversion = \"0.1.0\"\n",
    )
    .expect("could not write the manifest");
    let manifest_output = lsaca()
        .arg("init")
        .current_dir(&with_manifest)
        .output()
        .expect("could not run lsaca");
    assert_eq!(manifest_output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&manifest_output.stderr);
    assert!(
        stderr.contains("lsaca.toml") && stderr.contains("already exists"),
        "unexpected manifest refusal: {:?}",
        stderr
    );

    let with_main = dir.join("with_main");
    fs::create_dir_all(with_main.join("src")).expect("could not create the source directory");
    fs::write(with_main.join("src/main.ls"), "fn main() {}\n")
        .expect("could not write src/main.ls");
    let main_output = lsaca()
        .arg("init")
        .current_dir(&with_main)
        .output()
        .expect("could not run lsaca");
    assert_eq!(main_output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&main_output.stderr);
    assert!(
        stderr.contains("main.ls") && stderr.contains("already exists"),
        "unexpected source refusal: {:?}",
        stderr
    );
    assert!(
        !with_main.join("lsaca.toml").exists(),
        "init should not write a manifest after refusing"
    );

    let with_lib = dir.join("with_lib");
    fs::create_dir_all(with_lib.join("src")).expect("could not create the source directory");
    fs::write(
        with_lib.join("src/lib.ls"),
        "pub fn answer() -> i64 { 42 }\n",
    )
    .expect("could not write src/lib.ls");
    let lib_output = lsaca()
        .arg("init")
        .current_dir(&with_lib)
        .output()
        .expect("could not run lsaca");
    assert_eq!(lib_output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&lib_output.stderr);
    assert!(
        stderr.contains("lib.ls") && stderr.contains("already exists"),
        "unexpected library-root refusal: {:?}",
        stderr
    );
    assert!(
        !with_lib.join("lsaca.toml").exists(),
        "init should not write a manifest after refusing a library root"
    );

    let with_extra = dir.join("with_extra");
    fs::create_dir_all(&with_extra).expect("could not create the directory");
    fs::write(with_extra.join("notes.txt"), "keep me\n").expect("could not write notes");
    let extra_output = lsaca()
        .arg("init")
        .current_dir(&with_extra)
        .output()
        .expect("could not run lsaca");
    assert_eq!(
        extra_output.status.code(),
        Some(0),
        "init should accept an existing non-package directory: {:?}",
        String::from_utf8_lossy(&extra_output.stderr)
    );
    assert!(with_extra.join("notes.txt").is_file());
}

#[test]
fn clean_without_a_cache_succeeds() {
    let dir = unique_dir("clean-empty");
    let cache = dir.join("never-created-cache");
    let package = dir.join("empty-package");
    fs::create_dir_all(&package).expect("could not create the directory");
    let output = lsaca_with_cache(&cache)
        .arg("clean")
        .current_dir(&package)
        .output()
        .expect("could not run lsaca");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(output.status.code(), Some(0), "clean failed: {:?}", stdout);
    assert!(
        stdout.contains("no build cache found"),
        "expected a clear no-cache message, got {:?}",
        stdout
    );
    assert!(!cache.exists(), "clean must not create the cache directory");
}

#[test]
fn clean_removes_only_build_cache_entries() {
    let dir = unique_dir("clean-entries");
    let cache = dir.join("cache");
    let entry = cache.join("0123456789abcdef");
    fs::create_dir_all(&entry).expect("could not create the cache entry");
    fs::write(entry.join("artifact.bin"), b"artifact").expect("could not write a cache file");
    let short_name = cache.join("0123456789abcde");
    fs::create_dir_all(&short_name).expect("could not create the short name");
    let non_hex = cache.join("0123456789abcdeg");
    fs::create_dir_all(&non_hex).expect("could not create the non-hex name");
    fs::write(cache.join("keep.txt"), "unrelated\n").expect("could not write keep.txt");
    let package = dir.join("empty-package");
    fs::create_dir_all(&package).expect("could not create the directory");

    let output = lsaca_with_cache(&cache)
        .arg("clean")
        .current_dir(&package)
        .output()
        .expect("could not run lsaca");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(output.status.code(), Some(0), "clean failed: {:?}", stdout);
    assert!(
        stdout.contains("removed 1 build cache entry"),
        "unexpected clean output: {:?}",
        stdout
    );
    assert!(!entry.exists(), "the hex cache entry was not removed");
    assert!(short_name.is_dir(), "a short name must be left alone");
    assert!(non_hex.is_dir(), "a non-hex name must be left alone");
    assert!(cache.join("keep.txt").is_file(), "keep.txt was removed");
    assert!(
        cache.is_dir(),
        "the cache root should remain when it is not empty"
    );

    let again = lsaca_with_cache(&cache)
        .arg("clean")
        .current_dir(&package)
        .output()
        .expect("could not run lsaca");
    let stdout = String::from_utf8_lossy(&again.stdout);
    assert_eq!(again.status.code(), Some(0));
    assert!(
        stdout.contains("no build cache entries"),
        "unexpected second-clean output: {:?}",
        stdout
    );
    assert!(cache.join("keep.txt").is_file());
}

#[test]
fn test_runs_package_tests_and_imports_the_package() {
    let dir = unique_dir("test-command");
    let package = dir.join("test_pkg");
    create_package(
        &package,
        "[package]\nname = \"test_pkg\"\nversion = \"0.1.0\"\n",
        &[
            (
                "src/lib.ls",
                "pub fn double(value: i64) -> i64 {\n    value * 2\n}\n",
            ),
            (
                "tests/imports_package.ls",
                "use test_pkg::double;\n\nfn main() {\n    assert_eq!(double(21), 42);\n}\n",
            ),
            (
                "tests/standalone.ls",
                "fn main() {\n    println!(\"standalone\");\n}\n",
            ),
        ],
    );
    let output = lsaca()
        .arg("test")
        .current_dir(&package)
        .output()
        .expect("could not run lsaca");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        output.status.code(),
        Some(0),
        "lsaca test failed: stdout={:?} stderr={:?}",
        stdout,
        stderr
    );
    assert!(
        stdout.contains("running 2 tests"),
        "unexpected test output: {:?}",
        stdout
    );
    assert!(
        stdout.contains("test test_imports_package ... ok"),
        "the package import test did not run: {:?}",
        stdout
    );
    assert!(
        stdout.contains("test test_standalone ... ok"),
        "the standalone test did not run: {:?}",
        stdout
    );
    assert!(
        stdout.contains("test result: ok. 2 passed; 0 failed"),
        "unexpected summary: {:?}",
        stdout
    );
}

#[test]
fn test_no_run_compiles_without_executing() {
    let dir = unique_dir("test-no-run");
    let package = dir.join("no_run_pkg");
    create_package(
        &package,
        "[package]\nname = \"no_run_pkg\"\nversion = \"0.1.0\"\n",
        &[
            ("src/lib.ls", "pub fn one() -> i64 {\n    1\n}\n"),
            (
                "tests/would_fail.ls",
                "fn main() {\n    assert_eq!(1 + 1, 3);\n}\n",
            ),
        ],
    );
    let output = lsaca()
        .args(["test", "--no-run"])
        .current_dir(&package)
        .output()
        .expect("could not run lsaca");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        output.status.code(),
        Some(0),
        "lsaca test --no-run must not execute the test: stdout={:?} stderr={:?}",
        stdout,
        stderr
    );
    assert!(
        stdout.contains("compiling 1 test"),
        "unexpected no-run output: {:?}",
        stdout
    );
    assert!(
        stdout.contains("test test_would_fail ... compiled"),
        "the test was not reported as compiled: {:?}",
        stdout
    );
    assert!(
        stdout.contains("test result: ok. 1 compiled; 0 failed"),
        "unexpected no-run summary: {:?}",
        stdout
    );
    assert!(
        !stdout.contains("FAILED") && !stdout.contains("passed"),
        "no-run output must not claim tests ran: {:?}",
        stdout
    );

    let run = lsaca()
        .arg("test")
        .current_dir(&package)
        .output()
        .expect("could not run lsaca");
    let run_stdout = String::from_utf8_lossy(&run.stdout);
    assert_eq!(
        run.status.code(),
        Some(1),
        "the test should fail when it is actually executed: {:?}",
        run_stdout
    );
    assert!(
        run_stdout.contains("test test_would_fail ... FAILED"),
        "normal test output did not run the test: {:?}",
        run_stdout
    );
}

#[test]
fn test_no_run_reports_compile_failures() {
    let dir = unique_dir("test-no-run-broken");
    let package = dir.join("broken_no_run_pkg");
    create_package(
        &package,
        "[package]\nname = \"broken_no_run_pkg\"\nversion = \"0.1.0\"\n",
        &[
            ("src/main.ls", "fn main() {}\n"),
            (
                "tests/broken.ls",
                "fn main() {\n    let value: i64 = \"not an integer\";\n}\n",
            ),
        ],
    );
    let output = lsaca()
        .args(["test", "--no-run"])
        .current_dir(&package)
        .output()
        .expect("could not run lsaca");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        output.status.code(),
        Some(1),
        "a compile failure must exit 1: stdout={:?} stderr={:?}",
        stdout,
        stderr
    );
    assert!(
        stdout.contains("test test_broken ... FAILED"),
        "the compile failure was not reported: {:?}",
        stdout
    );
    assert!(
        stdout.contains("test result: FAILED. 0 compiled; 1 failed"),
        "unexpected compile-failure summary: {:?}",
        stdout
    );
    assert!(
        stderr.contains("error["),
        "the compiler diagnostic is missing: {:?}",
        stderr
    );
}

#[test]
fn test_reports_failures_and_supports_list_and_filter() {
    let dir = unique_dir("test-failures");
    let package = dir.join("failing_pkg");
    create_package(
        &package,
        "[package]\nname = \"failing_pkg\"\nversion = \"0.1.0\"\n",
        &[
            ("src/lib.ls", "pub fn one() -> i64 {\n    1\n}\n"),
            (
                "tests/passing.ls",
                "fn main() {\n    assert_eq!(1 + 1, 2);\n}\n",
            ),
            (
                "tests/failing.ls",
                "fn main() {\n    assert_eq!(1 + 1, 3);\n}\n",
            ),
        ],
    );
    let output = lsaca()
        .arg("test")
        .current_dir(&package)
        .output()
        .expect("could not run lsaca");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "a failing test must exit 1");
    assert!(
        stdout.contains("test test_failing ... FAILED"),
        "unexpected failure output: {:?}",
        stdout
    );
    assert!(
        stdout.contains("test result: FAILED. 1 passed; 1 failed"),
        "unexpected summary: {:?}",
        stdout
    );
    assert!(
        stderr.contains("assertion"),
        "the failing test output was not reported: {:?}",
        stderr
    );

    let filtered = lsaca()
        .arg("test")
        .arg("--filter")
        .arg("passing")
        .current_dir(&package)
        .output()
        .expect("could not run lsaca");
    let stdout = String::from_utf8_lossy(&filtered.stdout);
    assert_eq!(filtered.status.code(), Some(0));
    assert!(
        stdout.contains("running 1 test"),
        "unexpected filtered output: {:?}",
        stdout
    );
    assert!(
        stdout.contains("test test_passing ... ok"),
        "the matching test did not run: {:?}",
        stdout
    );
    assert!(
        stdout.contains("1 filtered out"),
        "the filtered count is missing: {:?}",
        stdout
    );

    let listed = lsaca()
        .arg("test")
        .arg("--list")
        .current_dir(&package)
        .output()
        .expect("could not run lsaca");
    let stdout = String::from_utf8_lossy(&listed.stdout);
    assert_eq!(listed.status.code(), Some(0));
    assert!(
        stdout.contains("test_passing: test") && stdout.contains("test_failing: test"),
        "--list did not list every test: {:?}",
        stdout
    );
    assert!(
        !stdout.contains("running"),
        "--list must not compile or run tests: {:?}",
        stdout
    );
}

#[test]
fn test_skip_and_exact_narrow_the_selection() {
    fn list(package: &Path, args: &[&str]) -> String {
        let mut command = lsaca();
        command.arg("test").arg("--list");
        for arg in args {
            command.arg(arg);
        }
        let output = command
            .current_dir(package)
            .output()
            .expect("could not run lsaca");
        assert!(
            output.status.success(),
            "'lsaca test --list {:?}' failed: {:?}",
            args,
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8_lossy(&output.stdout).into_owned()
    }

    let dir = unique_dir("test-skip-exact");
    let package = dir.join("selection_pkg");
    create_package(
        &package,
        "[package]\nname = \"selection_pkg\"\nversion = \"0.1.0\"\n",
        &[
            ("src/lib.ls", "pub fn one() -> i64 {\n    1\n}\n"),
            ("tests/alpha.ls", "fn main() {}\n"),
            ("tests/alpha_extra.ls", "fn main() {}\n"),
            ("tests/beta.ls", "fn main() {}\n"),
        ],
    );

    let filtered = list(&package, &["--filter", "alpha"]);
    assert!(
        filtered.contains("test_alpha: test") && filtered.contains("test_alpha_extra: test"),
        "--filter did not select both alpha tests: {:?}",
        filtered
    );
    assert!(
        !filtered.contains("test_beta: test"),
        "--filter selected a non-matching test: {:?}",
        filtered
    );

    let exact = list(&package, &["--filter", "alpha", "--exact"]);
    assert!(
        exact.contains("test_alpha: test"),
        "--exact dropped the exact match: {:?}",
        exact
    );
    assert!(
        !exact.contains("test_alpha_extra: test"),
        "--exact kept a substring match: {:?}",
        exact
    );

    let skipped = list(&package, &["--filter", "alpha", "--skip", "extra"]);
    assert!(
        skipped.contains("test_alpha: test"),
        "--skip dropped a test it should keep: {:?}",
        skipped
    );
    assert!(
        !skipped.contains("test_alpha_extra: test"),
        "--skip kept the excluded test: {:?}",
        skipped
    );

    let repeated = list(&package, &["--skip=alpha", "--skip", "beta"]);
    assert!(
        repeated.trim().is_empty(),
        "repeated --skip did not exclude every test: {:?}",
        repeated
    );

    let run = lsaca()
        .args(["test", "--filter", "alpha", "--skip", "extra"])
        .current_dir(&package)
        .output()
        .expect("could not run lsaca");
    let stdout = String::from_utf8_lossy(&run.stdout);
    let stderr = String::from_utf8_lossy(&run.stderr);
    assert_eq!(
        run.status.code(),
        Some(0),
        "the selected test should pass: stdout={:?} stderr={:?}",
        stdout,
        stderr
    );
    assert!(
        stdout.contains("running 1 test"),
        "the skip count is wrong: {:?}",
        stdout
    );
    assert!(
        stdout.contains("test test_alpha ... ok"),
        "the selected test did not run: {:?}",
        stdout
    );
    assert!(
        stdout.contains("0 failed; 0 ignored; 2 filtered out"),
        "the filtered-out count is wrong: {:?}",
        stdout
    );

    let missing = lsaca()
        .args(["test", "--skip"])
        .current_dir(&package)
        .output()
        .expect("could not run lsaca");
    assert_eq!(missing.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&missing.stderr).contains("missing value after '--skip'"),
        "unexpected missing-value error: {:?}",
        String::from_utf8_lossy(&missing.stderr)
    );

    let help = lsaca()
        .args(["help", "test"])
        .output()
        .expect("could not run lsaca");
    let help = String::from_utf8_lossy(&help.stdout);
    assert!(
        help.contains("--skip <SUBSTRING>") && help.contains("--exact"),
        "'lsaca help test' does not document the new options: {:?}",
        help
    );
}

#[test]
fn test_without_tests_succeeds_and_without_a_package_is_a_usage_error() {
    let dir = unique_dir("test-empty");
    let package = dir.join("empty_pkg");
    create_package(
        &package,
        "[package]\nname = \"empty_pkg\"\nversion = \"0.1.0\"\n",
        &[("src/main.ls", "fn main() {}\n")],
    );
    let output = lsaca()
        .arg("test")
        .current_dir(&package)
        .output()
        .expect("could not run lsaca");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(
        output.status.code(),
        Some(0),
        "an empty test suite must succeed: {:?}",
        stdout
    );
    assert!(
        stdout.contains("running 0 tests") && stdout.contains("0 passed; 0 failed"),
        "unexpected empty-suite output: {:?}",
        stdout
    );

    let no_manifest = unique_dir("test-no-manifest");
    let output = lsaca()
        .arg("test")
        .current_dir(&no_manifest)
        .output()
        .expect("could not run lsaca");
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("no lsaca.toml found"),
        "expected a package discovery error, got {:?}",
        stderr
    );
}

#[test]
fn test_command_imports_a_binary_package() {
    let dir = unique_dir("test-binary-package");
    let package = dir.join("binary_pkg");
    create_package(
        &package,
        "[package]\nname = \"binary_pkg\"\nversion = \"0.1.0\"\n",
        &[
            (
                "src/main.ls",
                "pub fn triple(value: i64) -> i64 {\n    value * 3\n}\n\nfn main() {\n    println!(\"{}\", triple(2));\n}\n",
            ),
            (
                "tests/uses_main_items.ls",
                "use binary_pkg::triple;\n\nfn main() {\n    assert_eq!(triple(4), 12);\n}\n",
            ),
        ],
    );
    let output = lsaca()
        .arg("test")
        .current_dir(&package)
        .output()
        .expect("could not run lsaca");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        output.status.code(),
        Some(0),
        "a test importing a binary package failed: stdout={:?} stderr={:?}",
        stdout,
        stderr
    );
    assert!(
        stdout.contains("test test_uses_main_items ... ok"),
        "the binary package test did not run: {:?}",
        stdout
    );
}

#[test]
fn add_and_remove_a_path_dependency() {
    let dir = unique_dir("dependency-edit");
    let util = dir.join("util");
    create_package(
        &util,
        "[package]\nname = \"util\"\nversion = \"0.1.0\"\n",
        &[(
            "src/lib.ls",
            "pub fn double(value: i64) -> i64 {\n    value * 2\n}\n",
        )],
    );
    let app = dir.join("app");
    create_package(
        &app,
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\n",
        &[(
            "src/main.ls",
            "use util::double;\n\nfn main() {\n    println!(\"{}\", double(21));\n}\n",
        )],
    );
    let added = lsaca()
        .args(["add", "util", "--path", "../util"])
        .current_dir(&app)
        .output()
        .expect("could not run lsaca");
    let stderr = String::from_utf8_lossy(&added.stderr);
    assert_eq!(
        added.status.code(),
        Some(0),
        "lsaca add failed: {:?}",
        stderr
    );
    assert!(
        stderr.contains("added dependency 'util'") && stderr.contains("path '../util'"),
        "unexpected add message: {:?}",
        stderr
    );
    let expected = "[package]\nname = \"app\"\nversion = \"0.1.0\"\n\n[dependencies]\nutil = { path = \"../util\" }\n";
    let manifest = fs::read_to_string(app.join("lsaca.toml")).expect("could not read lsaca.toml");
    assert_eq!(manifest, expected);

    let check = lsaca()
        .arg("check")
        .current_dir(&app)
        .output()
        .expect("could not run lsaca");
    assert_eq!(
        check.status.code(),
        Some(0),
        "the added dependency did not resolve: {:?}",
        String::from_utf8_lossy(&check.stderr)
    );

    let again = lsaca()
        .args(["add", "util", "--path", "../util"])
        .current_dir(&app)
        .output()
        .expect("could not run lsaca");
    assert_eq!(again.status.code(), Some(0));
    assert!(
        String::from_utf8_lossy(&again.stderr).contains("already declared"),
        "a repeated add should report the dependency: {:?}",
        String::from_utf8_lossy(&again.stderr)
    );
    assert_eq!(
        fs::read_to_string(app.join("lsaca.toml")).expect("could not read lsaca.toml"),
        expected
    );

    let removed = lsaca()
        .args(["remove", "util"])
        .current_dir(&app)
        .output()
        .expect("could not run lsaca");
    let stderr = String::from_utf8_lossy(&removed.stderr);
    assert_eq!(
        removed.status.code(),
        Some(0),
        "lsaca remove failed: {:?}",
        stderr
    );
    assert!(
        stderr.contains("removed dependency 'util'"),
        "unexpected remove message: {:?}",
        stderr
    );
    assert_eq!(
        fs::read_to_string(app.join("lsaca.toml")).expect("could not read lsaca.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\n\n[dependencies]\n"
    );
    let after = lsaca()
        .arg("check")
        .current_dir(&app)
        .output()
        .expect("could not run lsaca");
    assert_eq!(
        after.status.code(),
        Some(1),
        "the removed dependency should no longer resolve"
    );
}

#[test]
fn add_preserves_comments_and_existing_dependencies() {
    let dir = unique_dir("dependency-comments");
    for name in ["util", "extra"] {
        create_package(
            &dir.join(name),
            &format!("[package]\nname = \"{}\"\nversion = \"0.1.0\"\n", name),
            &[("src/lib.ls", "")],
        );
    }
    let app = dir.join("app");
    let original = "# package comment\n[package]\nname = \"app\" # trailing\nversion = \"0.1.0\"\n\n# dependencies\n[dependencies]\nutil = { path = \"../util\" }\n";
    create_package(&app, original, &[("src/main.ls", "fn main() {}\n")]);
    let output = lsaca()
        .args(["add", "extra", "--path", "../extra"])
        .current_dir(&app)
        .output()
        .expect("could not run lsaca");
    assert_eq!(
        output.status.code(),
        Some(0),
        "lsaca add failed: {:?}",
        String::from_utf8_lossy(&output.stderr)
    );
    let expected = "# package comment\n[package]\nname = \"app\" # trailing\nversion = \"0.1.0\"\n\n# dependencies\n[dependencies]\nutil = { path = \"../util\" }\nextra = { path = \"../extra\" }\n";
    assert_eq!(
        fs::read_to_string(app.join("lsaca.toml")).expect("could not read lsaca.toml"),
        expected
    );
    let removed = lsaca()
        .args(["remove", "util"])
        .current_dir(&app)
        .output()
        .expect("could not run lsaca");
    assert_eq!(
        removed.status.code(),
        Some(0),
        "lsaca remove failed: {:?}",
        String::from_utf8_lossy(&removed.stderr)
    );
    let expected = "# package comment\n[package]\nname = \"app\" # trailing\nversion = \"0.1.0\"\n\n# dependencies\n[dependencies]\nextra = { path = \"../extra\" }\n";
    assert_eq!(
        fs::read_to_string(app.join("lsaca.toml")).expect("could not read lsaca.toml"),
        expected
    );
}

#[test]
fn add_rejects_invalid_paths_and_names() {
    let dir = unique_dir("dependency-invalid");
    create_package(
        &dir.join("util"),
        "[package]\nname = \"util\"\nversion = \"0.1.0\"\n",
        &[("src/lib.ls", "")],
    );
    create_package(
        &dir.join("actual_name"),
        "[package]\nname = \"actual_name\"\nversion = \"0.1.0\"\n",
        &[("src/lib.ls", "")],
    );
    create_package(
        &dir.join("binary_only"),
        "[package]\nname = \"binary_only\"\nversion = \"0.1.0\"\n",
        &[("src/main.ls", "fn main() {}\n")],
    );
    let no_manifest = dir.join("no_manifest");
    fs::create_dir_all(&no_manifest).expect("could not create a plain directory");
    fs::write(no_manifest.join("lib.ls"), "").expect("could not write a plain file");
    let app = dir.join("app");
    create_package(
        &app,
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\n",
        &[("src/main.ls", "fn main() {}\n")],
    );
    fs::write(dir.join("not-a-dir"), "not a directory").expect("could not write file");
    let original = fs::read_to_string(app.join("lsaca.toml")).expect("could not read lsaca.toml");
    for (arguments, code, expected) in [
        (
            vec!["add", "util", "--path", "../missing"],
            1,
            "does not exist",
        ),
        (
            vec!["add", "util", "--path", "../not-a-dir"],
            1,
            "is not a directory",
        ),
        (
            vec!["add", "util", "--path", "../no_manifest"],
            1,
            "does not contain lsaca.toml",
        ),
        (
            vec!["add", "alias", "--path", "../actual_name"],
            1,
            "is named 'actual_name'",
        ),
        (
            vec!["add", "binary_only", "--path", "../binary_only"],
            1,
            "dependencies must be library packages",
        ),
        (
            vec!["add", "util", "--path", "."],
            1,
            "cannot depend on itself",
        ),
        (
            vec!["add", "Foo", "--path", "../util"],
            2,
            "invalid dependency name",
        ),
        (vec!["add", "match", "--path", "../util"], 2, "is a keyword"),
        (
            vec!["add", "std", "--path", "../util"],
            2,
            "reserved for the standard library",
        ),
        (vec!["add", "util"], 2, "missing --path"),
        (
            vec!["add", "util", "--path", "../util", "--path", "../util"],
            2,
            "--path may be given only once",
        ),
        (
            vec!["add", "util", "extra", "--path", "../util"],
            2,
            "takes one dependency name",
        ),
    ] {
        let output = lsaca()
            .args(&arguments)
            .current_dir(&app)
            .output()
            .expect("could not run lsaca");
        assert_eq!(
            output.status.code(),
            Some(code),
            "lsaca {:?} returned the wrong status: {:?}",
            arguments,
            String::from_utf8_lossy(&output.stderr)
        );
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.contains(expected),
            "lsaca {:?} is missing {:?}: {:?}",
            arguments,
            expected,
            stderr
        );
        assert_eq!(
            fs::read_to_string(app.join("lsaca.toml")).expect("could not read lsaca.toml"),
            original,
            "a rejected add changed the manifest"
        );
    }

    let no_package = unique_dir("dependency-no-package");
    let output = lsaca()
        .args(["add", "util", "--path", "../util"])
        .current_dir(&no_package)
        .output()
        .expect("could not run lsaca");
    assert_eq!(output.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("needs a package"),
        "expected a package discovery error: {:?}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn add_reports_a_conflicting_dependency_and_remove_reports_missing_ones() {
    let dir = unique_dir("dependency-conflict");
    for name in ["util", "other"] {
        create_package(
            &dir.join(name),
            &format!("[package]\nname = \"{}\"\nversion = \"0.1.0\"\n", name),
            &[("src/lib.ls", "")],
        );
    }
    let app = dir.join("app");
    let original = "[package]\nname = \"app\"\nversion = \"0.1.0\"\n\n[dependencies]\nutil = { path = \"../util\" }\n";
    create_package(&app, original, &[("src/main.ls", "fn main() {}\n")]);
    let conflict = lsaca()
        .args(["add", "util", "--path", "../other"])
        .current_dir(&app)
        .output()
        .expect("could not run lsaca");
    assert_eq!(conflict.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&conflict.stderr)
            .contains("already declared with a different path"),
        "unexpected conflict error: {:?}",
        String::from_utf8_lossy(&conflict.stderr)
    );
    assert_eq!(
        fs::read_to_string(app.join("lsaca.toml")).expect("could not read lsaca.toml"),
        original
    );

    let missing = lsaca()
        .args(["remove", "other"])
        .current_dir(&app)
        .output()
        .expect("could not run lsaca");
    assert_eq!(missing.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&missing.stderr).contains("is not declared"),
        "unexpected missing-dependency error: {:?}",
        String::from_utf8_lossy(&missing.stderr)
    );
    for arguments in [
        vec!["remove"],
        vec!["remove", "util", "other"],
        vec!["remove", "--force", "util"],
    ] {
        let output = lsaca()
            .args(&arguments)
            .current_dir(&app)
            .output()
            .expect("could not run lsaca");
        assert_eq!(
            output.status.code(),
            Some(2),
            "lsaca {:?} should be a usage error",
            arguments
        );
    }
}

#[test]
fn add_from_a_subdirectory_preserves_crlf_line_endings() {
    let dir = unique_dir("dependency-crlf");
    create_package(
        &dir.join("util"),
        "[package]\nname = \"util\"\nversion = \"0.1.0\"\n",
        &[("src/lib.ls", "")],
    );
    let app = dir.join("app");
    create_package(
        &app,
        "[package]\r\nname = \"app\"\r\nversion = \"0.1.0\"\r\n",
        &[("src/main.ls", "fn main() {}\n")],
    );
    let output = lsaca()
        .args(["add", "util", "--path", "../../util"])
        .current_dir(app.join("src"))
        .output()
        .expect("could not run lsaca");
    assert_eq!(
        output.status.code(),
        Some(0),
        "lsaca add from a subdirectory failed: {:?}",
        String::from_utf8_lossy(&output.stderr)
    );
    let expected = "[package]\r\nname = \"app\"\r\nversion = \"0.1.0\"\r\n\r\n[dependencies]\r\nutil = { path = \"../util\" }\r\n";
    assert_eq!(
        fs::read_to_string(app.join("lsaca.toml")).expect("could not read lsaca.toml"),
        expected
    );
}
