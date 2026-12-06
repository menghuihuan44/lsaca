// A reference-carrying Rc payload is still rejected as a HashMap value (v2.8).
// Shared references are fine as map values; Rc payloads wait for a later release.
struct Row<'a> {
    value: &'a i64,
}

fn main() {
    let number = 1;
    let row = Rc::new(Row { value: &number });
    let mut map: HashMap<String, Rc<Row>> = HashMap::new();
    map.insert(String::from("row"), row);
    println!("{}", map.len());
}
