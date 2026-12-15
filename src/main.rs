use std::env;
use std::fs;
use std::io;
use std::path::Path;

fn remove(path: &Path) -> io::Result<()> {
    if !path.exists() {
        eprintln!("No such file or directory exists.");
    }

    if path.is_dir() {
        fs::remove_dir(path)?;
    } else {
        fs::remove_file(path)?;
    }

    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    if args.is_empty() {
        eprintln!("touch: missing file operand");
        std::process::exit(1);
    }

    for arg in args {
        let path = Path::new(&arg);
        if let Err(e) = remove(path) {
            eprintln!("remove: cannot remove '{}': {}", arg, e);
        }
    }
}
