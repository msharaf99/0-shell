pub fn tokenize(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut buf = String::new();
    let mut in_quotes = false;
    let mut it = line.chars().peekable();

    while let Some(c) = it.next() {
        match c {
            '"' => in_quotes = !in_quotes,
            ' ' | '\t' if !in_quotes => {
                if !buf.is_empty() { out.push(std::mem::take(&mut buf)); }
            }
            '\\' => {
                if let Some(&n) = it.peek() {
                    if n == '"' || n == '\\' { buf.push(n); it.next(); }
                    else { buf.push(c); }
                } else { buf.push(c); }
            }
            _ => buf.push(c),
        }
    }
    if !buf.is_empty() { out.push(buf); }
    out
}
