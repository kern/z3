//! All quests that the program offers.

use z3_engine::assets::RuntimeAssets;
use z3_engine::fields as at;
use z3_engine::game_state::GameState;
use z3_engine::integration::{GameServices, NativeGameServices};
use z3_engine::quest::ActiveQuest;
use z3_engine::scenes::QuestScenes;
use z3_engine::screen::Margins;
use z3_play::player::Player;

use crate::{clockwork, garden, kit, shores, sounds};

/// Runs one turn of a quest with its own scenes.
type RunTurn = fn(&mut Player, &RuntimeAssets<'_>, u16);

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
    run: RunTurn,
}

fn run<S: QuestScenes>(player: &mut Player, assets: &RuntimeAssets<'_>, buttons: u16)
where
    for<'a> NativeGameServices<'a, S>: GameServices,
{
    let mut services = NativeGameServices::<S>::new(assets);
    let messages = assets.messaging(None);
    player.turn(assets, &messages.as_assets(), &mut services, buttons);
}

fn is_won(state: &GameState) -> bool {
    state.flag(kit::facts::WON)
}

pub const SHELF: [Entry; 4] = [
    Entry {
        name: "shores",
        title: "Far Shores",
        about: "Find seven pearls in an endless sea",
        quest: shores::QUEST,
        content: shores::content,
        autopilot: shores::autopilot,
        is_won,
        run: run::<shores::Scenes>,
    },
    Entry {
        name: "garden",
        title: "Slime Garden",
        about: "Fight your way to the slime queen",
        quest: garden::QUEST,
        content: garden::content,
        autopilot: garden::autopilot,
        is_won,
        run: run::<garden::Scenes>,
    },
    Entry {
        name: "clockwork",
        title: "Clockwork Paths",
        about: "Cross the bridges before time is up",
        quest: clockwork::QUEST,
        content: clockwork::content,
        autopilot: clockwork::autopilot,
        is_won,
        run: run::<clockwork::Scenes>,
    },
    Entry {
        name: "lamp",
        title: "The Lamp Keeper",
        about: "Take the ember and light the lamp",
        quest: z3_demo::LAMP_KEEPER,
        content: z3_demo::content,
        autopilot: |state, turn| z3_demo::next_buttons(state, turn as u32),
        is_won: |state| z3_demo::progress(state).dark,
        run: run::<z3_demo::Scenes>,
    },
];

/// A quest being played.
pub struct Session {
    pub entry: Entry,
    pub player: Player,
    content: Vec<u8>,
}

impl Session {
    #[must_use]
    pub fn new(entry: Entry, margins: Margins) -> Self {
        Self {
            entry,
            player: Player::new(entry.quest, sounds::book(), margins),
            content: (entry.content)(),
        }
    }

    /// Continues from what [`Self::saved`] returned. False if it cannot.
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
        // Start and Select open the original's menus, which these quests,
        // apart from the Lamp Keeper, have nothing in.
        const MENUS: u16 = 0xc;
        let has_menu = self.entry.name == "lamp";
        let buttons = if has_menu { buttons } else { buttons & !MENUS };
        let assets = RuntimeAssets::parse(&self.content).expect("the quest's own content");
        self.player.world();
        (self.entry.run)(&mut self.player, &assets, buttons);
        if has_menu {
            // That quest leaves the hero to whoever chose its pictures.
            kit::show_chosen_hero(&mut self.player.state);
        }
        let Player {
            state, save_file, ..
        } = &mut self.player;
        if !state.flag(kit::facts::SAVE) || state.get_u8(at::MAIN_MODULE_INDEX) != 9 {
            return None;
        }
        state.set_flag(kit::facts::SAVE, false);
        state.save_game(0, &mut save_file[..]);
        Some(self.player.saved_games())
    }
}
