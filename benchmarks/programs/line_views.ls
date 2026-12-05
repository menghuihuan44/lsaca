struct LineIndex<'a> {
    lines: Vec<&'a String>,
    first: Option<&'a String>,
    label: Result<&'a String, i64>,
}

fn main() {
    let n: i64 = 300000;
    let mut lines: Vec<String> = Vec::new();
    let mut i: i64 = 0;
    while i < n {
        lines.push(format!("{}", i));
        i += 1;
    }
    let mut views: Vec<&String> = Vec::new();
    for line in &lines {
        views.push(line);
    }
    let count = views.len();
    let first_view = views[0];
    let index = LineIndex { lines: views, first: Some(first_view), label: Ok(first_view) };
    let mut total: i64 = 0;
    for line in &index.lines {
        total += line.len() as i64;
    }
    let first_len = index.first.unwrap().len() as i64;
    let label_len = match index.label {
        Ok(line) => line.len() as i64,
        Err(value) => value,
    };
    println!("checksum={},{},{}", total, count, first_len + label_len);
}
