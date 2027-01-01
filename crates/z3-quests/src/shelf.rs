//! All quests that the program offers.

use std::sync::Arc;
use z3_engine::content::assets::RuntimeAssets;
use z3_engine::drawing::screen::Margins;
use z3_engine::game_state::GameState;
use z3_engine::quest::ActiveQuest;
use z3_engine::scenes::QuestScenes;
use z3_engine::turn::integration::{GameServices, NativeGameServices};
use z3_player::player::Player;

use crate::lamp;
use z3_kit::sheet::{self, Artwork};
use z3_kit::{chart, sounds, stage};

use crate::{clockwork, crown, garden, shores};

/// Runs one turn of a quest with its own scenes, such as [`run`].
pub type RunTurn = fn(&mut Player, &RuntimeAssets<'_>, &Taste, u16);

/// What a player may choose in any quest that has it.
#[derive(Clone, Debug, Default)]
pub struct Taste {
    /// One of the languages in the quest's content.
    pub language: Option<String>,
    /// Colors of the two kinds of gloves, which a hero of the player's own has.
    pub gloves: Option<[u16; 2]>,
}

#[derive(Clone, Copy, Debug)]
pub struct Entry {
    /// The name to ask for it with, also of its saved game.
    pub name: &'static str,
    pub title: &'static str,
    pub about: &'static str,
    pub quest: ActiveQuest,
    pub content: fn() -> Vec<u8>,
    pub autopilot: fn(&GameState, u64) -> u16,
    pub is_won: fn(&GameState) -> bool,
    pub keeps: Keeps,
    pub run: RunTurn,
}

/// How a quest keeps its games.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Keeps {
    /// Three of them, chosen on the kit's own screen.
    Choice,
    /// A single one.
    One,
    /// In the save file as a whole, which the quest writes by itself.
    WholeFile,
}

pub fn run<S: QuestScenes>(
    player: &mut Player,
    assets: &RuntimeAssets<'_>,
    taste: &Taste,
    buttons: u16,
) where
    for<'a> NativeGameServices<'a, S>: GameServices,
{
    let mut services = NativeGameServices::<S>::new(assets);
    services.enhanced_features0 = player.features;
    let messages = assets.messaging(taste.language.as_deref());
    player.turn(assets, &messages.as_assets(), &mut services, buttons);
}

fn is_won(state: &GameState) -> bool {
    state.flag(stage::facts::WON)
}

pub const SHELF: [Entry; 5] = [
    Entry {
        name: "crown",
        title: "The Hollow Crown",
        about: "Three dungeons, four weapons, one king",
        quest: crown::Scenes::QUEST,
        content: crown::Scenes::content,
        autopilot: crown::Scenes::autopilot,
        is_won,
        keeps: Keeps::Choice,
        run: run::<crown::Scenes>,
    },
    Entry {
        name: "shores",
        title: "Far Shores",
        about: "Find seven pearls in an endless sea",
        quest: shores::Scenes::QUEST,
        content: shores::Scenes::content,
        autopilot: shores::Scenes::autopilot,
        is_won,
        keeps: Keeps::Choice,
        run: run::<shores::Scenes>,
    },
    Entry {
        name: "garden",
        title: "Slime Garden",
        about: "Fight your way to the slime queen",
        quest: garden::Scenes::QUEST,
        content: garden::Scenes::content,
        autopilot: garden::Scenes::autopilot,
        is_won,
        keeps: Keeps::Choice,
        run: run::<garden::Scenes>,
    },
    Entry {
        name: "clockwork",
        title: "Clockwork Paths",
        about: "Cross the bridges before time is up",
        quest: clockwork::Scenes::QUEST,
        content: clockwork::Scenes::content,
        autopilot: clockwork::Scenes::autopilot,
        is_won,
        keeps: Keeps::Choice,
        run: run::<clockwork::Scenes>,
    },
    Entry {
        name: "lamp",
        title: "The Lamp Keeper",
        about: "Take the ember and light the lamp",
        quest: lamp::LAMP_KEEPER,
        content: lamp::content,
        autopilot: |state, turn| lamp::next_buttons(state, turn as u32),
        is_won: |state| lamp::progress(state).dark,
        keeps: Keeps::One,
        run: run::<lamp::Scenes>,
    },
];

