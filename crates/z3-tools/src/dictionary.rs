//! Finds which parts of words should have a number of their own, so that all texts
//! together are as short as they can be.

use std::collections::HashMap;
use std::fmt::Write;

use crate::Result;

/// The first parts have numbers of one byte, and the others of two.
const SHORT: usize = 111;
const LONG: usize = 256;
/// The longest part that is tried.
const LONGEST: usize = 31;
/// What each part needs in the dictionary besides its letters.
const OVERHEAD: i64 = 2;

/// Letters, commands and parts by number.
#[derive(Default)]
struct Names<'a> {
    all: Vec<std::borrow::Cow<'a, str>>,
    numbers: HashMap<std::borrow::Cow<'a, str>, usize>,
}

impl<'a> Names<'a> {
    fn number(&mut self, name: impl Into<std::borrow::Cow<'a, str>>) -> usize {
        let name = name.into();
        *self.numbers.entry(name).or_insert_with_key(|name| {
            self.all.push(name.clone());
            self.all.len() - 1
        })
    }

    fn text(&self, numbers: &[usize]) -> String {
        numbers.iter().map(|number| &*self.all[*number]).collect()
    }
}

/// Lists the parts from the best on, and then the texts with them.
pub fn find(texts: &str) -> Result<String> {
    let mut names = Names::default();
    let mut lines = Vec::new();
    for line in texts.lines() {
        // What comes after another colon is left out.
        let text = line
            .split(": ")
            .nth(1)
            .ok_or_else(|| format!("no number before {line}"))?;
        lines.push(split(text, &mut names)?);
    }
    let before: usize = lines.iter().map(Vec::len).sum();
    let mut text = String::new();
    let mut total = 0;
    for number in 0..SHORT + LONG {
        let cost = if number < SHORT { 1 } else { 2 };
        let Some((gain, part)) = best(&lines, cost) else {
            break;
        };
        total += gain;
        let own = names.text(&part);
        writeln!(
            text,
            "Removed best bigram \"{own}\" with gain {gain}, total gain {total} / {before}"
        )
        .expect("a text takes everything");
        let number = names.number(format!("{{{own}}}"));
        for line in &mut lines {
            replace(line, &part, number);
        }
    }
    for (number, line) in lines.iter().enumerate() {
        writeln!(text, "{number} {}", names.text(line)).expect("a text takes everything");
    }
    Ok(text)
}

fn split<'a>(text: &'a str, names: &mut Names<'a>) -> Result<Vec<usize>> {
    let mut all = Vec::new();
    let mut rest = text;
    while let Some(first) = rest.chars().next() {
        let length = if first == '[' {
            rest.find(']')
                .ok_or_else(|| format!("there is no ] after {rest}"))?
                + 1
        } else {
            first.len_utf8()
        };
        let (own, others) = rest.split_at(length);
        all.push(names.number(own));
        rest = others;
    }
    Ok(all)
}

/// The part that saves most, and how much.
fn best(lines: &[Vec<usize>], cost: i64) -> Option<(i64, Vec<usize>)> {
    let mut best: Option<(i64, Vec<usize>)> = None;
    for length in 2..=LONGEST {
        let mut counts = HashMap::<&[usize], i64>::new();
        // Two of the same at the start are left out: they would be counted twice.
        for part in lines
            .iter()
            .flat_map(|line| line.windows(length))
            .filter(|part| part[0] != part[1])
        {
            *counts.entry(part).or_default() += 1;
        }
        let most = counts.into_iter().map(|(part, count)| (count, part)).max();
        let Some((count, part)) = most.filter(|most| most.0 >= 2) else {
            continue;
        };
        let length = length as i64;
        let gain = (length - cost) * count - length - OVERHEAD;
        if gain > best.as_ref().map_or(0, |best| best.0) {
            best = Some((gain, part.to_vec()));
        }
    }
    best
}

fn replace(line: &mut Vec<usize>, part: &[usize], number: usize) {
    let mut at = 0;
    while at + part.len() <= line.len() {
        if line[at..].starts_with(part) {
            line.splice(at..at + part.len(), [number]);
        }
        at += 1;
    }
}
