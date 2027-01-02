//! Plays moments the recordings do not contain, in C and in Rust.
//!
//! A moment starts where a recording is about to ask a rule something. The
//! state is changed so that the rule is asked something else, both versions go
//! on from there, and as long as they agree, faulty copies run alongside.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::io;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};

use crate::console::runtime::NativeRuntime;
use crate::memory::CanonicalState;
use z3_game::messaging::MessagingAssets;

use crate::c_oracle::COracle;
use crate::first_difference;
use crate::rule_domain::{Change, Requirement, Value, apply, redirect, values};
use crate::rule_probe::{self, Key, RULES};
use crate::rule_run::{Player, Shadows, Turn, WATCHED};
use crate::rule_table::{Patience, RuleTable};

/// C and where to find it, restarted when a made-up state crashes it.
pub struct Reference {
    program: PathBuf,
    assets: PathBuf,
    running: Option<COracle>,
}

impl Reference {
    /// # Panics
    /// Panics without the program: a C that never answers would excuse everything.
    #[must_use]
    pub fn new(program: PathBuf, assets: PathBuf) -> Self {
        assert!(program.is_file(), "{} is not built", program.display());
        Self {
            program,
            assets,
            running: None,
        }
    }

    fn ask<T>(&mut self, question: impl FnOnce(&mut COracle) -> io::Result<T>) -> io::Result<T> {
        if self.running.is_none() {
            let mut command = Command::new(&self.program);
            // Reports of the strict version are not read: only that it stopped.
            command.arg(&self.assets).stderr(Stdio::null());
            command.env(
                "ASAN_OPTIONS",
                "symbolize=0:abort_on_error=0:detect_leaks=0",
            );
            command.env("UBSAN_OPTIONS", "symbolize=0:abort_on_error=0");
            let mut oracle = COracle::spawn_command(&mut command)?;
            oracle.configure_features(0, 0)?;
            self.running = Some(oracle);
        }
        let answer = question(self.running.as_mut().unwrap());
        if answer.is_err() {
            self.running = None;
        }
        answer
    }
}

/// What came of a moment.
#[derive(Debug)]
pub enum Outcome {
    /// Both versions did the same.
    Same,
    /// C crashed, never finished, or used memory it should not have: nothing can
    /// be learned from this state.
    Impossible,
    /// Rust gave up where C went on.
    RustStopped {
        frame: usize,
        why: String,
    },
    Differs {
        frame: usize,
        places: String,
    },
}

fn differing_places(expected: &CanonicalState, actual: &CanonicalState) -> String {
    let pairs = expected.wram.iter().zip(actual.wram.iter()).enumerate();
    let places = pairs.filter(|(_, (c, rust))| c != rust);
    let mut text: String = places
        .take(14)
        .map(|(at, (c, rust))| format!("{at:x}:{c:02x}/{rust:02x} "))
        .collect();
    if expected.vram != actual.vram {
        text.push_str("pictures");
    }
    text
}

/// Kind and state of every character before, and then in C and in Rust.
fn characters(start: &CanonicalState, c: &CanonicalState, rust: &CanonicalState) -> String {
    let list = |state: &CanonicalState| {
        let slots = (0..16).map(|slot| (state.wram[0xe20 + slot], state.wram[0xdd0 + slot]));
        let slots: Vec<_> = slots
            .map(|(kind, now)| format!("{kind:x}:{now:x}"))
            .collect();
        slots.join(",")
    };
    let effects = |state: &CanonicalState| {
        let slots = (0..10).map(|slot| {
            let [kind, step] = [0xc4a, 0xc54].map(|list| state.wram[list + slot]);
            format!("{kind:x}:{step:x}")
        });
        slots.collect::<Vec<_>>().join(",")
    };
    // Such as "f360,12e", to see these places too.
    let wanted = std::env::var("Z3_SHOW_PLACES").unwrap_or_default();
    let wanted: Vec<_> = wanted
        .split(',')
        .filter_map(|place| usize::from_str_radix(place, 16).ok())
        .collect();
    let places = |state: &CanonicalState| {
        let one = |&place: &usize| format!("{place:x}:{:02x}", state.wram[place]);
        wanted.iter().map(one).collect::<Vec<_>>().join(",")
    };
    let list = |state| {
        format!(
            "{} effects {} {}",
            list(state),
            effects(state),
            places(state)
        )
    };
    let [before, c, rust] = [start, c, rust].map(list);
    format!(" | before {before} | C {c} | Rust {rust}")
}

