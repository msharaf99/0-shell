use std::fs;

pub fn run(args: &[String]) -> std::io::Result<()> {
    if args.is_empty() {
        eprintln!("mkdir: missing operand");
        return Ok(());
    }
    for a in args {
        if let Err(e) = fs::create_dir(a) {
            eprintln!("mkdir: {}: {}", a, e);
        }
    }
    Ok(())
}
