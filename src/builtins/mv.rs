use std::fs;

pub fn run(args: &[String]) -> std::io::Result<()> {
    if args.len() < 2 {
        eprintln!("mv: missing operand");
        eprintln!("usage: mv <src> <dst>");
        return Ok(());
    }
    let src = &args[0];
    let dst = &args[1];
    if let Err(e) = fs::rename(src, dst) {
        eprintln!("mv: {} → {}: {}", src, dst, e);
    }
    Ok(())
}
