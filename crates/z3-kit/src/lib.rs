//! Parts that quests are put together from.
//!
//! The engine knows the rules of play. This crate adds what most adventures on
//! a [land](z3_engine::overworld::land) want besides: pictures, ground whose tiles join,
//! a hero and a panel to show, enemies' habits and an autopilot. A quest
//! then says only what is its own: maps, who lives there, words and numbers.
//!
//! - [`games`]: the first screen, with three games to go on with.
//! - [`stage`]: beginning a game, credits at its end, showing the hero, the panel and characters.
//! - [`sheet`]: every picture by name, from a sprite sheet, the original's
//!   asset file or [`art`]. [`files`] finds and reads those.
//! - [`terrain`], [`masonry`] and [`grid`]: tiles that join, and lands of them.
//! - [`dungeon`]: rooms, keys, doors, chests and traps from a simple plan.
//! - [`architect`], [`proof`] and [`dice`]: draws such plans from a few words
//!   about them, and proves that each can be won.
//! - [`chart`]: the map of a dungeon.
//! - [`gear`], [`shop`] and [`folk`]: weapons and potions, goods for coins, and
//!   people to talk to, signs, and questions with two answers.
//! - [`habits`] and [`things`]: how enemies move, and what flies or lies about.
//! - [`natives`]: what the creatures, bosses, guards, traps, companions and
//!   traders of the original adventure do, and its minigames. It runs its own characters with them.
//! - [`partner`]: someone who goes with the hero and fetches things.
//! - [`cast`], [`bestiary`] and [`rulers`]: a list of everyone on a quest's
//!   lands, creatures and rulers that are ready to put into it, and the
//!   moves that rulers of dungeons are put together from.
//! - [`meadow`] and [`island`]: ground outdoors, and isles from a map of letters.
//! - [`wilds`], [`places`], [`caves`] and [`worlds`]: lands without an end, the
//!   villages and ruins on them, what is below, and a world for each game.
//! - [`crafts`]: what the hero gathers, makes and builds on such a land.
//! - [`days`] and [`atlas`]: day, night and beds, and a map that fills in.
//! - [`adventure`] and [`tale`]: what a quest consists of, from the first turn
//!   to the last, and its answers to the engine.
//! - [`goals`] and [`sketch`]: what the hero has to do, gates and bridges that
//!   open for it, and maps of letters.
//! - [`session`]: a quest being played, its turns and its saved games.
//! - [`pilot`], [`seeker`] and [`guide`]: find ways and press the buttons, up to
//!   playing a whole adventure.
//! - [`sounds`] and [`blank`]: songs and sounds, letters and an empty room.

pub mod adventure;
pub mod architect;
pub mod art;
pub mod atlas;
pub mod bestiary;
pub mod blank;
pub mod blocks;
pub mod cast;
pub mod caves;
pub mod chart;
pub mod crafts;
pub mod darkness;
pub mod days;
pub mod dice;
mod drawings;
pub mod dungeon;
pub mod files;
pub mod folk;
pub mod games;
pub mod gear;
pub mod goals;
pub mod grid;
pub mod guide;
pub mod habits;
pub mod island;
mod letters;
pub mod looks;
pub mod masonry;
pub mod meadow;
pub mod natives;
pub mod original;
pub mod panel;
pub mod partner;
pub mod pilot;
pub mod places;
mod poses;
pub mod proof;
pub mod rides;
pub mod rulers;
pub mod seeker;
pub mod session;
pub mod sheet;
pub mod shop;
pub mod sketch;
pub mod soils;
pub mod sounds;
pub mod stage;
pub mod tale;
pub mod terrain;
pub mod things;
pub mod wilds;
pub mod worlds;
