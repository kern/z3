//! Songs and sounds, made by the program itself.

use std::collections::BTreeMap;
use std::sync::Arc;

use z3_player::sound::{Recording, Samples, SoundBook};

pub const SWORD: u64 = 1;
pub const HIT: u64 = 2;
pub const HURT: u64 = 3;
pub const CUT: u64 = 4;
pub const FOUND: u64 = 5;
pub const OPENED: u64 = 6;
pub const TICK: u64 = 7;
pub const FAINTED: u64 = 8;
pub const WON: u64 = 9;
pub const KINDLED: u64 = 10;
pub const SECRET: u64 = 11;
pub const SHUT: u64 = 12;
pub const BOLT: u64 = 13;
pub const FREEZE: u64 = 14;
pub const QUAKE: u64 = 15;
pub const DISC: u64 = 16;
pub const COIN: u64 = 17;
pub const THROWN: u64 = 18;
pub const ROAR: u64 = 19;
pub const SHORES_SONG: u64 = 100;
pub const GARDEN_SONG: u64 = 101;
pub const CLOCKWORK_SONG: u64 = 102;
pub const ISLE_SONG: u64 = 103;
pub const HOLLOW_SONG: u64 = 104;
pub const BOSS_SONG: u64 = 105;
pub const WOODS_SONG: u64 = 106;
pub const DESERT_SONG: u64 = 107;
pub const SNOW_SONG: u64 = 108;
pub const MOUNTAIN_SONG: u64 = 109;

const RATE: u32 = 32_000;

/// Notes: how long each lasts in seconds, and semitones from the middle A.
type Notes<'a> = &'a [(f32, i32)];

fn frequency(semitones: i32) -> f32 {
    440.0 * (semitones as f32 / 12.0).exp2()
}

/// One tone after the other, each fading away.
fn play(notes: Notes<'_>, loudness: f32) -> Vec<f32> {
    let mut samples = Vec::new();
    for &(seconds, note) in notes {
        let count = (seconds * RATE as f32) as usize;
        samples.extend((0..count).map(|index| {
            let time = index as f32 / RATE as f32;
            let turn = time * frequency(note) * std::f32::consts::TAU;
            let tone = turn.sin() + (turn * 2.0).sin() * 0.3 + (turn * 3.0).sin() * 0.12;
            let begin = (time * 200.0).min(1.0);
            let end = ((seconds - time) * 100.0).clamp(0.0, 1.0);
            tone * begin * end * (-time * 3.5).exp() * loudness
        }));
    }
    samples
}

/// A slide from one pitch to another, more or less noisy.
fn slide(seconds: f32, from: f32, to: f32, noise: f32, loudness: f32) -> Vec<f32> {
    let count = (seconds * RATE as f32) as usize;
    let (mut turn, mut random) = (0.0f32, 0x2545_f491u32);
    let sample = |index: usize| {
        let part = index as f32 / count as f32;
        turn += (from + (to - from) * part) / RATE as f32 * std::f32::consts::TAU;
        random ^= random << 13;
        random ^= random >> 17;
        random ^= random << 5;
        let hiss = random as f32 / u32::MAX as f32 * 2.0 - 1.0;
        (turn.sin() * (1.0 - noise) + hiss * noise) * (1.0 - part) * loudness
    };
    (0..count).map(sample).collect()
}

fn once(samples: Vec<f32>) -> Arc<Recording> {
    Arc::new(Recording {
        samples: Samples::Real(samples),
        channels: 1,
        rate: RATE,
        repeats_from: None,
    })
}

/// A song that goes on forever: a tune with a bass below it. Steps of the
/// tune are semitones, and `_` holds the note before.
fn song(tune: &str, bass: &str, step: f32) -> Arc<Recording> {
    let notes = |line: &str, step: f32| {
        let mut notes: Vec<(f32, i32)> = Vec::new();
        for word in line.split_whitespace() {
            match word.parse() {
                Ok(note) => notes.push((step, note)),
                Err(_) => notes.last_mut().expect("a first note").0 += step,
            }
        }
        notes
    };
    let mut samples = play(&notes(tune, step), 0.16);
    let below = play(&notes(bass, step * 4.0), 0.2);
    let length = samples.len();
    for (index, sample) in samples.iter_mut().enumerate() {
        *sample += below[index % below.len()];
    }
    let mut recording = Arc::unwrap_or_clone(once(samples));
    recording.repeats_from = (length > 0).then_some(0);
    Arc::new(recording)
}

