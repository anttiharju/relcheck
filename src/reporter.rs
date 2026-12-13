use std::io::{self, IsTerminal};

use crate::markdown::Link;

pub struct Reporter {
    verbose: bool,
    bold: &'static str,
    red: &'static str,
    yellow: &'static str,
    green: &'static str,
    gray: &'static str,
    reset: &'static str,
}

impl Reporter {
    pub fn new(verbose: bool, force_color: bool) -> Self {
        let color = force_color || io::stdout().is_terminal();
        let style = |code| if color { code } else { "" };
        Self {
            verbose,
            bold: style("\x1b[1m"),
            red: style("\x1b[31m"),
            yellow: style("\x1b[33m"),
            green: style("\x1b[32m"),
            gray: style("\x1b[90m"),
            reset: style("\x1b[0m"),
        }
    }

    pub fn missing(&self, name: &str) {
        println!("{}Error:{} {}File not found: {}{name}", self.bold, self.reset, self.red, self.reset);
    }

    pub fn scan_error(&self, name: &str, error: &str) {
        println!("{}Error:{} Could not process file {name}: {error}", self.bold, self.reset);
    }

    pub fn broken(&self, name: &str, link: &Link, reason: &str) {
        println!(
            "{}{name}:{}:{}:{} {}broken relative link ({reason}):{}",
            self.bold, link.line, link.column, self.reset, self.red, self.reset
        );
        println!("{}", link.text);
        println!("{}{}^{}", self.yellow, " ".repeat(link.column - 1), self.reset);
    }

    pub fn summary(&self, name: &str, valid: usize, broken: bool) {
        if !self.verbose {
            return;
        }
        if valid == 0 {
            if !broken {
                println!("{}✓{} {name}: {}no relative links{}", self.green, self.reset, self.gray, self.reset);
            }
            return;
        }
        let plural = if valid == 1 { "" } else { "s" };
        let count = format!("{valid} valid relative link{plural}");
        if broken {
            println!("{}{name}: also has {count}{}", self.gray, self.reset);
        } else {
            println!("{}✓{} {name}: {count}", self.green, self.reset);
        }
    }

    pub fn success(&self) {
        if self.verbose {
            println!("{}✓{} {}All relative links are valid!{}", self.green, self.reset, self.bold, self.reset);
        }
    }
}
