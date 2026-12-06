// v2.8: the stdlib Entry API over an owned HashMap value.
fn main() {
    let mut map: HashMap<String, i64> = HashMap::new();
    let mut entry = map.entry(String::from("a"));
    let value = entry.or_insert(1);
    *value = *value + 1;
    println!("{} {}", *value, map.len());
    let mut entry = map.entry(String::from("b"));
    let value = entry.or_insert_with(|| 40 + 2);
    println!("{}", *value);
    let mut entry = map.entry(String::from("a"));
    entry.and_modify(|value| *value = *value + 10).or_insert(0);
    let key = String::from("a");
    println!("{} {}", map.len(), *map.get(&key).unwrap());
}
