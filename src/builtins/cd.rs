use std::{env, path::PathBuf};

pub fn run(args: &[String]) {
    let target = if args.is_empty() {
        match env::var("HOME") {
            Ok(h) => PathBuf::from(h),
            Err(_) => { eprintln!("cd: HOME not set"); return; }
        }
    } else {
        PathBuf::from(&args[0])
    };
    if let Err(e) = env::set_current_dir(&target) {
        eprintln!("cd: {}: {}", target.display(), e);
    }
}
