use std::env;
use std::fs;
use std::io;
use std::io::Error;
use std::path::Path;
use trash;

fn remove(path: &Path, recursive: bool, permanent: bool) -> Result<(), Box<dyn std::error::Error>> {
    if !path.exists() {
        return Err(Error::new(io::ErrorKind::NotFound, "No such file or directory").into());
    }

    if permanent {
        if path.is_dir() {
            if recursive {
                fs::remove_dir_all(path)?;
            } else {
                fs::remove_dir(path)?;
            }
        } else {
            fs::remove_file(path)?;
        }
    } else {
        if !recursive && path.is_dir() && path.read_dir()?.next().is_some() {
            return Err("Directory not empty (use -r)".into());
        } else {
            trash::delete(path)?;
        }
    }

    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    let mut recursive = false;
    let mut permanent = false;
    let mut targets: Vec<String> = Vec::new();

    for arg in args {
        if arg == "-r" || arg == "--recursive" {
            recursive = true;
        } else if arg == "-p" || arg == "--permanent" {
            permanent = true;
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
        if let Err(e) = remove(path, recursive, permanent) {
            eprintln!("remove: cannot remove '{}': {}", target, e);
        }
    }
}
