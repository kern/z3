//! The least content that the engine runs with: letters and a bare room.

use z3_engine::content::{ContentPack, Room};
use z3_engine::rooms::dungeon::DungeonEntrance;

use crate::letters;

/// The number of the bare room.
pub const BARE_ROOM: usize = 0x104;

/// Content with letters and one bare room, for quests to build on.
#[must_use]
pub fn plain_content() -> ContentPack {
    let mut pack = ContentPack::blank();
    letters::write_letters(&mut pack);
    // Shades for the text and the menu, the same in each of their palettes.
    /// Nothing, black, gray and white, and how many groups of four there are.
    const SHADES: [u16; 4] = [0, 0x0421, 0x3def, 0x7fff];
    const GROUPS: usize = 16;
    let shades = SHADES.map(u16::to_le_bytes).concat();
    pack.replace(HUD_COLORS, shades.repeat(GROUPS));
    pack.set_entrance(0, &ARRIVAL);
    pack.set_room(BARE_ROOM, &Room::default());
    pack
}

const HUD_COLORS: usize = 92;
/// Entrance 0. The hero stands in the lower right quarter of the room.
const ARRIVAL: DungeonEntrance = DungeonEntrance {
    entrance: 0,
    room: BARE_ROOM as u16,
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
