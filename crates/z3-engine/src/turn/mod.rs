//! The order of work in one turn, a sixtieth of a second.
//!
//! A [`Machine`] supplies the screen and the sound. `z3-verify` has the
//! original console; a quest that is not compared with anything can use any.

pub mod buttons;
pub mod frame_support;
pub mod integration;
pub mod misc;
pub mod native_gameplay_services;
pub mod native_messaging_services;
pub mod native_services;

use crate::saves::SAVE_FILE_SIZE;

use crate::content::assets::RuntimeAssets;
use crate::drawing::publish::{PublishError, ScreenAssets};
use crate::drawing::screen::Screen;
use crate::fields as at;
use crate::game::Game;
use crate::menus::messaging::MessagingAssets;
use crate::sound::SoundOutput;
use crate::turn::integration::{GameLoop, GameServices};
use crate::{drawing::cel, drawing::poly, overworld::land};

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
        let turning = game.solid().is_shown != 0;
        if game.settings().bugs_fixed == 0 {
            let solids = turning && game.solid().resume_point != SOLIDS_START;
            return Self {
                game: !solids,
                solids,
            };
        }
        let step = game.display().split_line;
        let (time, over) = game.solid().time.overflowing_add(step);
        game.solid_mut().time = time;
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
    if game.motion().tiles == 0 {
        steps.initialize(game);
    }
    if schedule.solids {
        steps.turn_solids(game);
    }
    if schedule.game {
        let turns = game.scene().frame.wrapping_add(1);
        game.scene_mut().frame = turns;
        cel::clear_sprite_list(game);
        game.bytes_mut().artwork.clear();
        game.bytes_mut().cues.clear();
        land::begin_turn(game);
        steps.run_module(game);
        land::end_turn(game);
        game.bytes_mut().follow_other_delays();
        game.bytes_mut().run_clocks();
        steps.prepare_characters(game);
        game.scene_mut().turn_finished = 0;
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
    game.bytes_mut().clear_between(at::WORK, at::ROOM_TILES);
    game.colors_mut().shown[0] = 0;
    save_file[SAVE_FILE_SIZE - 2..].fill(0);
    for mark in SLOTS.map(|slot| slot + MARK) {
        if save_file[mark..mark + 2] != [0xaa, 0x55] {
            save_file[mark..mark + 2].fill(0);
        }
    }
    game.display_mut().brightness = 0x80;
    let colors = game.display().colors_changed.wrapping_add(1);
    game.display_mut().colors_changed = colors;
}

/// What shows and plays a game.
pub trait Machine {
    fn parts(&mut self) -> (&mut dyn Screen, &mut dyn SoundOutput);
    /// Calls [`finish_turn`](crate::drawing::publish::finish_turn) with this machine's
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
        game.motion_mut().tiles = 0xa680;
        game.motion_mut().trinket[0] = 0xb280;
        game.motion_mut().trinket[1] = 0xb2e0;
    }

    fn turn_solids(&mut self, game: &mut Game<'_>) {
        if game.solid().is_due != 0 && game.solid().has_changed == 0 {
            poly::run_frame(game);
            game.solid_mut().is_due = 0;
            game.solid_mut().has_changed = 0xff;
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
