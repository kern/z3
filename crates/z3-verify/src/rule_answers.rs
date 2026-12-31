//! Compares answers of the quest with those the original game gives when asked
//! directly. This is for rules that are lists: no recording visits every entry.
//!
//! That the game also uses the answers as C does is shown elsewhere, by moments
//! that go wrong when an answer is wrong.

use std::io::{self, BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};

use z3_engine::game_state::GameState;
use z3_engine::quest::Quest;
use z3_game::original_quest::OriginalQuest;

use crate::rule_domain::{Change, apply, meaning};
use crate::rule_probe::{RULES, all_changes, ask};
use crate::rule_table::RuleTable;

/// What came of the comparison.
#[derive(Default)]
pub struct Compared {
    pub same: usize,
    pub different: Vec<String>,
}

/// Asks everything `program` (c/oracle/rule_answers.c) answers.
pub fn compare(program: &Path, assets: &Path, table: &RuleTable) -> io::Result<Compared> {
    let mut command = Command::new(program);
    let mut child = command.arg(assets).stdout(Stdio::piped()).spawn()?;
    let mut compared = Compared::default();
    let lines = BufReader::new(child.stdout.take().expect("piped"));
    let mut question = (String::new(), None);
    for line in lines.lines() {
        let line = line?;
        let bad = || io::Error::other(format!("not an answer: {line}"));
        let [rule, arguments, state, name, value] = line.split('\t').collect::<Vec<_>>()[..] else {
            return Err(bad());
        };
        let rule = RULES
            .iter()
            .position(|&known| known == rule)
            .ok_or_else(bad)?;
        let numbers = numbers(arguments).ok_or_else(bad)?;
        if RULES[rule] == "draw_lasting_change" {
            if lasting_change(numbers[0]) == value {
                compared.same += 1;
                let memory = GameState::filled_for(z3_game::ORIGINAL, 0);
                let asked = ask(rule, numbers, &memory);
                table.require(&asked);
                table.confirm(asked.key, name);
            } else {
                compared.different.push(line);
            }
            continue;
        }
        // Consecutive lines are often parts of one answer.
        let about = format!("{rule} {arguments} {state}");
        if question.0 != about {
            let changes = changes(state).ok_or_else(bad)?;
            let mut memory = GameState::filled_for(z3_game::ORIGINAL, 0);
            apply(&mut memory, &changes);
            let asked = ask(rule, numbers, &memory);
            table.require(&asked);
            question = (about, Some(asked));
        }
        let asked = question.1.as_ref().expect("just asked");
        if name == "picture" {
            // Some of the background is always drawn over, so only the finished
            // panel can be compared. It vouches for all that went into it.
            if finished_panel(state).ok_or_else(bad)? == value {
                compared.same += 1;
                for leaf in &asked.leaves {
                    table.confirm(asked.key, &leaf.name);
                }
            } else {
                compared.different.push(line);
            }
            continue;
        }
        let leaf = asked.leaves.iter().find(|leaf| leaf.name == name);
        match leaf {
            Some(leaf) if meaning(rule as u16, &leaf.value) == meaning(rule as u16, value) => {
                compared.same += 1;
                table.confirm(asked.key, name);
            }
            leaf => {
                let ours = leaf.map(|leaf| leaf.value.clone());
                compared.different.push(format!("{line}\there: {ours:?}"));
            }
        }
    }
    if !child.wait()?.success() {
        return Err(io::Error::other("the original game stopped early"));
    }
    Ok(compared)
}

/// All that a lasting change draws, whatever was there before.
fn lasting_change(screen: i64) -> String {
    let before = GameState::filled_for(z3_game::ORIGINAL, 0xa5);
    let mut after = before.clone();
    OriginalQuest.draw_lasting_change(&mut after, screen as u16);
    all_changes(&before, &after)
}

fn finished_panel(state: &str) -> Option<String> {
    let mut memory = GameState::filled_for(z3_game::ORIGINAL, 0);
    apply(&mut memory, &changes(state)?);
    let mut picture = [0; 90];
    for tile in OriginalQuest.progress_panel(&memory) {
        picture[tile.y * 10 + tile.x] = tile.tile;
    }
    Some(picture.iter().map(|tile| format!("{tile:x} ")).collect())
}

fn numbers(text: &str) -> Option<[i64; 3]> {
    let mut numbers = [0; 3];
    for (number, text) in numbers.iter_mut().zip(text.split_whitespace()) {
        *number = i64::from_str_radix(text, 16).ok()?;
    }
    Some(numbers)
}

fn changes(text: &str) -> Option<Vec<Change>> {
    let parts = text.split(',').filter(|part| !part.is_empty());
    parts
        .map(|part| {
            let (address, value) = part.split_once('=')?;
            let address = usize::from_str_radix(address, 16).ok()?;
            Some((address, u8::from_str_radix(value, 16).ok()?))
        })
        .collect()
}
