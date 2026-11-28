use isles_installer::{manage, Result};
use std::{env, path::PathBuf, process::ExitCode};
fn ensure(condition: bool, message: &str) -> Result<()> {
    if condition {
        Ok(())
    } else {
        Err(message.into())
    }
}
fn usage() {
    println!("Isles of the Caliph installer {}\n\nUsage: isles-installer <install|check|restore> <game-folder>\n\nClose the game before installing or restoring.\nThe runtime and patch metadata are embedded; Python is not required.\nSupported game: Steam build 20356265 / 1.3.4.",env!("CARGO_PKG_VERSION"));
}
fn run() -> Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    if args.len() == 1 && (args[0] == "--help" || args[0] == "-h") {
        usage();
        return Ok(());
    }
    if args.len() == 1 && (args[0] == "--version" || args[0] == "-V") {
        println!("isles-installer {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    ensure(
        args.len() == 2,
        "Usage: isles-installer <install|check|restore> <game-folder>",
    )?;
    let action = args[0].to_str().ok_or("Invalid action")?;
    ensure(
        ["install", "check", "restore"].contains(&action),
        "Action must be install, check, or restore",
    )?;
    let root = PathBuf::from(&args[1]).canonicalize()?;
    ensure(root.is_dir(), "Game folder must be a directory")?;
    manage(action, &root)
}
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}
