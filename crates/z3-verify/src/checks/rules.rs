//! Shows that every rule of the original quest is checked against C.
//!
//! A rule is checked when a frame that matches C stops matching as soon as the
//! rule gives a wrong answer. First the recordings are searched for such
//! frames; then moments the recordings do not contain are made up.

use std::collections::{BTreeMap, HashSet};
use std::error::Error;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::{fs, thread};

use z3_engine::game_state::GameState;
use z3_engine::turn::possible_buttons;
use z3_game::assets::RuntimeAssets;
use z3_verify::console::host::{SaveLoadKind, save_slot_path};
use z3_verify::console::runtime::{NativeRuntime, StateRecorder};
use z3_verify::rule_domain::{Change, apply, requirements};
use z3_verify::rule_hijack::{
    Moment, Outcome, Reference, Requirements, Tries, Wanted, missing, play, proven, rule_name,
    schedule,
};
use z3_verify::rule_probe::{self, RULES};
use z3_verify::rule_run::{FRAMES_TO_SHOW, Player, Shadows, Turn, WATCHED};
use z3_verify::rule_table::{Patience, RuleTable};

const PATIENCE: Patience = Patience {
    special: 48,
    usual: 4,
};
/// Made-up moments tried per rule and place, and per value in one recording.
const PER_OCCASION: usize = 6;
const PER_VALUE: u16 = 6;
/// Each further pass tries so many times as many moments for what is left.
const MORE: u16 = 4;
const MADE_UP_PASSES: u32 = 6;

/// The state of the story shortly before its end.
const LATE: [Change; 8] = [
    (0xf3c5, 3),
    (0xf3c6, 0x3f),
    (0xf3c7, 8),
    (0xf357, 1),
    (0xf359, 4),
    (0xf374, 7),
    (0xf37a, 0x7f),
    (0xf3c9, 0xff),
];

struct Work<'a> {
    bytes: &'a [u8],
    table: &'a RuleTable,
    oracle: PathBuf,
    assets: PathBuf,
    required: Requirements,
    tries: Tries,
    log: Mutex<Vec<String>>,
}

fn in_parallel(count: usize, job: impl Fn(usize) + Sync) {
    let next = AtomicUsize::new(0);
    let workers = thread::available_parallelism()
        .map_or(4, usize::from)
        .min(9);
    thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                loop {
                    let index = next.fetch_add(1, Ordering::Relaxed);
                    if index >= count {
                        break;
                    }
                    job(index);
                }
            });
        }
    });
}

