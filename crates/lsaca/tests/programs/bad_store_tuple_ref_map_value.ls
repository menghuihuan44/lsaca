// A HashMap value that is a tuple with a mutable reference stays E0498.
fn main() {
    let mut number = 1;
    let mut map: HashMap<String, (i64, &mut i64)> = HashMap::new();
    map.insert(String::from("k"), (1, &mut number));
    println!("{}", map.len());
}
