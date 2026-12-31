//! Runs the original quest next to copies of itself in which one rule gives
//! one wrong answer.

use std::panic::{AssertUnwindSafe, catch_unwind};

use z3_console::driver::{run_integrated_core_frame, step_integrated_raw};
use z3_console::runtime::NativeRuntime;
use z3_engine::fields as at;
use z3_engine::quest::ActiveQuest;
use z3_game::assets::RuntimeAssets;
use z3_game::integration::NativeGameServices;
use z3_game::messaging::MessagingAssets;

use crate::rule_probe::{self, Asked, Fault, Probe};
use crate::rule_table::{Patience, RuleTable};

pub const WATCHED: ActiveQuest = ActiveQuest::new(&Probe);

/// One frame's cause: a recording, or buttons and a schedule.
#[derive(Clone, Copy, Debug)]
pub enum Turn {
    Recorded,
    Raw { buttons: u16, run_what: u8 },
}

/// A running game with everything it needs.
pub struct Player<'a> {
    pub native: NativeRuntime,
    pub services: NativeGameServices<'a>,
}

impl<'a> Player<'a> {
    #[must_use]
    pub fn new(native: NativeRuntime, assets: &'a RuntimeAssets<'a>) -> Self {
        Self {
            native,
            services: NativeGameServices::new(assets),
        }
    }

    #[must_use]
    pub fn fork(&self) -> Self {
        Self {
            native: self.native.fork(),
            services: self.services.fork(),
        }
    }

    pub fn step(&mut self, turn: Turn, messages: &MessagingAssets<'_>) {
        let assets = self.services.assets;
        let uploads = z3_engine::publish::screen_assets(assets);
        match turn {
            Turn::Recorded => {
                run_integrated_core_frame(
                    &mut self.native,
                    0,
                    uploads,
                    assets.bytes(0),
                    assets,
                    messages,
                    &mut self.services,
                    |_| None,
                )
                .expect("valid recording");
            }
            Turn::Raw { buttons, run_what } => {
                step_integrated_raw(
                    &mut self.native,
                    buttons,
                    run_what,
                    uploads,
                    assets.bytes(0),
                    assets,
                    messages,
                    &mut self.services,
                    |_| None,
                );
                self.native.audio.push_apu_state();
            }
        }
    }

    /// Whether everything that can be seen, heard or saved is the same.
    #[must_use]
    pub fn looks_like(&self, other: &Self) -> bool {
        let (a, b) = (&self.native, &other.native);
        a.memory == b.memory
            && a.ppu == b.ppu
            && a.dma == b.dma
            && a.sram == b.sram
            && a.audio.queue == b.audio.queue
            && a.audio.player.input_ports == b.audio.player.input_ports
            && a.audio.player.ram == b.audio.player.ram
    }

    /// Where the game is, to tell occasions apart.
    #[must_use]
    pub fn occasion(&self) -> [u16; 4] {
        let memory = &self.native.memory;
        [
            u16::from(memory.get_u8(at::MAIN_MODULE_INDEX)),
            u16::from(memory.get_u8(at::SUBMODULE_INDEX)),
            memory.get_u16(at::DUNGEON_ROOM_INDEX),
            memory.get_u16(at::OVERWORLD_SCREEN_INDEX),
        ]
    }
}

struct Shadow<'a> {
    fault: Fault,
    player: Player<'a>,
    left: u32,
}

impl Shadow<'_> {
    /// Runs one frame. True if the wrong answer shows, a crash included: C
    /// went on here.
    fn shows(&mut self, turn: Turn, right: &Player<'_>, messages: &MessagingAssets<'_>) -> bool {
        self.left -= 1;
        let player = &mut self.player;
        let run = || catch_unwind(AssertUnwindSafe(|| player.step(turn, messages)));
        let (result, _) = rule_probe::with_fault(self.fault, run);
        rule_probe::clear_fault();
        result.is_err() || !self.player.looks_like(right)
    }
}

/// How many frames a wrong answer has to show.
pub const FRAMES_TO_SHOW: u32 = 24;
const MAX_SHADOWS: usize = 64;

/// The faulty copies that run next to one game.
pub struct Shadows<'a, 'b> {
    table: &'b RuleTable,
    patience: Patience,
    frames: u32,
    running: Vec<Shadow<'a>>,
}

impl<'a, 'b> Shadows<'a, 'b> {
    #[must_use]
    pub fn new(table: &'b RuleTable, patience: Patience, frames: u32) -> Self {
        Self {
            table,
            patience,
            frames,
            running: Vec::new(),
        }
    }

    pub fn follow(&mut self, turn: Turn, right: &Player<'_>, messages: &MessagingAssets<'_>) {
        let table = self.table;
        self.running.retain_mut(|shadow| {
            if table.is_proven(shadow.fault) {
                return false;
            }
            if shadow.shows(turn, right, messages) {
                table.prove(shadow.fault);
                return false;
            }
            shadow.left > 0
        });
    }

    #[must_use]
    pub fn has_room(&self) -> bool {
        self.running.len() < MAX_SHADOWS
    }

    #[must_use]
    pub fn is_idle(&self) -> bool {
        self.running.is_empty()
    }

    /// Starts copies from the state before this frame and runs the frame.
    pub fn start(
        &mut self,
        asked: &[Asked],
        before: &Player<'a>,
        turn: Turn,
        right: &Player<'_>,
        messages: &MessagingAssets<'_>,
    ) {
        for asked in asked {
            for fault in self.table.plan(asked, self.patience) {
                let mut shadow = Shadow {
                    fault,
                    player: before.fork(),
                    left: self.frames,
                };
                if shadow.shows(turn, right, messages) {
                    self.table.prove(fault);
                } else {
                    self.running.push(shadow);
                }
            }
            if self.table.is_settled(asked.key, self.patience) {
                rule_probe::settle(asked.key);
            }
        }
    }
}
