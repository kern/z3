//! Game engine translated from `src/`: rooms, screens, movement, combat, menus,
//! graphics, sound, saves and the frame loop.
//!
//! It contains no adventure. The active [`quest::Quest`] says which places,
//! songs and followers are special, and hook traits run its characters and
//! scenes. This crate must never depend on a quest crate.
//!
//! Each folder is one subject: [`hero`], [`characters`], [`effects`], [`rooms`],
//! [`overworld`], [`drawing`], [`menus`], [`sound`], [`saves`] and [`content`].
//! [`turn`] runs them all once in every sixtieth of a second. What they share
//! is in [`game_state`], whose small parts are in [`state`].

pub mod characters;
pub mod content;
pub mod drawing;
pub mod effects;
pub mod features;
pub mod fields;
pub mod game;
pub mod game_state;
pub mod hero;
pub mod menus;
pub mod overworld;
pub mod quest;
pub mod rooms;
pub mod saves;
pub mod scenes;
pub mod sound;
pub mod state;
pub mod turn;
pub mod words;
