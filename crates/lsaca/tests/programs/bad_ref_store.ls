// Storing a reference-carrying user type inside a Vec is still rejected (v2.6).
// A borrowed view of the row is fine: Vec<&Row> is storage.
struct Row<'a> {
    value: &'a i64,
}

fn main() {
    let number = 1;
    let row = Row { value: &number };
    let rows: Vec<Row> = vec![row];
    println!("{}", rows.len());
}
