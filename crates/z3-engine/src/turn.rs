//! The order of work in one turn, a sixtieth of a second.
//!
//! A [`Machine`] supplies the screen and the sound. The parity layer's is the
//! original console; a quest that is not compared with anything can use any.

use z3_core::SAVE_FILE_SIZE;

use crate::assets::RuntimeAssets;
use crate::fields as at;
use crate::game::Game;
use crate::integration::{GameLoop, GameServices};
use crate::messaging::MessagingAssets;
use crate::publish::{PublishError, ScreenAssets};
use crate::screen::Screen;
use crate::sound::SoundOutput;
use crate::{cel, land, misc, poly};

/// Position of the solids' drawing loop when it starts over.
const SOLIDS_START: u16 = 0x1f31;

/// Which of the two loops run in a turn.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Schedule {
    pub game: bool,
    /// Draws the title's turning solids.
    pub solids: bool,
}

impl Schedule {
    /// Shares the time between the loops, as the original does.
    pub fn next(game: &mut Game<'_>) -> Self {
        let turning = game.get_u8(at::POLYHEDRAL_ACTIVE) != 0;
        if game.get_u8(at::BUGS_FIXED) == 0 {
            let solids = turning && game.get_u16(at::POLYHEDRAL_RESUME_POINT) != SOLIDS_START;
            return Self {
                game: !solids,
                solids,
            };
        }
        let step = game.get_u8(at::SPLIT_LINE);
        let (time, over) = game
            .get_u8(at::CRYSTAL_ROTATE_COUNTER)
            .overflowing_add(step);
        game.set_u8(at::CRYSTAL_ROTATE_COUNTER, time);
        Self {
            game: true,
            solids: turning && over,
        }
    }
}

/// The steps of a turn.
pub trait TurnSteps {
    /// Runs before the very first turn.
    fn initialize(&mut self, game: &mut Game<'_>);
    fn turn_solids(&mut self, game: &mut Game<'_>);
    fn run_module(&mut self, game: &mut Game<'_>);
    fn prepare_characters(&mut self, game: &mut Game<'_>);
    fn finish(&mut self, game: &mut Game<'_>, buttons: u16);
}

pub fn run_steps(
    game: &mut Game<'_>,
    steps: &mut impl TurnSteps,
    buttons: u16,
    schedule: Schedule,
) {
    if game.get_u16(at::ANIMATED_TILE_DATA_SRC) == 0 {
        steps.initialize(game);
    }
    if schedule.solids {
        steps.turn_solids(game);
    }
    if schedule.game {
        let turns = game.get_u8(at::FRAME_COUNTER).wrapping_add(1);
        game.set_u8(at::FRAME_COUNTER, turns);
        cel::clear_sprite_list(game);
        game.bytes_mut().artwork.clear();
        game.bytes_mut().cues.clear();
        land::begin_turn(game);
        steps.run_module(game);
        land::end_turn(game);
        game.bytes_mut().follow_other_delays();
        game.bytes_mut().run_clocks();
        steps.prepare_characters(game);
        game.set_u8(at::TURN_FINISHED, 0);
    }
    steps.finish(game, buttons);
}

/// Opposite directions cancel each other. The original applies this to what the
/// player presses, but not to buttons that come from a recording.
#[must_use]
pub const fn possible_buttons(mut buttons: u16) -> u16 {
    if buttons & 0x30 == 0x30 {
        buttons ^= 0x30;
    }
    if buttons & 0xc0 == 0xc0 {
        buttons ^= 0xc0;
    }
    buttons
}

/// Prepares the state and the save file before the very first turn.
pub fn start_up(game: &mut Game<'_>, save_file: &mut [u8; SAVE_FILE_SIZE]) {
    const SLOTS: [usize; 3] = [0, 0x500, 0xa00];
    const MARK: usize = 0x3e5;
    game.bytes_mut().fill_field(at::WORK.unbounded(), 0x2000, 0);
    game.set_u16(at::MAIN_PALETTE_BUFFER, 0);
    save_file[SAVE_FILE_SIZE - 2..].fill(0);
    for mark in SLOTS.map(|slot| slot + MARK) {
        if save_file[mark..mark + 2] != [0xaa, 0x55] {
            save_file[mark..mark + 2].fill(0);
        }
    }
    game.set_u8(at::BRIGHTNESS, 0x80);
    let colors = game.get_u8(at::COLORS_CHANGED).wrapping_add(1);
    game.set_u8(at::COLORS_CHANGED, colors);
}

/// What shows and plays a game.
pub trait Machine {
    fn parts(&mut self) -> (&mut dyn Screen, &mut dyn SoundOutput);
    /// Calls [`finish_turn`](crate::publish::finish_turn) with this machine's
    /// screen and sound player.
    fn finish(
        &mut self,
        game: &mut Game<'_>,
        assets: &ScreenAssets<'_>,
        buttons: u16,
    ) -> Result<(), PublishError>;
}

/// Everything a whole turn needs.
pub struct Turn<'a, 'assets, 'messages, S, M> {
    pub save_file: &'a mut [u8; SAVE_FILE_SIZE],
    pub machine: M,
    pub screen_assets: ScreenAssets<'assets>,
    /// Songs that can be played from the beginning.
    pub first_songs: &'assets [u8],
    pub assets: &'assets RuntimeAssets<'assets>,
    pub messaging_assets: &'messages MessagingAssets<'messages>,
    pub enhanced_features0: u32,
    pub services: &'a mut S,
}

impl<S: GameServices, M: Machine> Turn<'_, '_, '_, S, M> {
    /// Runs a turn with exactly these buttons. See [`possible_buttons`].
    pub fn run(&mut self, game: &mut Game<'_>, buttons: u16, schedule: Schedule) {
        run_steps(game, self, buttons, schedule);
    }
}

impl<S: GameServices, M: Machine> TurnSteps for Turn<'_, '_, '_, S, M> {
    fn initialize(&mut self, game: &mut Game<'_>) {
        self.machine.parts().1.load_songs(self.first_songs);
        start_up(game, self.save_file);
        game.set_u16(at::ANIMATED_TILE_DATA_SRC, 0xa680);
        game.set_u16(at::TRANSFER_SOURCE_ADDR_9, 0xb280);
        game.set_u16(at::TRANSFER_SOURCE_ADDR_14, 0xb2e0);
    }

    fn turn_solids(&mut self, game: &mut Game<'_>) {
        if game.get_u8(at::INTRO_DID_RUN_STEP) != 0 && game.get_u8(at::POLYHEDRAL_CHANGED) == 0 {
            poly::run_frame(game);
            game.set_u8(at::INTRO_DID_RUN_STEP, 0);
            game.set_u8(at::POLYHEDRAL_CHANGED, 0xff);
        }
    }

    fn run_module(&mut self, game: &mut Game<'_>) {
        let (screen, audio) = self.machine.parts();
        GameLoop {
            save_file: self.save_file,
            screen,
            audio,
            overworld_assets: self.assets,
            messaging_assets: self.messaging_assets,
            enhanced_features0: self.enhanced_features0,
            services: self.services,
        }
        .run_module(game);
    }

    fn prepare_characters(&mut self, game: &mut Game<'_>) {
        misc::refresh_prepare_sprites(game);
    }

    fn finish(&mut self, game: &mut Game<'_>, buttons: u16) {
        self.machine
            .finish(game, &self.screen_assets, buttons)
            .expect("valid pictures and maps");
    }
}
