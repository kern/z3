//! Changes of the picture from line to line, as [`LineEffect`]s ask for them.

use z3_engine::drawing::screen::{LineEffect, MAP_MODE_ZOOMS1, MAP_MODE_ZOOMS2};
use z3_engine::game::Game;

/// Lines a map's scales are given for. The last one goes on below.
const MAP_LINES: usize = 224;

/// One thing that changes on each line.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Change {
    SwayFront,
    SwayBack,
    Iris,
    MapAcross(Scale),
    MapDown(Scale),
    FrameWide,
    FrameNarrow,
    CreditsBackdrop,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Scale {
    Far,
    Near,
    Tilting,
}

/// The two changes that can happen at once. The game switches each on and off.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Lines([Option<Change>; 2]);

/// What the changes work on. It keeps its values from one picture to the next.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct LineState {
    pub scroll: [(u16, u16); 3],
    /// First and last dot of each window, which has none if they are swapped.
    pub windows: [(u8, u8); 2],
    /// Scale of the flat map, 256 being its own size.
    pub scale: (i16, i16),
}

impl Lines {
    const ALL: [Change; 12] = [
        Change::SwayFront,
        Change::SwayBack,
        Change::Iris,
        Change::MapAcross(Scale::Far),
        Change::MapAcross(Scale::Near),
        Change::MapAcross(Scale::Tilting),
        Change::MapDown(Scale::Far),
        Change::MapDown(Scale::Near),
        Change::MapDown(Scale::Tilting),
        Change::FrameWide,
        Change::FrameNarrow,
        Change::CreditsBackdrop,
    ];

    /// The changes as their numbers, from 1 on.
    pub(crate) fn numbers(&self) -> [u16; 2] {
        let number = |change| Self::ALL.iter().position(|&one| one == change);
        self.0
            .map(|change| change.and_then(number).map_or(0, |at| at as u16 + 1))
    }

    pub(crate) fn from_numbers(numbers: [u16; 2]) -> Self {
        let change = |number: u16| Self::ALL.get(usize::from(number.checked_sub(1)?));
        Self(numbers.map(|number| change(number).copied()))
    }

    /// An effect that changes one thing leaves the other as it was.
    pub fn set(&mut self, effect: LineEffect) {
        let map = |scale| (Some(Change::MapAcross(scale)), Change::MapDown(scale));
        let (first, second) = match effect {
            LineEffect::Ripple => (Some(Change::SwayFront), Change::SwayBack),
            LineEffect::Iris | LineEffect::PrayerLight => (None, Change::Iris),
            LineEffect::IrisEverywhere => (Some(Change::Iris), Change::Iris),
            LineEffect::MapFromAfar => map(Scale::Far),
            LineEffect::MapUpClose => map(Scale::Near),
            LineEffect::MapTilting => map(Scale::Tilting),
            LineEffect::StoryFrame => (Some(Change::FrameWide), Change::FrameNarrow),
            LineEffect::CreditsBackdrop => (None, Change::CreditsBackdrop),
        };
        self.0 = [first.or(self.0[0]), Some(second)];
    }

    pub fn apply(&self, game: &Game<'_>, line: usize, state: &mut LineState) {
        const FIRST: u8 = 0x40;
        let switches = game.display().raster_effects;
        for (change, switch) in self.0.into_iter().zip([FIRST, FIRST << 1]) {
            if switches & switch != 0
                && let Some(change) = change
            {
                change.apply(game, line, state);
            }
        }
    }
}

impl Change {
    fn apply(self, game: &Game<'_>, line: usize, state: &mut LineState) {
        const HIDDEN: (u8, u8) = (0xff, 0);
        let given = |line: usize| game.display().lines[line];
        let scale = |scale| {
            let line = line.min(MAP_LINES - 1);
            let value = match scale {
                Scale::Far => MAP_MODE_ZOOMS1[line],
                Scale::Near => MAP_MODE_ZOOMS2[line],
                Scale::Tilting => given(line),
            };
            value.cast_signed()
        };
        match self {
            Self::SwayFront | Self::SwayBack | Self::Iris if line >= 240 => {}
            Self::SwayFront => state.scroll[0].0 = given(line),
            Self::SwayBack => state.scroll[1].0 = given(line),
            Self::Iris => state.windows[0] = given(line).to_le_bytes().into(),
            Self::MapAcross(kind) => state.scale.0 = scale(kind),
            Self::MapDown(kind) => state.scale.1 = scale(kind),
            Self::FrameWide => {
                let inside = (0x20..0xc0).contains(&line);
                state.windows[0] = if inside { (0x18, 0xe0) } else { HIDDEN };
            }
            Self::FrameNarrow => {
                let inside = (0x48..0x78).contains(&line);
                state.windows[1] = if inside { (0x30, 0xd8) } else { HIDDEN };
            }
            Self::CreditsBackdrop => {
                state.scroll[1].0 = match line {
                    0..0x52 => game.camera().bounds_y[0],
                    0x5a..0x62 => game.camera().bounds_y[1],
                    0x62..0x67 => game.camera().bounds_y[2],
                    0x67..0x77 => game.camera().bounds_y[3],
                    _ => game.camera().back_x,
                };
            }
        }
    }
}
