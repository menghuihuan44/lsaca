//! The lsaca command line interface: compile, build and run source files or
//! packages.

use std::collections::HashSet;
use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

use lsaca::codegen::CodegenOptions;
use lsaca::diag::Diagnostics;
use lsaca::driver::{self, BuildOptions, Frontend, LoadError};
use lsaca::package;
use lsaca::span::{SourceFile, SourceMap};

const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Published documentation site for this version of the language.
const DOCS_URL: &str = "https://menghuihuan44.github.io/lsaca/";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match dispatch(&args) {
        Ok(code) => ExitCode::from(code),
        Err(Cli::Help(topic)) => {
            match topic {
                Some(topic) => print_command_help(topic),
                None => print_help(),
            }
            ExitCode::from(0)
        }
        Err(Cli::Usage(message)) => {
            eprintln!("lsaca: {}", message);
            eprintln!("lsaca: run 'lsaca help' for usage");
            ExitCode::from(2)
        }
        Err(Cli::Failure(message)) => {
            eprintln!("lsaca: {}", message);
            ExitCode::from(1)
        }
    }
}

/// Errors that end a command early.
enum Cli {
    /// Print help and exit successfully: the overview for None, or the focused
    /// page for a command name (--help, or 'help <command>').
    Help(Option<&'static str>),
    /// Bad usage: exit code 2.
    Usage(String),
    /// Compile, build or test failure: exit code 1.
    Failure(String),
}

impl From<io::Error> for Cli {
    fn from(error: io::Error) -> Cli {
        Cli::Failure(error.to_string())
    }
}

type CliResult = Result<u8, Cli>;

fn dispatch(args: &[String]) -> CliResult {
    let Some(first) = args.first() else {
        print_help();
        return Ok(2);
    };
    match first.as_str() {
        "run" => command_run(&args[1..]),
        "build" => command_build(&args[1..]),
        "emit-c" => command_emit_c(&args[1..]),
        "check" => command_check(&args[1..]),
        "test" => command_test(&args[1..]),
        "fmt" => command_fmt(&args[1..]),
        "new" => command_new(&args[1..]),
        "init" => command_init(&args[1..]),
        "add" => command_add(&args[1..]),
        "remove" => command_remove(&args[1..]),
        "tree" => command_tree(&args[1..]),
        "clean" => command_clean(&args[1..]),
        "doc" => command_doc(&args[1..]),
        "version" | "--version" | "-V" => command_version(&args[1..]),
        "help" => command_help(&args[1..]),
        "--help" | "-h" => {
            reject_extra_args("help", &args[1..])?;
            print_help();
            Ok(0)
        }
        other if other.ends_with(".ls") => command_run(args),
        other => Err(Cli::Usage(format!("unknown command '{}'", other))),
    }
}

/// Reject arguments for a command that takes none (version and help).
fn reject_extra_args(command: &str, args: &[String]) -> Result<(), Cli> {
    if let Some(arg) = args.first() {
        return Err(Cli::Usage(format!(
            "unexpected argument '{}' for 'lsaca {}'",
            arg, command
        )));
    }
    Ok(())
}

/// Canonical help topic for a command name, or None for an unknown command.
fn help_topic(command: &str) -> Option<&'static str> {
    match command {
        "run" => Some("run"),
        "build" => Some("build"),
        "emit-c" => Some("emit-c"),
        "check" => Some("check"),
        "test" => Some("test"),
        "fmt" => Some("fmt"),
        "new" => Some("new"),
        "init" => Some("init"),
        "add" => Some("add"),
        "remove" => Some("remove"),
        "tree" => Some("tree"),
        "clean" => Some("clean"),
        "doc" => Some("doc"),
        "version" => Some("version"),
        "help" => Some("help"),
        _ => None,
    }
}

/// Print the version, or the focused help page when --help is given.
fn command_version(args: &[String]) -> CliResult {
    if args.len() == 1 && matches!(args[0].as_str(), "--help" | "-h") {
        print_command_help("version");
        return Ok(0);
    }
    reject_extra_args("version", args)?;
    println!("lsaca {}", VERSION);
    Ok(0)
}

/// Print the overview, or the focused page for one command.
fn command_help(args: &[String]) -> CliResult {
    if let Some(extra) = args.get(1) {
        return Err(Cli::Usage(format!(
            "unexpected argument '{}' for 'lsaca help'",
            extra
        )));
    }
    match args.first().map(String::as_str) {
        None => {
            print_help();
            Ok(0)
        }
        Some("--help" | "-h") => {
            print_command_help("help");
            Ok(0)
        }
        Some(argument) if argument.starts_with('-') => Err(Cli::Usage(format!(
            "unexpected argument '{}' for 'lsaca help'",
            argument
        ))),
        Some(command) => match help_topic(command) {
            Some(topic) => {
                print_command_help(topic);
                Ok(0)
            }
            None => Err(Cli::Usage(format!("unknown command '{}'", command))),
        },
    }
}

/// Parsed command line options shared by every command.
///
/// The input file is optional: when it is missing, run/build/emit-c/check
/// operate on the package whose lsaca.toml is the nearest one walking up from
/// the current directory.
struct Options {
    file: Option<PathBuf>,
    release: bool,
    verbose: bool,
    out: Option<PathBuf>,
    keep: bool,
    cmake: bool,
    all_targets: bool,
    program_args: Vec<String>,
}

fn parse_options(command: &str, args: &[String]) -> Result<Options, Cli> {
    let mut options = Options {
        file: None,
        release: false,
        verbose: false,
        out: None,
        keep: false,
        cmake: false,
        all_targets: false,
        program_args: Vec::new(),
    };
    let mut index = 0;
    while index < args.len() {
        let arg = &args[index];
        match arg.as_str() {
            "--release" | "-r" => options.release = true,
            "--verbose" | "-v" => options.verbose = true,
            "--keep" => options.keep = true,
            "--all-targets" => {
                if command != "check" && command != "build" {
                    return Err(Cli::Usage(format!(
                        "unknown option '--all-targets' for 'lsaca {}'",
                        command
                    )));
                }
                options.all_targets = true;
            }
            "--cmake" => {
                if command != "run" && command != "build" {
                    return Err(Cli::Usage(format!(
                        "unknown option '--cmake' for 'lsaca {}'",
                        command
                    )));
                }
                options.cmake = true;
            }
            "--help" | "-h" => return Err(Cli::Help(help_topic(command))),
            "-o" | "--out-dir" => {
                index += 1;
                let Some(value) = args.get(index) else {
                    return Err(Cli::Usage(String::from("missing value after -o")));
                };
                options.out = Some(PathBuf::from(value));
            }
            "--" => {
                if command != "run" {
                    return Err(Cli::Usage(String::from(
                        "'--' program arguments are only supported by 'lsaca run'",
                    )));
                }
                options
                    .program_args
                    .extend(args[index + 1..].iter().cloned());
                break;
            }
            other if other.starts_with('-') && other != "-" => {
                return Err(Cli::Usage(format!(
                    "unknown option '{}' for 'lsaca {}'",
                    other, command
                )));
            }
            other => {
                if options.file.is_none() {
                    options.file = Some(PathBuf::from(other));
                } else {
                    return Err(Cli::Usage(format!(
                        "unexpected argument '{}': only one source file may be given (did you mean '-- {}'?)",
                        other, other
                    )));
                }
            }
        }
        index += 1;
    }
    Ok(options)
}

fn command_run(args: &[String]) -> CliResult {
    let options = parse_options("run", args)?;
    let frontend = load_input(&options)?;
    require_binary(&options, &frontend)?;
    let program_name = program_name_for(&options, &frontend);
    let generated = compile_to_c(&frontend, &program_name, &options)?;
    let cache_root = build_cache(&options, &frontend)?;
    let build = BuildOptions::new(program_name.clone())
        .release(options.release)
        .verbose(options.verbose)
        .use_cmake(options.cmake);
    let description = input_description(&options, &frontend);
    let built = driver::build_with_cache(&generated, &build, &cache_root)
        .map_err(|error| Cli::Failure(format!("failed to build {}: {}", description, error)))?;
    if options.verbose || options.keep {
        eprintln!("lsaca: build tree: {}", built.build_dir.display());
    }
    run_program(&built.executable, &options.program_args)
}

fn command_build(args: &[String]) -> CliResult {
    let options = parse_options("build", args)?;
    if options.all_targets {
        return build_all_targets(&options);
    }
    let frontend = load_input(&options)?;
    require_binary(&options, &frontend)?;
    let destination = build_binary(&options, &frontend)?;
    eprintln!("lsaca: built {}", destination.display());
    Ok(0)
}

/// Compile and build the program, returning the executable's destination.
fn build_binary(options: &Options, frontend: &Frontend) -> Result<PathBuf, Cli> {
    let program_name = program_name_for(options, frontend);
    let generated = compile_to_c(frontend, &program_name, options)?;
    let cache_root = build_cache(options, frontend)?;
    let build = BuildOptions::new(program_name.clone())
        .release(options.release)
        .verbose(options.verbose)
        .use_cmake(options.cmake);
    let description = input_description(options, frontend);
    let built = driver::build_with_cache(&generated, &build, &cache_root)
        .map_err(|error| Cli::Failure(format!("failed to build {}: {}", description, error)))?;
    let out_dir = options.out.clone().unwrap_or_else(|| PathBuf::from("."));
    let destination = out_dir.join(executable_file_name(&program_name));
    driver::copy_executable(&built.executable, &destination)?;
    if options.verbose || options.keep {
        eprintln!("lsaca: build tree: {}", built.build_dir.display());
    }
    Ok(destination)
}

