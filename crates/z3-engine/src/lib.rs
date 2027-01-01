//! Game engine translated from `src/`: rooms, screens, movement, combat, menus,
//! graphics, sound, saves and the frame loop.
//!
//! It contains no adventure. The active [`quest::Quest`] says which places,
//! songs and followers are special, and hook traits run its characters and
//! scenes. This crate must never depend on a quest crate.

pub mod ancilla;
pub mod ancilla_state;
pub mod area;
pub mod artwork;
pub mod asset_file;
pub mod assets;
pub mod bodies;
pub mod buttons;
pub mod camera;
pub mod canvas;
pub mod cast;
pub mod cel;
pub mod cels;
pub mod characters;
pub mod colors;
pub mod companion;
pub mod content;
pub mod cues;
pub mod delays;
pub mod dialogue;
pub mod display;
pub mod doors;
pub mod drawing;
pub mod dungeon;
pub mod edits;
pub mod facts;
pub mod features;
pub mod fields;
pub mod frame_support;
pub mod game;
pub mod game_state;
pub mod garnish_state;
pub mod ground;
pub mod groups;
pub mod hero;
pub mod hero_file;
pub mod history;
pub mod hud;
pub mod integration;
pub mod inventory_receipt;
pub mod land;
pub mod lists;
pub mod load_gfx;
pub mod look;
pub mod maps;
pub mod menu;
pub mod messaging;
pub mod misc;
pub mod motion;
pub mod movables;
pub mod native_gameplay_services;
pub mod native_messaging_services;
pub mod native_services;
pub mod numbers;
pub mod outdoors;
pub mod overlord_state;
pub mod overworld;
pub mod pack;
pub mod picture_store;
pub mod player;
pub mod player_cel;
pub mod poly;
pub mod position;
pub mod publish;
pub mod quest;
#[cfg(any(test, feature = "test-support"))]
mod raw_access;
pub mod reach;
pub mod residents;
pub mod returns;
pub mod room;
pub mod saves;
pub mod scene;
pub mod scenes;
pub mod screen;
pub mod sequence;
pub mod settings;
pub mod shared;
mod snapshot;
pub mod solid;
pub mod sound;
pub mod sounds;
pub mod spark;
pub mod sprite;
pub mod sprite_effects;
pub mod sprite_state;
pub mod stairs;
pub mod status;
pub mod strip;
pub mod swim_state;
pub mod tile_detect;
pub mod tile_map;
pub mod tilesets;
pub mod transfers;
pub mod turn;
pub mod velocity;
#[cfg(any(test, feature = "layout"))]
mod whole_state;
pub mod window;
pub mod work;
pub mod world_state;
pub mod worlds;

// Many engine tests replay original rooms and screens, so test builds compile
// the original rules in. The library itself never sees them.

// Many unit tests compare with frozen translations of C, which know addresses.
// The mapping depends on this crate, so its source is compiled into the tests.
#[cfg(test)]
extern crate self as z3_engine;
#[cfg(test)]
#[path = "../../z3-mapping/src/lib.rs"]
#[allow(dead_code, unused_imports)]
mod z3_mapping;
