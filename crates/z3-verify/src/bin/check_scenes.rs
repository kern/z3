//! Shows that characters, effects and controllers of the original quest act as
//! in C, also those and the states of those that no recording contains.
//!
//! Each is put into moments taken from the recordings, in many states, while
//! someone plays at random. Both versions go on from there and must agree in
//! everything after every turn. What C itself cannot survive does not count.

use std::collections::{BTreeMap, HashSet};
use std::error::Error;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::{env, fs, thread};

use z3_console::runtime::{NativeRuntime, StateRecorder};
use z3_engine::fields as at;
use z3_engine::turn::possible_buttons;
use z3_game::assets::RuntimeAssets;
use z3_game::host::{SaveLoadKind, save_slot_path};
use z3_verify::rule_domain::Change;
use z3_verify::rule_hijack::{Moment, Outcome, Reference, play};
use z3_verify::rule_probe;
use z3_verify::rule_run::{Player, Turn, WATCHED};
use z3_verify::rule_table::{Patience, RuleTable};

const RECORDINGS: usize = 13;
/// Moments used from each recording, each in another place.
const PLACES: usize = 12;
const TURNS: usize = 48;
/// Nothing is made wrong here.
const NONE: Patience = Patience {
    special: 0,
    usual: 0,
};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Cast {
    Character,
    Effect,
    Controller,
    Garnish,
    /// The hero, in each of the states of being.
    Hero,
    /// The hero, using each of the things to carry.
    Item,
    /// What makes a room special.
    RoomRule,
    /// How the second picture of a room moves.
    RoomEffect,
    /// What a room does while play stands still.
    RoomStep,
    /// What the land does while play stands still.
    LandStep,
}

/// What can be put into a moment, how many kinds there are, and in how many
/// states each is tried.
const CAST: [(Cast, u8, usize); 10] = [
    (Cast::Character, 243, 40),
    (Cast::Effect, 0x44, 40),
    (Cast::Controller, 0x1b, 40),
    (Cast::Garnish, 0x17, 60),
    (Cast::Hero, 31, 80),
    (Cast::Item, 22, 80),
    (Cast::RoomRule, 64, 40),
    (Cast::RoomEffect, 8, 40),
    (Cast::RoomStep, 27, 40),
    (Cast::LandStep, 48, 40),
];

struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, end: u64) -> u64 {
        (self.next() >> 16) % end
    }

    /// Mostly a small number: states and directions are.
    fn small(&mut self) -> u8 {
        match self.below(8) {
            0 => self.next() as u8,
            1..=3 => self.below(16) as u8,
            _ => self.below(4) as u8,
        }
    }
}

struct Place {
    snapshot: Vec<u8>,
    hero: [u16; 2],
    floor: u8,
    indoors: bool,
    /// What a room or the land was doing while play stood still.
    step: Option<u8>,
}

/// What C does not have either: it stops as soon as one of these is used.
const NOT_IN_C: [(Cast, u8); 9] = [
    (Cast::Effect, 0x14),
    (Cast::Effect, 0x25),
    (Cast::Controller, 0x4),
    (Cast::Garnish, 0xd),
    (Cast::Hero, 0x5),
    (Cast::Hero, 0xf),
    (Cast::Hero, 0x10),
    (Cast::LandStep, 0x1d),
    (Cast::LandStep, 0x1e),
];