/// Build the package executable and every top-level tests/*.ls program without
/// running them. Test binaries stay in the build cache; --out-dir applies to
/// the package executable only.
fn build_all_targets(options: &Options) -> CliResult {
    if options.file.is_some() {
        return Err(Cli::Usage(String::from(
            "'--all-targets' builds every target of a package; do not pass a source file",
        )));
    }
    let current_dir = env::current_dir()?;
    let frontend = load_input(options)?;
    require_binary(options, &frontend)?;
    let package_dir = match package::discover_manifest(&current_dir) {
        Ok(Some(manifest)) => manifest
            .parent()
            .map_or_else(|| PathBuf::from("."), Path::to_path_buf),
        Ok(None) => {
            return Err(Cli::Usage(format!(
                "no lsaca.toml found in {} or its ancestors",
                current_dir.display()
            )));
        }
        Err(error) => return Err(Cli::Failure(error.to_string())),
    };
    let mut targets = 1usize;
    let mut failed = 0usize;
    let root_label = input_description(options, &frontend);
    match build_binary(options, &frontend) {
        Ok(destination) => eprintln!("lsaca: built {}", destination.display()),
        Err(Cli::Failure(message)) => {
            failed += 1;
            eprintln!("lsaca: {}", message);
            eprintln!("lsaca: {}: FAILED", root_label);
        }
        Err(other) => return Err(other),
    }
    let mut tests = Vec::new();
    collect_test_files(&package_dir.join("tests"), &mut tests)?;
    tests.sort();
    for path in &tests {
        targets += 1;
        let relative = path.strip_prefix(&package_dir).unwrap_or(path);
        let label = format!("test '{}'", relative.to_string_lossy().replace('\\', "/"));
        match build_one_test(
            &package_dir,
            path,
            options.release,
            options.verbose,
            options.keep,
        ) {
            Ok(_) => eprintln!("lsaca: {}: ok", label),
            Err(Cli::Failure(message)) => {
                failed += 1;
                eprintln!("lsaca: {}", message);
                eprintln!("lsaca: {}: FAILED", label);
            }
            Err(other) => return Err(other),
        }
    }
    let noun = if targets == 1 { "target" } else { "targets" };
    if failed == 0 {
        eprintln!("lsaca: built {} {}: ok", targets, noun);
        Ok(0)
    } else {
        eprintln!("lsaca: built {} {}: {} failed", targets, noun, failed);
        Ok(1)
    }
}

/// Resolve the build cache, reporting the input that triggered the build.
fn build_cache(options: &Options, frontend: &Frontend) -> Result<PathBuf, Cli> {
    let cache_root = driver::cache_root().map_err(|error| {
        Cli::Failure(format!(
            "failed to build {}: {}",
            input_description(options, frontend),
            error
        ))
    })?;
    if options.verbose {
        eprintln!("lsaca: build cache: {}", cache_root.display());
    }
    Ok(cache_root)
}

fn command_emit_c(args: &[String]) -> CliResult {
    let options = parse_options("emit-c", args)?;
    let frontend = load_input(&options)?;
    // The generated C project is an executable: a library package has no
    // entry point, so only 'check' and 'test' apply to it.
    require_binary(&options, &frontend)?;
    let program_name = program_name_for(&options, &frontend);
    let generated = compile_to_c(&frontend, &program_name, &options)?;
    let default_dir = PathBuf::from(format!("{}_c", program_name));
    let out_dir = options.out.clone().unwrap_or(default_dir);
    driver::write_project(&out_dir, &generated)?;
    let description = input_description(&options, &frontend);
    eprintln!(
        "lsaca: wrote C project for {} to {}",
        description,
        out_dir.display()
    );
    eprintln!(
        "lsaca: build it with: cmake -S {} -B {}/build && cmake --build {}/build",
        out_dir.display(),
        out_dir.display(),
        out_dir.display()
    );
    Ok(0)
}

fn command_check(args: &[String]) -> CliResult {
    let options = parse_options("check", args)?;
    if options.all_targets {
        return check_all_targets(&options);
    }
    let frontend = load_input(&options)?;
    let description = input_description(&options, &frontend);
    match frontend.check_reporting() {
        Ok((_program, warnings)) => {
            print_diagnostics(frontend.sources(), &warnings);
            eprintln!("lsaca: {}: ok", description);
            Ok(0)
        }
        Err(diagnostics) => {
            print_diagnostics(frontend.sources(), &diagnostics);
            Err(Cli::Failure(format!(
                "{}: could not compile {} due to previous error(s)",
                description, description
            )))
        }
    }
}

/// Check the package and every top-level tests/*.ls program without building.
fn check_all_targets(options: &Options) -> CliResult {
    if options.file.is_some() {
        return Err(Cli::Usage(String::from(
            "'--all-targets' checks every target of a package; do not pass a source file",
        )));
    }
    let current_dir = env::current_dir()?;
    let root = load_input(options)?;
    let package_dir = match package::discover_manifest(&current_dir) {
        Ok(Some(manifest)) => manifest
            .parent()
            .map_or_else(|| PathBuf::from("."), Path::to_path_buf),
        Ok(None) => {
            return Err(Cli::Usage(format!(
                "no lsaca.toml found in {} or its ancestors",
                current_dir.display()
            )));
        }
        Err(error) => return Err(Cli::Failure(error.to_string())),
    };
    let mut checked = 1usize;
    let mut failed = 0usize;
    let root_label = input_description(options, &root);
    if !check_one_target(&root, &root_label) {
        failed += 1;
    }
    let mut tests = Vec::new();
    collect_test_files(&package_dir.join("tests"), &mut tests)?;
    tests.sort();
    for path in &tests {
        checked += 1;
        let relative = path.strip_prefix(&package_dir).unwrap_or(path);
        let label = format!("test '{}'", relative.to_string_lossy().replace('\\', "/"));
        match Frontend::load_package_test(&package_dir, path) {
            Ok(frontend) => {
                if !check_one_target(&frontend, &label) {
                    failed += 1;
                }
            }
            Err(LoadError::Io(error)) => {
                failed += 1;
                eprintln!("lsaca: {}: cannot read: {}", label, error);
            }
            Err(other) => {
                failed += 1;
                eprint!("{}", other.render());
                eprintln!("lsaca: {}: FAILED", label);
            }
        }
    }
    let noun = if checked == 1 { "target" } else { "targets" };
    if failed == 0 {
        eprintln!("lsaca: checked {} {}: ok", checked, noun);
        Ok(0)
    } else {
        eprintln!("lsaca: checked {} {}: {} failed", checked, noun, failed);
        Ok(1)
    }
}

/// Check one loaded target and print its status. Returns whether it passed.
fn check_one_target(frontend: &Frontend, label: &str) -> bool {
    match frontend.check_reporting() {
        Ok((_program, warnings)) => {
            print_diagnostics(frontend.sources(), &warnings);
            eprintln!("lsaca: {}: ok", label);
            true
        }
        Err(diagnostics) => {
            print_diagnostics(frontend.sources(), &diagnostics);
            eprintln!("lsaca: {}: FAILED", label);
            false
        }
    }
}

/// Parsed command line options for 'lsaca test'.
struct TestOptions {
    release: bool,
    verbose: bool,
    keep: bool,
    filter: Option<String>,
    skip: Vec<String>,
    exact: bool,
    list: bool,
    no_run: bool,
}

fn parse_test_options(args: &[String]) -> Result<TestOptions, Cli> {
    let mut options = TestOptions {
        release: false,
        verbose: false,
        keep: false,
        filter: None,
        skip: Vec::new(),
        exact: false,
        list: false,
        no_run: false,
    };
    let mut index = 0;
    while index < args.len() {
        let arg = &args[index];
        if let Some(value) = arg.strip_prefix("--filter=") {
            options.filter = Some(value.to_string());
            index += 1;
            continue;
        }
        if let Some(value) = arg.strip_prefix("--skip=") {
            options.skip.push(value.to_string());
            index += 1;
            continue;
        }
        match arg.as_str() {
            "--release" | "-r" => options.release = true,
            "--verbose" | "-v" => options.verbose = true,
            "--keep" => options.keep = true,
            "--list" => options.list = true,
            "--no-run" => options.no_run = true,
            "--exact" => options.exact = true,
            "--help" | "-h" => return Err(Cli::Help(Some("test"))),
            "--filter" => {
                index += 1;
                let Some(value) = args.get(index) else {
                    return Err(Cli::Usage(String::from("missing value after '--filter'")));
                };
                options.filter = Some(value.clone());
            }
            "--skip" => {
                index += 1;
                let Some(value) = args.get(index) else {
                    return Err(Cli::Usage(String::from("missing value after '--skip'")));
                };
                options.skip.push(value.clone());
            }
            other if other.starts_with('-') && other != "-" => {
                return Err(Cli::Usage(format!(
                    "unknown option '{}' for 'lsaca test'",
                    other
                )));
            }
            other => {
                return Err(Cli::Usage(format!(
                    "unexpected argument '{}': 'lsaca test' takes no source file; tests live in tests/*.ls",
                    other
                )));
            }
        }
        index += 1;
    }
    Ok(options)
}

/// Run every top-level tests/*.ls program of the package found from the
/// current directory.
fn command_test(args: &[String]) -> CliResult {
    let options = parse_test_options(args)?;
    let current_dir = env::current_dir()?;
    let manifest = match package::discover_manifest(&current_dir) {
        Ok(Some(manifest)) => manifest,
        Ok(None) => {
            return Err(Cli::Usage(format!(
                "'lsaca test' needs a package: no lsaca.toml found in {} or its ancestors",
                current_dir.display()
            )));
        }
        Err(error) => return Err(Cli::Failure(error.to_string())),
    };
    let package_dir = manifest
        .parent()
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf);
    let tests_dir = package_dir.join("tests");
    let mut tests = Vec::new();
    collect_test_files(&tests_dir, &mut tests)?;
    tests.sort();
    let discovered = tests.len();
    let filter = options.filter.as_deref();
    tests.retain(|path| {
        let stem = test_stem(path);
        let selected = match filter {
            Some(filter) => {
                if options.exact {
                    stem == filter
                } else {
                    stem.contains(filter)
                }
            }
            None => true,
        };
        selected && !options.skip.iter().any(|skip| stem.contains(skip.as_str()))
    });
    let filtered = discovered - tests.len();
    if options.list {
        for path in &tests {
            println!("{}: test", test_name(path));
        }
        return Ok(0);
    }
    let total = tests.len();
    let noun = if total == 1 { "test" } else { "tests" };
    if options.no_run {
        println!("compiling {} {}", total, noun);
    } else {
        println!("running {} {}", total, noun);
    }
    println!();
    let mut passed = 0usize;
    let mut compiled = 0usize;
    let mut failed = 0usize;
    for path in &tests {
        let name = test_name(path);
        print!("test {} ... ", name);
        io::stdout().flush()?;
        let outcome = if options.no_run {
            build_one_test(
                &package_dir,
                path,
                options.release,
                options.verbose,
                options.keep,
            )
            .map(|_| ())
        } else {
            run_one_test(&package_dir, path, &options)
        };
        match outcome {
            Ok(()) => {
                if options.no_run {
                    println!("compiled");
                    compiled += 1;
                } else {
                    println!("ok");
                    passed += 1;
                }
            }
            Err(Cli::Failure(message)) => {
                println!("FAILED");
                eprintln!("lsaca: {}", message);
                failed += 1;
            }
            Err(other) => return Err(other),
        }
    }
    let status = if failed == 0 { "ok" } else { "FAILED" };
    println!();
    if options.no_run {
        println!(
            "test result: {}. {} compiled; {} failed; 0 ignored; {} filtered out",
            status, compiled, failed, filtered
        );
    } else {
        println!(
            "test result: {}. {} passed; {} failed; 0 ignored; {} filtered out",
            status, passed, failed, filtered
        );
    }
    Ok(if failed == 0 { 0 } else { 1 })
}

