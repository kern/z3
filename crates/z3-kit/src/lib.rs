//! Parts that quests are put together from.
//!
//! The engine knows the rules of play. This crate adds what most adventures on
//! a [land](z3_engine::land) want besides: pictures, ground whose tiles join,
//! a hero and a panel to show, enemies' habits and an autopilot. A quest
//! then says only what is its own: maps, who lives there, words and numbers.
//!
//! - [`stage`]: beginning a game, showing the hero, the panel and characters.
//! - [`sheet`]: every picture by name, from a sprite sheet, the original's
//!   asset file or [`art`]. [`files`] finds and reads those.
//! - [`terrain`], [`masonry`] and [`grid`]: tiles that join, and lands of them.
//! - [`dungeon`]: rooms, keys, doors, chests and traps from a simple plan.
//! - [`gear`], [`shop`] and [`folk`]: weapons and potions, goods for coins, and
//!   people and signs to talk to.
//! - [`habits`] and [`things`]: how enemies move, and what flies or lies about.
//! - [`pilot`]: finds ways and presses the buttons.
//! - [`sounds`] and [`blank`]: songs and sounds, letters and an empty room.

pub mod art;
pub mod blank;
pub mod dungeon;
pub mod files;
pub mod folk;
pub mod gear;
pub mod grid;
pub mod habits;
mod letters;
pub mod looks;
pub mod masonry;
pub mod original;
pub mod panel;
pub mod pilot;
mod poses;
pub mod sheet;
pub mod shop;
pub mod sounds;
pub mod stage;
pub mod terrain;
pub mod things;
