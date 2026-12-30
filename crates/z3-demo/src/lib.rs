//! The Lamp Keeper: a second, very small quest on [`z3_engine`].
//!
//! The hero starts in a workshop, is given an ember by its keeper, lights the
//! lamp with it, and the quest ends. The room, the words and their letters, the
//! people, the ember and what the lamp does all belong to this quest. It needs
//! no file of the original game and none of the original console.

pub mod art;
pub mod letters;

use core::any::Any;

use z3_engine::assets::RuntimeAssets;
use z3_engine::content::{ContentPack, Placement, Room};
use z3_engine::dungeon::DungeonEntrance;
use z3_engine::fields::Place;
use z3_engine::fields::{self, Field};
use z3_engine::game::Game;
use z3_engine::game_state::GameState;
use z3_engine::integration::{IntegratedGame, NativeGameServices};
use z3_engine::inventory_receipt::LAST_ENGINE_ITEM;
use z3_engine::quest::Stored;
use z3_engine::quest::{
    ActiveQuest, ItemMessage, MenuTool, Moment, NewItem, Quest, QuestState, menu_cell,
};
use z3_engine::scenes::QuestScenes;
use z3_engine::screen::Margins;
use z3_engine::sprite::{DrawMultipleData, Sprite, SpriteHooks};
use z3_engine::sprite_state::SpriteInitialProperties;
use z3_play::player::Player;
use z3_play::sound::SoundBook;

/// An item the engine does not know.
pub const EMBER: u8 = LAST_ENGINE_ITEM + 1;
/// The starting point's room.
const WORKSHOP: usize = 0x104;
const KEEPER: u8 = 0;
const ONLOOKER: u8 = 1;
/// More than the sixteen characters the original game has room for.
pub const ONLOOKERS: u8 = 20;
const KEEPER_WORDS: &str = "The great lamp is cold.\n\
Take this ember, and light\n\
it with the Y Button!";
/// The quest's only message.
const WORDS: u16 = 0;
/// Main modules of this quest.
pub const TITLE: u8 = 0;
pub const ENDING: u8 = 0x1a;

const MAIN_MODULE: Field = fields::MAIN_MODULE_INDEX;
const SUBMODULE: Field = fields::SUBMODULE_INDEX;
const LOAD_FILE: u8 = 5;
const BRIGHTNESS: Field = fields::BRIGHTNESS;
const CHOSEN_CELL: Field = fields::HUD_CUR_ITEM;
/// The ember sits on a menu page the original game does not have.
const EMBER_CELL: u8 = menu_cell(1, 0);
const NO_NAME: [u16; 16] = [0x24f5; 16];
const EMBER_NAME: [u16; 16] = {
    let mut name = NO_NAME;
    let letters = b"EMBER";
    let mut index = 0;
    while index < letters.len() {
        name[index] = 0x2550 + (letters[index] - b'A') as u16;
        index += 1;
    }
    name
};
const HEALTH_CAPACITY: Field = fields::LINK_HEALTH_CAPACITY;
const HEALTH: Field = fields::LINK_HEALTH_CURRENT;

/// Content with letters and one bare room, for quests to build on.
#[must_use]
pub fn plain_content() -> ContentPack {
    let mut pack = ContentPack::blank();
    letters::write_letters(&mut pack);
    // Shades for the text and the menu, the same in each of their palettes.
    let shades: [u16; 4] = [0, 0x0421, 0x3def, 0x7fff];
    let shades = shades.map(u16::to_le_bytes).concat();
    pack.replace(HUD_COLORS, shades.repeat(16));
    pack.set_entrance(0, &ARRIVAL);
    pack.set_room(WORKSHOP, &Room::default());
    pack
}

/// Builds this quest's asset file.
#[must_use]
pub fn content() -> Vec<u8> {
    let mut pack = plain_content();
    let keeper = Placement {
        x: 0x1a,
        y: 0x18,
        kind: KEEPER,
    };
    let onlookers = (0..ONLOOKERS).map(|number| Placement {
        x: 0x13 + number % 10,
        y: 0x14 + number / 10,
        kind: ONLOOKER,
    });
    let characters: Vec<_> = [keeper].into_iter().chain(onlookers).collect();
    pack.set_characters(WORKSHOP, &characters);
    pack.set_message(usize::from(WORDS), KEEPER_WORDS);
    pack.add("credits", b"The Lamp Keeper".to_vec());
    pack.build()
}