/// Compile and build one test program, returning its executable.
fn build_one_test(
    package_dir: &Path,
    test_file: &Path,
    release: bool,
    verbose: bool,
    keep: bool,
) -> Result<PathBuf, Cli> {
    let frontend =
        Frontend::load_package_test(package_dir, test_file).map_err(|error| match &error {
            LoadError::Io(io_error) => {
                Cli::Failure(format!("cannot read {}: {}", test_file.display(), io_error))
            }
            other => Cli::Failure(other.render().trim_end().to_string()),
        })?;
    let name = test_name(test_file);
    let compile_options = Options {
        file: Some(test_file.to_path_buf()),
        release,
        verbose,
        out: None,
        keep,
        cmake: false,
        all_targets: false,
        program_args: Vec::new(),
    };
    let generated = compile_to_c(&frontend, &name, &compile_options)?;
    let cache_root = build_cache(&compile_options, &frontend)?;
    let build = BuildOptions::new(name.clone())
        .release(release)
        .verbose(verbose);
    let built = driver::build_with_cache(&generated, &build, &cache_root).map_err(|error| {
        Cli::Failure(format!(
            "failed to build {}: {}",
            test_file.display(),
            error
        ))
    })?;
    if verbose || keep {
        eprintln!("lsaca: build tree: {}", built.build_dir.display());
    }
    Ok(built.executable)
}

/// Compile, build and execute one test program, capturing its output.
fn run_one_test(package_dir: &Path, test_file: &Path, options: &TestOptions) -> Result<(), Cli> {
    let name = test_name(test_file);
    let executable = build_one_test(
        package_dir,
        test_file,
        options.release,
        options.verbose,
        options.keep,
    )?;
    let output = Command::new(&executable)
        .stdin(Stdio::null())
        .output()
        .map_err(|error| {
            Cli::Failure(format!("failed to run {}: {}", executable.display(), error))
        })?;
    if output.status.success() {
        return Ok(());
    }
    let mut message = format!("test {} failed with {}", name, output.status);
    if !output.stdout.is_empty() {
        message.push_str("\nstdout:\n");
        message.push_str(&String::from_utf8_lossy(&output.stdout));
    }
    if !output.stderr.is_empty() {
        message.push_str("\nstderr:\n");
        message.push_str(&String::from_utf8_lossy(&output.stderr));
    }
    Err(Cli::Failure(message))
}

/// Collect the .ls files directly inside a package's tests directory.
fn collect_test_files(directory: &Path, files: &mut Vec<PathBuf>) -> Result<(), Cli> {
    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(Cli::from(error)),
    };
    for entry in entries {
        let path = entry.map_err(Cli::from)?.path();
        if path.is_file() && path.extension().is_some_and(|extension| extension == "ls") {
            files.push(path);
        }
    }
    Ok(())
}

fn test_stem(path: &Path) -> String {
    path.file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_else(|| String::from("test"))
}

fn test_name(path: &Path) -> String {
    sanitize_program_name(&format!("test_{}", test_stem(path)))
}

/// Parsed command line options for 'lsaca fmt'.
struct FmtOptions {
    /// File or directory to format; the current directory when absent.
    target: PathBuf,
    check: bool,
    stdout: bool,
}

fn parse_fmt_options(args: &[String]) -> Result<FmtOptions, Cli> {
    let mut target: Option<PathBuf> = None;
    let mut check = false;
    let mut stdout = false;
    for arg in args {
        match arg.as_str() {
            "-h" | "--help" => return Err(Cli::Help(Some("fmt"))),
            "--check" => check = true,
            "--stdout" => stdout = true,
            other if other.starts_with('-') && other != "-" => {
                return Err(Cli::Usage(format!(
                    "unknown option '{}' for 'lsaca fmt'",
                    other
                )));
            }
            other => {
                if target.is_some() {
                    return Err(Cli::Usage(format!(
                        "unexpected argument '{}': 'lsaca fmt' takes one file or directory",
                        other
                    )));
                }
                target = Some(PathBuf::from(other));
            }
        }
    }
    if check && stdout {
        return Err(Cli::Usage(
            "'lsaca fmt' accepts either --check or --stdout, not both".to_string(),
        ));
    }
    Ok(FmtOptions {
        target: target.unwrap_or_else(|| PathBuf::from(".")),
        check,
        stdout,
    })
}

/// Format one source file, or every module of the package containing the target.
///
/// A file is only rewritten when it parses cleanly: a syntax error leaves the
/// original bytes untouched and reports the usual diagnostics. With --check the
/// command reports which files would change and exits with 1 in that case;
/// with --stdout the formatted text goes to standard output instead of the
/// file (single-file mode only).
///
/// When the target is a directory, the nearest lsaca.toml is discovered and
/// every .ls file under that package's src directory is formatted. All modules
/// are validated before anything is written, so a broken module never leaves a
/// package half formatted.
fn command_fmt(args: &[String]) -> CliResult {
    let options = parse_fmt_options(args)?;
    let is_directory = fs::metadata(&options.target)
        .map(|metadata| metadata.is_dir())
        .unwrap_or(false);
    if is_directory {
        if options.stdout {
            return Err(Cli::Usage(
                "'--stdout' formats a single file; a directory formats a whole package".to_string(),
            ));
        }
        return format_package(&options);
    }
    format_single_file(&options)
}

/// Format a single file given on the command line.
fn format_single_file(options: &FmtOptions) -> CliResult {
    let path = &options.target;
    let source = fs::read_to_string(path)
        .map_err(|error| Cli::Failure(format!("failed to read {}: {}", path.display(), error)))?;
    validate_source(path, &source)?;
    let formatted = lsaca::fmt::format_source(&source);
    if options.stdout {
        print!("{}", formatted);
        return Ok(0);
    }
    if formatted == source {
        return Ok(0);
    }
    if options.check {
        eprintln!("lsaca: would format {}", path.display());
        return Ok(1);
    }
    fs::write(path, formatted.as_bytes())
        .map_err(|error| Cli::Failure(format!("failed to write {}: {}", path.display(), error)))?;
    Ok(0)
}

/// Format every module of the package containing the fmt target directory.
fn format_package(options: &FmtOptions) -> CliResult {
    let Some(manifest) = package::discover_manifest(&options.target)? else {
        return Err(Cli::Usage(format!(
            "'lsaca fmt' needs a file or a directory inside a package: no lsaca.toml found in {} or its ancestors",
            options.target.display()
        )));
    };
    let package_dir = manifest
        .parent()
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf);
    let source_root = package_dir.join("src");
    let mut files = Vec::new();
    collect_source_files(&source_root, &mut files)?;
    files.sort();
    if files.is_empty() {
        return Err(Cli::Failure(format!(
            "no .ls source files found under {}",
            display_relative(&source_root)
        )));
    }
    // Validate every module before touching any file, so a syntax error never
    // leaves the package partially formatted.
    let mut invalid = false;
    for path in &files {
        let source = fs::read_to_string(path).map_err(|error| {
            Cli::Failure(format!("failed to read {}: {}", path.display(), error))
        })?;
        if validate_source(path, &source).is_err() {
            invalid = true;
        }
    }
    if invalid {
        return Err(Cli::Failure(format!(
            "{}: could not be formatted due to previous error(s)",
            display_relative(&package_dir)
        )));
    }
    let mut changed: Vec<(PathBuf, String)> = Vec::new();
    for path in &files {
        let source = fs::read_to_string(path).map_err(|error| {
            Cli::Failure(format!("failed to read {}: {}", path.display(), error))
        })?;
        let formatted = lsaca::fmt::format_source(&source);
        if formatted != source {
            changed.push((path.clone(), formatted));
        }
    }
    if options.check {
        for (path, _) in &changed {
            eprintln!("lsaca: would format {}", display_relative(path));
        }
        return Ok(if changed.is_empty() { 0 } else { 1 });
    }
    for (path, text) in &changed {
        fs::write(path, text.as_bytes()).map_err(|error| {
            Cli::Failure(format!("failed to write {}: {}", path.display(), error))
        })?;
    }
    let noun = if changed.len() == 1 { "file" } else { "files" };
    eprintln!(
        "lsaca: formatted {} {} in {}",
        changed.len(),
        noun,
        display_relative(&package_dir)
    );
    Ok(0)
}

/// Check that a source file lexes and parses before it is reformatted.
fn validate_source(path: &Path, source: &str) -> Result<(), Cli> {
    let file = SourceFile::new(path.display().to_string(), source.to_string());
    let (tokens, mut diagnostics) = lsaca::lexer::tokenize_file(&file);
    let (_, parse_diagnostics) = lsaca::parser::parse(&tokens, &file);
    diagnostics.extend(parse_diagnostics);
    if diagnostics.has_errors() {
        eprint!("{}", diagnostics.render(&file));
        return Err(Cli::Failure(format!(
            "{}: could not be formatted due to previous error(s)",
            path.display()
        )));
    }
    Ok(())
}

/// Collect .ls files below a directory in a deterministic order.
fn collect_source_files(directory: &Path, files: &mut Vec<PathBuf>) -> Result<(), Cli> {
    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(Cli::from(error)),
    };
    let mut paths = Vec::new();
    for entry in entries {
        paths.push(entry.map_err(Cli::from)?.path());
    }
    paths.sort();
    for path in paths {
        if path.is_dir() {
            collect_source_files(&path, files)?;
        } else if path.extension().is_some_and(|extension| extension == "ls") {
            files.push(path);
        }
    }
    Ok(())
}

/// Path shown in fmt messages: relative to the current directory when
/// possible and always with forward slashes.
fn display_relative(path: &Path) -> String {
    let relative = env::current_dir()
        .ok()
        .and_then(|cwd| path.strip_prefix(&cwd).ok().map(Path::to_path_buf))
        .unwrap_or_else(|| path.to_path_buf());
    relative.to_string_lossy().replace('\\', "/")
}
/// What kind of package 'new' and 'init' create.
#[derive(Clone, Copy, PartialEq, Eq)]
enum PackageKind {
    Binary,
    Library,
}

