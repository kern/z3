//! The original adventure, running on [`z3_engine`]: its characters, bosses,
//! scenes, items, location rules and story state.

pub use z3_engine::{
    characters, characters::garnish_state, characters::overlord_state, characters::sprite,
    characters::sprite_state, content::assets, drawing::cel, drawing::load_gfx, drawing::poly,
    drawing::screen, effects::ancilla, effects::ancilla_state, game, game_state,
    hero::inventory_receipt, hero::player, hero::player_cel, hero::swim_state, hero::tile_detect,
    menus::hud, menus::messaging, overworld, overworld::world_state, quest, rooms::dungeon,
    rooms::tile_map, sound, state::history, state::position, state::velocity, turn::frame_support,
};

pub mod ancilla_scenes;
pub mod attract;
pub mod boss_state;
mod character_rules;
mod digging_game;
pub mod dungeon_scenes;
pub mod ending;
pub mod fields;
pub mod garnish_scenes;
pub mod integration;
pub mod misc;
mod native_gameplay_services;
mod native_services;
pub mod original_quest;
#[cfg(test)]
mod original_rules_tests;
pub mod overlord;
#[cfg(test)]
mod overlord_tests;
pub mod overworld_scenes;
pub mod palette_scenes;
pub mod pond_scenes;
#[cfg(test)]
mod receipt_oracle_tests;
pub mod scene_data;
pub mod scenes;
pub mod select_file;
pub mod soundtrack;
pub mod sprite_main_bank0;
pub mod sprite_main_bank1;
pub mod sprite_main_bank2a;
pub mod sprite_main_bank2b;
pub mod story_state;
pub mod tagalong;
pub mod world_data;

use game_state::GameState;
use quest::ActiveQuest;
#[cfg(test)]
use z3_verify::mapping::OriginalImage;

/// The original adventure's rules.
pub const ORIGINAL: ActiveQuest = ActiveQuest::new(&original_quest::OriginalQuest);

/// Cleared memory for the original adventure.
#[must_use]
pub fn new_memory() -> GameState {
    filled_memory(0)
}

/// Memory whose complete legacy image has every byte set to `value`.
#[must_use]
pub fn filled_memory(value: u8) -> GameState {
    GameState::filled_for(ORIGINAL, value)
}

#[cfg(test)]
fn memory_from_image(image: &[u8; z3_verify::mapping::WRAM_SIZE]) -> GameState {
    GameState::from_image_for(ORIGINAL, image)
}

/// A runtime set up for the original adventure.
#[cfg(test)]
fn new_runtime() -> z3_verify::console::runtime::NativeRuntime {
    z3_verify::console::runtime::NativeRuntime::for_quest(ORIGINAL)
}
