struct Entry<'a> {
    value: &'a i64,
    weight: i64,
}

struct View<'a> {
    entries: Vec<Entry<'a>>,
    first: Option<&'a i64>,
}

fn build<'a>(values: &'a Vec<i64>) -> View<'a> {
    let mut entries: Vec<Entry> = Vec::new();
    let mut index = 0;
    while index < values.len() {
        let value = &values[index];
        entries.push(Entry { value: value, weight: (index as i64) % 7 });
        index += 1;
    }
    let first = if values.len() > 0 { Some(&values[0]) } else { None };
    return View { entries: entries, first: first };
}

fn weighted(view: &View) -> i64 {
    let mut total = 0;
    let mut index = 0;
    while index < view.entries.len() {
        let entry = &view.entries[index];
        total += *entry.value * entry.weight;
        index += 1;
    }
    return total;
}

fn main() {
    let count = 2000000;
    let mut values: Vec<i64> = Vec::new();
    let mut index = 0;
    while index < count {
        values.push(index as i64);
        index += 1;
    }

    let view = build(&values);
    let weighted_total = weighted(&view);
    let first = view.first.unwrap();

    let mut views: Vec<&i64> = values.iter().collect();
    let mut view_sum = 0;
    let mut position = 0;
    while position < views.len() {
        view_sum += *views[position];
        position += 1;
    }

    let add = |x: i64| x + *first;
    let closure_total = add(view_sum as i64);
    let tagged: Vec<(&i64, i64)> = vec![(&values[1], 1), (&values[2], 2)];
    let mut tagged_sum = 0;
    let mut tag = 0;
    while tag < tagged.len() {
        tagged_sum += *tagged[tag].0 * tagged[tag].1;
        tag += 1;
    }
    views.clear();
    println!("checksum={},{},{},{},{}", weighted_total, view_sum, closure_total, tagged_sum, *first);
}
