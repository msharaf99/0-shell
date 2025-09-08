pub fn run() {
    println!(
r#"Built-ins:
  echo <text>            - print text
  cd [dir]               - change directory (no arg -> $HOME)
  pwd                    - print working directory
  ls [-a] [-F] [-l] [p]  - list files (a: show hidden, F: classify, l: long)
  cat <file...>          - print files
  cp <src> <dst>         - copy file
  rm [-r] <path...>      - remove file(s) or directories with -r
  mv <src> <dst>         - move/rename
  mkdir <dir...>         - create directories
  exit                   - exit the shell

Notes:
  • No external programs are run by this shell.
  • Pipes/Redirection/Globbing are out of scope unless you add them as bonus.
"#);
}
