//! Keeps three things apart: the engine, the quests that run on it, and the
//! original console with its memory, which only the parity side knows.
//! `docs/quest-engine-boundary.md` explains the rules and lists what was moved.

use std::collections::HashMap;
use std::process::Command;
use std::sync::LazyLock;

use regex::Regex;

use crate::source::{Report, Result, Tree, number, part, parts, regex};

const CLEAN: &[&str] = &[
    "z3-engine",
    "z3-player",
    "z3-kit",
    "z3-game",
    "z3-quests",
    "z3-play",
];

/// What each crate may depend on.
const DEPENDENCIES: [(&str, &[&str]); 7] = [
    ("z3-engine", &[]),
    ("z3-synth", &[]),
    ("z3-player", &["z3-engine", "z3-synth"]),
    ("z3-game", &["z3-engine", "z3-kit"]),
    ("z3-kit", &["png", "z3-engine", "z3-player"]),
    ("z3-quests", &["z3-engine", "z3-kit", "z3-player"]),
    (
        "z3-play",
        &[
            "z3-engine",
            "z3-game",
            "z3-kit",
            "z3-player",
            "z3-quests",
            "z3-host",
            "z3-synth",
            "serde",
            "toml",
        ],
    ),
];

/// What the original does not have at all: worlds with other rules, lands with
/// their pits and solid characters, and numbers of more than two bytes. With
/// their defaults nothing changes, so the original adventure must not answer
/// them.
const WIDE: [&str; 11] = [
    "in_world",
    "limits",
    "character_health",
    "hit_strength",
    "land",
    "land_outside",
    "on_tile_worked",
    "is_about",
    "pit_damage",
    "is_solid",
    "gait",
];
/// Not decisions about play: what the quest is called and what it saves.
const NO_DECISIONS: [&str; 3] = ["name", "new_state", "chapter_save"];

/// Words of the console's hardware, on their own.
static HARDWARE: LazyLock<Regex> = LazyLock::new(|| {
    regex(
        r"(?i)(?:^|[^a-z])(?:wram|vram|sram|cgram|oam|hdma|dma|nmi|ppu|apu|spc|snes|mode7|m7[a-dxy]|inidisp|[bw]g?[1-4][hv]ofs|7[ef]_?[0-9a-f]{4})(?:$|[^a-z])",
    )
});
/// Ways to reach state by the original's address.
static BY_ADDRESS: LazyLock<Regex> = LazyLock::new(|| {
    regex(
        r"Field::original\(|\.address\(\)|\b(?:to_image|from_image(?:_for)?|load_image|legacy_(?:read|write)\w*|copy_legacy_\w+|read_[ui](?:8|16|32)\(0x|write_[ui](?:8|16|32)\(0x)",
    )
});
/// Names that belong to one adventure.
static STORY: LazyLock<Regex> = LazyLock::new(|| {
    regex(
        r"(?i)agahnim|ganon|sahasrahla|kakariko|hyrule|triforce|\bkiki\b|\bzora|hobo|locksmith|thieves|lumberjack|death_?mountain|misery|desert_palace|tagalong_[A-Z]",
    )
});

fn is_hardware(text: &str) -> bool {
    HARDWARE.is_match(text)
}

fn is_by_address(text: &str) -> bool {
    BY_ADDRESS.is_match(text)
}

fn is_story(text: &str) -> bool {
    /// The name of a kind of picture, which is not of that story.
    const NOT_A_NAME: &str = "ganondorf_";
    STORY.is_match(&text.to_lowercase().replace(NOT_A_NAME, " "))
}

pub fn check(tree: &Tree, report: &mut Report) -> Result {
    words(tree, report)?;
    dependencies(tree, report)?;
    places(tree, report)?;
    rules(tree, report)?;
    builds(tree, report)
}

fn none(title: &str, mut rows: Vec<String>) -> Result {
    const SHOWN: usize = 40;
    if rows.is_empty() {
        return Ok(());
    }
    let mut seen = std::collections::HashSet::new();
    rows.retain(|row| seen.insert(row.clone()));
    rows.truncate(SHOWN);
    Err(format!("{title}:\n  {}", rows.join("\n  ")))
}

