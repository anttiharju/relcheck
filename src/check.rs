use std::path::{Path, PathBuf};

use path_clean::PathClean;

use crate::{
    markdown::{Link, Scanner, normalize},
    reporter::Reporter,
};

pub fn files(files: Vec<String>, report: &Reporter) -> bool {
    let mut scanner = Scanner::default();
    let mut success = true;
    for name in files {
        let file = Path::new(&name);
        if matches!(file.try_exists(), Ok(false)) {
            report.missing(&name);
            success = false;
            continue;
        }
        let document = match scanner.file(file) {
            Ok(document) => document,
            Err(error) => {
                report.scan_error(&name, &error);
                success = false;
                continue;
            }
        };
        let mut valid = 0;
        for link in &document.links {
            match validate(&mut scanner, file, link) {
                Ok(()) => valid += 1,
                Err(Error::Broken(reason)) => report.broken(&name, link, reason),
                Err(Error::Scan(error)) => report.scan_error(&name, &error),
            }
        }
        let broken = valid != document.links.len();
        report.summary(&name, valid, broken);
        success &= !broken;
    }
    if success {
        report.success();
    }
    success
}

enum Error {
    Broken(&'static str),
    Scan(String),
}

fn validate(scanner: &mut Scanner, file: &Path, link: &Link) -> Result<(), Error> {
    let target = file.parent().unwrap_or(Path::new(".")).join(decode(&link.path)?).clean();
    if matches!(target.try_exists(), Ok(false)) {
        return Err(Error::Broken("target not found"));
    }
    if link.anchor.is_empty() {
        return Ok(());
    }
    if target.is_dir() {
        return Err(Error::Broken("cannot refer to a heading of a directory"));
    }
    let document = scanner.file(&target).map_err(Error::Scan)?;
    if let Some(digits) = link
        .anchor
        .strip_prefix('L')
        .filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
    {
        let line = digits.parse::<isize>().map_err(|_| Error::Broken("invalid line number"))?;
        if line == 0 || line as usize > document.lines {
            return Err(Error::Broken("line number out of range"));
        }
    } else if !document.anchors.contains(&normalize(&link.anchor)) {
        return Err(Error::Broken("heading not found"));
    }
    Ok(())
}

// Go's QueryUnescape treats '+' as a space and rejects incomplete escapes.
fn decode(path: &str) -> Result<PathBuf, Error> {
    let mut decoded = Vec::new();
    let mut bytes = path.as_bytes();
    while let Some((&byte, rest)) = bytes.split_first() {
        match byte {
            b'%' => {
                let Some(hex) = rest.get(..2).filter(|pair| pair.iter().all(u8::is_ascii_hexdigit)) else {
                    let escape = String::from_utf8_lossy(&bytes[..bytes.len().min(3)]);
                    return Err(Error::Scan(format!("invalid URL escape {escape:?}")));
                };
                decoded.push(u8::from_str_radix(std::str::from_utf8(hex).unwrap(), 16).unwrap());
                bytes = &rest[2..];
            }
            _ => {
                decoded.push(if byte == b'+' { b' ' } else { byte });
                bytes = rest;
            }
        }
    }
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        Ok(std::ffi::OsString::from_vec(decoded).into())
    }
    #[cfg(not(unix))]
    Ok(String::from_utf8_lossy(&decoded).into_owned().into())
}