/// Moments of a recording in which the hero walks about, and one of each step
/// of a room or the land while play stands still.
fn places(bytes: &[u8], recording: u16) -> Result<Vec<Place>, String> {
    let assets = RuntimeAssets::parse(bytes).map_err(|error| error.to_string())?;
    let messages = assets.messaging(None);
    let messages = messages.as_assets();
    let quest = &z3_game::original_quest::OriginalQuest;
    let path = save_slot_path(quest, SaveLoadKind::Replay, 255 + recording).ok_or("no save")?;
    let recorded = fs::read(path).map_err(|error| error.to_string())?;
    let (recorder, base) =
        StateRecorder::decode_state_file(&recorded, true).map_err(|error| format!("{error:?}"))?;
    let mut native = NativeRuntime::for_quest(WATCHED);
    if base.is_empty() {
        native.reset(false);
    } else {
        native.load_snes_state(&base).map_err(|e| e.to_string())?;
    }
    native.ppu.extra_left_right = 0;
    let frames = recorder.total_frames();
    native.recorder = recorder;
    let mut player = Player::new(native, &assets);
    let mut seen = HashSet::new();
    let mut places = Vec::new();
    let mut steps = Vec::new();
    let mut seen_steps = HashSet::new();
    let mut next = 0;
    for frame in 0..frames {
        player.step(Turn::Recorded, &messages);
        let memory = &player.native.memory;
        let state = [at::MAIN_MODULE_INDEX, at::SUBMODULE_INDEX].map(|place| memory.get_u8(place));
        if !matches!(state[0], 7 | 9 | 0xb) {
            continue;
        }
        let indoors = state[0] == 7;
        let mut take = |step: Option<u8>| -> Result<(), String> {
            let found = if step.is_some() {
                &mut steps
            } else {
                &mut places
            };
            found.push(Place {
                hero: [at::LINK_X_COORD, at::LINK_Y_COORD].map(|place| memory.get_u16(place)),
                floor: memory.get_u8(at::LINK_IS_ON_LOWER_LEVEL),
                indoors,
                step,
                snapshot: player
                    .fork()
                    .native
                    .save_snes_state()
                    .map_err(|e| e.to_string())?,
            });
            Ok(())
        };
        if state[1] != 0 {
            if seen_steps.insert((state, memory.get_u8(at::SUBSUBMODULE_INDEX))) {
                take(Some(state[1]))?;
            }
            continue;
        }
        if frame < next {
            continue;
        }
        let place = memory.get_u16(if indoors {
            at::DUNGEON_ROOM_INDEX
        } else {
            at::OVERWORLD_SCREEN_INDEX
        });
        if seen.insert((indoors, place)) {
            next = frame + 600;
            take(None)?;
        }
    }
    // Evenly spread over the recording.
    let step = places.len().div_ceil(PLACES).max(1);
    let mut number = 0;
    places.retain(|_| {
        number += 1;
        (number - 1) % step == 0
    });
    places.append(&mut steps);
    Ok(places)
}

