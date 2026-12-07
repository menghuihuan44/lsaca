// A reference return needs a lifetime source in the input (v2.2).
fn borrow() -> &i64 {
    let value = 1;
    &value
}

fn main() {
    println!("{}", *borrow());
}
