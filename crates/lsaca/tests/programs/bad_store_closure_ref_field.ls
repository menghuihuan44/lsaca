// A mutable reference cannot be captured by a closure (E0498).
struct Stored {
    read: fn() -> i64,
}

fn main() {
    let mut number = 1;
    let reference = &mut number;
    let read = || *reference;
    let stored = Stored { read: read };
    println!("{}", (stored.read)());
}
