# 0-Shell

A simple Unix-like shell built in **Rust**.  
It supports interactive input, history, built-in commands, and safe signal handling.

---

## 🚀 Features
- Interactive REPL loop (Read–Eval–Print–Loop).
- Command history saved in `~/.0shell_history`.
- Bang expansion:
  - `!!` → last command.
  - `!N` → Nth command from history.
- Built-in commands:
  - `cd`, `pwd`, `ls`, `cat`, `echo`, `mkdir`, `rm`, `mv`, `cp`, `help`, `exit`.
- Colored prompt with `~` expansion.
- Handles `Ctrl+C` and `Ctrl+D` gracefully.

---

```bash
git clone <repo_url>
cd 0-shell
cargo build --release
