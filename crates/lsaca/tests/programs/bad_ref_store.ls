// A reference-carrying user type is still rejected as a HashMap value (v2.7).
// Borrowed views of the rows are fine: Vec<&Row> is supported storage.
struct Row<'a> {
    value: &'a i64,
}

fn main() {
    let number = 1;
    let row = Row { value: &number };
    let mut map: HashMap<String, Row> = HashMap::new();
    map.insert(String::from("row"), row);
    println!("{}", map.len());
}