impl PackageKind {
    fn noun(self) -> &'static str {
        match self {
            PackageKind::Binary => "binary",
            PackageKind::Library => "library",
        }
    }

    fn root_file(self) -> &'static str {
        match self {
            PackageKind::Binary => "main.ls",
            PackageKind::Library => "lib.ls",
        }
    }

    fn starter_source(self) -> &'static str {
        match self {
            PackageKind::Binary => "fn main() {\n    println!(\"Hello, world!\");\n}\n",
            PackageKind::Library => {
                "pub fn add(left: i64, right: i64) -> i64 {\n    left + right\n}\n"
            }
        }
    }

    fn next_command(self) -> &'static str {
        match self {
            PackageKind::Binary => "lsaca run",
            PackageKind::Library => "lsaca check",
        }
    }
}

/// The options shared by 'lsaca new' and 'lsaca init'.
struct PackageOptions {
    destination: Option<PathBuf>,
    kind: PackageKind,
    name: Option<String>,
}

/// Parse the options shared by 'lsaca new' and 'lsaca init'. Both commands take
/// at most one directory, an optional --lib and an optional explicit --name.
fn parse_package_options(
    help: &'static str,
    command: &str,
    args: &[String],
) -> Result<PackageOptions, Cli> {
    let mut options = PackageOptions {
        destination: None,
        kind: PackageKind::Binary,
        name: None,
    };
    let mut index = 0;
    while index < args.len() {
        let argument = args[index].as_str();
        match argument {
            "--help" | "-h" => return Err(Cli::Help(Some(help))),
            "--lib" => options.kind = PackageKind::Library,
            "--name" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(Cli::Usage(format!(
                        "option '--name' requires a value for 'lsaca {}'",
                        command
                    )));
                };
                if value.starts_with('-') {
                    return Err(Cli::Usage(format!(
                        "option '--name' requires a value for 'lsaca {}'",
                        command
                    )));
                }
                options.name = Some(explicit_package_name(value)?);
                index += 2;
                continue;
            }
            other if other.starts_with('-') && other != "-" => {
                return Err(Cli::Usage(format!(
                    "unknown option '{}' for 'lsaca {}'",
                    other, command
                )));
            }
            other => {
                if options.destination.is_some() {
                    return Err(Cli::Usage(format!(
                        "unexpected argument '{}': 'lsaca {}' takes one directory",
                        other, command
                    )));
                }
                options.destination = Some(PathBuf::from(other));
            }
        }
        index += 1;
    }
    Ok(options)
}

/// Create a new package: lsaca.toml plus the source root.
fn command_new(args: &[String]) -> CliResult {
    let options = parse_package_options("new", "new", args)?;
    let Some(destination) = options.destination else {
        return Err(Cli::Usage(String::from(
            "no directory given for 'lsaca new'",
        )));
    };
    create_package(&destination, options.kind, options.name.as_deref())?;
    Ok(0)
}

fn create_package(destination: &Path, kind: PackageKind, name: Option<&str>) -> Result<(), Cli> {
    if destination.exists() {
        if !destination.is_dir() {
            return Err(Cli::Failure(format!(
                "cannot create a package at {}: the path exists and is not a directory",
                destination.display()
            )));
        }
        let mut entries = fs::read_dir(destination).map_err(Cli::from)?;
        if entries.next().is_some() {
            return Err(Cli::Failure(format!(
                "cannot create a package at {}: the directory already exists and is not empty",
                destination.display()
            )));
        }
    }
    let name = match name {
        Some(name) => name.to_string(),
        None => {
            let raw_name = destination
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .ok_or_else(|| {
                    Cli::Failure(format!(
                        "cannot derive a package name from {}",
                        destination.display()
                    ))
                })?;
            package_identifier(&raw_name)?
        }
    };
    write_package_files(destination, &name, kind)?;
    eprintln!(
        "lsaca: created {} package '{}' in {}",
        kind.noun(),
        name,
        destination.display()
    );
    eprintln!(
        "lsaca: next: cd {} && {}",
        destination.display(),
        kind.next_command()
    );
    Ok(())
}

/// Create a package skeleton in an existing directory.
fn command_init(args: &[String]) -> CliResult {
    let options = parse_package_options("init", "init", args)?;
    let destination = match options.destination {
        Some(destination) => destination,
        None => env::current_dir().map_err(|error| {
            Cli::Failure(format!("cannot determine the current directory: {}", error))
        })?,
    };
    init_package(&destination, options.kind, options.name.as_deref())?;
    Ok(0)
}

fn init_package(destination: &Path, kind: PackageKind, name: Option<&str>) -> Result<(), Cli> {
    if !destination.is_dir() {
        return Err(Cli::Failure(format!(
            "cannot initialise a package in {}: the path does not exist or is not a directory",
            destination.display()
        )));
    }
    let manifest = destination.join("lsaca.toml");
    if manifest.exists() {
        return Err(Cli::Failure(format!(
            "cannot initialise a package in {}: {} already exists",
            destination.display(),
            manifest.display()
        )));
    }
    for root in ["lib.ls", "main.ls"] {
        let source = destination.join("src").join(root);
        if source.exists() {
            return Err(Cli::Failure(format!(
                "cannot initialise a package in {}: {} already exists",
                destination.display(),
                source.display()
            )));
        }
    }
    let absolute = fs::canonicalize(destination).map_err(|error| {
        Cli::Failure(format!(
            "cannot resolve {}: {}",
            destination.display(),
            error
        ))
    })?;
    let name = match name {
        Some(name) => name.to_string(),
        None => {
            let raw_name = absolute
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .ok_or_else(|| {
                    Cli::Failure(format!(
                        "cannot derive a package name from {}",
                        destination.display()
                    ))
                })?;
            package_identifier(&raw_name)?
        }
    };
    write_package_files(destination, &name, kind)?;
    eprintln!(
        "lsaca: created {} package '{}' in {}",
        kind.noun(),
        name,
        destination.display()
    );
    let cwd = env::current_dir()
        .ok()
        .and_then(|cwd| fs::canonicalize(cwd).ok());
    if cwd.as_deref() == Some(absolute.as_path()) {
        eprintln!("lsaca: next: {}", kind.next_command());
    } else {
        eprintln!(
            "lsaca: next: cd {} && {}",
            destination.display(),
            kind.next_command()
        );
    }
    Ok(())
}

/// Write the manifest and source root shared by 'new' and 'init'.
fn write_package_files(destination: &Path, name: &str, kind: PackageKind) -> Result<(), Cli> {
    let source_dir = destination.join("src");
    fs::create_dir_all(&source_dir).map_err(|error| {
        Cli::Failure(format!(
            "cannot create {}: {}",
            destination.display(),
            error
        ))
    })?;
    let manifest = format!("[package]\nname = \"{}\"\nversion = \"0.1.0\"\n", name);
    fs::write(destination.join("lsaca.toml"), manifest)
        .map_err(|error| Cli::Failure(format!("cannot write lsaca.toml: {}", error)))?;
    let source = source_dir.join(kind.root_file());
    fs::write(&source, kind.starter_source())
        .map_err(|error| Cli::Failure(format!("cannot write {}: {}", source.display(), error)))?;
    Ok(())
}

/// Options of 'lsaca add'.
struct AddOptions {
    /// Dependency name, which is also the import name in lsaca code.
    name: String,
    /// Path of the dependency package, relative to the current directory.
    path: PathBuf,
}

/// Parse 'lsaca add <NAME> --path <DIR>'.
fn parse_add_options(args: &[String]) -> Result<AddOptions, Cli> {
    let mut name: Option<String> = None;
    let mut path: Option<PathBuf> = None;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--help" | "-h" => return Err(Cli::Help(Some("add"))),
            "--path" => {
                index += 1;
                let Some(value) = args.get(index) else {
                    return Err(Cli::Usage(String::from("missing value after --path")));
                };
                if path.is_some() {
                    return Err(Cli::Usage(String::from("--path may be given only once")));
                }
                path = Some(PathBuf::from(value));
            }
            other if other.starts_with('-') => {
                return Err(Cli::Usage(format!(
                    "unknown option '{}' for 'lsaca add'",
                    other
                )));
            }
            other => {
                if name.is_some() {
                    return Err(Cli::Usage(format!(
                        "unexpected argument '{}': 'lsaca add' takes one dependency name",
                        other
                    )));
                }
                name = Some(other.to_string());
            }
        }
        index += 1;
    }
    let Some(name) = name else {
        return Err(Cli::Usage(String::from(
            "no dependency name given for 'lsaca add'",
        )));
    };
    let Some(path) = path else {
        return Err(Cli::Usage(String::from(
            "missing --path <DIR> for 'lsaca add'",
        )));
    };
    Ok(AddOptions { name, path })
}

/// Add a path dependency to the nearest package manifest.
fn command_add(args: &[String]) -> CliResult {
    let options = parse_add_options(args)?;
    if let Some(message) = package::dependency_name_error(&options.name) {
        return Err(Cli::Usage(message));
    }
    let manifest_path = dependency_manifest("add")?;
    let manifest_name = manifest_path_string(&manifest_path);
    let package_dir = manifest_path
        .parent()
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf);
    let dependency_dir = resolve_dependency_directory(&options.name, &options.path)?;
    if dependency_dir == package_dir {
        return Err(Cli::Failure(format!(
            "cannot add dependency '{}': a package cannot depend on itself",
            options.name
        )));
    }
    let (text, manifest) = read_dependency_manifest(&manifest_path)?;
    if let Some(existing) = manifest
        .dependencies
        .iter()
        .find(|dependency| dependency.name == options.name)
    {
        if existing.path == dependency_dir {
            eprintln!(
                "lsaca: dependency '{}' is already declared in {}; nothing to do",
                options.name, manifest_name
            );
            return Ok(0);
        }
        return Err(Cli::Failure(format!(
            "dependency '{}' is already declared with a different path; run 'lsaca remove {}' first",
            options.name, options.name
        )));
    }
    verify_dependency_package(&options.name, &dependency_dir)?;
    let relative = relative_dependency_path(&package_dir, &dependency_dir);
    if relative.as_os_str().is_empty() {
        return Err(Cli::Failure(format!(
            "cannot add dependency '{}': a package cannot depend on itself",
            options.name
        )));
    }
    let stored_path = manifest_path_string(&relative);
    let newline = manifest_newline(&text);
    let entry = format!(
        "{} = {{ path = \"{}\" }}",
        options.name,
        escape_manifest_path(&stored_path)?
    );
    let updated = match dependency_section_offset(&text) {
        Some(offset) => insert_manifest_line(&text, offset, &entry, newline),
        None => append_dependency_section(&text, &entry, newline),
    };
    write_manifest_checked(&manifest_path, &text, &updated)?;
    eprintln!(
        "lsaca: added dependency '{}' (path '{}') to {}",
        options.name, stored_path, manifest_name
    );
    Ok(0)
}