pub fn main(args: &[String]) -> Result<(), Box<dyn Error>> {
    let started = std::time::Instant::now();
    let mut args = args.iter().cloned();
    let oracle = args.next().ok_or("missing C oracle path")?;
    let assets_path = args.next().ok_or("missing assets path")?;
    let table_path = args.next();
    let bytes = fs::read(&assets_path)?;
    let known = table_path.as_ref().and_then(|p| fs::read_to_string(p).ok());
    let resumed = known.is_some();
    let table = known.map_or_else(RuleTable::default, |text| RuleTable::from_text(&text));

    // A crash of the game is a result here.
    std::panic::set_hook(Box::new(|crash| {
        if crash
            .location()
            .is_some_and(|at| at.file().contains("z3-verify"))
        {
            eprintln!("{crash}");
        }
        rule_probe::note_crash(crash.to_string().replace('\n', " "));
    }));
    // Nothing done yet, and everything done.
    let mut late = GameState::filled_for(z3_game::ORIGINAL, 0);
    apply(&mut late, &LATE);
    let bases = [GameState::filled_for(z3_game::ORIGINAL, 0), late];
    let found = Mutex::new(BTreeMap::new());
    in_parallel(RULES.len(), |rule| {
        let begun = std::time::Instant::now();
        let list = requirements(rule, &bases);
        if begun.elapsed().as_secs() > 2 {
            println!(
                "{}: {} questions in {:?}",
                RULES[rule],
                list.len(),
                begun.elapsed()
            );
        }
        let list = list.into_iter().map(Arc::new).collect();
        found.lock().unwrap().insert(rule as u16, list);
    });
    println!(
        "questions known after {:.0} s",
        started.elapsed().as_secs_f32()
    );
    let work = Work {
        bytes: &bytes,
        table: &table,
        oracle: oracle.into(),
        assets: assets_path.into(),
        required: found.into_inner()?,
        tries: Tries::default(),
        log: Mutex::default(),
    };
    let program = work
        .oracle
        .to_str()
        .unwrap()
        .replace("c-oracle/stream_oracle", "c-rules/rule_answers");
    let compared = z3_verify::rule_answers::compare(program.as_ref(), &work.assets, &table)?;
    println!(
        "{} answers are those of C, {} are not",
        compared.same,
        compared.different.len()
    );
    let different = compared
        .different
        .iter()
        .map(|line| format!("DIFFERS {line}"));
    work.log.lock().unwrap().extend(different);
    // With an earlier table, only what it lacks is tried again.
    // Pass 0 only watches; the others make moments up.
    for pass in u32::from(resumed)..=MADE_UP_PASSES {
        if pass > 0 && missing(&table, &work.required).is_empty() {
            break;
        }
        in_parallel(13, |index| {
            let chapter = index as u16 + 1;
            if let Err(error) = watch_recording(&work, chapter, pass) {
                let mut log = work.log.lock().unwrap();
                log.push(format!("recording {chapter} stopped: {error}"));
            }
        });
        table.renew();
        println!(
            "pass {pass} done after {:.0} s",
            started.elapsed().as_secs_f32()
        );
    }
    if let Some(path) = &table_path {
        fs::write(path, table.to_text())?;
    }
    report(&work, table_path)
}

fn report(work: &Work<'_>, path: Option<String>) -> Result<(), Box<dyn Error>> {
    let proven = proven(work.table);
    let left = missing(work.table, &work.required);
    let mut lines = Vec::new();
    let (mut all, mut open) = (HashSet::new(), HashSet::new());
    for (rule, list) in &work.required {
        for requirement in list {
            for value in requirement.values.iter().cloned() {
                if !proven.contains(&value) && open.insert(value.clone()) {
                    let name = RULES[usize::from(*rule)];
                    let arguments = requirement.asked.key.arguments;
                    let (_, position, which, leaf, value) = &value;
                    let which = if *which < 0 { "any" } else { "this" };
                    let story = &requirement.story;
                    lines.push(format!(
                        "{name}\t{arguments:x?}\t{position} {which}\t{leaf}\t{value}\t{story:x?}"
                    ));
                }
                all.insert(value);
            }
        }
    }
    let log = work.log.lock().unwrap();
    if let Some(path) = path {
        fs::write(format!("{path}.missing"), lines.join("\n") + "\n")?;
        fs::write(format!("{path}.log"), log.join("\n") + "\n")?;
    }
    let differing = log.iter().filter(|line| line.contains("DIFFERS")).count();
    println!(
        "{} of {} values proven; {} rules incomplete; {differing} moments differ from C",
        all.len() - open.len(),
        all.len(),
        left.len()
    );
    let differing_lines = log.iter().filter(|line| line.contains("DIFFERS"));
    for line in lines.iter().chain(differing_lines).take(20) {
        println!("  {}", line.replace('\t', " "));
    }
    if open.is_empty() && differing == 0 {
        Ok(())
    } else {
        Err("not every rule is checked".into())
    }
}

