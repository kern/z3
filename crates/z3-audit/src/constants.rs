//! No magic constants in the engine or the kit: a number with a meaning has a
//! name, or a quest supplies it. Numbers inside `const`, `static` and `type`
//! items have one, and so do those in a list of a macro that makes such items, as
//! in `NAME = 7, 2;`. In a table of places, `LIST + 7: field` says that the field
//! begins at the seventh byte. 0, 1 and 2 may stand for themselves.
//!
//! Older files still have some. `constants-left.txt` says how many, and no file
//! may have more than that; a file that is not listed there has none. After
//! naming some, run this with `--update`.

use std::collections::BTreeMap;
use std::fs;
use std::sync::LazyLock;

use regex::Regex;

use crate::source::{Report, Result, Tree, regex, without_comments};

const LEFT: &str = "scripts/constants-left.txt";

pub fn check(tree: &Tree, report: &mut Report) -> Result {
    let tests = regex(r"/tests/|/examples/|_tests?/|tests?\.rs$");
    let mut found = BTreeMap::new();
    for folder in ["crates/z3-engine/src", "crates/z3-kit/src"] {
        for path in tree.rust_files(folder) {
            if tests.is_match(&path) {
                continue;
            }
            let count = count(&tree.read(&path)?);
            if count > 0 {
                found.insert(path, count);
            }
        }
    }
    if tree.has_option("--update") {
        let rows: String = found
            .iter()
            .map(|(path, count)| format!("{count} {path}\n"))
            .collect();
        fs::write(tree.root.join(LEFT), rows).map_err(|error| error.to_string())?;
    }
    let allowed = tree.read(LEFT)?;
    let row = |line: &str| {
        let (count, path) = line.trim().split_once(' ')?;
        Some((path.to_string(), count.parse::<usize>().ok()?))
    };
    let allowed = allowed.lines().map(|line| {
        row(line).ok_or_else(|| format!("{LEFT}: this line has no count and path: {line:?}"))
    });
    let allowed: BTreeMap<_, _> = allowed.collect::<Result<_>>()?;
    let worse = found.iter().filter_map(|(path, &count)| {
        let allowed = allowed.get(path).copied().unwrap_or(0);
        (count > allowed).then(|| format!("\n  {path}: {count}, and {allowed} are allowed"))
    });
    let worse: String = worse.collect();
    if !worse.is_empty() {
        return Err(format!("Magic constants, which need a name:{worse}"));
    }
    report.say(format!(
        "constants: {} without a name are left, in {} files",
        found.values().sum::<usize>(),
        found.len()
    ));
    Ok(())
}

fn count(source: &str) -> usize {
    static TESTS: LazyLock<Regex> =
        LazyLock::new(|| regex(r"(?m)^#\[cfg\(test\)\]\n(?:#\[[^\n]*\n)*mod "));
    static TEXT: LazyLock<Regex> = LazyLock::new(|| regex(r#"(?s)"(?:\\.|[^"\\])*""#));
    static LETTER: LazyLock<Regex> = LazyLock::new(|| regex(r"b?'(?:\\.|[^'\\])'"));
    let source = TESTS.split(source).next().unwrap_or_default();
    let source = without_comments(source);
    let source = TEXT.replace_all(&source, "\"\"");
    numbers(&unnamed(&LETTER.replace_all(&source, "' '")))
}

/// The code without what has a name.
fn unnamed(code: &str) -> String {
    // A parameter as in `<const N: usize>` is no item, and names nothing.
    static PARAMETER: LazyLock<Regex> = LazyLock::new(|| regex(r"([<,]\s*)const\s+(\w+\s*:)"));
    let code = PARAMETER.replace_all(code, "$1$2");
    static PLACE: LazyLock<Regex> = LazyLock::new(|| regex(r"(?m)^( {4}[A-Z][A-Z0-9_]*) \+ \w+:"));
    let code = &*PLACE.replace_all(&code, "$1:");
    static NAMED: LazyLock<Regex> = LazyLock::new(|| {
        regex(r"\b(?:(?:const|static)\s+\w+\s*:|type\s+\w+\s*=)|(?m)^ {4}[A-Z][A-Z0-9_]* =")
    });
    let mut rest = String::new();
    let mut from = 0;
    while let Some(found) = NAMED.find_at(code, from) {
        rest += &code[from..found.start()];
        let mut depth = 0;
        let end = code[found.end()..].find(|letter| {
            match letter {
                '(' | '[' | '{' => depth += 1,
                ')' | ']' | '}' => depth -= 1,
                _ => {}
            }
            letter == ';' && depth == 0
        });
        from = end.map_or(code.len(), |end| found.end() + end);
    }
    rest + &code[from..]
}

/// How many numbers there are that do not stand for themselves.
fn numbers(code: &str) -> usize {
    const KIND: &str = r"(?:_?[iuf]\d+|_?[iu]size)?";
    static FRACTION: LazyLock<Regex> = LazyLock::new(|| regex(&format!(r"^(\d[\d_]*\.\d+){KIND}")));
    static WHOLE: LazyLock<Regex> =
        LazyLock::new(|| regex(&format!(r"^(0x[0-9a-fA-F][0-9a-fA-F_]*|\d[\d_]*){KIND}")));
    let is_word = |letter: char| letter == '_' || letter.is_alphanumeric();
    let mut count = 0;
    let mut last = ' ';
    let mut at = 0;
    while let Some(letter) = code[at..].chars().next() {
        let found = (letter.is_ascii_digit() && last != '.' && !is_word(last)).then(|| {
            [&FRACTION, &WHOLE].into_iter().find_map(|form| {
                let found = form.captures(&code[at..])?;
                let end = at + found[0].len();
                let ends = !code[end..].chars().next().is_some_and(is_word);
                ends.then(|| (end, is_plain(&found[1])))
            })
        });
        if let Some(Some((end, is_plain))) = found {
            count += usize::from(!is_plain);
            last = '0';
            at = end;
        } else {
            last = letter;
            at += letter.len_utf8();
        }
    }
    count
}

fn is_plain(number: &str) -> bool {
    let number = number.replace('_', "");
    match number.strip_prefix("0x") {
        Some(digits) => matches!(digits.trim_start_matches('0'), "" | "1" | "2"),
        None => number
            .parse::<f64>()
            .is_ok_and(|value| [0.0, 1.0, 2.0].contains(&value)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_numbers_without_a_name_count() {
        assert_eq!(count("let a = 7 + 0x10_u8 + 1.5f32 + 2.0 + 1;"), 3);
        assert_eq!(count("const A: [u8; 3] = [4, 5, 6];\nlet b = A[0];"), 0);
        assert_eq!(count("let a = b.7 + c7; // 8\nlet d = \"9\";"), 0);
        assert_eq!(count("fields! { A:\n    NAME = 7, 0x30;\n}\nlet b = 9;"), 1);
        assert_eq!(count("stored! { A;\n    LIST + 7: field, [u8; 4];\n}"), 1);
        assert_eq!(count("const fn a() -> u8 { 9 }"), 1);
        assert_eq!(count("fn a<const N: usize>() { b(9); }\nc(8);"), 2);
        assert_eq!(count("a(9);\n#[cfg(test)]\nmod tests { b(8); }"), 1);
    }
}