/// A made-up moment: a place in a recording, what is changed there, and the
/// turns that follow.
#[derive(Clone, Copy)]
pub struct Moment<'a> {
    pub snapshot: &'a [u8],
    pub changes: &'a [Change],
    pub turns: &'a [Turn],
    /// Optional improvements over the original, switched on in both versions.
    pub features: u32,
}

/// Runs one moment for as many frames as there are `turns`.
///
/// An impossible moment may damage what C keeps outside the state, and spoil
/// later ones. So a difference counts only if C, started anew, shows it too.
pub fn play(
    reference: &mut Reference,
    strict: &mut Reference,
    moment: Moment<'_>,
    assets: &z3_game::assets::RuntimeAssets<'_>,
    messages: &MessagingAssets<'_>,
    table: &RuleTable,
    patience: Patience,
) -> Outcome {
    let mut once = |reference: &mut Reference| {
        play_once(reference, strict, moment, assets, messages, table, patience)
    };
    match once(reference) {
        Outcome::Differs { .. } | Outcome::RustStopped { .. } => {
            reference.running = None;
            once(reference)
        }
        outcome => outcome,
    }
}

fn play_once(
    reference: &mut Reference,
    strict: &mut Reference,
    moment: Moment<'_>,
    assets: &z3_game::assets::RuntimeAssets<'_>,
    messages: &MessagingAssets<'_>,
    table: &RuleTable,
    patience: Patience,
) -> Outcome {
    let Moment {
        snapshot,
        changes,
        turns,
        features,
    } = moment;
    let mut native = NativeRuntime::for_quest(WATCHED);
    native.load_snes_state(snapshot).expect("own snapshot");
    native.ppu.extra_left_right = 0;
    native.wanted_features = features;
    native.memory.settings_mut().features = features;
    apply(&mut native.memory, changes);
    let mut player = Player::new(native, assets);
    player.services.enhanced_features0 = features;
    let start = player.native.canonical_state();
    let run = |oracle: &mut COracle| {
        oracle.import_snapshot(snapshot)?;
        let taken = oracle.import_state(&start)?;
        assert_eq!(
            first_difference(&taken, &start),
            None,
            "C took another state"
        );
        oracle.configure_features(features, 0)?;
        turns
            .iter()
            .map(|turn| {
                let Turn::Raw { buttons, run_what } = *turn else {
                    unreachable!("made-up moments have no recording");
                };
                oracle.step(buttons, run_what)
            })
            .collect::<io::Result<Vec<CanonicalState>>>()
    };
    let expected = reference.ask(run);
    let Ok(expected) = expected else {
        return Outcome::Impossible;
    };
    // The strict C stops where C reads or writes past an end. It also fills
    // values that were never set with something else: if it then plays on
    // differently, C's own answer was a matter of luck.
    // It starts anew, or what earlier moments left behind could excuse a difference.
    let undefined = |strict: &mut Reference| {
        strict.running = None;
        strict.ask(run).map_or(true, |states| {
            let mut pairs = states.iter().zip(&expected);
            pairs.any(|(strict, usual)| first_difference(usual, strict).is_some())
        })
    };
    let mut before = Vec::with_capacity(turns.len());
    let mut asked = Vec::with_capacity(turns.len());
    for (frame, (&turn, expected)) in turns.iter().zip(&expected).enumerate() {
        before.push(player.fork());
        rule_probe::watch();
        let step = || player.step(turn, messages);
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(step));
        asked.push(rule_probe::stop_watching());
        if result.is_err() {
            let why = rule_probe::last_crash();
            if undefined(strict) {
                return Outcome::Impossible;
            }
            return Outcome::RustStopped { frame, why };
        }
        let actual = player.native.canonical_state();
        if first_difference(expected, &actual).is_some() {
            let mut places = differing_places(expected, &actual);
            if std::env::var_os("Z3_SHOW_CHARACTERS").is_some() {
                places.push_str(&characters(&start, expected, &actual));
            }
            if undefined(strict) {
                return Outcome::Impossible;
            }
            return Outcome::Differs { frame, places };
        }
    }
    before.push(player);
    let mut shadows = Shadows::new(table, patience, turns.len() as u32);
    for (frame, &turn) in turns.iter().enumerate() {
        let (first, rest) = before[frame..].split_at(1);
        shadows.follow(turn, &rest[0], messages);
        shadows.start(&asked[frame], &first[0], turn, &rest[0], messages);
    }
    Outcome::Same
}