/// Parse 'lsaca remove <NAME>'.
fn parse_remove_name(args: &[String]) -> Result<String, Cli> {
    let mut name: Option<String> = None;
    for arg in args {
        match arg.as_str() {
            "--help" | "-h" => return Err(Cli::Help(Some("remove"))),
            other if other.starts_with('-') => {
                return Err(Cli::Usage(format!(
                    "unknown option '{}' for 'lsaca remove'",
                    other
                )));
            }
            other => {
                if name.is_some() {
                    return Err(Cli::Usage(format!(
                        "unexpected argument '{}': 'lsaca remove' takes one dependency name",
                        other
                    )));
                }
                name = Some(other.to_string());
            }
        }
    }
    name.ok_or_else(|| Cli::Usage(String::from("no dependency name given for 'lsaca remove'")))
}

/// Remove a path dependency from the nearest package manifest.
fn command_remove(args: &[String]) -> CliResult {
    let name = parse_remove_name(args)?;
    let manifest_path = dependency_manifest("remove")?;
    let manifest_name = manifest_path_string(&manifest_path);
    let (text, manifest) = read_dependency_manifest(&manifest_path)?;
    if !manifest
        .dependencies
        .iter()
        .any(|dependency| dependency.name == name)
    {
        return Err(Cli::Failure(format!(
            "dependency '{}' is not declared in {}",
            name, manifest_name
        )));
    }
    let Some((start, end)) = dependency_line_range(&text, &name) else {
        return Err(Cli::Failure(format!(
            "could not locate the declaration of dependency '{}' in {}",
            name, manifest_name
        )));
    };
    let updated = format!("{}{}", &text[..start], &text[end..]);
    write_manifest_checked(&manifest_path, &text, &updated)?;
    eprintln!(
        "lsaca: removed dependency '{}' from {}",
        name, manifest_name
    );
    Ok(0)
}

/// Print the resolved package dependency tree.
fn command_tree(args: &[String]) -> CliResult {
    let depth = parse_tree_depth(args)?;
    let manifest_path = dependency_manifest("tree")?;
    let mut sources = SourceMap::new();
    let mut diagnostics = Diagnostics::new();
    let Some(graph) = package::resolve(&manifest_path, &mut sources, &mut diagnostics) else {
        eprint!("{}", diagnostics.render(&sources));
        return Err(Cli::Failure(format!(
            "could not resolve the package graph for {}",
            manifest_path_string(&manifest_path)
        )));
    };
    let root = &graph.packages[graph.root];
    let mut output = format!("{} v{} (.)\n", root.name, root.version);
    let mut expanded = HashSet::new();
    expanded.insert(graph.root);
    if depth != Some(0) {
        append_tree_children(&graph, graph.root, "", depth, &mut expanded, &mut output);
    }
    print!("{}", output);
    Ok(0)
}

/// Parse the arguments of `lsaca tree`.
///
/// The only option is `--depth <N>`, written separately or as `--depth=N`.
/// It limits how many dependency levels below the root are printed.
fn parse_tree_depth(args: &[String]) -> Result<Option<usize>, Cli> {
    let mut depth = None;
    let mut index = 0;
    while index < args.len() {
        let argument = &args[index];
        if argument == "--help" || argument == "-h" {
            return Err(Cli::Help(Some("tree")));
        }
        let value = if argument == "--depth" {
            let Some(value) = args.get(index + 1) else {
                return Err(Cli::Usage(String::from("'--depth' needs a value")));
            };
            index += 2;
            value
        } else if let Some(value) = argument.strip_prefix("--depth=") {
            index += 1;
            value
        } else {
            return Err(Cli::Usage(format!(
                "unexpected argument '{}': 'lsaca tree' takes only '--depth <N>'",
                argument
            )));
        };
        if depth.is_some() {
            return Err(Cli::Usage(String::from("'--depth' may only be given once")));
        }
        depth = Some(parse_tree_depth_value(value)?);
    }
    Ok(depth)
}

/// Parse a non-negative depth for `lsaca tree --depth`.
fn parse_tree_depth_value(value: &str) -> Result<usize, Cli> {
    value.parse().map_err(|_| {
        Cli::Usage(format!(
            "invalid value '{}' for '--depth': expected a non-negative integer",
            value
        ))
    })
}

/// Append one package's dependencies to a dependency tree.
///
/// `expanded` holds packages whose children were already printed. A package
/// reachable by several paths is printed in full once and marked with (*) on
/// later appearances, so shared dependencies do not repeat their whole
/// subtree. `depth` is the number of levels still allowed below the current
/// package; `None` means unlimited.
fn append_tree_children(
    graph: &package::PackageGraph,
    index: usize,
    prefix: &str,
    depth: Option<usize>,
    expanded: &mut HashSet<usize>,
    output: &mut String,
) {
    let dependencies = &graph.packages[index].dependencies;
    for (position, &child) in dependencies.iter().enumerate() {
        let last = position + 1 == dependencies.len();
        let connector = if last { "\\-- " } else { "+-- " };
        let package = &graph.packages[child];
        let path = tree_display_path(&graph.packages[graph.root].dir, &package.dir);
        let repeated = !expanded.insert(child);
        let suffix = if repeated { " (*)" } else { "" };
        output.push_str(&format!(
            "{}{}{} v{} ({}){}\n",
            prefix, connector, package.name, package.version, path, suffix
        ));
        if !repeated {
            let next_prefix = format!("{}{}", prefix, if last { "    " } else { "|   " });
            if depth.is_none_or(|remaining| remaining > 1) {
                append_tree_children(
                    graph,
                    child,
                    &next_prefix,
                    depth.map(|remaining| remaining - 1),
                    expanded,
                    output,
                );
            }
        }
    }
}

/// Display a package directory relative to the root package.
fn tree_display_path(root: &Path, directory: &Path) -> String {
    if directory == root {
        return String::from(".");
    }
    let relative = relative_dependency_path(root, directory);
    let display = manifest_path_string(&relative);
    if display.is_empty() {
        String::from(".")
    } else {
        display
    }
}

/// Find the nearest lsaca.toml for a dependency command.
fn dependency_manifest(command: &str) -> Result<PathBuf, Cli> {
    let current_dir = env::current_dir()?;
    match package::discover_manifest(&current_dir) {
        Ok(Some(manifest)) => Ok(manifest),
        Ok(None) => Err(Cli::Usage(format!(
            "'lsaca {}' needs a package: no lsaca.toml found in {} or its ancestors",
            command,
            current_dir.display()
        ))),
        Err(error) => Err(Cli::Failure(error.to_string())),
    }
}

/// Resolve and validate the directory of a dependency being added.
fn resolve_dependency_directory(name: &str, path: &Path) -> Result<PathBuf, Cli> {
    let canonical = match fs::canonicalize(path) {
        Ok(path) => path,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Err(Cli::Failure(format!(
                "cannot add dependency '{}': path `{}` does not exist",
                name,
                path.display()
            )));
        }
        Err(error) => {
            return Err(Cli::Failure(format!(
                "cannot add dependency '{}': cannot resolve `{}`: {}",
                name,
                path.display(),
                error
            )));
        }
    };
    if !canonical.is_dir() {
        return Err(Cli::Failure(format!(
            "cannot add dependency '{}': `{}` is not a directory",
            name,
            path.display()
        )));
    }
    if !canonical.join("lsaca.toml").is_file() {
        return Err(Cli::Failure(format!(
            "cannot add dependency '{}': `{}` does not contain lsaca.toml",
            name,
            path.display()
        )));
    }
    Ok(canonical)
}

/// Check that the directory being added is a library package whose package
/// name matches the dependency key.
///
/// lsaca imports a dependency by its package name, not by its key in
/// [dependencies], and has no rename syntax. Accepting a different key would
/// add a dependency that cannot be imported, so the command rejects it.
fn verify_dependency_package(name: &str, directory: &Path) -> Result<(), Cli> {
    let display = manifest_path_string(directory);
    if !directory.join("src/lib.ls").is_file() {
        return Err(Cli::Failure(format!(
            "cannot add dependency '{}': '{}' does not contain src/lib.ls; dependencies must be library packages",
            name, display
        )));
    }
    let manifest_path = directory.join("lsaca.toml");
    let mut sources = SourceMap::new();
    let mut diagnostics = Diagnostics::new();
    let manifest = package::parse_manifest(&manifest_path, &mut sources, &mut diagnostics);
    if !diagnostics.is_empty() {
        eprint!("{}", diagnostics.render(&sources));
    }
    let Some(manifest) = manifest else {
        return Err(Cli::Failure(format!(
            "cannot add dependency '{}': the manifest in '{}' is invalid",
            name, display
        )));
    };
    if manifest.package.name != name {
        return Err(Cli::Failure(format!(
            "cannot add dependency '{}': the package in '{}' is named '{}'; lsaca imports a dependency by its package name and has no rename syntax, so use '{}' as the dependency name",
            name, display, manifest.package.name, manifest.package.name
        )));
    }
    Ok(())
}

/// Read a manifest and parse it, reporting its diagnostics when it is invalid.
fn read_dependency_manifest(path: &Path) -> Result<(String, package::Manifest), Cli> {
    let text = fs::read_to_string(path)
        .map_err(|error| Cli::Failure(format!("cannot read {}: {}", path.display(), error)))?;
    let mut sources = SourceMap::new();
    let mut diagnostics = Diagnostics::new();
    let manifest = package::parse_manifest(path, &mut sources, &mut diagnostics);
    if !diagnostics.is_empty() {
        eprint!("{}", diagnostics.render(&sources));
    }
    match manifest {
        Some(manifest) if diagnostics.is_empty() => Ok((text, manifest)),
        _ => Err(Cli::Failure(format!(
            "cannot update {}: the manifest is invalid",
            path.display()
        ))),
    }
}