fn words(tree: &Tree, report: &mut Report) -> Result {
    type Rule = (&'static str, &'static [&'static str], fn(&str) -> bool);
    const RULES: [Rule; 3] = [
        (
            "Hardware words in the engine or a quest",
            CLEAN,
            is_hardware,
        ),
        (
            "State reached by address in the engine or a quest",
            CLEAN,
            is_by_address,
        ),
        ("Story names in the engine", &["z3-engine"], is_story),
    ];
    for (title, crates, is_wrong) in RULES {
        none(title, scan(tree, crates, is_wrong)?)?;
    }
    report
        .say("Engine and quests: no hardware words, no access by address; engine: no story names");
    Ok(())
}

/// The lines of some crates, without their tests, that something is true of.
fn scan(tree: &Tree, crates: &[&str], is_wrong: impl Fn(&str) -> bool) -> Result<Vec<String>> {
    static TESTS: LazyLock<Regex> = LazyLock::new(|| {
        regex(r"/tests/|/examples/|_tests?/|tests?\.rs$|frozen|original_(?:image|access)\.rs$")
    });
    // Files of C that comments point to, the parity crate and long digests.
    static ALLOWED: LazyLock<Regex> = LazyLock::new(|| {
        regex(r#"(?:c/)?src/\w+\.[ch]|z3_verify::[\w:]+|saves/sram\.dat|"[0-9a-fA-F]{20,}"#)
    });
    let mut all = Vec::new();
    for name in crates {
        for path in tree.rust_files(&format!("crates/{name}/src")) {
            if TESTS.is_match(&path) {
                continue;
            }
            for (number, line) in production(&tree.read(&path)?) {
                if is_wrong(&ALLOWED.replace_all(line, "")) {
                    all.push(format!("{path}:{number}: {}", line.trim()));
                }
            }
        }
    }
    Ok(all)
}

/// Lines and their numbers, without the items under `#[cfg(test)]`.
fn production(source: &str) -> Vec<(usize, &str)> {
    let mut inside: Option<&str> = None;
    let mut all = Vec::new();
    for (number, line) in (1..).zip(source.lines()) {
        if let Some(indent) = inside {
            let ends = line.strip_prefix(indent).is_some_and(|rest| {
                let is_item = !rest.starts_with(char::is_whitespace)
                    && !rest.starts_with("#[")
                    && !rest.starts_with("//");
                rest.starts_with('}') || is_item && rest.len() > 1 && rest.ends_with(';')
            });
            if ends {
                inside = None;
            }
            continue;
        }
        let code = line.trim_start();
        if code.starts_with("#[cfg(test)]") {
            inside = Some(&line[..line.len() - code.len()]);
        } else {
            all.push((number, line));
        }
    }
    all
}

fn dependencies(tree: &Tree, report: &mut Report) -> Result {
    for (name, allowed) in DEPENDENCIES {
        let manifest = tree.read(&format!("crates/{name}/Cargo.toml"))?;
        let section = manifest
            .split_once("[dependencies]\n")
            .map_or("", |(_, rest)| rest);
        let section = section.split("\n[").next().unwrap_or_default();
        let all = parts(section, r"(?m)^([\w-]+) *=");
        let extra = all.iter().filter(|name| !allowed.contains(name));
        none(
            &format!("{name} may not depend on"),
            extra.map(ToString::to_string).collect(),
        )?;
        if section.contains("layout") || section.contains("test-support") {
            none(
                &format!("{name} turns on the parity features"),
                vec![section.to_string()],
            )?;
        }
    }
    report.say("Dependencies: quest -> player -> engine; only the console and the comparison know the mapping");
    Ok(())
}

/// Every field of the mapping pairs with a C variable at the same address.
fn places(tree: &Tree, report: &mut Report) -> Result {
    let mut variables: HashMap<i64, Vec<String>> = HashMap::new();
    let define = regex(r"^#define (\w+)\b.*g_ram\s*\+\s*(0x[0-9a-fA-F]+|\d+)");
    for path in ["c/src/variables.h", "c/src/features.h"] {
        for found in tree
            .read(path)?
            .lines()
            .filter_map(|line| define.captures(line))
        {
            variables
                .entry(number(&found[2])?)
                .or_default()
                .push(found[1].to_lowercase());
        }
    }
    let source = tree.read("crates/z3-verify/src/mapping/places.rs")?;
    let row = regex(r"(?m)^ {4}(\w+) = (0x[0-9a-fA-F]+), 0x[0-9a-fA-F]+;(?: // (\w+))?$");
    let (mut unnamed, mut wrong) = (0, Vec::new());
    for found in row.captures_iter(&source) {
        let (name, address) = (&found[1], &found[2]);
        let claimed = found.get(3).map(|name| name.as_str());
        match (variables.get(&number(address)?), claimed) {
            (None, None) => unnamed += 1,
            (None, Some(claimed)) => {
                unnamed += 1;
                wrong.push(format!(
                    "{name} has no C variable at {address} but claims {claimed}"
                ));
            }
            (Some(known), _) => {
                if !known.contains(&claimed.unwrap_or(name).to_lowercase()) {
                    wrong.push(format!("{name} at {address}: C has {}", known.join(", ")));
                }
            }
        }
    }
    none("Places that do not match c/src/variables.h", wrong)?;
    report.say(format!(
        "Places: every one pairs with its C variable ({unnamed} are free bytes in C)"
    ));
    Ok(())
}

/// Every decision a quest makes is compared with C by `verify rules`.
fn rules(tree: &Tree, report: &mut Report) -> Result {
    let source = tree.read("crates/z3-engine/src/quest.rs")?;
    let quest =
        part(&source, r"(?ms)^(pub trait Quest: .*?^\})").ok_or("there is no trait Quest")?;
    let decisions = parts(quest, r"(?m)^    fn (\w+)");
    let source = tree.read("crates/z3-verify/src/rule_probe/rules.rs")?;
    let checked = parts(&source, r"(?m)^    (?:pure|live|acts) (\w+)\(");
    let answer = regex(&format!(r"^\s*fn (?:{})\(", WIDE.join("|")));
    none(
        "The original adventure answers questions that C does not have",
        scan(tree, &["z3-game"], |text| answer.is_match(text))?,
    )?;
    let missing = |names: &[&str], from: &[&[&str]]| {
        let missing = names
            .iter()
            .filter(|name| !from.iter().any(|all| all.contains(name)));
        missing.map(ToString::to_string).collect()
    };
    none(
        "Quest rules that are not compared with C",
        missing(&decisions, &[&checked, &NO_DECISIONS, &WIDE]),
    )?;
    none(
        "Compared rules that are gone",
        missing(&checked, &[&decisions]),
    )?;
    report.say(format!(
        "Rules: all {} decisions of a quest are compared with C",
        checked.len()
    ));
    Ok(())
}

/// The compiler is the real proof: these builds have no access by address. The
/// tests of the quests play whole quests without the parity layer.
fn builds(tree: &Tree, report: &mut Report) -> Result {
    const BUILDS: [(&str, &[&str]); 5] = [
        ("z3-engine", &[]),
        ("z3-player", &[]),
        ("z3-kit", &[]),
        ("z3-game", &[]),
        ("z3-quests", &["--all-targets"]),
    ];
    for (name, options) in BUILDS {
        let output = Command::new("cargo")
            .args(["check", "-q", "-p", name])
            .args(options)
            .current_dir(&tree.root)
            .output()
            .map_err(|error| format!("cargo: {error}"))?;
        if !output.status.success() {
            let errors = String::from_utf8_lossy(&output.stderr);
            none(
                &format!("{name} does not build on its own"),
                errors.lines().map(Into::into).collect(),
            )?;
            return Err(format!("{name} does not build on its own"));
        }
    }
    report.say(
        "Engine, player and quests build without access by address and without the parity layer",
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_of_the_hardware_are_seen() {
        for word in ["oam_x", "VRAM_WORDS", "BYTE_7E0FC6", "scratch_hdma"] {
            assert!(is_hardware(word), "{word}");
        }
        for word in ["roam", "landmark", "geldman", "display"] {
            assert!(!is_hardware(word), "{word}");
        }
        assert!(is_by_address("memory.legacy_read(4)"));
    }

    #[test]
    fn names_of_the_story_are_seen() {
        assert!(is_story("GanonTower") && is_story("TAGALONG_A"));
        assert!(!is_story("ganondorf_x") && !is_story("tagalong_1"));
    }

    #[test]
    fn tests_are_left_out() {
        let source =
            "a\n  #[cfg(test)]\n  #[path]\n  fn b() {\n    c;\n  }\nd\n#[cfg(test)]\nmod e;\nf";
        let lines: Vec<_> = production(source)
            .into_iter()
            .map(|(_, line)| line)
            .collect();
        assert_eq!(lines, ["a", "d", "f"]);
    }
}
