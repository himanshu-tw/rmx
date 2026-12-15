use std::env;
use std::fs;
use std::io;
use std::io::Error;
use std::path::Path;

fn remove(path: &Path, recursive: bool) -> io::Result<()> {
    if !path.exists() {
        return Err(Error::new(io::ErrorKind::NotFound, "No such file or directory"));
    }

    if path.is_dir() {
        if recursive {
            fs::remove_dir_all(path)?;
        } else {
            fs::remove_dir(path)?;
        }
    } else {
        fs::remove_file(path)?;
    }

    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    let mut recursive = false;
    let mut targets: Vec<String> = Vec::new();

    for arg in args {
        if arg == "-r" || arg == "--recursive" {
            recursive = true;
        } else if arg.starts_with('-') {
            eprintln!("No such flags");
            std::process::exit(1);
        } else {
            targets.push(arg);
        }
    }

    if targets.is_empty() {
        eprintln!("remove: missing file operand");
        std::process::exit(1);
    }

    for target in targets {
        let path = Path::new(&target);
        if let Err(e) = remove(path, recursive) {
            eprintln!("remove: cannot remove '{}': {}", target, e);
        }
    }
}
