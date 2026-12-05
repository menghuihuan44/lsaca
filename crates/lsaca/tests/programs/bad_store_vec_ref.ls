// A mutable reference cannot be stored as a Vec element (E0498).
fn main() {
    let mut number = 1;
    let values: Vec<&mut i64> = vec![&mut number];
    println!("{}", values.len());
}