/// Write an edited manifest, then parse it again; restore the original bytes
/// and fail when the edit would have produced an invalid manifest.
fn write_manifest_checked(path: &Path, original: &str, updated: &str) -> Result<(), Cli> {
    fs::write(path, updated)
        .map_err(|error| Cli::Failure(format!("cannot write {}: {}", path.display(), error)))?;
    let mut sources = SourceMap::new();
    let mut diagnostics = Diagnostics::new();
    let manifest = package::parse_manifest(path, &mut sources, &mut diagnostics);
    if diagnostics.is_empty() && manifest.is_some() {
        return Ok(());
    }
    let restored = fs::write(path, original);
    if !diagnostics.is_empty() {
        eprint!("{}", diagnostics.render(&sources));
    }
    let suffix = match restored {
        Ok(()) => "the original manifest was restored",
        Err(_) => "the original manifest could not be restored",
    };
    Err(Cli::Failure(format!(
        "refusing to update {}: the edited manifest is invalid; {}",
        path.display(),
        suffix
    )))
}

/// Make `target` relative to the directory `base`.
fn relative_dependency_path(base: &Path, target: &Path) -> PathBuf {
    let base_components: Vec<std::path::Component> = base.components().collect();
    let target_components: Vec<std::path::Component> = target.components().collect();
    let mut common = 0;
    while common < base_components.len()
        && common < target_components.len()
        && base_components[common] == target_components[common]
    {
        common += 1;
    }
    let mut relative = PathBuf::new();
    for component in &base_components[common..] {
        if matches!(component, std::path::Component::Normal(_)) {
            relative.push("..");
        }
    }
    for component in &target_components[common..] {
        relative.push(component.as_os_str());
    }
    relative
}

/// Display a path the way manifests store it: forward slashes, without the
/// Windows verbatim prefix that canonicalization adds.
fn manifest_path_string(path: &Path) -> String {
    let text = path.to_string_lossy().replace('\\', "/");
    text.strip_prefix("//?/")
        .map_or(text.clone(), str::to_string)
}

/// Escape a path for a double-quoted manifest string.
fn escape_manifest_path(path: &str) -> Result<String, Cli> {
    let mut escaped = String::with_capacity(path.len());
    for character in path.chars() {
        match character {
            '\\' => escaped.push_str("\\\\"),
            '"' => escaped.push_str("\\\""),
            '\n' => escaped.push_str("\\n"),
            '\t' => escaped.push_str("\\t"),
            '\r' => {
                return Err(Cli::Failure(String::from(
                    "cannot store a dependency path that contains a carriage return",
                )));
            }
            other => escaped.push(other),
        }
    }
    Ok(escaped)
}

/// The line ending used by a manifest.
fn manifest_newline(text: &str) -> &'static str {
    if text.contains("\r\n") { "\r\n" } else { "\n" }
}

/// One physical line of a manifest. `end` excludes the line ending and a
/// trailing carriage return; `full_end` includes the line ending.
struct ManifestLine {
    start: usize,
    end: usize,
    full_end: usize,
}

fn manifest_lines(text: &str) -> Vec<ManifestLine> {
    let mut lines = Vec::new();
    let mut start = 0;
    while start < text.len() {
        let newline = text[start..].find('\n').map(|offset| start + offset);
        let end = newline.unwrap_or(text.len());
        let end = if end > start && text.as_bytes()[end - 1] == b'\r' {
            end - 1
        } else {
            end
        };
        let full_end = newline.map_or(end, |position| position + 1);
        lines.push(ManifestLine {
            start,
            end,
            full_end,
        });
        if newline.is_none() {
            break;
        }
        start = full_end;
    }
    lines
}

/// Name of a `[table]` header line, if the line is a header.
fn manifest_table_name(line: &str) -> Option<&str> {
    let trimmed = line.trim();
    let rest = trimmed.strip_prefix('[')?;
    let close = rest.find(']')?;
    Some(rest[..close].trim())
}

/// Byte offset immediately after the last meaningful line of an existing
/// `[dependencies]` section, or `None` when the section does not exist.
fn dependency_section_offset(text: &str) -> Option<usize> {
    let lines = manifest_lines(text);
    let header = lines.iter().position(|line| {
        manifest_table_name(&text[line.start..line.end]) == Some("dependencies")
    })?;
    let mut offset = lines[header].full_end;
    for line in &lines[header + 1..] {
        let content = &text[line.start..line.end];
        let trimmed = content.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if trimmed.starts_with('[') {
            break;
        }
        offset = line.full_end;
    }
    Some(offset)
}

/// Insert `entry` on its own line at `offset`.
fn insert_manifest_line(text: &str, offset: usize, entry: &str, newline: &str) -> String {
    let mut updated = String::with_capacity(text.len() + entry.len() + newline.len() * 2);
    updated.push_str(&text[..offset]);
    if offset > 0 && !text[..offset].ends_with('\n') {
        updated.push_str(newline);
    }
    updated.push_str(entry);
    updated.push_str(newline);
    updated.push_str(&text[offset..]);
    updated
}

/// Append a new `[dependencies]` section with one entry.
fn append_dependency_section(text: &str, entry: &str, newline: &str) -> String {
    let mut updated = String::with_capacity(text.len() + entry.len() + 32);
    updated.push_str(text);
    if !updated.is_empty() {
        let mut end = updated.len();
        let mut trailing = 0;
        while end > 0 && updated.as_bytes()[end - 1] == b'\n' {
            trailing += 1;
            end -= 1;
        }
        if trailing == 0 {
            updated.push_str(newline);
            updated.push_str(newline);
        } else if trailing == 1 {
            updated.push_str(newline);
        }
    }
    updated.push_str("[dependencies]");
    updated.push_str(newline);
    updated.push_str(entry);
    updated.push_str(newline);
    updated
}

/// Byte range of the declaration line of dependency `name`.
fn dependency_line_range(text: &str, name: &str) -> Option<(usize, usize)> {
    let lines = manifest_lines(text);
    let mut in_dependencies = false;
    for line in &lines {
        let content = &text[line.start..line.end];
        let trimmed = content.trim();
        if trimmed.starts_with('[') {
            in_dependencies = manifest_table_name(trimmed) == Some("dependencies");
            continue;
        }
        if !in_dependencies || trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let key_end = trimmed
            .find(|character: char| !(character.is_ascii_alphanumeric() || character == '_'))
            .unwrap_or(trimmed.len());
        if &trimmed[..key_end] == name {
            return Some((line.start, line.full_end));
        }
    }
    None
}

/// Remove the compiler build cache used for this machine.
fn command_clean(args: &[String]) -> CliResult {
    let mut verbose = false;
    for arg in args {
        match arg.as_str() {
            "--help" | "-h" => return Err(Cli::Help(Some("clean"))),
            "--verbose" | "-v" => verbose = true,
            other if other.starts_with('-') && other != "-" => {
                return Err(Cli::Usage(format!(
                    "unknown option '{}' for 'lsaca clean'",
                    other
                )));
            }
            other => {
                return Err(Cli::Usage(format!(
                    "unexpected argument '{}': 'lsaca clean' takes no directory",
                    other
                )));
            }
        }
    }
    let Some(cache) = driver::existing_cache_root().map_err(Cli::from)? else {
        println!("lsaca: no build cache found; nothing to remove");
        return Ok(0);
    };
    ensure_cleanable(&cache)?;
    if verbose {
        eprintln!("lsaca: build cache: {}", cache.display());
    }
    let mut removed = 0usize;
    let entries = fs::read_dir(&cache).map_err(|error| {
        Cli::Failure(format!(
            "cannot read build cache {}: {}",
            cache.display(),
            error
        ))
    })?;
    for entry in entries {
        let entry = entry.map_err(|error| {
            Cli::Failure(format!(
                "cannot read build cache {}: {}",
                cache.display(),
                error
            ))
        })?;
        if !is_cache_entry_name(&entry.file_name()) {
            continue;
        }
        let path = entry.path();
        if verbose {
            eprintln!("lsaca: removing {}", path.display());
        }
        let result = if path.is_dir() {
            fs::remove_dir_all(&path)
        } else {
            fs::remove_file(&path)
        };
        result.map_err(|error| {
            Cli::Failure(format!("cannot remove {}: {}", path.display(), error))
        })?;
        removed += 1;
    }
    if removed == 0 {
        println!(
            "lsaca: no build cache entries found in {}; nothing to remove",
            cache.display()
        );
    } else {
        let noun = if removed == 1 { "entry" } else { "entries" };
        println!(
            "lsaca: removed {} build cache {} from {}",
            removed,
            noun,
            cache.display()
        );
    }
    // Only remove the root itself when nothing else is left in it.
    match fs::remove_dir(&cache) {
        Ok(()) => {
            if verbose {
                eprintln!("lsaca: removed empty cache directory {}", cache.display());
            }
        }
        Err(error)
            if matches!(
                error.kind(),
                io::ErrorKind::DirectoryNotEmpty | io::ErrorKind::NotFound
            ) => {}
        Err(error) => {
            return Err(Cli::Failure(format!(
                "cannot remove build cache directory {}: {}",
                cache.display(),
                error
            )));
        }
    }
    Ok(0)
}

/// Open the published language documentation in the default browser.
fn command_doc(args: &[String]) -> CliResult {
    let mut print_only = false;
    for arg in args {
        match arg.as_str() {
            "--help" | "-h" => return Err(Cli::Help(Some("doc"))),
            "--print" => print_only = true,
            other if other.starts_with('-') && other != "-" => {
                return Err(Cli::Usage(format!(
                    "unknown option '{}' for 'lsaca doc'",
                    other
                )));
            }
            other => {
                return Err(Cli::Usage(format!(
                    "unexpected argument '{}' for 'lsaca doc'",
                    other
                )));
            }
        }
    }
    if print_only {
        println!("{}", DOCS_URL);
        return Ok(0);
    }
    println!("lsaca doc: opening {}", DOCS_URL);
    match open_browser(DOCS_URL) {
        Ok(()) => Ok(0),
        Err(error) => Err(Cli::Failure(format!(
            "could not open the documentation at {}: {}; visit the URL manually",
            DOCS_URL, error
        ))),
    }
}

#[cfg(target_os = "windows")]
fn open_browser(url: &str) -> io::Result<()> {
    let status = Command::new("cmd")
        .args(["/C", "start", "", url])
        .status()?;
    check_browser_status(status)
}

#[cfg(target_os = "macos")]
fn open_browser(url: &str) -> io::Result<()> {
    let status = Command::new("open").arg(url).status()?;
    check_browser_status(status)
}

#[cfg(all(unix, not(target_os = "macos")))]
fn open_browser(url: &str) -> io::Result<()> {
    let status = Command::new("xdg-open").arg(url).status()?;
    check_browser_status(status)
}

