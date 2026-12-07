//! v3.0 single-threaded release gate.
//!
//! The v3.0 contract freezes the language as single-threaded: there is no
//! `std::thread`, no `Arc`, no `Send`/`Sync` and no synchronization or atomic
//! surface. This test compiles small programs that try to use each name and
//! requires a normal unresolved-name diagnostic. It is the executable half of
//! the contract; `docs/language/05-memory-model.md` and
//! `docs/language/limitations.md` are the documentation half.

use lsaca::driver::Frontend;

fn rejected(program: &str) -> String {
    let frontend = Frontend::new("v30-contract.ls", program);
    match frontend.check() {
        Ok(_) => {
            panic!("the v3.0 surface accepted a program that uses a threaded name:\n{program}")
        }
        Err(diagnostics) => diagnostics.render(frontend.sources()),
    }
}

fn assert_rejected(program: &str, code: &str, name: &str) {
    let rendered = rejected(program);
    assert!(
        rendered.contains(code),
        "expected {code} for {name}, got:\n{rendered}"
    );
    assert!(
        rendered.contains(name),
        "the diagnostic for {name} does not mention it:\n{rendered}"
    );
    assert!(
        !rendered.contains("internal standard library error"),
        "the {name} diagnostic leaked an internal error:\n{rendered}"
    );
}

#[test]
fn thread_module_and_spawn_are_absent() {
    assert_rejected(
        "use std::thread;\nfn main() {}\n",
        "error[E0432]",
        "std::thread",
    );
    assert_rejected(
        "fn main() { std::thread::spawn(|| {}); }\n",
        "error[E0412]",
        "thread",
    );
}

#[test]
fn arc_is_absent() {
    assert_rejected(
        "use std::sync::Arc;\nfn main() {}\n",
        "error[E0432]",
        "std::sync::Arc",
    );
    assert_rejected(
        "fn main() { let value = Arc::new(1); println!(\"{}\", value); }\n",
        "error[E0412]",
        "Arc",
    );
    assert_rejected(
        "fn main() { let value: Arc<i64> = Arc::new(1); println!(\"{}\", value); }\n",
        "error[E0412]",
        "Arc",
    );
}

#[test]
fn send_and_sync_are_absent() {
    assert_rejected(
        "fn takes(value: Send) {}\nfn main() {}\n",
        "error[E0412]",
        "Send",
    );
    assert_rejected(
        "fn takes(value: Sync) {}\nfn main() {}\n",
        "error[E0412]",
        "Sync",
    );
}

#[test]
fn mutex_and_atomics_are_absent() {
    assert_rejected(
        "use std::sync::Mutex;\nfn main() {}\n",
        "error[E0432]",
        "std::sync::Mutex",
    );
    assert_rejected(
        "use std::sync::atomic::AtomicUsize;\nfn main() {}\n",
        "error[E0432]",
        "std::sync::atomic::AtomicUsize",
    );
}