/// Puts one thing somewhere near the hero.
fn cast(cast: Cast, kind: u8, attempt: usize, place: &Place, random: &mut Random) -> Vec<Change> {
    let mut near = |from: u16| from.wrapping_add(random.below(128) as u16).wrapping_sub(64);
    let [x, y] = [near(place.hero[0]), near(place.hero[1])].map(u16::to_le_bytes);
    let mut changes = Vec::new();
    match cast {
        Cast::Character => {
            // Another character stands beside it, for those that work in pairs.
            const SLOT: usize = 3;
            let mut set = |base: usize, value: u8| changes.push((base + SLOT, value));
            for (base, value) in [
                (0xd10, x[0]),
                (0xd30, x[1]),
                (0xd00, y[0]),
                (0xd20, y[1]),
                (0xe20, kind),
                (0xf20, place.floor),
                (0xf70, 0),
            ] {
                set(base, value);
            }
            // At first it appears as it does in play. Later it is already
            // about, in the middle of something.
            const PREPARE: u8 = 8;
            const ACTIVE: u8 = 9;
            set(0xe30, if attempt % 4 == 0 { 0 } else { random.small() });
            if attempt % 2 == 0 {
                set(0xdd0, PREPARE);
            } else {
                set(0xdd0, ACTIVE);
                set(0xe50, 1 + random.small());
                for base in [0xd80, 0xd90, 0xda0, 0xdb0, 0xde0, 0xe80, 0xe90, 0xed0] {
                    set(base, random.small());
                }
                for base in [0xdf0, 0xe00, 0xe10, 0xee0] {
                    let time = [0, 1, 16, random.next() as u8][random.below(4) as usize];
                    set(base, time);
                }
                set(0xeb0, random.below(4) as u8);
            }
            // These are drawn in so many pieces. With more than they can have, C
            // draws over whatever comes next.
            const LANMOLA: u8 = 0x54;
            const HOKBOK: u8 = 0xc7;
            match kind {
                LANMOLA => set(0x1f81e, random.below(8) as u8),
                HOKBOK => set(0xd90, random.below(4) as u8),
                _ => {}
            }
            if attempt % 8 >= 6 {
                const FALLING: u8 = 6;
                set(0xdd0, [FALLING, 10, 11, 5][random.below(4) as usize]);
            }
        }
        Cast::Effect => {
            const SLOT: usize = 2;
            for (base, value) in [
                (0xbfa, y[0]),
                (0xc04, x[0]),
                (0xc0e, y[1]),
                (0xc18, x[1]),
                (0xc4a, kind),
                (0xc7c, place.floor),
                (0xc54, random.small()),
                (0xc5e, random.small()),
                (0xc68, random.next() as u8 & 0x3f),
                (0xc72, random.below(4) as u8),
                (0x39f, random.small()),
                (0x3b1, random.next() as u8 & 0x1f),
            ] {
                changes.push((base + SLOT, value));
            }
        }
        Cast::Controller => {
            const SLOT: usize = 1;
            for (base, value) in [
                (0xb00, kind),
                (0xb08, x[0]),
                (0xb10, x[1]),
                (0xb18, y[0]),
                (0xb20, y[1]),
                (0xb28, random.small()),
                (0xb30, random.next() as u8 & 0x7f),
                (0xb38, random.next() as u8 & 0x7f),
                (0xb40, place.floor),
            ] {
                changes.push((base + SLOT, value));
            }
        }
        Cast::Garnish => {
            const SLOT: usize = 4;
            changes.push((0xfb4, 1));
            for (base, value) in [
                (0x1f800, kind),
                (0x1f81e, y[0]),
                (0x1f83c, x[0]),
                (0x1f85a, y[1]),
                (0x1f878, x[1]),
                (0x1f90e, 1 + (random.next() as u8 & 0x3f)),
                (0x1f92c, random.below(16) as u8),
                (0x1f968, place.floor),
            ] {
                changes.push((base + SLOT, value));
            }
        }
        // See below.
        _ => {}
    }
    if let Cast::Hero | Cast::Item | Cast::RoomRule | Cast::RoomEffect = cast {
        // The hero stands somewhere else, and looks elsewhere.
        if attempt % 2 == 1 {
            changes.extend([(0x20, y[0]), (0x21, y[1]), (0x22, x[0]), (0x23, x[1])]);
        }
        changes.push((0x2f, random.below(4) as u8 * 2));
    }
    match cast {
        Cast::Hero => {
            changes.push((0x5d, kind));
            for place in [0x3d, 0x5c, 0x300, 0x31d] {
                changes.push((place, random.small()));
            }
            // How he moves, whether he was hit, and how high he is.
            for place in [0x27, 0x28, 0x29, 0x2c7] {
                changes.push((place, (random.below(64) as u8).wrapping_sub(32)));
            }
            if attempt % 4 >= 2 {
                changes.push((0x46, random.below(32) as u8));
                changes.push((0x4d, random.below(5) as u8));
                changes.push((0x24, random.below(32) as u8));
                changes.push((0x5b, random.below(4) as u8));
            }
            if random.below(4) == 0 {
                changes.extend([(0x372, 1), (0x2f1, random.below(64) as u8)]);
            }
        }
        Cast::Item => {
            changes.extend([(0x303, kind), (0x3a, 0), (0x3c, 0), (0x301, 0), (0x37a, 0)]);
            // He owns it, in one of the kinds there are.
            for item in 0xf340..0xf358 {
                changes.push((item, 1 + random.below(3) as u8));
            }
            for bottle in 0xf35c..0xf360 {
                changes.push((bottle, 2 + random.below(7) as u8));
            }
            changes.push((0xf34f, 1 + random.below(4) as u8));
            changes.push((0xf377, random.below(3) as u8));
            changes.push((0xf36e, random.next() as u8 & 0x80));
        }
        Cast::RoomRule => {
            changes.push((0xae + (attempt & 1), kind));
            // Most wait until everyone is gone, or until something happened.
            if attempt % 4 >= 2 {
                changes.extend((0xdd0..0xde0).map(|slot| (slot, 0)));
            }
            for place in [0x641, 0x642, 0x646] {
                changes.push((place, random.below(2) as u8));
            }
        }
        Cast::RoomEffect => changes.push((0xad, kind)),
        // It does this already.
        Cast::RoomStep | Cast::LandStep if place.step.is_some() => {}
        Cast::RoomStep | Cast::LandStep => {
            changes.push((0x11, kind));
            changes.push((0xb0, if attempt % 2 == 0 { 0 } else { random.small() }));
        }
        Cast::Character | Cast::Effect | Cast::Controller | Cast::Garnish => {}
    }
    // Now and then the hero has everything, so that more can happen.
    if random.below(2) == 0 {
        changes.extend([(0xf359, 4), (0xf36d, 0xa0), (0xf36e, 0x80), (0xf360, 0xff)]);
    }
    changes
}