fn watch_recording(work: &Work<'_>, chapter: u16, pass: u32) -> Result<(), String> {
    let made_up = pass > 0;
    let more = MORE.pow(pass.saturating_sub(1));
    let patience = Patience {
        special: PATIENCE.special * more,
        usual: PATIENCE.usual * more,
    };
    let table = work.table;
    let assets = RuntimeAssets::parse(work.bytes).map_err(|error| format!("{error:?}"))?;
    let messages = assets.messaging(None);
    let messages = messages.as_assets();
    let quest = &z3_game::original_quest::OriginalQuest;
    let path = save_slot_path(quest, SaveLoadKind::Replay, 255 + chapter).unwrap();
    let recording = fs::read(path).map_err(|error| error.to_string())?;
    let (recorder, base) =
        StateRecorder::decode_state_file(&recording, true).map_err(|error| format!("{error:?}"))?;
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
    let mut shadows = Shadows::new(table, patience, FRAMES_TO_SHOW);
    let mut tried = HashSet::new();
    let mut reference = Reference::new(work.oracle.clone(), work.assets.clone());
    let strict = work
        .oracle
        .to_str()
        .unwrap()
        .replace("c-oracle", "c-strict");
    let mut strict = Reference::new(strict.into(), work.assets.clone());
    let mut wanted = Wanted::new(missing(table, &work.required), &work.tries);
    // A copy a few frames back, from which any later state can be made again.
    let mut earlier = (0, player.fork());
    for frame in 0..frames {
        if frame - earlier.0 >= 64 {
            earlier = (frame, player.fork());
        }
        let watching = made_up || shadows.has_room();
        if watching {
            rule_probe::watch();
        }
        player.step(Turn::Recorded, &messages);
        let mut asked = if watching {
            rule_probe::stop_watching()
        } else {
            Vec::new()
        };
        if made_up {
            if wanted.is_empty() {
                break;
            }
            let moments = wanted.moments(&player, PER_OCCASION, PER_VALUE * more);
            if moments.is_empty() {
                continue;
            }
            while earlier.0 < frame {
                earlier.1.step(Turn::Recorded, &messages);
                earlier.0 += 1;
            }
            let snapshot = earlier.1.fork().native.save_snes_state();
            let snapshot = snapshot.map_err(|error| error.to_string())?;
            let mut ahead = earlier.1.fork();
            let mut turns = Vec::new();
            for _ in 0..FRAMES_TO_SHOW.min(frames - frame) {
                let run_what = schedule(&ahead);
                ahead.step(Turn::Recorded, &messages);
                let buttons = possible_buttons(ahead.native.recorder.last_inputs());
                turns.push(Turn::Raw { buttons, run_what });
            }
            for (key, changes) in moments {
                let outcome = play(
                    &mut reference,
                    &mut strict,
                    Moment {
                        snapshot: &snapshot,
                        changes: &changes,
                        turns: &turns,
                        features: 0,
                    },
                    &assets,
                    &messages,
                    table,
                    patience,
                );
                let problem = match outcome {
                    Outcome::Same => continue,
                    Outcome::Impossible => "impossible".to_owned(),
                    Outcome::RustStopped { frame, why } => {
                        format!("DIFFERS rust stopped at {frame}: {why}")
                    }
                    Outcome::Differs { frame, places } => format!("DIFFERS at {frame}: {places}"),
                };
                let line = format!(
                    "{chapter}:{frame} {} {:x?} {changes:x?} {:x?} {problem}",
                    rule_name(key),
                    key.arguments,
                    earlier.1.occasion()
                );
                work.log.lock().unwrap().push(line);
            }
            wanted.forget_proven(table);
            continue;
        }
        shadows.follow(Turn::Recorded, &player, &messages);
        let occasion = player.occasion();
        asked.retain(|asked| tried.insert((asked.key, occasion)));
        if asked.is_empty() {
            continue;
        }
        while earlier.0 < frame {
            earlier.1.step(Turn::Recorded, &messages);
            earlier.0 += 1;
        }
        shadows.start(&asked, &earlier.1, Turn::Recorded, &player, &messages);
    }
    Ok(())
}
