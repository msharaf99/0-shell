use std::{env, path::PathBuf};

const C_RESET: &str = "\x1b[0m";
const C_CYAN: &str  = "\x1b[36m";
const C_BOLD: &str  = "\x1b[1m";

pub fn make_prompt() -> std::io::Result<String> {
    let cwd = env::current_dir().unwrap_or(PathBuf::from("?"));
    let nice = nice_path(&cwd);
    // مثال: ~projects/shell0 $  (بلون سماوي عريض)
    Ok(format!("{C_BOLD}{C_CYAN}{}{C_RESET} $ ", nice))
}

fn nice_path(p: &std::path::Path) -> String {
    if let Ok(home) = std::env::var("HOME") {
        if let Ok(abs) = p.canonicalize() {
            let home = std::path::PathBuf::from(home);
            if abs.starts_with(&home) {
                let rest = abs.strip_prefix(&home).unwrap().to_string_lossy();
                return format!("~{}", rest);
            }
        }
    }
    p.display().to_string()
}
