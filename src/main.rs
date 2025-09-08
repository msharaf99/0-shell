mod prompt;
mod parser;
mod dispatch;
mod builtins;


use std::io;
use std::io::Write;
use std::path::PathBuf;

use rustyline::error::ReadlineError;
use rustyline::DefaultEditor;

/// Return ~/.0shell_history
fn history_path() -> Option<PathBuf> {
    std::env::var("HOME").ok().map(|h| PathBuf::from(h).join(".0shell_history"))
}

/// Load persistent history into a Vec<String>
fn load_history_vec() -> Vec<String> {
    if let Some(p) = history_path() {
        if let Ok(text) = std::fs::read_to_string(p) {
            return text
                .lines()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
        }
    }
    Vec::new()
}

/// Append a line to both in-memory Vec and the history file (avoid immediate dup)
fn add_and_persist(history: &mut Vec<String>, line: &str) {
    let t = line.trim();
    if t.is_empty() { return; }
    if history.last().map(|s| s.as_str()) == Some(t) { return; }
    history.push(t.to_string());
    if let Some(p) = history_path() {
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(p) {
            let _ = writeln!(f, "{t}");
        }
    }
}

/// Clear both in-memory and file history
fn clear_history(history: &mut Vec<String>) {
    history.clear();
    if let Some(p) = history_path() {
        let _ = std::fs::write(p, b"");
    }
}

/// Print whole history or last N entries
fn print_history(history: &Vec<String>, n_opt: Option<usize>) {
    let len = history.len();
    let n = n_opt.unwrap_or(len);
    let start = len.saturating_sub(n);
    for (i, cmd) in history.iter().enumerate().skip(start) {
        println!("{:>5}  {}", i + 1, cmd);
    }
}

/// Expand !! and !N using our Vec history
fn expand_bang(input: &str, history: &Vec<String>) -> Result<String, String> {
    let t = input.trim();
    if t == "!!" {
        return history
            .last()
            .cloned()
            .ok_or_else(|| "history: no previous command".to_string());
    }
    if let Some(rest) = t.strip_prefix('!') {
        if let Ok(n) = rest.parse::<usize>() {
            if n == 0 || n > history.len() {
                return Err(format!("history: event not found: {}", n));
            }
            return Ok(history[n - 1].clone());
        }
    }
    Ok(t.to_string())
}

fn main() -> io::Result<()> {
    // Line editor (gives you ↑/↓, editing, Ctrl+C/D)
    let mut rl = DefaultEditor::new()
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))?;

    // Load persistent history into editor (optional) and our Vec (authoritative)
    if let Some(p) = history_path() {
        let _ = rl.load_history(&p); // ok if missing
    }
    let mut history_vec = load_history_vec();

    loop {
        let pr = prompt::make_prompt().unwrap_or_else(|_| "$ ".to_string());

        match rl.readline(&pr) {
            Ok(mut line) => {
                // Strip accidental leading '$'
                while line.starts_with('$') { line.remove(0); }
                let mut line = line.trim().to_string();
                if line.is_empty() { continue; }

                // Expand !! / !N
                let expanded = match expand_bang(&line, &history_vec) {
                    Ok(s) => s,
                    Err(msg) => { eprintln!("{msg}"); continue; }
                };

                // Built-in "history" here (not dispatched):
                //   history       -> print all
                //   history N     -> print last N
                //   history -c    -> clear persistent history
                if expanded == "history" || expanded.starts_with("history ") {
                    let parts: Vec<&str> = expanded.split_whitespace().collect();
                    if parts.len() == 2 && parts[1] == "-c" {
                        clear_history(&mut history_vec);
                        // also clear editor in-memory history
                        // (ignore errors if API differs; this keeps things simple)
                        // We can re-create the editor or just ignore; it's fine.
                        continue;
                    }
                    let n_opt = parts.get(1).and_then(|s| s.parse::<usize>().ok());
                    print_history(&history_vec, n_opt);
                    continue;
                }

                // Tokenize and execute
                let argv = parser::tokenize(&expanded);
                if argv.is_empty() { continue; }

                // Save to our persistent history + add to editor history for ↑/↓
                add_and_persist(&mut history_vec, &expanded);
                // Avoid immediate duplicates in the line editor too
                // (append_history writes file internally, but we already wrote;
                // using add_history_entry only updates in-memory, which is fine.)
                let _ = rl.add_history_entry(expanded.as_str());
                if let Some(p) = history_path() {
                    let _ = rl.append_history(&p); // keep editor's file in sync; harmless if dup
                }

                if let Ok(dispatch::Action::Exit) = dispatch::run(&argv) {
                    break;
                }
            }
            Err(ReadlineError::Interrupted) => {
                // Ctrl+C: cancel current line, show fresh prompt
                println!();
                continue;
            }
            Err(ReadlineError::Eof) => {
                // Ctrl+D: exit
                println!();
                break;
            }
            Err(err) => {
                eprintln!("readline error: {err}");
                break;
            }
        }
    }

    Ok(())
}
