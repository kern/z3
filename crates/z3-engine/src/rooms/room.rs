//! The room that the hero is in.

use crate::fields::store::{Row, stored};
use crate::words::ROOM_TILES;

/// What a room is like, and what has changed in it. The ends are where the next entry of a list goes.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Room {
    /// The room that the hero is in.
    pub number: u16,
    pub previous: u16,
    /// The room in view, until the hero is through a door.
    pub shown: u16,
    /// Twice the number of the dungeon; 255 is none.
    pub dungeon: u16,
    /// 0 is the ground floor; cellars count down from 255.
    pub floor: u8,
    pub layout: u16,
    pub layout_quadrant: u8,
    /// The quarter that the hero is in: 0 or 1.
    pub quadrant_x: u8,
    /// 0 or 2.
    pub quadrant_y: u8,
    /// 2 if nothing divides the room in the middle, else 0.
    pub is_wide: u8,
    pub is_tall: u8,
    pub quadrants_visited: u16,
    /// What the hero did here: one bit for each chest, lock and so on.
    pub progress: u16,
    pub back_layer: u8,
    /// Which layers stop the hero.
    pub collision: u8,
    pub second_collision: u8,
    pub front_follows_floor: u8,
    /// The two special rules of the room.
    pub tags: [u8; 2],
    pub needs_lamp: u8,
    pub lit_torches: u8,
    pub torches_end: u16,
    pub torches_start: u16,
    pub floor_moves: u16,
    pub floor_fraction: [u8; 2],
    /// How far a moving floor has come.
    pub floor_x: u16,
    pub floor_y: u16,
    pub floor_speed_x: u16,
    pub floor_speed_y: u16,
    /// Twice how many things can change.
    pub objects_end: u16,
    /// The size of what is being built.
    pub object_width: u16,
    pub object_height: u16,
    pub first_floor_tiles: u16,
    pub second_floor_tiles: u16,
    pub overlay: u8,
    pub quadrant_to_draw: u8,
    pub chests_end: u16,
    pub big_locks_end: u16,
    pub star_switches_end: u16,
    pub trapdoors_down: u16,
    /// One bit for each door.
    pub open_doors: u16,
    /// With those on the other side.
    pub open_doors_around: u16,
    /// Twice the number of the door that moves.
    pub door: u16,
    pub door_position: u16,
    pub door_step: u16,
    pub door_counter: u16,
    pub invisible_door: u16,
    pub stairs: u8,
    pub stairs_timer: u8,
    pub inner_stairs: u16,
    pub stairs_plane: u8,
    pub stairs_position: u16,
    pub inner_stairs_up_north: u16,
    pub inner_stairs_down_south: u16,
    pub wet_stairs_up_north: u16,
    pub wet_stairs_up_south: u16,
    pub active_ladders: u16,
    pub ladders: u16,
    pub wet_stairs: u16,
    /// Twice how many changed tiles are kept.
    pub remembered_tiles_end: u16,
    pub told_of_big_key: u16,
    /// Which of the two colors of barriers is up.
    pub barriers: u16,
    pub is_dark: u8,
    pub was_dark: u8,
    pub water_puzzle: u8,
    pub block_on_switch: u8,
    pub blown_wall_x: u8,
    pub blown_wall_y: u8,
    pub blown_wall_step: u16,
    pub blown_wall_width: u16,
    pub chest_places: [u16; Room::CHESTS],
    pub floor_toggles_end: u16,
    pub palace_toggles_end: u16,
    pub floor_toggles: [u16; Room::SWITCHES],
    pub palace_toggles: [u16; Room::SWITCHES],
    pub hole_plane: u8,
    pub stairs_planes: [u8; Room::STAIRS],
    /// The rooms below and at the end of each staircase.
    pub destinations: [u8; Room::STAIRS + 1],
    /// How far the description of the room has been read.
    pub read_at: u16,
    /// Where the room begins in the building.
    pub corner_x: u16,
    pub corner_y: u16,
    /// Whether the hero leaves at once after coming in, across or down.
    pub turns_around: u8,
    pub floor_is_swapped: u8,
    pub last_floor_tile: u16,
    pub has_rails: u8,
    pub transition_step: u8,
    pub item_number: u8,
    pub trap_is_sprung: u8,
    /// Which part of a place counts for finding its tile.
    pub tile_mask: u16,
    pub wall_size: u8,
    /// Where the tiles that replace a moving wall go.
    pub wall_target: u16,
    pub wall_mark: u16,
    pub door_switch_is_down: u16,
    /// Always 0.
    pub never_set: u16,
    pub first_tag_again: u8,
    pub water_gate_step: u8,
    pub water_gate: u16,
    pub water_basin: u16,
    /// Makes a quadrant wide or tall, whatever the layout says.
    pub is_wide_anyway: u8,
    pub is_tall_anyway: u8,
    pub previous_back_layer: u8,
    pub number_times_3: u16,
    /// What a block on a switch does to the trapdoors.
    pub trapdoors_after_push: u16,
    pub skips_tags: u8,
    pub stairs_row: u8,
    pub arrives_in_front: u8,
    pub opening_door: u16,
    pub load_mark: u16,
    pub has_boss_music: u8,
    /// How many chests or shots of a game of chance are left.
    pub chances: u8,
    pub maiden_timer: u8,
    pub star_switches: [u16; Room::SWITCHES],
    /// How many torches are lit in the last fight.
    pub final_torches: u8,
    /// The tiles that come out from behind a moving wall.
    pub behind_wall: Row<u16, { Room::BEHIND_WALL }>,
    /// How each picture of a tile behaves.
    pub tile_kinds: Row<u8, { Room::KINDS }>,
}

