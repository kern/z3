//! Functions of C that have no function of the same name in Rust. Names may
//! differ as [`names`] says, where somebody compared what they do.

mod names;

use std::collections::{HashMap, HashSet};
use std::process::Command;

use names::{EQUIVALENT, PAIRS};

use crate::source::{Report, Result, Tree, ensure, parts, regex};

pub fn check(tree: &Tree, report: &mut Report) -> Result {
    let equivalent: HashMap<_, _> = EQUIVALENT.iter().copied().collect();
    let (mut total, mut missing) = (0, Vec::new());
    for (c_path, rust_paths) in PAIRS {
        let originals = c_functions(tree, c_path)?;
        let own = Names::read(tree, rust_paths)?;
        let gone: Vec<_> = originals
            .iter()
            .filter(|name| !own.has(name, equivalent.get(&***name).copied()))
            .collect();
        report.say(format!(
            "{c_path:<24} {:>4}/{:<4} missing {}",
            originals.len() - gone.len(),
            originals.len(),
            gone.len()
        ));
        total += originals.len();
        missing.extend(gone.into_iter().map(|name| format!("\n  {c_path}: {name}")));
    }
    report.say(format!(
        "TOTAL                    {:>4}/{total:<4} missing {}",
        total - missing.len(),
        missing.len()
    ));
    ensure!(
        missing.is_empty(),
        "Functions of C that are not in Rust:{}",
        missing.concat()
    );
    Ok(())
}

fn c_functions(tree: &Tree, path: &str) -> Result<Vec<String>> {
    let output = Command::new("ctags")
        .args(["-x", path])
        .current_dir(&tree.root)
        .output();
    let output = output.map_err(|error| format!("ctags: {error}"))?;
    ensure!(output.status.success(), "ctags failed for {path}");
    // Each line has a name, the number of its line, the file and the text.
    let row = regex(r"^\s*(\S+)\s+\S+\s+\S+\s+(.*)$");
    let text = String::from_utf8_lossy(&output.stdout);
    let function = |line| {
        let found = row.captures(line)?;
        let is_function = found[2].contains('{') && !found[2].contains("#define");
        is_function.then(|| found[1].to_string())
    };
    Ok(text.lines().filter_map(function).collect())
}

/// The functions of some files of Rust.
struct Names {
    all: HashSet<String>,
    /// Without underscores, as [`normal`] has them.
    normal: HashSet<String>,
}

impl Names {
    fn read(tree: &Tree, paths: &[&str]) -> Result<Self> {
        let tests = regex(r"tests?\.rs$|frozen");
        let mut all = HashSet::new();
        for &path in paths {
            let folder = path.strip_suffix(".rs").unwrap_or(path);
            let mut files = tree.rust_files(folder.strip_suffix("/mod").unwrap_or(folder));
            files.retain(|part| !tests.is_match(part) && part != path);
            files.push(path.to_string());
            for file in files.iter().filter(|file| tree.root.join(file).is_file()) {
                let source = tree.read(file)?;
                let names = parts(
                    &source,
                    r"(?:pub\s+)?(?:const\s+)?fn\s+([A-Za-z_][A-Za-z0-9_]*)",
                );
                all.extend(names.into_iter().map(ToString::to_string));
            }
        }
        let normal = all.iter().map(|name| normal(name)).collect();
        Ok(Self { all, normal })
    }

    /// Whether there is a function for one of C.
    fn has(&self, original: &str, reviewed: Option<&str>) -> bool {
        reviewed.is_some_and(|name| self.all.contains(name) || self.all.contains(&plain(name)))
            || self.has_alike(&normal(original))
            || self.has_alike(&normal(&plain(original)))
    }

    /// Whether one is the same apart from what its file or owner already says.
    fn has_alike(&self, original: &str) -> bool {
        /// Shorter names say too little.
        const LONG: usize = 5;
        /// C has the name of the file before that of a function. In Rust the
        /// owner has it, as in `cpu_adc` and `Cpu::adc`.
        const OWNERS: [&str; 9] = [
            "apu", "cart", "cpu", "dma", "dsp", "input", "ppu", "snes", "spc",
        ];
        let short = OWNERS
            .iter()
            .filter_map(|owner| original.strip_prefix(owner));
        let mut variants = short.filter(|name| !name.is_empty()).chain([original]);
        variants.any(|name| {
            self.normal.contains(name)
                || self
                    .normal
                    .iter()
                    .any(|own| own.len() >= LONG && (name.ends_with(&**own) || own.ends_with(name)))
        })
    }
}

fn normal(name: &str) -> String {
    name.to_lowercase().replace('_', "")
}

/// A name in the engine's words, which are not those of the console. Each word
/// of the hardware has one fixed replacement.
fn plain(name: &str) -> String {
    const WORDS: [(&str, &str); 9] = [
        ("oam", "cel"),
        ("vram", "canvas"),
        ("hdma", "raster"),
        ("dma", "transfer"),
        ("nmi", "refresh"),
        ("wram", "memory"),
        ("sram", "save_file"),
        ("cgram", "palette"),
        ("ppu", "display"),
    ];
    let word = |word: &str| {
        let found = WORDS.iter().find(|pair| pair.0 == word.to_lowercase());
        found.map_or(word, |pair| pair.1).to_string()
    };
    words(name).into_iter().map(word).collect()
}

/// `NMI_DoUpdates2` has the words NMI, _, Do and Updates2.
fn words(name: &str) -> Vec<&str> {
    let is_small = |byte: &u8| byte.is_ascii_lowercase() || byte.is_ascii_digit();
    let mut all = Vec::new();
    let mut rest = name;
    while let Some(first) = rest.bytes().next() {
        let large = rest.bytes().take_while(u8::is_ascii_uppercase).count();
        let next_is_small = rest
            .as_bytes()
            .get(large)
            .is_some_and(u8::is_ascii_lowercase);
        let length = match large {
            0 if first == b'_' => 1,
            0 | 1 if large == 0 || next_is_small => {
                large
                    + rest.as_bytes()[large..]
                        .iter()
                        .take_while(|byte| is_small(byte))
                        .count()
            }
            // The last large letter begins the next word.
            _ if next_is_small => large - 1,
            _ => large,
        };
        let (word, others) = rest.split_at(length.max(1));
        all.push(word);
        rest = others;
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_fall_into_words() {
        assert_eq!(words("NMI_DoUpdates2"), ["NMI", "_", "Do", "Updates2"]);
        assert_eq!(words("HDMAFoo"), ["HDMA", "Foo"]);
        assert_eq!(words("drawOam"), ["draw", "Oam"]);
        assert_eq!(plain("ClearOamBuffer"), "ClearcelBuffer");
    }
}
