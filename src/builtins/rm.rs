use std::fs;

pub fn run(args: &[String]) -> std::io::Result<()> {
    if args.is_empty() {
        eprintln!("rm: missing operand");
        return Ok(());
    }

    let mut recursive = false;
    let mut targets: Vec<&str> = Vec::new();
    for a in args {
        if a == "-r" {
            recursive = true;
        } else {
            targets.push(a);
        }
    }

    for t in targets {
        match fs::metadata(t) {
            Ok(md) => {
                if md.is_dir() {
                    if recursive {
                        if let Err(e) = fs::remove_dir_all(t) {
                            eprintln!("rm: {}: {}", t, e);
                        }
                    } else {
                        eprintln!("rm: {}: is a directory (use -r)", t);
                    }
                } else {
                    if let Err(e) = fs::remove_file(t) {
                        eprintln!("rm: {}: {}", t, e);
                    }
                }
            }
            Err(e) => eprintln!("rm: {}: {}", t, e),
        }
    }
    Ok(())
}
