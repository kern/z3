//! All quests that the program offers.

use std::sync::Arc;

use z3_kit::session::{Entry, Keeps, run};
use z3_kit::sheet::{self, Artwork};

use crate::{clockwork, crown, endless, garden, lamp, shores};

pub const SHELF: [Entry; 6] = [
    Entry::of::<crown::HollowCrown>(
        "crown",
        "The Hollow Crown",
        "Three dungeons, four weapons, one king",
    ),
    Entry::of::<endless::EndlessWilds>(
        "wilds",
        "The Endless Wilds",
        "A new world each time, without an end",
    ),
    Entry::of::<shores::FarShores>(
        "shores",
        "Far Shores",
        "Find seven pearls in an endless sea",
    ),
    Entry::of::<garden::SlimeGarden>(
        "garden",
        "Slime Garden",
        "Fight your way to the slime queen",
    ),
    Entry::of::<clockwork::ClockworkPaths>(
        "clockwork",
        "Clockwork Paths",
        "Cross the bridges before time is up",
    ),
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
