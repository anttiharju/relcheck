mod check;
mod cli;
mod markdown;
mod reporter;

use signal_hook::{consts::SIGINT, iterator::Signals};
use std::{env, path::Path, process, thread};

fn main() -> process::ExitCode {
    let mut args = env::args();
    let executable = args.next().unwrap_or_default();
    let name = Path::new(&executable).file_name().unwrap_or_default().to_string_lossy();
    let program = name.to_string();
    let mut signals = Signals::new([SIGINT]).expect("Cannot set the interrupt handler");
    thread::spawn(move || {
        signals.forever().next();
        println!("\n{program}: interrupted");
        process::exit(1);
    });
    cli::run(&name, args)
}