/// Chooses the pictures for all quests. Only possible before the first is
/// shown. Returns whether it was.
pub fn choose(artwork: Artwork) -> bool {
    // The Lamp Keeper has a room of its own drawing, which stays with it.
    let lamp = artwork.hero.is_none() || lamp::art::choose(lamp_pictures(&artwork));
    lamp && sheet::choose(artwork)
}

/// The Lamp Keeper's pictures. Its room is laid out from tiles.
fn lamp_pictures(artwork: &Artwork) -> lamp::art::Pictures {
    let get = |name| artwork.get(name).expect("a picture of the list");
    let (boards, timber) = (get("boards"), get("timber"));
    let tile = |x: usize, y: usize, wall: bool| {
        let tile = if wall { &timber } else { &boards };
        tile.row(y % 16)[x % 16]
    };
    let room = |lit| Arc::new(lamp::art::room(lit, tile));
    lamp::art::Pictures {
        dark: room(false),
        lit: room(true),
        hero: None,
        keeper: get("keeper"),
        onlooker: get("onlooker"),
    }
}

/// A quest being played.
pub struct Session {
    pub entry: Entry,
    pub player: Player,
    pub taste: Taste,
    content: Vec<u8>,
    /// Whether the button for the map was held a turn ago.
    unfolds: bool,
}

impl Session {
    #[must_use]
    pub fn new(entry: Entry, margins: Margins) -> Self {
        let player = Player::new(entry.quest, sounds::book(), margins);
        Self {
            entry,
            player,
            taste: Taste::default(),
            content: (entry.content)(),
            unfolds: false,
        }
    }

    /// Takes what [`Self::turn`] returned to store. The quest then begins with
    /// the choice of a game, or `anew` with a new one if there is room. False
    /// if it cannot be read.
    pub fn open(&mut self, saved: &[u8], anew: bool) -> bool {
        match self.entry.keeps {
            Keeps::One => return anew || self.continue_from(saved),
            Keeps::WholeFile => return self.player.load_saved_games(saved),
            Keeps::Choice => {}
        }
        self.player.state.set_flag(stage::facts::ANEW, anew);
        self.player.load_saved_games(saved)
    }

    /// Continues the first game of what [`Self::turn`] returned to store.
    /// False if it cannot.
    pub fn continue_from(&mut self, saved: &[u8]) -> bool {
        self.player.load_saved_games(saved)
            && self
                .player
                .state
                .continue_game(0, &self.player.save_file[..])
    }

    /// Runs a turn. Returns what to store when the game was saved.
    ///
    /// # Panics
    /// Panics if the quest's content is broken.
    pub fn turn(&mut self, buttons: u16) -> Option<Vec<u8>> {
        // Start and Select open the original's menus, which the kit's quests
        // have nothing in. There they unfold the map.
        const MENUS: u16 = 0xc;
        let unfolds = buttons & MENUS != 0;
        if self.entry.keeps == Keeps::Choice && unfolds && !self.unfolds {
            chart::toggle(&mut self.player.state);
        }
        self.unfolds = unfolds;
        let has_menu = self.entry.keeps != Keeps::Choice;
        let before = (self.entry.keeps == Keeps::WholeFile).then(|| self.player.save_file.clone());
        let buttons = if has_menu { buttons } else { buttons & !MENUS };
        let content = &self.content;
        let assets = match self.taste.gloves {
            Some(gloves) => RuntimeAssets::parse_with_gloves(content, gloves),
            None => RuntimeAssets::parse(content),
        };
        let assets = assets.expect("the quest's own content");
        self.player.world();
        (self.entry.run)(&mut self.player, &assets, &self.taste, buttons);
        if let Some(before) = before {
            let is_saved = before != self.player.save_file;
            return is_saved.then(|| self.player.saved_games());
        }
        if has_menu {
            // The Lamp Keeper leaves the hero to whoever chose its pictures.
            stage::show_chosen_hero(&mut self.player.state);
        }
        let Player {
            state, save_file, ..
        } = &mut self.player;
        if state.flag(stage::facts::ERASED) {
            state.set_flag(stage::facts::ERASED, false);
            return Some(self.player.saved_games());
        }
        if !state.flag(stage::facts::SAVE) || state.scene().module != 9 {
            return None;
        }
        state.set_flag(stage::facts::SAVE, false);
        let number = state.number(stage::facts::SLOT) as usize;
        state.save_game(number, &mut save_file[..]);
        Some(self.player.saved_games())
    }
}
