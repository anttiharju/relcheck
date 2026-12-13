use std::{
    collections::HashMap,
    fs::File,
    io::{BufRead, BufReader, Read},
    path::{Path, PathBuf},
    rc::Rc,
    sync::LazyLock,
};

use regex::Regex;

static LINK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"\]\(\.[^)"']*(?:"[^"]*"|'[^']*')?\)"#).unwrap());
static HEADING: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^#{1,6} [ \t]*").unwrap());
static UNDERLINE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(-+|=+)[ \t\r\n\f]*$").unwrap());
static HEADING_LINK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[(.*?)\]\([^)]*\)").unwrap());

pub struct Link {
    pub path: String,
    pub anchor: String,
    pub line: usize,
    pub column: usize,
    pub text: String,
}

#[derive(Default)]
pub struct Document {
    pub links: Vec<Link>,
    pub anchors: Vec<String>,
    pub lines: usize,
}

#[derive(Default)]
pub struct Scanner {
    cache: HashMap<PathBuf, Rc<Document>>,
}

impl Scanner {
    pub fn file(&mut self, path: &Path) -> Result<Rc<Document>, String> {
        if let Some(document) = self.cache.get(path) {
            return Ok(Rc::clone(document));
        }
        if path.is_dir() {
            return Err(format!("path is a directory, not a file: {}", path.display()));
        }
        let file = File::open(path).map_err(|e| format!("failed to open file {}: {e}", path.display()))?;
        let document = Rc::new(scan(BufReader::new(file))?);
        self.cache.insert(path.to_owned(), Rc::clone(&document));
        Ok(document)
    }
}

pub fn normalize(text: &str) -> String {
    let mut anchor = String::new();
    for c in text.to_lowercase().chars() {
        match c {
            'a'..='z' | '0'..='9' | '_' => anchor.push(c),
            ' ' | '-' if !anchor.ends_with('-') => anchor.push('-'),
            _ => {}
        }
    }
    anchor.trim_end_matches('-').to_owned()
}

fn scan(mut reader: impl BufRead) -> Result<Document, String> {
    let mut document = Document::default();
    let mut counts = HashMap::new();
    let mut comment = false;
    let mut code = false;
    let mut previous = String::new();
    let mut bytes = Vec::new();
    loop {
        bytes.clear();
        // Match bufio.Scanner's 64 KiB token limit, including the newline.
        let size = reader
            .by_ref()
            .take(65536)
            .read_until(b'\n', &mut bytes)
            .map_err(|e| format!("error scanning file: {e}"))?;
        if size == 0 {
            break;
        }
        if bytes.last() == Some(&b'\n') {
            bytes.pop();
        } else if size == 65536 {
            return Err("error scanning file: bufio.Scanner: token too long".into());
        }
        if bytes.last() == Some(&b'\r') {
            bytes.pop();
        }
        document.lines += 1;
        let line = String::from_utf8_lossy(&bytes);
        if comment || line.trim_start().starts_with("<!--") {
            comment = !line.contains("-->");
        } else if line
            .trim_start_matches([' ', '\t'])
            .strip_prefix("```")
            .is_some_and(|rest| !rest.contains("```"))
        {
            code = !code;
        } else if !code {
            let heading = if !previous.is_empty() && UNDERLINE.is_match(&line) {
                Some(normalize(&previous))
            } else {
                HEADING
                    .find(&line)
                    .map(|prefix| normalize(&HEADING_LINK.replace_all(&line[prefix.end()..], "$1")))
            };
            if let Some(anchor) = heading {
                let count = counts.entry(anchor.clone()).or_insert(0);
                document.anchors.push(if *count == 0 { anchor } else { format!("{anchor}-{count}") });
                *count += 1;
            } else {
                extract_links(&mut document, &line);
            }
        }
        previous = line.into_owned();
    }
    Ok(document)
}

fn extract_links(document: &mut Document, line: &str) {
    for found in LINK.find_iter(line) {
        let start = found.start() + 2;
        let raw = &line[start..found.end() - 1];
        let url = raw.split_once(['"', '\'']).map_or(raw, |(url, _)| url.trim());
        let (path, anchor) = url.split_once('#').unwrap_or((url, ""));
        document.links.push(Link {
            path: path.into(),
            anchor: anchor.into(),
            line: document.lines,
            column: start + 1,
            text: line.into(),
        });
    }
}
