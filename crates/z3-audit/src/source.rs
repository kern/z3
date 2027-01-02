//! Reading sources, and comparing parts of them.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use regex::{Captures, Regex};
use sha2::{Digest, Sha256};

/// What is wrong, in words.
pub type Result<T = ()> = std::result::Result<T, String>;

/// Returns with a message unless something holds.
macro_rules! ensure {
    ($holds:expr, $($message:tt)+) => {
        if !$holds {
            return Err(format!($($message)+));
        }
    };
}
pub(crate) use ensure;

/// What a check has to say when all is well.
#[derive(Debug, Default)]
pub struct Report {
    pub lines: Vec<String>,
}

impl Report {
    pub fn say(&mut self, line: impl Into<String>) {
        self.lines.push(line.into());
    }
}

/// The folder with all sources.
#[derive(Debug)]
pub struct Tree {
    pub root: PathBuf,
    options: Vec<String>,
}

impl Tree {
    /// The nearest one around the current folder.
    pub fn find(options: Vec<String>) -> Result<Self> {
        let here = std::env::current_dir().map_err(|error| error.to_string())?;
        let is_root = |path: &&Path| path.join("c/src").is_dir() && path.join("crates").is_dir();
        let root = here.ancestors().find(is_root);
        let root = root.ok_or("run this inside the repository")?.to_path_buf();
        Ok(Self { root, options })
    }

    pub fn has_option(&self, name: &str) -> bool {
        self.options.iter().any(|option| option == name)
    }

    pub fn read(&self, path: &str) -> Result<String> {
        fs::read_to_string(self.root.join(path)).map_err(|error| format!("{path}: {error}"))
    }

    /// All Rust files in a folder and those in it, in order.
    pub fn rust_files(&self, folder: &str) -> Vec<String> {
        fn visit(root: &Path, folder: &Path, all: &mut Vec<String>) {
            let Ok(entries) = fs::read_dir(root.join(folder)) else {
                return;
            };
            for entry in entries.flatten() {
                let path = folder.join(entry.file_name());
                if entry.path().is_dir() {
                    visit(root, &path, all);
                } else if path.extension().is_some_and(|ending| ending == "rs") {
                    all.push(path.to_string_lossy().into_owned());
                }
            }
        }
        let mut all = Vec::new();
        visit(&self.root, Path::new(folder), &mut all);
        all.sort();
        all
    }
}

/// A pattern of this program itself.
pub fn regex(pattern: &str) -> Regex {
    Regex::new(pattern).expect("the patterns are correct")
}

/// The first group of the first place that a pattern fits.
pub fn part<'a>(source: &'a str, pattern: &str) -> Option<&'a str> {
    Some(regex(pattern).captures(source)?.get(1)?.as_str())
}

/// Every first group of a pattern.
pub fn parts<'a>(source: &'a str, pattern: &str) -> Vec<&'a str> {
    let pattern = regex(pattern);
    let first = |found: Captures<'a>| found.get(1).map_or("", |group| group.as_str());
    pattern.captures_iter(source).map(first).collect()
}

/// A number as C and Rust write them.
pub fn number(text: &str) -> Result<i64> {
    let (sign, digits) = text.strip_prefix('-').map_or((1, text), |rest| (-1, rest));
    let value = match digits.strip_prefix("0x") {
        Some(digits) => i64::from_str_radix(digits, 16),
        None => digits.parse(),
    };
    value
        .map(|value| sign * value)
        .map_err(|_| format!("{text} is no number"))
}

pub fn without_comments(source: &str) -> String {
    static COMMENT: LazyLock<Regex> = LazyLock::new(|| regex(r"//[^\n]*"));
    COMMENT.replace_all(source, "").into_owned()
}

/// Nothing but the code: no comments and no spaces.
pub fn bare(source: &str) -> String {
    without_comments(source).split_ascii_whitespace().collect()
}

pub fn digest(text: &str) -> String {
    let digest = Sha256::digest(text.as_bytes());
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// From a place to the end of the block that opens after it.
pub fn block<'a>(source: &'a str, from: usize, name: &str) -> Result<&'a str> {
    let missing = || format!("unclosed block of {name}");
    let opening = from + source[from..].find('{').ok_or_else(missing)?;
    let mut depth = 0;
    for (at, letter) in source[opening..].char_indices() {
        match letter {
            '{' => depth += 1,
            '}' => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            return Ok(&source[from..=opening + at]);
        }
    }
    Err(missing())
}

/// The lines of a table that have something in them.
pub fn rows(body: &str) -> impl Iterator<Item = &str> {
    body.lines().filter(|line| !line.trim().is_empty())
}

/// A change to one of the sources.
type Change<'a> = &'a dyn Fn(&str) -> String;

/// A check has to notice each of these changes to the sources it compares.
pub fn notices<const N: usize>(
    name: &str,
    sources: &[String; N],
    compare: impl Fn(&[String; N]) -> Result,
    changes: &[(usize, Change<'_>)],
) -> Result {
    compare(sources)?;
    for (number, (which, change)) in changes.iter().enumerate() {
        let mut changed = sources.clone();
        changed[*which] = change(&sources[*which]);
        ensure!(
            changed != *sources,
            "{name}: change {number} changes nothing"
        );
        ensure!(
            compare(&changed).is_err(),
            "{name}: change {number} is not noticed"
        );
    }
    Ok(())
}

/// Replaces the first of something.
pub fn swap(from: &'static str, to: &'static str) -> impl Fn(&str) -> String {
    move |source| source.replacen(from, to, 1)
}

/// Replaces the first place that a pattern fits.
pub fn swap_pattern(from: &'static str, to: &'static str) -> impl Fn(&str) -> String {
    move |source| regex(from).replace(source, to).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_read_as_in_the_sources() {
        assert_eq!(number("-0x1f"), Ok(-31));
        assert_eq!(number("20"), Ok(20));
        assert!(number("0x").is_err());
    }

    #[test]
    fn blocks_end_where_they_should() {
        assert_eq!(block("fn a() { { } } }", 0, "a"), Ok("fn a() { { } }"));
        assert!(block("fn a() { {", 0, "a").is_err());
    }

    #[test]
    fn code_is_all_that_is_left() {
        assert_eq!(bare("a // b\n  c"), "ac");
    }
}
