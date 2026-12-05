// lineindex.ls -- a two-pass line index built from borrowed views.
//
// Pass one owns the text as a Vec<String> and measures it. Pass two builds one
// shared reference per owned line and answers queries through that view only.
// The owned lines never move while the views are alive, so no line is copied.

struct LineIndex<'a> {
    views: Vec<&'a String>,
    bytes: usize,
}

fn embedded_text() -> String {
    let mut text = String::new();
    text += "A line index keeps borrowed views over owned lines.\n";
    text += "The first pass owns the text and splits it into lines.\n";
    text += "The second pass reads the borrowed view without copying.\n";
    text += "Borrowed line views stay valid because the owned text never moves.\n";
    text += "Each view is a shared reference; the index owns no line.\n";
    text += "Word counts, keyword matches and the longest line use the view.\n";
    text += "A missing keyword returns None and a bad line number returns an error.\n";
    text += "Index entries are counted in order, so the report is deterministic.\n";
    text += "The final section prints every line's word count in order.\n";
    text += "End of the embedded line index.\n";
    return text;
}

fn is_word_byte(value: char) -> bool {
    return value.is_ascii_alphanumeric();
}

fn word_count(line: &str) -> usize {
    let chars: Vec<char> = line.chars();
    let mut total: usize = 0;
    let mut inside: bool = false;
    let mut position: usize = 0;
    while position < chars.len() {
        if is_word_byte(chars[position]) {
            if !inside {
                total += 1;
                inside = true;
            }
        } else {
            inside = false;
        }
        position += 1;
    }
    return total;
}

fn count_line_words(views: &Vec<&String>) -> Vec<usize> {
    let mut counts: Vec<usize> = Vec::new();
    let mut position: usize = 0;
    while position < views.len() {
        counts.push(word_count(views[position].as_str()));
        position += 1;
    }
    return counts;
}

fn build_index<'a>(lines: &'a Vec<String>, bytes: usize) -> LineIndex<'a> {
    let mut views: Vec<&String> = Vec::new();
    let mut position: usize = 0;
    while position < lines.len() {
        views.push(&lines[position]);
        position += 1;
    }
    return LineIndex { views: views, bytes: bytes };
}

fn count_matches(views: &Vec<&String>, needle: &str) -> usize {
    let mut matches: usize = 0;
    let mut position: usize = 0;
    while position < views.len() {
        if views[position].contains(needle) {
            matches += 1;
        }
        position += 1;
    }
    return matches;
}

fn print_matches(views: &Vec<&String>, needle: &str) {
    let mut position: usize = 0;
    while position < views.len() {
        if views[position].contains(needle) {
            println!("  {}: {}", position + 1, views[position].as_str());
        }
        position += 1;
    }
}

fn first_containing<'a>(views: &'a Vec<&'a String>, needle: &str) -> Option<&'a String> {
    let mut position: usize = 0;
    while position < views.len() {
        if views[position].contains(needle) {
            return Some(views[position]);
        }
        position += 1;
    }
    return None;
}

fn line_at<'a>(views: &'a Vec<&'a String>, number: usize) -> Result<&'a String, String> {
    if number == 0 || number > views.len() {
        let message = format!("line {} out of range", number);
        return Err(message);
    }
    return Ok(views[number - 1]);
}

fn print_report(text: &str) {
    // Pass one: own the lines and measure them. This pass touches each line
    // only through its owned String, so nothing is borrowed yet.
    let lines: Vec<String> = text.lines();
    let mut words: usize = 0;
    let mut longest_number: usize = 0;
    let mut longest_len: usize = 0;
    let mut position: usize = 0;
    while position < lines.len() {
        words += word_count(lines[position].as_str());
        let size = lines[position].len();
        if size > longest_len {
            longest_len = size;
            longest_number = position + 1;
        }
        position += 1;
    }

    // Pass two: one borrowed view per owned line. Building the index is the
    // only place where references to the owned lines are taken; every query
    // below reads through the index instead of the owned vector.
    let index = build_index(&lines, text.len());
    let counts = count_line_words(&index.views);

    println!("lines: {}", index.views.len());
    println!("bytes: {}", index.bytes);
    println!("words: {}", words);
    println!("longest line: {} ({} bytes)", longest_number, longest_len);
    println!("index entries: {}", index.views.len());
    println!("word counts:");
    position = 0;
    while position < counts.len() {
        println!("  {}: {}", position + 1, counts[position]);
        position += 1;
    }

    let keywords: [&str; 3] = ["line", "the", "zebra"];
    let mut keyword_index: usize = 0;
    while keyword_index < 3 {
        let needle = keywords[keyword_index];
        let matches = count_matches(&index.views, needle);
        if matches == 0 {
            println!("keyword \"{}\": no match", needle);
        } else {
            println!("keyword \"{}\": {} matches", needle, matches);
            print_matches(&index.views, needle);
        }
        keyword_index += 1;
    }

    let first = first_containing(&index.views, "borrowed");
    match first {
        Some(line) => {
            println!("first line with \"borrowed\":");
            println!("  {}", line.as_str());
        }
        None => println!("first line with \"borrowed\": none"),
    }

    match line_at(&index.views, 3) {
        Ok(line) => println!("line 3: {}", line.as_str()),
        Err(error) => println!("line 3: error: {}", error),
    }
    match line_at(&index.views, 99) {
        Ok(line) => println!("line 99: {}", line.as_str()),
        Err(error) => println!("line 99: error: {}", error),
    }
}

fn main() {
    println!("line index");
    let text = embedded_text();
    print_report(text.as_str());

    let args = std::process::args();
    if args.len() > 0 {
        let path = args[0].clone();
        println!("file: {}", path);
        match std::fs::read_to_string(&path) {
            Ok(file_text) => print_report(file_text.as_str()),
            Err(error) => println!("file read error: {}", error.message()),
        }
    }
}