const HUD_COLORS: usize = 92;
/// The quest begins at entrance 0. The hero stands in the lower right quarter of the workshop.
const ARRIVAL: DungeonEntrance = DungeonEntrance {
    entrance: 0,
    room: WORKSHOP as u16,
    scroll_y: 0x2110,
    scroll_x: 0x900,
    player_y: 0x2178,
    player_x: 0x978,
    camera_y: 0x17f,
    camera_x: 0x17f,
    door_settings: 0,
    relative_coords: [0x21, 0x20, 0x21, 0x21, 9, 9, 9, 10],
    blockset: 0,
    floor: 0,
    palace: 0xff,
    doorway_orientation: 0,
    starting_bg: 0,
    quadrant1: 0,
    quadrant2: 2,
    music: 0,
};

/// The quest's rules.
pub const LAMP_KEEPER: ActiveQuest = ActiveQuest::new(&LampKeeper);

/// A player set up for this quest.
#[must_use]
pub fn new_player() -> Player {
    Player::new(LAMP_KEEPER, SoundBook::default(), Margins::default())
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Chapter {
    #[default]
    Searching,
    EmberGiven,
    Finished,
}

/// Progress, stored in the save like the engine's own state.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Progress {
    pub chapter: Chapter,
    /// Whether the ending has gone completely dark.
    pub dark: bool,
}

impl Stored for Progress {
    fn name(&self) -> &'static str {
        "lamp keeper"
    }
    fn places(&self) -> &'static [Place] {
        const { &[Place::new(fields::QUEST_PROGRESS, 2)] }
    }
    fn byte(&self, _place: usize, offset: usize) -> u8 {
        [self.chapter as u8, u8::from(self.dark)][offset]
    }
    fn set_byte(&mut self, _place: usize, offset: usize, value: u8) {
        if offset == 0 {
            self.chapter = match value {
                0 => Chapter::Searching,
                1 => Chapter::EmberGiven,
                _ => Chapter::Finished,
            };
        } else {
            self.dark = value != 0;
        }
    }
}

/// Reads the quest's progress. Panics if another quest is running.
#[must_use]
pub fn progress(memory: &GameState) -> Progress {
    let state: &dyn Any = memory.quest_state();
    *state.downcast_ref().expect("the lamp keeper is active")
}

fn progress_mut(memory: &mut GameState) -> &mut Progress {
    let state: &mut dyn Any = memory.quest_state_mut();
    state.downcast_mut().expect("the lamp keeper is active")
}

#[derive(Debug)]
pub struct LampKeeper;

impl Quest for LampKeeper {
    fn name(&self) -> &'static str {
        "The Lamp Keeper"
    }
    fn new_state(&self) -> Box<dyn QuestState> {
        Box::new(Progress::default())
    }
    fn room_is_lit(&self, _memory: &GameState, _room: u16) -> bool {
        true
    }
    fn sprite_stats(&self, _kind: u8) -> SpriteInitialProperties {
        SpriteInitialProperties {
            flags2: 2,
            flags3: 0x0b,
            cel_flags: 0x0b,
            ..SpriteInitialProperties::default()
        }
    }
    fn new_item(&self, item: u8) -> Option<NewItem> {
        (item == EMBER).then_some(NewItem {
            picture: 0x28,
            wide: true,
            palette: 1,
        })
    }
    fn song_for(&self, moment: Moment) -> u8 {
        match moment {
            Moment::InFirstWorld => 2,
            Moment::InOtherWorld => 9,
            Moment::ChangingWorlds => 8,
            Moment::PrizeWon => 0x13,
            Moment::GameOver => 11,
        }
    }
    fn character_groups(&self) -> u8 {
        2
    }
    fn menu_pages(&self) -> u8 {
        2
    }
    /// The ember is this quest's only tool; the engine's stay out of the menu.
    fn menu_tool(&self, memory: &GameState, cell: u8) -> Option<MenuTool> {
        Some(MenuTool {
            owned: cell == EMBER_CELL && progress(memory).chapter != Chapter::Searching,
            icon: [0x24b0, 0x24b1, 0x24c0, 0x24c1],
        })
    }
    fn item_name(&self, cell: u8, _level: u8) -> &'static [u16] {
        if cell == EMBER_CELL {
            &EMBER_NAME
        } else {
            &NO_NAME
        }
    }
    fn on_new_item(&self, memory: &mut GameState, _item: u8) {
        progress_mut(memory).chapter = Chapter::EmberGiven;
        memory.set_u8(CHOSEN_CELL, EMBER_CELL);
    }
    fn receipt_message(&self, _memory: &GameState, item: u8, _source: u8) -> Option<ItemMessage> {
        (item == EMBER).then_some(ItemMessage {
            text: WORDS,
            sound: None,
        })
    }
}