/// How many seconds a note takes.
mod beat {
    pub const WOODS: f32 = 0.21;
    pub const DESERT: f32 = 0.19;
    pub const SNOW: f32 = 0.22;
    pub const MOUNTAIN: f32 = 0.2;
}

/// Everything the quests play.
#[must_use]
pub fn book() -> SoundBook {
    let own = BTreeMap::from([
        (SWORD, once(slide(0.14, 900.0, 300.0, 0.75, 0.25))),
        (HIT, once(slide(0.16, 260.0, 90.0, 0.4, 0.5))),
        (HURT, once(slide(0.3, 700.0, 180.0, 0.15, 0.4))),
        (CUT, once(slide(0.2, 2400.0, 800.0, 0.95, 0.25))),
        (
            FOUND,
            once(play(&[(0.09, 3), (0.09, 7), (0.09, 10), (0.4, 15)], 0.35)),
        ),
        (
            OPENED,
            once(play(&[(0.12, -9), (0.12, -5), (0.35, -2)], 0.4)),
        ),
        (TICK, once(slide(0.03, 1800.0, 1500.0, 0.2, 0.3))),
        (
            FAINTED,
            once(play(&[(0.2, 0), (0.2, -3), (0.2, -6), (0.6, -9)], 0.4)),
        ),
        (
            WON,
            once(play(
                &[
                    (0.13, -2),
                    (0.13, 3),
                    (0.13, 7),
                    (0.26, 10),
                    (0.13, 7),
                    (0.8, 15),
                ],
                0.4,
            )),
        ),
        (KINDLED, once(slide(0.35, 300.0, 900.0, 0.8, 0.3))),
        (
            SECRET,
            once(play(
                &[
                    (0.08, 10),
                    (0.08, 9),
                    (0.08, 6),
                    (0.08, 0),
                    (0.08, -1),
                    (0.08, 7),
                    (0.4, 11),
                ],
                0.35,
            )),
        ),
        (SHUT, once(slide(0.22, 150.0, 60.0, 0.5, 0.6))),
        (BOLT, once(slide(0.2, 1400.0, 500.0, 0.35, 0.3))),
        (
            FREEZE,
            once(play(&[(0.05, 27), (0.05, 24), (0.05, 31), (0.2, 34)], 0.3)),
        ),
        (QUAKE, once(slide(0.5, 90.0, 30.0, 0.55, 0.8))),
        (DISC, once(slide(0.25, 500.0, 1100.0, 0.5, 0.25))),
        (COIN, once(play(&[(0.06, 14), (0.25, 19)], 0.3))),
        (THROWN, once(slide(0.12, 500.0, 250.0, 0.5, 0.25))),
        (ROAR, once(slide(0.8, 180.0, 50.0, 0.6, 0.7))),
        (
            SHORES_SONG,
            song(
                "-2 _ 3 _ 7 _ 5 3 5 _ _ _ 0 _ _ _ 0 _ 3 _ 8 _ 7 5 7 _ _ _ _ _ _ _ \
                 -2 _ 3 _ 7 _ 10 12 10 _ _ 7 5 _ _ _ 3 _ 5 _ 7 5 3 0 3 _ _ _ _ _ _ _",
                "-21 -21 -26 -26 -25 -25 -21 -21 -21 -21 -26 -26 -25 -26 -21 -21",
                0.2,
            ),
        ),
        (
            GARDEN_SONG,
            song(
                "0 0 3 0 7 _ 6 _ 5 5 3 2 3 _ _ _ 0 0 3 0 8 _ 7 _ 10 8 7 5 7 _ _ _ \
                 12 _ 10 8 7 _ 5 _ 8 7 5 3 2 _ _ _ 0 0 3 0 7 _ 6 _ 5 3 2 -1 0 _ _ _",
                "-24 -24 -19 -17 -24 -24 -16 -17 -16 -21 -19 -17 -24 -24 -17 -24",
                0.14,
            ),
        ),
        (
            CLOCKWORK_SONG,
            song(
                "3 10 7 10 3 10 7 10 2 10 5 10 2 10 5 10 0 7 3 7 0 7 3 7 -2 5 2 5 -2 5 2 5 \
                 8 12 3 12 8 12 3 12 7 10 3 10 7 10 3 10 5 8 0 8 5 8 2 10 3 _ 10 _ 15 _ _ _",
                "-21 -21 -26 -26 -24 -24 -26 -26 -25 -25 -21 -21 -28 -26 -21 -21",
                0.16,
            ),
        ),
        (
            ISLE_SONG,
            song(
                "-5 _ 2 _ _ -5 2 3 5 _ _ _ _ _ 5 _ 7 5 3 _ 5 3 2 _ 0 _ _ _ _ _ _ _ \
                 -5 _ 2 _ _ -5 2 3 5 _ _ _ _ 7 9 _ 10 9 7 _ 5 _ 3 5 7 _ _ _ _ _ _ _ \
                 10 _ _ 9 7 _ 5 _ 7 _ _ 5 3 _ 2 _ 3 _ 5 _ 7 _ 3 _ 2 _ _ _ 0 _ _ _",
                "-29 -22 -26 -22 -29 -24 -21 -24 -29 -22 -26 -22 -21 -24 -22 -22 \
                 -26 -22 -29 -24 -21 -24 -22 -29",
                0.17,
            ),
        ),
        (
            HOLLOW_SONG,
            song(
                "-9 _ _ -8 _ _ -2 _ -3 _ _ _ _ _ _ _ -9 _ _ -8 _ _ -5 _ -6 _ _ _ _ _ _ _ \
                 -12 _ -9 _ -6 _ -3 _ -4 _ _ _ -8 _ _ _ -9 _ _ -14 _ _ -15 _ -9 _ _ _ _ _ _ _",
                "-33 -33 -32 -32 -33 -33 -36 -36 -30 -30 -32 -32 -33 -38 -33 -33",
                0.24,
            ),
        ),
        (
            WOODS_SONG,
            song(
                "0 _ 3 _ 5 _ 7 _ _ _ 5 3 5 _ _ _ 0 _ 3 _ 5 _ 3 _ -2 _ _ _ _ _ _ _ \
                 0 _ 3 _ 5 _ 7 _ 10 _ _ 7 8 _ 7 _ 5 _ 3 _ 2 _ -2 _ 0 _ _ _ _ _ _ _",
                "-24 -24 -17 -17 -24 -24 -26 -26 -24 -24 -16 -16 -19 -26 -24 -24",
                beat::WOODS,
            ),
        ),
        (
            DESERT_SONG,
            song(
                "0 _ 1 _ 4 _ 5 4 1 _ 0 _ _ _ _ _ 7 _ 8 7 5 _ 4 _ 5 4 1 _ 0 _ _ _ \
                 0 _ 1 4 5 _ 7 _ 8 _ 11 _ 12 _ _ _ 11 _ 8 _ 7 _ 5 4 1 _ 4 _ 0 _ _ _",
                "-24 -17 -24 -17 -24 -17 -23 -17 -24 -17 -19 -17 -16 -17 -23 -24",
                beat::DESERT,
            ),
        ),
        (
            SNOW_SONG,
            song(
                "12 _ _ 7 _ _ 3 _ 10 _ _ 7 _ _ _ _ 8 _ _ 3 _ _ 0 _ 7 _ _ _ _ _ _ _ \
                 12 _ _ 7 _ _ 3 _ 15 _ _ 14 _ _ 10 _ 12 _ _ 8 _ _ 7 _ 7 _ _ _ _ _ _ _",
                "-24 -24 -26 -26 -28 -28 -29 -29 -24 -24 -21 -21 -28 -26 -24 -24",
                beat::SNOW,
            ),
        ),
        (
            MOUNTAIN_SONG,
            song(
                "-5 _ _ -5 2 _ _ _ 3 2 0 _ -2 _ _ _ -5 _ _ -5 3 _ _ 5 7 _ _ _ _ _ _ _ \
                 7 _ _ 5 3 _ 2 _ 3 _ 5 _ 0 _ _ _ -2 _ 0 _ 2 _ 3 _ 2 _ _ _ _ _ -5 _",
                "-29 -29 -24 -24 -29 -29 -22 -22 -24 -24 -21 -21 -26 -24 -22 -22",
                beat::MOUNTAIN,
            ),
        ),
        (
            BOSS_SONG,
            song(
                "-9 -9 3 -9 2 -9 -2 -9 -9 -9 3 -9 5 3 2 -2 -11 -11 1 -11 0 -11 -4 -11 \
                 -11 -11 1 -11 3 1 0 -4 -6 -3 0 3 6 3 0 -3 -4 -1 2 5 8 5 2 -1 \
                 3 _ 2 _ -2 _ -4 _ -9 _ -8 _ -9 _ _ _",
                "-33 -33 -33 -30 -35 -35 -35 -31 -30 -30 -28 -28 -33 -34 -33 -33",
                0.105,
            ),
        ),
    ]);
    SoundBook {
        own,
        ..SoundBook::default()
    }
}