pub type Requirements = BTreeMap<u16, Vec<Arc<Requirement>>>;

/// How often each value was tried, in all recordings together.
pub type Tries = Mutex<HashMap<(Key, Vec<Change>), u16>>;

/// What is still to be shown, by rule.
pub struct Wanted<'a> {
    by_rule: Requirements,
    tries: &'a Tries,
    seen: HashSet<(Key, [u16; 4])>,
}

/// Values of special answers that are not proven yet.
#[must_use]
pub fn missing(table: &RuleTable, all: &Requirements) -> Requirements {
    let proven = proven(table);
    let mut missing = all.clone();
    for list in missing.values_mut() {
        list.retain(|requirement| {
            let mut values = requirement.values.iter();
            values.any(|value| !proven.contains(value))
        });
    }
    missing.retain(|_, list| !list.is_empty());
    missing
}

#[must_use]
pub fn proven(table: &RuleTable) -> HashSet<Value> {
    let mut proven = HashSet::new();
    for (key, leaves) in table.records() {
        for leaf in leaves.into_iter().filter(|leaf| leaf.proven) {
            proven.extend(values(key, &leaf.name, &leaf.value));
        }
    }
    proven
}

impl<'a> Wanted<'a> {
    #[must_use]
    pub fn new(by_rule: Requirements, tries: &'a Tries) -> Self {
        Self {
            by_rule,
            tries,
            seen: HashSet::new(),
        }
    }

    /// Moments to try now that these questions are being asked: state changes
    /// and what they are for.
    pub fn moments(
        &mut self,
        player: &Player<'_>,
        per_occasion: usize,
        limit: u16,
    ) -> Vec<(Key, Vec<Change>)> {
        let mut moments = Vec::new();
        for (rule, key) in rule_probe::called() {
            let Some(list) = self.by_rule.get(&rule) else {
                continue;
            };
            if !self.seen.insert((key, player.occasion())) {
                continue;
            }
            let mut taken = 0;
            let mut all_tries = self.tries.lock().unwrap();
            for wanted in list {
                let entry = (wanted.asked.key, wanted.story.clone());
                let tries = all_tries.entry(entry).or_default();
                if taken == per_occasion || *tries >= limit {
                    continue;
                }
                *tries += 1;
                taken += 1;
                let arguments = wanted.asked.key.arguments;
                let memory = &player.native.memory;
                let mut changes = redirect(usize::from(rule), key.arguments, arguments, memory);
                changes.extend(&wanted.story);
                moments.push((wanted.asked.key, changes));
            }
        }
        moments
    }

    pub fn forget_proven(&mut self, table: &RuleTable) {
        self.by_rule = missing(table, &self.by_rule);
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.by_rule.is_empty()
    }
}

/// The schedule C would use for the next frame.
#[must_use]
pub fn schedule(player: &Player<'_>) -> u8 {
    if player.native.memory.solid().is_shown != 0 {
        3
    } else {
        1
    }
}

#[must_use]
pub fn rule_name(key: Key) -> &'static str {
    RULES[usize::from(key.rule)]
}
