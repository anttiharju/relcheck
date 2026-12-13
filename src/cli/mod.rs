use std::{
    env,
    process::{Command, ExitCode},
};

use crate::{check, reporter::Reporter};

enum Mode {
    Usage,
    Version,
    All,
    Files,
}

pub fn run(name: &str, mut args: impl Iterator<Item = String>) -> ExitCode {
    let mut files = Vec::new();
    let mut mode = Mode::Usage;
    let mut directory = String::new();
    let mut verbose = false;
    let mut color = false;
    // The last command or filename selects the mode. Flags can appear anywhere.
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--verbose" => verbose = true,
            "--color=always" => color = true,
            "-C" | "--directory" => match args.next() {
                Some(path) => directory = path,
                None => mode = Mode::Usage,
            },
            "version" | "-v" | "--version" => mode = Mode::Version,
            "all" => mode = Mode::All,
            _ => {
                mode = Mode::Files;
                files.push(arg);
            }
        }
    }
    if !directory.is_empty() && env::set_current_dir(directory).is_err() {
        println!("Error: Unable to change directory.");
        return ExitCode::from(4);
    }
    match mode {
        Mode::Usage => {
            println!("Usage: relcheck [--verbose] [--color=always] <file1.md> [file2.md] ...");
            println!("   or: relcheck [--verbose] [--color=always] all  (to check all *.md files tracked by Git)");
            println!("   or: relcheck version  (to show version information)");
            return ExitCode::from(3);
        }
        Mode::Version => {
            println!(
                "{name} has version {} built with {} from {} on {}",
                env!("CARGO_PKG_VERSION"),
                env!("COMPILER"),
                option_env!("REVISION").unwrap_or("unknown"),
                option_env!("COMMIT_DATE").unwrap_or("unknown")
            );
            return ExitCode::SUCCESS;
        }
        Mode::All => files = tracked_markdown(),
        Mode::Files => {}
    }
    if check::files(files, &Reporter::new(verbose, color)) {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(5)
    }
}

fn tracked_markdown() -> Vec<String> {
    // As in the Go CLI, a failed Git lookup selects no files.
    match Command::new("git").args(["ls-files", "-z", "*.md"]).output() {
        Ok(output) if output.status.success() => String::from_utf8_lossy(&output.stdout).split_terminator('\0').map(String::from).collect(),
        _ => Vec::new(),
    }
}