#[cfg(not(any(target_os = "windows", target_os = "macos", unix)))]
fn open_browser(_url: &str) -> io::Result<()> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "opening a browser is not supported on this platform",
    ))
}

fn check_browser_status(status: std::process::ExitStatus) -> io::Result<()> {
    if status.success() {
        Ok(())
    } else {
        Err(io::Error::other(format!(
            "the browser launcher exited with {}",
            status
        )))
    }
}

/// A build cache entry is one sixteen-character lowercase hex directory name.
fn is_cache_entry_name(name: &std::ffi::OsStr) -> bool {
    let Some(name) = name.to_str() else {
        return false;
    };
    name.len() == 16
        && name
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

/// Refuse to remove a directory that could contain sources or the package.
fn ensure_cleanable(cache: &Path) -> Result<(), Cli> {
    let cache = fs::canonicalize(cache).map_err(|error| {
        Cli::Failure(format!(
            "cannot resolve build cache {}: {}",
            cache.display(),
            error
        ))
    })?;
    if cache.parent().is_none() {
        return Err(Cli::Failure(format!(
            "refusing to remove {}: it is a filesystem root",
            cache.display()
        )));
    }
    let cwd = env::current_dir()
        .ok()
        .and_then(|cwd| fs::canonicalize(cwd).ok());
    if let Some(cwd) = cwd
        && cwd.starts_with(&cache)
    {
        return Err(Cli::Failure(format!(
            "refusing to remove build cache {}: it contains the current directory",
            cache.display()
        )));
    }
    if cache.join("lsaca.toml").exists() || cache.join("src").is_dir() {
        return Err(Cli::Failure(format!(
            "refusing to remove {}: it looks like a package directory, not a build cache",
            cache.display()
        )));
    }
    Ok(())
}

/// Validate a package name supplied with --name.
///
/// Unlike a name derived from a directory, an explicit name is never rewritten:
/// the command fails instead of silently changing what the user asked for.
fn explicit_package_name(raw: &str) -> Result<String, Cli> {
    if raw == "std" {
        return Err(Cli::Usage(String::from(
            "`std` is reserved for the standard library and cannot be a package name",
        )));
    }
    if package_identifier_reserved(raw) {
        return Err(Cli::Usage(format!(
            "`{}` is a keyword and cannot be a package name",
            raw
        )));
    }
    let mut characters = raw.chars();
    let first_is_valid = characters
        .next()
        .is_some_and(|character| character.is_ascii_lowercase() || character == '_');
    let rest_is_valid = characters.all(|character| {
        character.is_ascii_lowercase() || character.is_ascii_digit() || character == '_'
    });
    if !first_is_valid || !rest_is_valid || raw == "_" {
        return Err(Cli::Usage(format!(
            "invalid package name `{}`: package names start with a lowercase letter or `_` and contain only lowercase ASCII letters, digits and `_`",
            raw
        )));
    }
    Ok(raw.to_string())
}

/// Turn a directory name into a valid package name.
fn package_identifier(raw: &str) -> Result<String, Cli> {
    let mut name = String::with_capacity(raw.len());
    for (index, character) in raw.trim().chars().enumerate() {
        if character.is_ascii_alphanumeric() || character == '_' {
            if index == 0 && character.is_ascii_digit() {
                name.push('_');
            }
            name.push(character.to_ascii_lowercase());
        } else {
            name.push('_');
        }
    }
    if name.is_empty() {
        return Err(Cli::Failure(format!(
            "cannot derive a package name from '{}'",
            raw
        )));
    }
    if package_identifier_reserved(&name) {
        name.push('_');
    }
    Ok(name)
}

fn package_identifier_reserved(name: &str) -> bool {
    matches!(
        name,
        "as" | "break"
            | "const"
            | "continue"
            | "crate"
            | "else"
            | "enum"
            | "false"
            | "fn"
            | "for"
            | "if"
            | "impl"
            | "in"
            | "let"
            | "loop"
            | "match"
            | "mod"
            | "move"
            | "mut"
            | "pub"
            | "return"
            | "self"
            | "struct"
            | "super"
            | "trait"
            | "true"
            | "type"
            | "use"
            | "while"
    )
}

/// Type check the program and generate its C project.
fn compile_to_c(
    frontend: &Frontend,
    program_name: &str,
    options: &Options,
) -> Result<lsaca::codegen::Generated, Cli> {
    let description = input_description(options, frontend);
    let program = match frontend.check_reporting() {
        Ok((program, warnings)) => {
            print_diagnostics(frontend.sources(), &warnings);
            program
        }
        Err(diagnostics) => {
            print_diagnostics(frontend.sources(), &diagnostics);
            return Err(Cli::Failure(format!(
                "{}: could not compile the program due to previous error(s)",
                description
            )));
        }
    };
    let codegen_options = CodegenOptions {
        program_name: program_name.to_string(),
        debug_checks: !options.release,
        emit_location_info: true,
        verbose: options.verbose,
        sources: Some(frontend.sources().clone()),
    };
    Ok(driver::generate_c(&program, &codegen_options))
}

/// Load the program from the file given on the command line, or from the
/// package discovered in the current directory (or one of its parents).
fn load_input(options: &Options) -> Result<Frontend, Cli> {
    match &options.file {
        Some(path) => Frontend::load(path)
            .map_err(|error| Cli::Failure(format!("cannot read {}: {}", path.display(), error))),
        None => {
            let current_dir = env::current_dir()?;
            Frontend::load_package(&current_dir).map_err(|error| match &error {
                LoadError::Io(io_error) if io_error.kind() == io::ErrorKind::NotFound => {
                    Cli::Usage(io_error.to_string())
                }
                other => Cli::Failure(other.render().trim_end().to_string()),
            })
        }
    }
}

fn input_description(options: &Options, frontend: &Frontend) -> String {
    match &options.file {
        Some(path) => path.display().to_string(),
        None => format!("package '{}'", frontend.graph().root_crate().name),
    }
}

/// run/build/emit-c need an entry point: either a single file or a binary
/// package that defines fn main(). Libraries are only type checked.
fn require_binary(options: &Options, frontend: &Frontend) -> Result<(), Cli> {
    if options.file.is_some() || frontend.has_main() {
        return Ok(());
    }
    let name = &frontend.graph().root_crate().name;
    if frontend.has_binary_root() {
        return Err(Cli::Failure(format!(
            "package '{}' has a src/main.ls but no fn main(): add fn main() or move the crate root to src/lib.ls to make it a library",
            name
        )));
    }
    Err(Cli::Failure(format!(
        "package '{}' is a library package: 'lsaca run', 'lsaca build' and 'lsaca emit-c' need a binary package with src/main.ls ('lsaca check' and 'lsaca test' work on a library)",
        name
    )))
}

fn print_diagnostics(sources: &SourceMap, diagnostics: &Diagnostics) {
    eprint!("{}", diagnostics.render(sources));
}

fn run_program(executable: &Path, args: &[String]) -> CliResult {
    let status = Command::new(executable)
        .args(args)
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
        .map_err(|error| {
            Cli::Failure(format!("failed to run {}: {}", executable.display(), error))
        })?;
    Ok(status.code().unwrap_or(1) as u8)
}

fn program_name_for(options: &Options, frontend: &Frontend) -> String {
    match &options.file {
        Some(path) => program_name(path),
        None => sanitize_program_name(&frontend.graph().root_crate().name),
    }
}

fn program_name(path: &Path) -> String {
    let stem = path
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_else(|| String::from("program"));
    sanitize_program_name(&stem)
}

fn sanitize_program_name(raw: &str) -> String {
    let mut name = String::new();
    for character in raw.chars() {
        if character.is_ascii_alphanumeric() || character == '_' {
            name.push(character);
        } else {
            name.push('_');
        }
    }
    let starts_with_digit = name
        .chars()
        .next()
        .map(|character| character.is_ascii_digit())
        .unwrap_or(true);
    if name.is_empty() || starts_with_digit {
        name = format!("program_{}", name);
    }
    name
}

fn executable_file_name(program_name: &str) -> String {
    if cfg!(windows) {
        format!("{}.exe", program_name)
    } else {
        program_name.to_string()
    }
}

fn print_help() {
    println!(
        r#"lsaca {} - a small statically typed language with an ORC memory model

USAGE:
    lsaca <COMMAND> [OPTIONS] [FILE.ls]

COMMANDS:
    run [FILE.ls] [-- args...]   compile, build (cached) and run the program
    build [FILE.ls]              compile and build a native executable
    emit-c [FILE.ls]             write the generated C project only
    check [FILE.ls]              run the front end and report diagnostics
    test [OPTIONS]               run the package's tests (or compile with --no-run)
    fmt [FILE.ls|DIR] [--check]  format one file or every module of a package
    new [--lib] <DIR>            create a new package (binary by default)
    init [--lib] [DIR]           set up a package in an existing directory
    add <NAME> --path <DIR>      add a path dependency to the package manifest
    remove <NAME>                remove a dependency from the package manifest
    tree                         print the package dependency tree
    clean                        remove the compiler build cache
    doc                          open the language documentation
    version                      print the compiler version
    help [COMMAND]               print this overview or one command's help

Run 'lsaca help <COMMAND>' or 'lsaca <COMMAND> --help' for a focused page.

When no FILE.ls is given, run/build/emit-c/check operate on the package whose
lsaca.toml is the nearest one walking up from the current directory. Package
dependencies declared in [dependencies] with a path are compiled together.

'lsaca test' runs every top-level tests/*.ls program of the package found from
the current directory. A test is an ordinary program with fn main(); it exits
successfully when main returns normally, and fails when it panics or exits
with a non-zero status. Test programs may import the package and its
dependencies. --filter narrows by substring, --exact makes it match the whole
file stem, --skip drops matching tests, and --no-run compiles and builds every
selected test without executing it.

'lsaca check --all-targets' type-checks and 'lsaca build --all-targets' builds
the package root and every top-level tests/*.ls program.

'lsaca new' and 'lsaca init' derive the package name from the directory name;
--name NAME sets it explicitly instead and must be a valid package name.

'lsaca add' adds a path dependency to the nearest lsaca.toml. NAME must match
the dependency package's own name, which is also the name imports use, and
--path points at an existing library package directory. 'lsaca remove' deletes
that declaration again. Both commands edit only the manifest and preserve its
comments and other entries. 'lsaca tree' prints the resolved dependency tree
without building or changing anything.

'lsaca fmt' formats a single file, or - when given a directory (or no path at
all inside a package) - every module file under that package's src directory.

OPTIONS:
    -r, --release                build with optimizations and wrapping arithmetic
    -o, --out-dir <DIR>          output directory for 'build' and 'emit-c'
    -v, --verbose                print the commands executed by the build
        --keep                   print the temporary build tree location
        --cmake                  build via the generated CMake project instead
                                 of the built-in direct C compiler back end
        --stdout                 (fmt) print the formatted file instead of writing it
    -h, --help                   print this help

EXIT CODES:
    0   success
    1   compile, build or test error
    2   command line usage error
    101 a panic inside the compiled program (propagated from the child)
"#,
        VERSION
    );
}

/// Print the focused usage page for one command.
fn print_command_help(topic: &str) {
    let page = match topic {
        "run" => {
            r#"lsaca run - compile, build (cached) and run the program

USAGE:
    lsaca run [FILE.ls] [OPTIONS] [-- args...]

Compiles the given file, or the package found from the current directory,
builds it through the content-addressed cache, and runs the result. Any
arguments after '--' are passed to the compiled program.

OPTIONS:
    -r, --release                build with optimizations and wrapping arithmetic
    -v, --verbose                print the commands executed by the build
        --keep                   print the temporary build tree location
        --cmake                  build via the generated CMake project instead
                                 of the built-in direct C compiler back end
    -h, --help                   print this help

EXIT CODES:
    0   success
    1   compile or build error
    2   command line usage error
    101 a panic inside the compiled program (propagated from the child)
"#
        }
        "build" => {
            r#"lsaca build - compile and build a native executable

USAGE:
    lsaca build [FILE.ls] [OPTIONS]

Compiles the given file, or the package found from the current directory, and
copies the resulting executable to the output directory. With --all-targets,
builds the package executable and every top-level tests/*.ls program without
running them; this needs a binary package. --out-dir applies to the package
executable only.

OPTIONS:
        --all-targets            build the package and every top-level test
    -r, --release                build with optimizations and wrapping arithmetic
    -o, --out-dir <DIR>          directory for the executable (default: .)
    -v, --verbose                print the commands executed by the build
        --keep                   print the temporary build tree location
        --cmake                  build via the generated CMake project instead
                                 of the built-in direct C compiler back end
    -h, --help                   print this help

EXIT CODES:
    0   success
    1   compile or build error
    2   command line usage error
"#
        }
        "emit-c" => {
            r#"lsaca emit-c - write the generated C project only

USAGE:
    lsaca emit-c [FILE.ls] [OPTIONS]

Runs the compiler and writes the generated C sources and CMake project instead
of building them. The default output directory is '<program>_c'.

OPTIONS:
    -o, --out-dir <DIR>          directory for the generated C project
    -v, --verbose                print the commands executed by the compiler
    -h, --help                   print this help

EXIT CODES:
    0   success
    1   compile error
    2   command line usage error
"#
        }
        "check" => {
            r#"lsaca check - run the front end and report diagnostics

USAGE:
    lsaca check [FILE.ls] [OPTIONS]

Parses and type-checks the given file, or the package found from the current
directory, without generating C or building anything. With --all-targets, the
package root and every top-level tests/*.ls program are checked.

OPTIONS:
        --all-targets            check every target of the package (no FILE.ls)
    -h, --help                   print this help

EXIT CODES:
    0   success
    1   compile error
    2   command line usage error
"#
        }
        "test" => {
            r#"lsaca test - run the package's test programs

USAGE:
    lsaca test [OPTIONS]

Runs every top-level tests/*.ls file of the package found from the current
directory, sorted by name. A test is an ordinary program with fn main(); it
passes when main returns normally and fails when it panics or exits with a
non-zero status. Each test is compiled as its own binary and can import the
package and its dependencies.

OPTIONS:
        --filter <SUBSTRING>     only include tests whose file stem contains it
        --exact                  match --filter against the whole file stem
        --skip <SUBSTRING>       exclude tests whose file stem contains it
                                 (may be given more than once)
        --list                   list matching tests without compiling or running
        --no-run                 compile and build tests without running them
    -r, --release                build tests with optimizations
    -v, --verbose                print the commands executed by the build
        --keep                   print the temporary build tree location
    -h, --help                   print this help

EXIT CODES:
    0   all tests passed (or compiled with --no-run, or there are no tests)
    1   a test failed to compile, build or run
    2   command line usage error
"#
        }
        "fmt" => {
            r#"lsaca fmt - format one file or every module of a package

USAGE:
    lsaca fmt [FILE.ls|DIR] [--check|--stdout]

Formats a single file, or - when given a directory (or no path at all inside a
package) - every module file under that package's src directory. A file with
syntax errors is never rewritten.

OPTIONS:
        --check                  report files that would change and exit 1
        --stdout                 print the formatted file instead of writing it
    -h, --help                   print this help

EXIT CODES:
    0   success (or nothing to format)
    1   a file would change with --check, or a compile error
    2   command line usage error
"#
        }
        "new" => {
            r#"lsaca new - create a new package

USAGE:
    lsaca new [--lib] [--name NAME] <DIR>

Creates lsaca.toml and src/main.ls in a new directory, or src/lib.ls with
--lib. The directory must not exist yet, or must be empty. The package name
defaults to the directory name made into an identifier; --name sets it
explicitly and must already be a valid package name.

OPTIONS:
    --lib                        create a library package instead of a binary
    --name <NAME>                set the package name (default: the directory name)
    -h, --help                   print this help

EXIT CODES:
    0   success
    1   the package could not be created
    2   command line usage error
"#
        }
        "init" => {
            r#"lsaca init - set up a package in an existing directory

USAGE:
    lsaca init [--lib] [--name NAME] [DIR]

Creates lsaca.toml and src/main.ls in an existing directory, by default the
current directory, or src/lib.ls with --lib. Refuses to run when lsaca.toml,
src/lib.ls or src/main.ls already exist. The package name defaults to the
directory name made into an identifier; --name sets it explicitly and must
already be a valid package name.

OPTIONS:
    --lib                        create a library package instead of a binary
    --name <NAME>                set the package name (default: the directory name)
    -h, --help                   print this help

EXIT CODES:
    0   success
    1   the directory is missing or already contains a package
    2   command line usage error
"#
        }
        "add" => {
            r#"lsaca add - add a path dependency to the package manifest

USAGE:
    lsaca add <NAME> --path <DIR>

Adds a path dependency to the nearest lsaca.toml, walking up from the current
directory. NAME must match the dependency package's own name: lsaca imports a
dependency by its package name and has no rename syntax. --path names an
existing library package directory containing lsaca.toml and src/lib.ls. The
path is resolved from the current directory and stored relative to the manifest
with forward slashes. Comments and other manifest entries are preserved. A
package cannot depend on itself, and an existing dependency with the same name
must be removed first. lsaca supports path dependencies only: there is no
registry and no version field in a dependency entry.

OPTIONS:
        --path <DIR>             directory of the dependency package (required)
    -h, --help                  print this help

EXIT CODES:
    0   success (or the dependency was already declared with that path)
    1   the path is invalid, or the manifest could not be updated
    2   command line usage error, including an invalid dependency name
"#
        }
        "remove" => {
            r#"lsaca remove - remove a dependency from the package manifest

USAGE:
    lsaca remove <NAME>

Removes the named path dependency from the nearest lsaca.toml, walking up from
the current directory. Only that declaration is deleted; comments, blank lines
and every other entry stay untouched. It is not an error for the dependency
section to remain empty.

OPTIONS:
    -h, --help                   print this help

EXIT CODES:
    0   success
    1   the dependency is not declared, or the manifest could not be updated
    2   command line usage error
"#
        }
        "tree" => {
            r#"lsaca tree - print the package dependency tree

USAGE:
    lsaca tree [--depth <N>]

Finds the nearest lsaca.toml walking up from the current directory, resolves
every path dependency, and prints the tree rooted at that package. Each line
shows the package name, its version and its directory relative to the root
package. Dependencies appear in manifest declaration order.

A package reachable through more than one dependency is printed in full the
first time and marked (*) on later appearances, so shared dependencies do not
repeat their subtree. lsaca has path dependencies only: there is no registry,
version solver or feature selection for this command to show, and it never
builds or modifies anything.

OPTIONS:
    --depth <N>                  stop after N levels below the root (0 = root only)
    -h, --help                   print this help

EXIT CODES:
    0   success
    1   a manifest could not be read or resolved, or the graph is invalid
    2   command line usage error, or no package was found
"#
        }
        "clean" => {
            r#"lsaca clean - remove the compiler build cache

USAGE:
    lsaca clean [--verbose]

Removes the content-addressed entries of the compiler build cache used for
this machine: only entries whose names are sixteen hexadecimal digits are
deleted, and unrelated files in the cache directory are left alone. The
separate runtime object cache (.lsaca-runtime-cache or lsaca-runtime-cache)
is not removed. When no cache exists this command succeeds without doing
anything.

OPTIONS:
    -v, --verbose                print the cache directory before removing it
    -h, --help                   print this help

EXIT CODES:
    0   success (including when there is no cache)
    1   the cache could not be removed
    2   command line usage error
"#
        }

        "doc" => {
            r#"lsaca doc - open the language documentation

USAGE:
    lsaca doc [--print]

Opens the published lsaca documentation in your default browser. The site is
the tutorial, the language reference and the standard library published from
this repository. With --print, prints the URL and exits instead; this is useful
over SSH or in scripts that want to check or bookmark it.

OPTIONS:
        --print                  print the documentation URL without opening it
    -h, --help                   print this help

EXIT CODES:
    0   success
    1   the browser could not be opened
    2   command line usage error
"#
        }
        "version" => {
            r#"lsaca version - print the compiler version

USAGE:
    lsaca version

OPTIONS:
    -h, --help                   print this help

EXIT CODES:
    0   success
    2   command line usage error
"#
        }
        "help" => {
            r#"lsaca help - print the overview or one command's help

USAGE:
    lsaca help [COMMAND]

With no command, prints the overview. With a command name, prints that
command's focused usage page. Unknown commands are a usage error.

COMMANDS:
    run, build, emit-c, check, test, fmt, new, init, add, remove, tree, clean, doc, version, help

OPTIONS:
    -h, --help                   print this help

EXIT CODES:
    0   success
    2   unknown command or command line usage error
"#
        }
        _ => {
            print_help();
            return;
        }
    };
    print!("{}", page);
}
