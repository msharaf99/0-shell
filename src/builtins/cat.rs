use std::io::{self, Read, Write};
use std::fs::File;

pub fn run(args: &[String]) -> io::Result<()> {
    if args.is_empty() {
        // ما في ملفات → اقرأ من stdin
        let stdin = io::stdin();
        let mut handle_in = stdin.lock();
        let stdout = io::stdout();
        let mut handle_out = stdout.lock();

        let mut buf = [0u8; 4096];
        loop {
            let n = handle_in.read(&mut buf)?;
            if n == 0 { break; } // EOF (Ctrl+D)
            handle_out.write_all(&buf[..n])?;
        }
        return Ok(());
    }

    // عندك ملفات → اطبع محتواها
    for path in args {
        match File::open(path) {
            Ok(mut f) => {
                let mut buf = [0u8; 4096];
                let stdout = io::stdout();
                let mut handle_out = stdout.lock();
                loop {
                    let n = f.read(&mut buf)?;
                    if n == 0 { break; }
                    handle_out.write_all(&buf[..n])?;
                }
            }
            Err(e) => eprintln!("cat: {}: {}", path, e),
        }
    }
    Ok(())
}
