// A mutable reference cannot be stored as a HashMap value (E0498).
fn main() {
    let mut number = 1;
    let mut map: HashMap<String, &mut i64> = HashMap::new();
    map.insert(String::from("k"), &mut number);
    println!("{}", map.len());
}