#[derive(Debug, Default)]
pub struct Scenes;

pub type Host<'a> = NativeGameServices<'a, Scenes>;

impl QuestScenes for Scenes {
    type Action = core::convert::Infallible;

    fn run_module(runner: &mut IntegratedGame<'_, '_, Host<'_>>, game: &mut Game<'_>, module: u8) {
        match module {
            TITLE => {
                runner.prepare_session(game);
                begin(game);
            }
            ENDING => fade_out(game),
            _ => panic!("the lamp keeper has no main module {module:#x}"),
        }
    }

    /// Using the ember lights the lamp and ends the quest.
    fn use_tool(_host: &mut Host<'_>, game: &mut Game<'_>, tool: u8) -> bool {
        const NEW_BUTTONS: Field = fields::BUTTONS_PRESSED;
        const Y: u8 = 0x40;
        let ready = progress(game.memory()).chapter == Chapter::EmberGiven;
        if tool == EMBER_CELL && ready && game.get_u8(NEW_BUTTONS) & Y != 0 {
            game.set_u8(MAIN_MODULE, ENDING);
            game.set_u8(SUBMODULE, 0);
        }
        true
    }

    fn run_sprite(host: &mut Host<'_>, game: &mut Game<'_>, slot: usize, kind: u8) {
        const BODY: [DrawMultipleData; 2] = [
            DrawMultipleData {
                x: 0,
                y: -8,
                char_flags: 0x0100,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 0,
                char_flags: 0x0120,
                ext: 2,
            },
        ];
        let mut character = Sprite::new(game.bytes_mut(), host);
        character.sprite_draw_multiple(slot, &BODY, None);
        let inactive = character.sprite_return_if_inactive(slot);
        show(game.bytes_mut(), slot, kind);
        if inactive || kind != KEEPER {
            return;
        }
        let mut character = Sprite::new(game.bytes_mut(), host);
        let (_, distance) = character.sprite_direction_to_face_link(slot);
        let is_near = |delta: u8| delta.cast_signed().unsigned_abs() < 40;
        let near = is_near(distance.a) && is_near(distance.b);
        if near && progress(game.memory()).chapter == Chapter::Searching {
            SpriteHooks::link_receive_item(host, game, EMBER, 0);
        }
    }
}

/// Shows a character, and the keeper's workshop with them.
fn show(state: &mut GameState, slot: usize, kind: u8) {
    let place = |low: Field, high: Field| {
        let bytes = [low, high].map(|table| state.get_u8(table + slot));
        i64::from(u16::from_le_bytes(bytes))
    };
    let x = place(fields::SPRITE_X_LO, fields::SPRITE_X_HI);
    let y = place(fields::SPRITE_Y_LO, fields::SPRITE_Y_HI);
    if kind == KEEPER {
        art::show_workshop(state, progress(state).chapter == Chapter::Finished);
    }
    art::show_person(state, x, y, kind == KEEPER);
}

/// Starts a new game at once: this quest has no title screen or save slots.
fn begin(game: &mut Game<'_>) {
    game.bytes_mut().clear_save_block();
    game.set_u8(HEALTH_CAPACITY, 24);
    game.set_u8(HEALTH, 24);
    game.set_u8(MAIN_MODULE, LOAD_FILE);
    game.set_u8(SUBMODULE, 0);
}

fn fade_out(game: &mut Game<'_>) {
    let brightness = (game.get_u8(BRIGHTNESS) & 0x0f).saturating_sub(1);
    game.set_u8(BRIGHTNESS, brightness);
    let progress = progress_mut(game.bytes_mut());
    progress.chapter = Chapter::Finished;
    progress.dark = brightness == 0;
}

/// Runs one frame with the given buttons held.
pub fn run_frame(
    player: &mut Player,
    services: &mut Host<'_>,
    assets: &RuntimeAssets<'_>,
    buttons: u16,
) {
    let messages = assets.messaging(None);
    player.turn(assets, &messages.as_assets(), services, buttons);
}

/// Buttons a player would press now: walk to the keeper, read on, light up.
#[must_use]
pub fn next_buttons(memory: &GameState, frame: u32) -> u16 {
    const RIGHT: u16 = 0x80;
    const A: u16 = 0x100;
    const Y: u16 = 0x2;
    const MESSAGE: u8 = 14;
    match progress(memory).chapter {
        Chapter::Searching => RIGHT,
        _ if memory.get_u8(MAIN_MODULE) == MESSAGE && frame & 8 != 0 => A,
        Chapter::EmberGiven if frame & 8 != 0 => Y,
        _ => 0,
    }
}
