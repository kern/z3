//! A machine made only of data: it runs a quest's turns, shows and plays them.

use z3_engine::content::assets::RuntimeAssets;
use z3_engine::drawing::canvas::Canvas;
use z3_engine::drawing::publish::{PublishError, ScreenAssets, finish_turn, screen_assets};
use z3_engine::drawing::reach::{ORIGINAL_MOST, Reach, Spot};
use z3_engine::drawing::screen::{
    COLORS, CelList, Layer, LayerMap, LineEffect, Margins, PICTURE_WORDS, Screen, View,
};
use z3_engine::game::Game;
use z3_engine::game_state::GameState;
use z3_engine::menus::messaging::MessagingAssets;
use z3_engine::overworld::OverworldAssets;
use z3_engine::quest::ActiveQuest;
use z3_engine::saves::SAVE_FILE_SIZE;
use z3_engine::sound::SoundOutput;
use z3_engine::turn::integration::GameServices;
use z3_engine::turn::{Machine, Schedule, Turn, possible_buttons};

use crate::picture::{Painter, Picture};
use crate::sound::{Mixer, SoundBook};

/// A running quest. It needs nothing of the original console.
#[derive(Clone, Debug)]
pub struct Player {
    pub state: GameState,
    /// The saved games, for the host to keep in a file.
    pub save_file: Box<[u8; SAVE_FILE_SIZE]>,
    pub canvas: Canvas,
    pub painter: Painter,
    pub mixer: Mixer,
    /// The world whose outdoor blocks the painter has.
    blocks_of: Option<u64>,
    margins: Margins,
    /// Optional improvements over the original's behavior.
    pub features: u32,
}

/// The canvas and the painter's line effects as one screen.
struct Display<'a> {
    canvas: &'a mut Canvas,
    painter: &'a mut Painter,
}

struct Data<'a> {
    display: Display<'a>,
    mixer: &'a mut Mixer,
}

impl Machine for Data<'_> {
    fn parts(&mut self) -> (&mut dyn Screen, &mut dyn SoundOutput) {
        (&mut self.display, self.mixer)
    }

    fn finish(
        &mut self,
        game: &mut Game<'_>,
        assets: &ScreenAssets<'_>,
        buttons: u16,
    ) -> Result<(), PublishError> {
        finish_turn(game, &mut self.display, assets, self.mixer, buttons)
    }
}

impl Screen for Display<'_> {
    fn pictures(&self) -> &[u16; PICTURE_WORDS] {
        self.canvas.pictures()
    }
    fn pictures_mut(&mut self) -> &mut [u16; PICTURE_WORDS] {
        self.canvas.pictures_mut()
    }
    fn set_layer_map(&mut self, layer: Layer, map: LayerMap) {
        self.canvas.set_layer_map(layer, map);
    }
    fn set_colors(&mut self, colors: &[u16; COLORS]) {
        self.canvas.set_colors(colors);
    }
    fn set_cels(&mut self, first: &CelList, others: Vec<CelList>) {
        self.canvas.set_cels(first, others);
    }
    fn place_cels(&mut self, spots: Vec<Vec<Option<Spot>>>) {
        self.canvas.place_cels(spots);
    }
    fn show(&mut self, view: &View) {
        self.canvas.show(view);
    }
    fn reset_text_pictures(&mut self) {
        self.canvas.reset_text_pictures();
    }
    fn set_line_effect(&mut self, effect: LineEffect) {
        self.painter.lines.set(effect);
    }
}

const fn reach_of(margins: Margins) -> Reach {
    Reach {
        side: if margins.left > margins.right {
            margins.left as u16
        } else {
            margins.right as u16
        },
        above: margins.top as u16,
        below: margins.bottom as u16,
    }
}

impl Player {
    #[must_use]
    pub fn new(quest: ActiveQuest, sounds: SoundBook, margins: Margins) -> Self {
        let save_file = vec![0; SAVE_FILE_SIZE].into_boxed_slice();
        let mut state = GameState::filled_for(quest, 0);
        if margins.go_beyond(ORIGINAL_MOST) {
            state.set_reach(Some(reach_of(margins)));
        }
        Self {
            state,
            blocks_of: None,
            save_file: save_file.try_into().expect("exactly one save file"),
            canvas: Canvas::default(),
            painter: Painter::new(margins),
            mixer: Mixer::new(sounds),
            features: 0,
            margins,
        }
    }

    /// The world the next turn happens in. Give [`Self::turn`] its content.
    /// A journey that was asked for begins here.
    pub fn world(&mut self) -> u64 {
        self.state.begin_journey()
    }

    /// Everything to keep between sessions, for the host to store.
    #[must_use]
    pub fn saved_games(&self) -> Vec<u8> {
        let mut bytes = self.save_file.to_vec();
        bytes.extend(self.state.export_saves());
        bytes
    }

    /// Takes back [`Self::saved_games`], or a save file of the original.
    /// Returns whether it was complete.
    pub fn load_saved_games(&mut self, bytes: &[u8]) -> bool {
        let Some((file, beyond)) = bytes.split_at_checked(SAVE_FILE_SIZE) else {
            return false;
        };
        self.save_file.copy_from_slice(file);
        self.state.import_saves(beyond)
    }

    /// Runs the next turn with these buttons held.
    pub fn turn<'a>(
        &mut self,
        assets: &'a RuntimeAssets<'a>,
        messages: &MessagingAssets<'_>,
        services: &mut impl GameServices,
        buttons: u16,
    ) {
        let world = self.state.current_world();
        if self.state.reach().is_none() && self.state.has_lands() {
            // However little wider the picture is than the original's, nobody
            // on a land may appear inside it.
            self.state.set_reach(Some(reach_of(self.margins)));
        }
        if self.state.reach().is_some() && self.blocks_of != Some(world) {
            self.painter.blocks = assets.map16_to_map8().to_vec();
            self.blocks_of = Some(world);
        }
        let mut game = Game::new(&mut self.state);
        game.settings_mut().song_is_playing = u8::from(self.mixer.is_song_playing());
        if game.motion().tiles != 0 {
            game.settings_mut().bugs_fixed = game.settings().bugs_fixed.max(1);
            game.settings_mut().features = self.features;
        }
        let schedule = Schedule::next(&mut game);
        let buttons = possible_buttons(buttons);
        self.run(assets, messages, services, buttons, schedule);
    }

    /// Runs a turn without preparing the state first, with exactly these buttons.
    pub fn run<'a>(
        &mut self,
        assets: &'a RuntimeAssets<'a>,
        messages: &MessagingAssets<'_>,
        services: &mut impl GameServices,
        buttons: u16,
        schedule: Schedule,
    ) {
        let display = Display {
            canvas: &mut self.canvas,
            painter: &mut self.painter,
        };
        let mut turn = Turn {
            save_file: &mut self.save_file,
            machine: Data {
                display,
                mixer: &mut self.mixer,
            },
            screen_assets: screen_assets(assets),
            first_songs: assets.bytes(0),
            assets,
            messaging_assets: messages,
            enhanced_features0: self.features,
            services,
        };
        turn.run(&mut Game::new(&mut self.state), buttons, schedule);
        self.mixer.end_turn();
        if schedule.game {
            self.mixer.follow(self.state.cues());
        }
    }

    /// Draws what the last turn showed.
    pub fn draw(&mut self) -> &Picture {
        let mut game = Game::new(&mut self.state);
        self.painter.draw(&self.canvas, &mut game)
    }
}