impl Room {
    /// The most that a room has of these.
    pub const CHESTS: usize = 6;
    const SWITCHES: usize = 8;
    const STAIRS: usize = 4;
    /// Tiles of one column of a room.
    const BEHIND_WALL: usize = ROOM_TILES as usize;
    /// Pictures of tiles that there are.
    const KINDS: usize = 512;
}

stored! { Room, "room";
    DUNGEON_ROOM_INDEX: number, u16;
    DUNGEON_ROOM_INDEX_PREV: previous, u16;
    DUNGEON_ROOM_INDEX2: shown, u16;
    CUR_PALACE_INDEX_X2: dungeon, u16;
    DUNG_CUR_FLOOR: floor, u8;
    DUNG_LAYOUT_AND_STARTING_QUADRANT: layout, u16;
    COMPOSITE_OF_LAYOUT_AND_QUADRANT: layout_quadrant, u8;
    LINK_QUADRANT_X: quadrant_x, u8;
    LINK_QUADRANT_Y: quadrant_y, u8;
    QUADRANT_FULLSIZE_X: is_wide, u8;
    QUADRANT_FULLSIZE_Y: is_tall, u8;
    DUNG_QUADRANTS_VISITED: quadrants_visited, u16;
    DUNG_SAVEGAME_STATE_BITS: progress, u16;
    DUNG_HDR_BG2_PROPERTIES: back_layer, u8;
    DUNG_HDR_COLLISION: collision, u8;
    DUNG_HDR_COLLISION_2: second_collision, u8;
    DUNG_HDR_COLLISION_2_MIRROR: front_follows_floor, u8;
    DUNG_HDR_TAG: tags, [u8; 2];
    HDR_DUNGEON_DARK_WITH_LANTERN: needs_lamp, u8;
    DUNG_NUM_LIT_TORCHES: lit_torches, u8;
    DUNG_INDEX_OF_TORCHES: torches_end, u16;
    DUNG_INDEX_OF_TORCHES_START: torches_start, u16;
    DUNG_FLOOR_MOVE_FLAGS: floor_moves, u16;
    DUNG_SOME_SUBPIXEL: floor_fraction, [u8; 2];
    DUNG_FLOOR_X_OFFS: floor_x, u16;
    DUNG_FLOOR_Y_OFFS: floor_y, u16;
    DUNG_FLOOR_X_VEL: floor_speed_x, u16;
    DUNG_FLOOR_Y_VEL: floor_speed_y, u16;
    DUNG_MISC_OBJS_INDEX: objects_end, u16;
    DUNG_DRAW_WIDTH_INDICATOR: object_width, u16;
    DUNG_DRAW_HEIGHT_INDICATOR: object_height, u16;
    DUNG_FLOOR_1_FILLER_TILES: first_floor_tiles, u16;
    DUNG_FLOOR_2_FILLER_TILES: second_floor_tiles, u16;
    DUNG_OVERLAY_TO_LOAD: overlay, u8;
    DUNG_CUR_QUADRANT_UPLOAD: quadrant_to_draw, u8;
    DUNG_NUM_CHESTS_X2: chests_end, u16;
    DUNG_NUM_BIGKEY_LOCKS_X2: big_locks_end, u16;
    DUNG_NUM_STAR_SHAPED_SWITCHES: star_switches_end, u16;
    DUNG_FLAG_TRAPDOORS_DOWN: trapdoors_down, u16;
    DUNG_DOOR_OPENED: open_doors, u16;
    DUNG_DOOR_OPENED_INCL_ADJACENT: open_doors_around, u16;
    DUNG_CUR_DOOR_IDX: door, u16;
    DUNG_CUR_DOOR_POS: door_position, u16;
    DOOR_ANIMATION_STEP_INDICATOR: door_step, u16;
    DOOR_OPEN_CLOSED_COUNTER: door_counter, u16;
    INVISIBLE_DOOR_DIR_AND_INDEX_X2: invisible_door, u16;
    WHICH_STAIRCASE_INDEX: stairs, u8;
    STAIRCASE_VAR1: stairs_timer, u8;
    KIND_OF_IN_ROOM_STAIRCASE: inner_stairs, u16;
    CUR_STAIRCASE_PLANE: stairs_plane, u8;
    STAIR_TILE_POSITION: stairs_position, u16;
    DUNG_NUM_INROOM_UPNORTH_STAIRS: inner_stairs_up_north, u16;
    DUNG_NUM_INROOM_SOUTHDOWN_STAIRS: inner_stairs_down_south, u16;
    DUNG_NUM_INROOM_UPNORTH_STAIRS_WATER: wet_stairs_up_north, u16;
    DUNG_NUM_INROOM_UPSOUTH_STAIRS_WATER: wet_stairs_up_south, u16;
    DUNG_NUM_ACTIVATED_WATER_LADDERS: active_ladders, u16;
    DUNG_NUM_WATER_LADDERS: ladders, u16;
    DUNG_NUM_STAIRS_WET: wet_stairs, u16;
    NUM_MEMORIZED_TILES: remembered_tiles_end, u16;
    BIG_KEY_DOOR_MESSAGE_TRIGGERED: told_of_big_key, u16;
    ORANGE_BLUE_BARRIER_STATE: barriers, u16;
    DUNG_WANT_LIGHTS_OUT: is_dark, u8;
    DUNG_WANT_LIGHTS_OUT_COPY: was_dark, u8;
    DUNG_FLAG_STATECHANGE_WATERPUZZLE: water_puzzle, u8;
    DUNG_FLAG_SOMARIA_BLOCK_SWITCH: block_on_switch, u8;
    DUNG_BLASTWALL_FLAG_X: blown_wall_x, u8;
    DUNG_BLASTWALL_FLAG_Y: blown_wall_y, u8;
    DUNG_UNK_BLAST_WALLS_2: blown_wall_step, u16;
    DUNG_UNK_BLAST_WALLS_3: blown_wall_width, u16;
    DUNG_CHEST_LOCATIONS: chest_places, [u16; Room::CHESTS];
    DUNG_NUM_TOGGLE_FLOOR: floor_toggles_end, u16;
    DUNG_NUM_TOGGLE_PALACE: palace_toggles_end, u16;
    DUNG_TOGGLE_FLOOR_POS: floor_toggles, [u16; Room::SWITCHES];
    DUNG_TOGGLE_PALACE_POS: palace_toggles, [u16; Room::SWITCHES];
    DUNG_HDR_HOLE_TELEPORTER_PLANE: hole_plane, u8;
    DUNG_HDR_STAIRCASE_PLANE: stairs_planes, [u8; Room::STAIRS];
    DUNG_HDR_TRAVEL_DESTINATIONS: destinations, [u8; Room::STAIRS + 1];
    DUNG_LOAD_PTR_OFFS: read_at, u16;
    DUNG_LOADE_BGOFFS_H_COPY: corner_x, u16;
    DUNG_LOADE_BGOFFS_V_COPY: corner_y, u16;
    ROOM_TRANSITIONING_FLAGS: turns_around, u8;
    FLOOR_PATTERN_SWAPPED: floor_is_swapped, u8;
    LAST_FLOOR_TILE: last_floor_tile, u16;
    DUNG_UNK6: has_rails, u8;
    TRANSITION_COUNTER: transition_step, u8;
    ROOM_ITEM_NUMBER: item_number, u8;
    TRAP_TRIGGERED: trap_is_sprung, u8;
    TILEMAP_LOCATION_CALC_MASK: tile_mask, u16;
    MOVING_WALL_VAR2: wall_size, u8;
    MOVING_WALL_VAR1: wall_target, u16;
    MOVING_WALL_MARK: wall_mark, u16;
    DUNG_DOOR_SWITCH_TRIGGERED: door_switch_is_down, u16;
    DUNG_UNK5: never_set, u16;
    DUNG_HDR_COLLISION_2_MIRROR_PADDING: first_tag_again, u8;
    WATERGATE_VAR1: water_gate_step, u8;
    WATERGATE_POS: water_gate, u16;
    REPLACED_TILE_TARGET: water_basin, u16;
    DUNG_UNK2: is_wide_anyway, u8;
    DUNG_UNK2 + 1: is_tall_anyway, u8;
    DUNG_BG2_PROPERTIES_BACKUP: previous_back_layer, u8;
    DUNG_INDEX_X3: number_times_3, u16;
    RELATED_TO_TRAPDOORS_SOMEHOW: trapdoors_after_push, u16;
    FLAG_SKIP_CALL_TAG_ROUTINES: skips_tags, u8;
    WHICH_STAIRCASE_INDEX_PADDING: stairs_row, u8;
    STAIR_ARRIVAL_PLANE: arrives_in_front, u8;
    DUNG_WHICH_KEY_X2: opening_door, u16;
    ROOM_LOAD_MARK: load_mark, u16;
    FLAG_WHICH_MUSIC_TYPE: has_boss_music, u8;
    MINIGAME_CREDITS: chances, u8;
    CRYSTAL_DECODE_TIMER: maiden_timer, u8;
    STAR_SHAPED_SWITCHES_TILE: star_switches, [u16; Room::SWITCHES];
    LIT_TORCH_COUNT: final_torches, u8;
    MOVING_WALL_ARR1: behind_wall, [u16; Room::BEHIND_WALL];
    ATTRIBUTES_FOR_TILE: tile_kinds, [u8; Room::KINDS];
}