/// Someone who holds random buttons, a while each.
fn turns(run_what: u8, use_item: bool, random: &mut Random) -> Vec<Turn> {
    let mut buttons = 0;
    (0..TURNS)
        .map(|turn| {
            if turn % 8 == 0 {
                const DIRECTIONS: u16 = 0xf0;
                const START_AND_SELECT: u16 = 0xc;
                let pressed = random.next() as u16 & random.next() as u16;
                let direction = random.next() as u16 & DIRECTIONS;
                buttons = possible_buttons((pressed | direction) & 0xfff & !START_AND_SELECT);
                const USE_ITEM: u16 = 2;
                if use_item {
                    buttons = buttons & !USE_ITEM | if turn % 16 == 0 { USE_ITEM } else { 0 };
                }
            }
            Turn::Raw { buttons, run_what }
        })
        .collect()
}

#[derive(Default)]
struct Tally {
    same: usize,
    impossible: usize,
    differing: Vec<String>,
}

fn main() -> Result<(), Box<dyn Error>> {
    let usage = "usage: check_scenes ORACLE ASSETS [SEED [FEATURES]]";
    let mut arguments = env::args().skip(1);
    let oracle = PathBuf::from(arguments.next().ok_or(usage)?);
    let assets_path = PathBuf::from(arguments.next().ok_or(usage)?);
    let seed: u64 = arguments.next().map_or(Ok(1), |seed| seed.parse())?;
    // As in `features.h`. The original has none of these.
    let features: u32 = arguments.next().map_or(Ok(0), |bits| bits.parse())?;
    let bytes = fs::read(&assets_path)?;
    let strict = oracle
        .to_str()
        .ok_or(usage)?
        .replace("c-oracle", "c-strict");

    // A crash of the game is a result here.
    std::panic::set_hook(Box::new(|crash| {
        if crash
            .location()
            .is_some_and(|at| at.file().contains("z3-verify"))
        {
            eprintln!("{crash}");
        }
        if env::var_os("Z3_ONLY_SCENE").is_some() {
            eprintln!("{}", std::backtrace::Backtrace::capture());
        }
        rule_probe::note_crash(crash.to_string().replace('\n', " "));
    }));
    let found: Vec<Result<Vec<Place>, String>> = thread::scope(|scope| {
        let bytes = &bytes;
        let threads: Vec<_> = (1..=RECORDINGS)
            .map(|recording| scope.spawn(move || places(bytes, recording as u16)))
            .collect();
        let join = |thread: thread::ScopedJoinHandle<'_, _>| thread.join().expect("no panic");
        threads.into_iter().map(join).collect()
    });
    let places: Vec<Place> = found
        .into_iter()
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .flatten()
        .collect();

    let jobs: Vec<_> = CAST
        .into_iter()
        .flat_map(|(cast, kinds, attempts)| {
            (0..kinds).flat_map(move |kind| (0..attempts).map(move |attempt| (cast, kind, attempt)))
        })
        .collect();
    // Such as "Character 0x24 8", to look into one difference.
    let only = env::var("Z3_ONLY_SCENE").ok();
    let jobs: Vec<_> = jobs
        .into_iter()
        .filter(|(who, kind, attempt)| {
            let name = format!("{who:?} {kind:#x} {attempt}");
            only.as_ref()
                .is_none_or(|only| only.split(',').any(|only| only == name))
        })
        .collect();
    let next = AtomicUsize::new(0);
    let results: Mutex<BTreeMap<(Cast, u8), Tally>> = Mutex::default();
    let work = || {
        let assets = RuntimeAssets::parse(&bytes).expect("parsed before");
        let messages = assets.messaging(None);
        let messages = messages.as_assets();
        let mut reference = Reference::new(oracle.clone(), assets_path.clone());
        let mut strict = Reference::new(strict.clone().into(), assets_path.clone());
        while let Some(&(who, kind, attempt)) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) {
            let number = (who as u64) << 32 | u64::from(kind) << 16 | attempt as u64;
            let mut random = Random((number + 1).wrapping_mul(seed * 2 + 0x9e37_79b9_7f4a_7c15));
            for _ in 0..4 {
                random.next();
            }
            // Half of the steps go on from where a recording did the same.
            let inside = who == Cast::RoomStep;
            let does_it = |place: &&Place| place.indoors == inside && place.step == Some(kind);
            let known = matches!(who, Cast::RoomStep | Cast::LandStep)
                && attempt % 2 == 1
                && places.iter().any(|place| does_it(&place));
            let fits = |place: &&Place| match who {
                _ if known => does_it(place),
                _ if place.step.is_some() => false,
                Cast::RoomRule | Cast::RoomEffect | Cast::RoomStep => place.indoors,
                Cast::LandStep => !place.indoors,
                _ => true,
            };
            let fitting: Vec<&Place> = places.iter().filter(fits).collect();
            let place = fitting[random.below(fitting.len() as u64) as usize];
            let changes = cast(who, kind, attempt, place, &mut random);
            let turns = turns(1, who == Cast::Item, &mut random);
            let moment = Moment {
                snapshot: &place.snapshot,
                changes: &changes,
                turns: &turns,
                features,
            };
            let table = RuleTable::default();
            let outcome = play(
                &mut reference,
                &mut strict,
                moment,
                &assets,
                &messages,
                &table,
                NONE,
            );
            let mut results = results.lock().unwrap();
            let result = results.entry((who, kind)).or_default();
            let whereabouts = if place.indoors { "indoors" } else { "outdoors" };
            match outcome {
                Outcome::Same => result.same += 1,
                Outcome::Impossible => result.impossible += 1,
                Outcome::RustStopped { frame, why } => result.differing.push(format!(
                    "{who:?} {kind:#x} try {attempt} {whereabouts}: Rust stopped in turn {frame}: {why}"
                )),
                Outcome::Differs { frame, places } => result.differing.push(format!(
                    "{who:?} {kind:#x} try {attempt} {whereabouts}: differs in turn {frame}: {places}"
                )),
            }
        }
    };
    let workers = thread::available_parallelism()
        .map_or(4, usize::from)
        .min(9);
    thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(work);
        }
    });

    let results = results.into_inner().unwrap();
    let mut failed = false;
    for ((who, kind), result) in &results {
        for line in result
            .differing
            .iter()
            .take(if env::var_os("Z3_SHOW_ALL").is_some() {
                99
            } else {
                2
            })
        {
            failed = true;
            println!("DIFFERS {line}");
        }
        let missing = NOT_IN_C.contains(&(*who, *kind));
        if result.same == 0 && !missing {
            failed = true;
            println!("NEVER COMPARED {who:?} {kind:#x}: C could not play it");
        }
    }
    let sum = |count: fn(&Tally) -> usize| results.values().map(count).sum::<usize>();
    println!(
        "{} kinds in {} places and steps: {} moments of {TURNS} turns are the same as in C, {} differ, \
         {} are impossible in C",
        results.len(),
        places.len(),
        sum(|result| result.same),
        sum(|result| result.differing.len()),
        sum(|result| result.impossible)
    );
    if failed {
        return Err("the scenes are not the same".into());
    }
    Ok(())
}
