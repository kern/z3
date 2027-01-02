//! Renames words in C files.

use std::collections::HashMap;
use std::path::Path;

use crate::{Result, text, write};

/// Renames in all C files of a folder, and prints how often in each.
pub fn all(names: &str, folder: &Path) -> Result {
    let pair = |line: &str| match *line.split(' ').collect::<Vec<_>>() {
        [old, new] => Ok((old.to_string(), new.to_string())),
        _ => Err(format!("`{line}` is not an old and a new name")),
    };
    let names = names.lines().map(pair).collect::<Result<HashMap<_, _>>>()?;
    let files = std::fs::read_dir(folder).map_err(|error| error.to_string())?;
    let mut files: Vec<_> = files.filter_map(|file| Some(file.ok()?.path())).collect();
    files.retain(|file| {
        file.extension()
            .is_some_and(|ending| ending == "c" || ending == "h")
    });
    files.sort();
    for file in files {
        let (renamed, count) = rename(&text(&file)?, &names);
        println!("{}: {count}", file.display());
        if count > 0 {
            write(&file, renamed)?;
        }
    }
    Ok(())
}

fn rename(text: &str, names: &HashMap<String, String>) -> (String, usize) {
    let is_word = |letter: char| letter.is_alphanumeric() || letter == '_';
    let mut count = 0;
    let mut all = String::new();
    let mut rest = text;
    while let Some(first) = rest.chars().next() {
        let end = rest
            .find(|letter| is_word(letter) != is_word(first))
            .unwrap_or(rest.len());
        let (own, others) = rest.split_at(end);
        match names.get(own) {
            Some(new) => {
                count += 1;
                all += new;
            }
            None => all += own,
        }
        rest = others;
    }
    (all, count)
}

#[test]
fn only_whole_words_are_renamed() {
    let names = HashMap::from([("a".to_string(), "b".to_string())]);
    assert_eq!(rename("a=aa+a_(a)", &names), ("b=aa+a_(b)".to_string(), 2));
}
