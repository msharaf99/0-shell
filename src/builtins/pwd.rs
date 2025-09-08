pub fn run() -> std::io::Result<()> {
    println!("{}", std::env::current_dir()?.display());
    Ok(())
}
