use std::fs;

pub fn run(args: &[String]) -> std::io::Result<()> {
    if args.len() < 2 {
        eprintln!("cp: missing operand");
        eprintln!("usage: cp <src> <dst>");
        return Ok(());
    }
    let src = &args[0];
    let dst = &args[1];
    if let Err(e) = fs::copy(src, dst) {
        eprintln!("cp: {} → {}: {}", src, dst, e);
    }
    Ok(())
}
