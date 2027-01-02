//! Dungeon room construction, transitions, doors, tags, and runtime effects.
//!
//! This module preserves the original tilemaps and wrapping
//! arithmetic from `c/src/dungeon.c`. Cross-translation-unit calls and ROM assets
//! are exposed through [`DungeonHooks`].

mod attributes;
mod blocks;
mod camera;
mod changes;
mod chests;
mod door_pictures;
mod doors;
mod layers;
mod loading;
mod names;
mod objects;
mod quadrants;
mod saving;
mod shapes;
mod stairs;
mod steps;
mod tags;
mod torches;
mod transitions;
mod water;

pub use loading::*;

use crate::content::tilesets::*;
use crate::drawing::camera::Camera;
use crate::drawing::cel;
use crate::drawing::cel::CelEnt;
use crate::fields::{self as at, Field};
use crate::game::Game;
use crate::game_state::GameState;
use crate::hero::swim_state::SwimAxis;
use crate::quest::{BossExitSequence, ChestGame, FloorChange, SystemMessage};
use crate::rooms::stairs::StairKind;
use crate::rooms::tile_map::{DUNGEON_BG1, DUNGEON_BG2, DungeonAttributes, TileWordIndex, Tiles};
use crate::sound::{SoundPort, SoundRequest};
use crate::state::lists::{Block, Lists};
use crate::state::numbers::Amount;
use crate::state::shared::WallBlast;
use crate::words::{HALF_ROOM, NOWHERE, ROOM_DOTS, song};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DungeonEntrance {
    pub entrance: u16,
    pub room: u16,
    pub scroll_y: u16,
    pub scroll_x: u16,
    pub player_y: u16,
    pub player_x: u16,
    pub camera_y: u16,
    pub camera_x: u16,
    pub door_settings: u16,
    pub relative_coords: [u8; DungeonEntrance::EDGES],
    pub blockset: u8,
    pub floor: u8,
    pub palace: u8,
    pub doorway_orientation: u8,
    pub starting_bg: u8,
    pub quadrant1: u8,
    pub quadrant2: u8,
    pub music: u8,
}

impl DungeonEntrance {
    /// Four edges that the camera stops at, down and across.
    const EDGES: usize = 8;
}

pub trait DungeonHooks {
    /// Draws one of the quest's own room decorations.
    fn draw_scene_object(
        &mut self,
        _game: &mut Game<'_>,
        _object: u8,
        _tiles: &[u16],
        _first_tile: usize,
        _position: u16,
    ) {
    }
    /// Runs a room's scripted background effect every frame.
    fn run_scene_layer_effect(&mut self, _game: &mut Game<'_>, _effect: u8) {}
    /// Runs a scripted room tag from one of the room's two tag slots.
    fn run_scene_room_tag(&mut self, _game: &mut Game<'_>, _tag: u8, _slot: usize) {}
    /// Runs a scripted dungeon scene, which ends by returning to submodule 0.
    fn run_scene_submodule(&mut self, _game: &mut Game<'_>, _submodule: u8) {}
    fn dungeon_draw_pushable_block(
        &mut self,
        _game: &mut Game<'_>,
        _tilemap: u16,
        _object_offset: u16,
    ) {
    }
    fn dungeon_draw_lightable_torch(
        &mut self,
        _game: &mut Game<'_>,
        _descriptor: u16,
        _object_offset: u16,
    ) {
    }
    fn dungeon_movable_block(&self, _index: usize) -> (u16, u16) {
        (NOWHERE, 0)
    }
    fn dungeon_movable_init_data(&self) -> &[u8] {
        &[]
    }
    fn dungeon_torch_init_data(&self) -> &[u8] {
        &[]
    }
    fn dungeon_torch_junk_data(&self) -> &[u8] {
        &[]
    }
    fn dungeon_torch_data(&self, _index: usize) -> u16 {
        NOWHERE
    }
    fn dungeon_transition_aux_gfx_sprite(&mut self, _game: &mut Game<'_>) {}
    fn dungeon_transition_aux_gfx(&mut self, _game: &mut Game<'_>) {}
    fn dungeon_refresh_upload_tilemap(&mut self, _game: &mut Game<'_>) {}
    fn dungeon_entrance(&self, _starting_point: bool, _index: usize) -> DungeonEntrance {
        DungeonEntrance::default()
    }
    fn dungeon_entrance_music(&self, _entrance: usize) -> u8 {
        song::NONE
    }
    fn dungeon_starting_music(&self, _starting_point: usize) -> u8 {
        song::NONE
    }
    fn dungeon_entrance_music_track(&self, _entrance: usize) -> u8 {
        song::NONE
    }
    fn hud_rebuild(&mut self, _game: &mut Game<'_>) {}
    fn hud_refill_logic(&mut self, _game: &mut Game<'_>) {}
    fn hud_floor_indicator(&mut self, _game: &mut Game<'_>) {}
    fn initialize_tilesets(&mut self, _game: &mut Game<'_>) {}
    fn dungeon_load_palettes(&mut self, _game: &mut Game<'_>) {}
    fn decompress_animated_dungeon_tiles(&mut self, _game: &mut Game<'_>, _tile_set: u8) {}
    fn load_gear_palettes_bunny(&mut self, _game: &mut Game<'_>) {}
    fn hud_remove_super_bomb_indicator(&mut self, _game: &mut Game<'_>) {}
    fn link_tuck_into_bed(&mut self, _game: &mut Game<'_>) {}
    fn enable_force_blank(&mut self, _game: &mut Game<'_>) {}
    fn sprite_repel_dash(&mut self, _game: &mut Game<'_>) {}
    fn ancilla_add_door_debris(&mut self, _game: &mut Game<'_>) -> i32 {
        -1
    }
    fn overworld_bomb_tiles_32x32(&mut self, _game: &mut Game<'_>, _x: u16, _y: u16) {}
    fn dungeon_calculate_sfx_pan(&self, _game: &Game<'_>, _x: u16) -> u8 {
        0
    }
    fn dungeon_object_data(&self, _word_offset: usize) -> &[u16] {
        &[]
    }
    fn dungeon_tele_message(&self, _room: usize) -> u16 {
        0
    }
    fn dungeon_pits_hurt_player(&self) -> &[u16] {
        &[]
    }
    fn dungeon_tile_attribute(&self, _game: &Game<'_>, _tile: usize) -> u8 {
        0
    }
    fn dungeon_room_door_info(&self, _room: usize) -> &[u16] {
        &[]
    }
    fn dungeon_room_header(&self, _room: usize) -> &[u8] {
        &[]
    }
    fn dungeon_room_chests(&self) -> &[u8] {
        &[]
    }
    fn dungeon_secrets(&self) -> &[u8] {
        &[]
    }
    fn default_room_layout(&self, _layout: usize) -> &[u8] {
        &[]
    }
    fn dungeon_room_layout(&self, _layout: usize) -> &[u8] {
        &[]
    }
    fn dungeon_restore_star_tile_chr(&mut self, _game: &mut Game<'_>) {}
    fn cache_camera_properties(&mut self, _game: &mut Game<'_>) {}
    fn prep_trans_aux_gfx(&mut self, _game: &mut Game<'_>) {}
    fn iris_spotlight_reset_table(&mut self, _game: &mut Game<'_>) {}
    fn dungeon_prep_overlay_transfer_next(
        &mut self,
        _game: &mut Game<'_>,
        destination: usize,
        _source: u16,
    ) -> usize {
        destination
    }
    fn dungeon_prep_overlay_transfer_watergate(
        &mut self,
        _game: &mut Game<'_>,
        destination: usize,
        _source: u16,
        _mode: u16,
        _loops: usize,
    ) -> usize {
        destination
    }
    fn sprite_check_if_screen_is_clear(&self, _game: &Game<'_>) -> bool {
        false
    }
    fn sprite_check_if_room_is_clear(&self, _game: &Game<'_>) -> bool {
        false
    }
    fn load_overworld_songs(&mut self, _game: &mut Game<'_>) {}
    fn load_dungeon_songs(&mut self, _game: &mut Game<'_>) {}
    fn apply_palette_filter_bounce(&mut self, _game: &mut Game<'_>) {}
    fn dungeon_handle_translucency_and_palette(&mut self, _game: &mut Game<'_>) {}
    fn hud_restore_torch_background(&mut self, _game: &mut Game<'_>) {}
    fn ancilla_terminate_select_interactives(&mut self, _game: &mut Game<'_>, _kind: u8) -> u8 {
        0
    }
    fn turn_while_dashing_enabled(&self) -> bool {
        false
    }
    fn overworld_copy_palettes_to_cache(&mut self, _game: &mut Game<'_>) {}
    fn orient_lamp_light_cone(&mut self, _game: &mut Game<'_>) {}
    fn link_handle_moving_animation_full_long_entry(&mut self, _game: &mut Game<'_>) {}
    fn mirror_bg1_bg2_offsets(&mut self, _game: &mut Game<'_>) {}
    fn conditional_mosaic_control(&mut self, _game: &mut Game<'_>) {}
    fn dungeon_custom_tile_attributes(&self, _theme: usize) -> &[u8] {
        &[]
    }
    fn update_pegs_step1(&mut self, _game: &mut Game<'_>) {}
    fn update_pegs_step2(&mut self, _game: &mut Game<'_>) {}
    fn recover_peg_gfx_from_mapping(&mut self, _game: &mut Game<'_>) {}
    fn dungeon_reset_sprites(&mut self, _game: &mut Game<'_>) {}
    fn sprite_reset_all(&mut self, _game: &mut Game<'_>) {}
    fn load_new_sprite_gfx_set(&mut self, _game: &mut Game<'_>) {}
    fn palette_assert_translucency_swap(&mut self, _game: &mut Game<'_>) {}
    fn room_draw_adjust_torch_lighting_change(
        &mut self,
        _game: &mut Game<'_>,
        _x: u16,
        _source: u16,
        _transfer: u16,
    ) {
    }
    fn ancilla_add_blast_wall(&mut self, _game: &mut Game<'_>) {}
    fn ancilla_spawn_falling_prize(&mut self, _game: &mut Game<'_>, _kind: u8) -> i32 {
        -1
    }
    fn spotlight_open(&mut self, _game: &mut Game<'_>) {}
    fn iris_spotlight_configure_table(&mut self, _game: &mut Game<'_>) {}
    fn sprite_main(&mut self, _game: &mut Game<'_>) {}
    fn overworld_reset_mosaic_always_increase(&mut self, _game: &mut Game<'_>) {}
    fn palette_revert_translucency_swap(&mut self, _game: &mut Game<'_>) {}
    fn recover_position_after_drowning(&mut self, _game: &mut Game<'_>) {}
    fn is_playing_music_track_here(&self, _track: u8) -> bool {
        false
    }
    fn adjust_water_raster_window(&mut self, _game: &mut Game<'_>) {}
    fn adjust_water_raster_window_x(&mut self, _game: &mut Game<'_>, _upper: u16) {}
    fn save_dungeon_keys(&mut self, _game: &mut Game<'_>) {}
    fn graphics_load_chr_half_slot(&mut self, _game: &mut Game<'_>) {}
    fn dungeon_room_overlay(&self, _index: usize) -> &[u8] {
        &[]
    }
    fn sprite_load_graphics_properties_light_world_only(&mut self, _game: &mut Game<'_>) {}
    fn cel_allocate_from_region_b(&mut self, _game: &mut Game<'_>, _bytes: u8) -> (u16, u16) {
        (0, 0)
    }
    fn handle_indoor_camera_and_doors(&mut self, _game: &mut Game<'_>) {}
    fn ancilla_sfx2_near(&mut self, _game: &mut Game<'_>, _sound: u8) {}
    fn link_move_position(&mut self, _game: &mut Game<'_>) {}
    fn link_handle_moving_animation_start_with_dash(&mut self, _game: &mut Game<'_>) {}
    fn follower_initialize(&mut self, _game: &mut Game<'_>) {}
    fn flood_dam_prep_flood_raster(&mut self, _game: &mut Game<'_>) {}
    fn graphics_incremental_canvas_upload(&mut self, _game: &mut Game<'_>) {}
    fn link_cel_main(&mut self, _game: &mut Game<'_>) {}
    fn misc_bug_fixes_enabled(&self) -> bool {
        false
    }
    fn sprite_spawn_dynamically(&mut self, _game: &mut Game<'_>, _parent: u8, _kind: u8) -> i32 {
        -1
    }
    fn load_follower_graphics(&mut self, _game: &mut Game<'_>) {}
    fn palette_filter_restore_bg_subtractive_strict(&mut self, _game: &mut Game<'_>) {}
    fn main_show_text_message(&mut self, _game: &mut Game<'_>) {}
    fn get_random_number(&mut self, _game: &mut Game<'_>) -> u8 {
        0
    }
    fn break_pots_with_sword_enabled(&self) -> bool {
        false
    }
    fn sprite_spawn_immediately_smashed_terrain(
        &mut self,
        _game: &mut Game<'_>,
        _kind: u8,
        _x: u16,
        _y: u16,
    ) {
    }
    fn ancilla_add_bush_poof(&mut self, _game: &mut Game<'_>, _x: u16, _y: u16) {}
    fn link_handle_velocity(&mut self, _game: &mut Game<'_>) {}
    fn apply_links_movement_to_camera(&mut self, _game: &mut Game<'_>) {}
    fn link_check_for_edge_screen_transition(&mut self, _game: &mut Game<'_>) -> bool {
        false
    }
    fn did_press_button_for_map(&self, _game: &Game<'_>) -> bool {
        false
    }
    fn display_select_menu(&mut self, _game: &mut Game<'_>) {}
    fn hud_handle_item_switch_inputs(&mut self, _game: &mut Game<'_>) {}
    fn link_main(&mut self, _game: &mut Game<'_>) {}
    fn handle_dungeon_landing_from_pit(&mut self, _game: &mut Game<'_>) {}
}

/// Puts the keys in hand back into a dungeon.
pub(crate) fn leave_keys(game: &mut Game<'_>, slot: usize) {
    let left = Amount::DungeonKeys(slot as u8);
    if let Some(keys) = game.keys() {
        game.set_amount(left, keys);
    } else {
        game.pack_mut().dungeon_keys[slot] = NO_KEYS;
    }
}

/// Takes a dungeon's keys into the hero's hand. See [`NO_DUNGEON`].
fn take_keys(game: &mut Game<'_>, palace: u8) {
    let slot = game.quest().key_slot(palace);
    let left = at::LINK_KEYS_EARNED_PER_DUNGEON + slot;
    if palace == NO_DUNGEON || game.get_u8(left) == NO_KEYS {
        game.pack_mut().keys = NO_KEYS;
    } else {
        let keys = game.amount(Amount::DungeonKeys(slot as u8));
        game.set_amount(Amount::Keys, keys);
    }
}

/// The corners of a block of four tiles, one column after the other.
const TWO_BY_TWO: [usize; 4] = [xy(0, 0), xy(0, 1), xy(1, 0), xy(1, 1)];

/// The number that stored cursors have for the first tile of the upper floor.
const FIRST_ROOM_TILE: u16 = 0x2000;
const NO_KEYS: u8 = 0xff;
/// The number of a room that is in no dungeon.
const NO_DUNGEON: u8 = 0xff;
/// The bit of a tile that shows it before the characters.
const IN_FRONT: u16 = 0x2000;

pub struct Dungeon<'a, 'h, H: DungeonHooks> {
    pub game: Game<'a>,
    pub hooks: &'h mut H,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RoomBounds {
    pub a0: u16,
    pub b0: u16,
    pub a1: u16,
    pub b1: u16,
}

impl RoomBounds {
    pub fn add_a(&mut self) {
        self.a0 = self.a0.wrapping_add(HALF_ROOM);
        self.a1 = self.a1.wrapping_add(HALF_ROOM);
    }
    pub fn add_b(&mut self) {
        self.b0 = self.b0.wrapping_add(ROOM_DOTS);
        self.b1 = self.b1.wrapping_add(ROOM_DOTS);
    }
    pub fn sub_b(&mut self) {
        self.b0 = self.b0.wrapping_sub(ROOM_DOTS);
        self.b1 = self.b1.wrapping_sub(ROOM_DOTS);
    }
    pub fn sub_a(&mut self) {
        self.a0 = self.a0.wrapping_sub(HALF_ROOM);
        self.a1 = self.a1.wrapping_sub(HALF_ROOM);
    }
}

impl<'a, 'h, H: DungeonHooks> Dungeon<'a, 'h, H> {
    pub fn new(memory: &'a mut GameState, hooks: &'h mut H) -> Self {
        Self {
            game: Game::new(memory),
            hooks,
        }
    }

    pub fn r8(&self, address: Field) -> u8 {
        self.game.get_u8(address)
    }

    pub fn w8(&mut self, address: Field, value: u8) {
        self.game.set_u8(address, value);
    }

    pub fn r16(&self, address: Field) -> u16 {
        self.game.get_u16(address)
    }

    pub fn w16(&mut self, address: Field, value: u16) {
        self.game.set_u16(address, value);
    }

    pub fn set_bg1(&mut self, word_offset: usize, value: u16) {
        self.set_bg1_tile(TileWordIndex::new(word_offset), value);
    }

    pub fn set_bg2(&mut self, word_offset: usize, value: u16) {
        self.set_bg2_tile(TileWordIndex::new(word_offset), value);
    }

    fn bg1_tile(&self, index: TileWordIndex) -> u16 {
        DUNGEON_BG1.read(&self.game, index)
    }

    fn bg2_tile(&self, index: TileWordIndex) -> u16 {
        DUNGEON_BG2.read(&self.game, index)
    }

    fn set_bg1_tile(&mut self, index: TileWordIndex, value: u16) {
        DUNGEON_BG1.write(&mut self.game, index, value);
    }

    fn set_bg2_tile(&mut self, index: TileWordIndex, value: u16) {
        DUNGEON_BG2.write(&mut self.game, index, value);
    }

    fn collision_attribute(&self, index: TileWordIndex) -> u8 {
        DungeonAttributes::read(&self.game, index)
    }

    fn collision_attribute_pair(&self, index: TileWordIndex) -> u16 {
        DungeonAttributes::read_pair(&self.game, index)
    }

    fn set_collision_attribute(&mut self, index: TileWordIndex, value: u8) {
        DungeonAttributes::write(&mut self.game, index, value);
    }

    fn set_collision_attribute_pair(&mut self, index: TileWordIndex, value: u16) {
        DungeonAttributes::write_pair(&mut self.game, index, value);
    }

    pub fn object_data<const N: usize>(&self, byte_offset: usize) -> [u16; N] {
        let source = self.hooks.dungeon_object_data(byte_offset / 2);
        assert!(source.len() >= N);
        core::array::from_fn(|index| source[index])
    }

    #[must_use]
    pub fn dsto_ptr(&self, offset: u16) -> usize {
        let first = self.game.sequence().rows[0] - FIRST_ROOM_TILE;
        usize::from(first / 2) + usize::from(offset)
    }

    /// A tile of the room, counted through both layers.
    fn tile(&self, index: usize) -> u16 {
        DUNGEON_BG2.read(&self.game, TileWordIndex::new(index))
    }

    fn set_tile(&mut self, index: usize, tile: u16) {
        DUNGEON_BG2.write(&mut self.game, TileWordIndex::new(index), tile);
    }

    /// Shows a tile before the characters.
    pub fn raise_tile(&mut self, index: usize) {
        self.set_tile(index, self.tile(index) | IN_FRONT);
    }

    pub fn room_bounds_add_a(bounds: &mut RoomBounds) {
        bounds.add_a();
    }

    pub fn room_bounds_add_b(bounds: &mut RoomBounds) {
        bounds.add_b();
    }

    pub fn room_bounds_sub_b(bounds: &mut RoomBounds) {
        bounds.sub_b();
    }

    pub fn room_bounds_sub_a(bounds: &mut RoomBounds) {
        bounds.sub_a();
    }
}

pub const OBJECT_SUBTYPE1_PARAMS: [u16; 256] = [
    0x3d8, 0x2e8, 0x2f8, 0x328, 0x338, 0x400, 0x410, 0x388, 0x390, 0x420, 0x42a, 0x434, 0x43e,
    0x448, 0x452, 0x45c, 0x466, 0x470, 0x47a, 0x484, 0x48e, 0x498, 0x4a2, 0x4ac, 0x4b6, 0x4c0,
    0x4ca, 0x4d4, 0x4de, 0x4e8, 0x4f2, 0x4fc, 0x506, 0x598, 0x600, 0x63c, 0x63c, 0x63c, 0x63c,
    0x63c, 0x642, 0x64c, 0x652, 0x658, 0x65e, 0x664, 0x66a, 0x688, 0x694, 0x6a8, 0x6a8, 0x6a8,
    0x6c8, 0x0, 0x78a, 0x7aa, 0xe26, 0x84a, 0x86a, 0x882, 0x8ca, 0x85a, 0x8fa, 0x91a, 0x920, 0x92a,
    0x930, 0x936, 0x93c, 0x942, 0x948, 0x94e, 0x96c, 0x97e, 0x98e, 0x902, 0x99e, 0x9d8, 0x9d8,
    0x9d8, 0x9fa, 0x156c, 0x1590, 0x1d86, 0x0, 0xa14, 0xa24, 0xa54, 0xa54, 0xa84, 0xa84, 0x14dc,
    0x1500, 0x61e, 0xe52, 0x600, 0x3d8, 0x2c8, 0x2d8, 0x308, 0x318, 0x3e0, 0x3f0, 0x378, 0x380,
    0x5fa, 0x648, 0x64a, 0x670, 0x67c, 0x6a8, 0x6a8, 0x6a8, 0x6c8, 0x0, 0x7aa, 0x7ca, 0x84a, 0x89a,
    0x8b2, 0x90a, 0x926, 0x928, 0x912, 0x9f8, 0x1d7e, 0x0, 0xa34, 0xa44, 0xa54, 0xa6c, 0xa84,
    0xa9c, 0x1524, 0x1548, 0x85a, 0x606, 0xe52, 0x5fa, 0x6a0, 0x6a2, 0xb12, 0xb14, 0x9b0, 0xb46,
    0xb56, 0x1f52, 0x1f5a, 0x288, 0xe82, 0x1df2, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0,
    0x3d8, 0x3d8, 0x3d8, 0x3d8, 0x5aa, 0x5b2, 0x5b2, 0x5b2, 0x5b2, 0xe0, 0xe0, 0xe0, 0xe0, 0x110,
    0x0, 0x0, 0x6a4, 0x6a6, 0xae6, 0xb06, 0xb0c, 0xb16, 0xb26, 0xb36, 0x1f52, 0x1f5a, 0x288, 0xeba,
    0xe82, 0x1df2, 0x0, 0x0, 0x3d8, 0x510, 0x5aa, 0x5aa, 0x0, 0x168, 0xe0, 0x158, 0x100, 0x110,
    0x178, 0x72a, 0x72a, 0x72a, 0x75a, 0x670, 0x670, 0x130, 0x148, 0x72a, 0x72a, 0x72a, 0x75a,
    0xe0, 0x110, 0xf0, 0x110, 0x0, 0xab4, 0x8da, 0xade, 0x188, 0x1a0, 0x1b0, 0x1c0, 0x1d0, 0x1e0,
    0x1f0, 0x200, 0x120, 0x2a8, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0,
    0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0,
];
pub const OBJECT_SUBTYPE2_PARAMS: [u16; 64] = [
    0xb66, 0xb86, 0xba6, 0xbc6, 0xc66, 0xc86, 0xca6, 0xcc6, 0xbe6, 0xc06, 0xc26, 0xc46, 0xce6,
    0xd06, 0xd26, 0xd46, 0xd66, 0xd7e, 0xd96, 0xdae, 0xdc6, 0xdde, 0xdf6, 0xe0e, 0x398, 0x3a0,
    0x3a8, 0x3b0, 0xe32, 0xe26, 0xea2, 0xe9a, 0xeca, 0xed2, 0xede, 0xede, 0xf1e, 0xf3e, 0xf5e,
    0xf6a, 0xef6, 0xf72, 0xf92, 0xfa2, 0xfa2, 0x1088, 0x10a8, 0x10a8, 0x10c8, 0x10c8, 0x10c8,
    0x10c8, 0xe52, 0x1108, 0x1108, 0x12a8, 0x1148, 0x1160, 0x1178, 0x1190, 0x1458, 0x1488, 0x2062,
    0x2086,
];
pub const OBJECT_SUBTYPE3_PARAMS: [u16; 128] = [
    0x1614, 0x162c, 0x1654, 0xa0e, 0xa0c, 0x9fc, 0x9fe, 0xa00, 0xa02, 0xa04, 0xa06, 0xa08, 0xa0a,
    0, 0xa10, 0xa12, 0x1dda, 0x1de2, 0x1dd6, 0x1dea, 0x15fc, 0x1dfa, 0x1df2, 0x1488, 0x1494,
    0x149c, 0x14a4, 0x10e8, 0x10e8, 0x10e8, 0x11a8, 0x11c8, 0x11e8, 0x1208, 0x3b8, 0x3c0, 0x3c8,
    0x3d0, 0x1228, 0x1248, 0x1268, 0x1288, 0, 0xe5a, 0xe62, 0, 0, 0xe82, 0xe8a, 0x14ac, 0x14c4,
    0x10e8, 0x1614, 0x1614, 0x1614, 0x1614, 0x1614, 0x1614, 0x1cbe, 0x1cee, 0x1d1e, 0x1d4e, 0x1d8e,
    0x1d96, 0x1d9e, 0x1da6, 0x1dae, 0x1db6, 0x1dbe, 0x1dc6, 0x1dce, 0x220, 0x260, 0x280, 0x1f3a,
    0x1f62, 0x1f92, 0x1ff2, 0x2016, 0x1f42, 0xeaa, 0x1f4a, 0x1f52, 0x1f5a, 0x202e, 0x2062, 0x9b8,
    0x9c0, 0x9c8, 0x9d0, 0xfa2, 0xfb2, 0xfc4, 0xff4, 0x1018, 0x1020, 0x15b4, 0x15d8, 0x20f6, 0xeba,
    0x22e6, 0x22ee, 0x5da, 0x281e, 0x2ae0, 0x2d2a, 0x2f2a, 0x22f6, 0x2316, 0x232e, 0x2346, 0x235e,
    0x2376, 0x23b6, 0x1e9a, 0, 0x2436, 0x149c, 0x24b6, 0x24e6, 0x2516, 0x1028, 0x1040, 0x1060,
    0x1070, 0x1078, 0x1080, 0,
];
pub const DOOR_TYPE_SRC_DATA: [u16; 52] = [
    0x2716, 0x272e, 0x272e, 0x2746, 0x2746, 0x2746, 0x2746, 0x2746, 0x2746, 0x275e, 0x275e, 0x275e,
    0x275e, 0x2776, 0x278e, 0x27a6, 0x27be, 0x27be, 0x27d6, 0x27d6, 0x27ee, 0x2806, 0x2806, 0x281e,
    0x2836, 0x2836, 0x2836, 0x2836, 0x284e, 0x2866, 0x2866, 0x2866, 0x2866, 0x287e, 0x2896, 0x28ae,
    0x28c6, 0x28de, 0x28f6, 0x28f6, 0x28f6, 0x290e, 0x2926, 0x2958, 0x2978, 0x2990, 0x2990, 0x2990,
    0x2990, 0x29a8, 0x29c0, 0x29d8,
];
pub const DOOR_TYPE_SRC_DATA2: [u16; 48] = [
    0x29f0, 0x2a08, 0x2a08, 0x2a20, 0x2a20, 0x2a20, 0x2a20, 0x2a20, 0x2a20, 0x2a38, 0x2a38, 0x2a38,
    0x2a38, 0x2a50, 0x2a68, 0x2a80, 0x2a98, 0x2a98, 0x2a98, 0x2a98, 0x2a98, 0x2ab0, 0x2ac8, 0x2ae0,
    0x2af8, 0x2af8, 0x2af8, 0x2af8, 0x2b10, 0x2b28, 0x2b28, 0x2b28, 0x2b28, 0x2b40, 0x2b58, 0x2b70,
    0x2b88, 0x2ba0, 0x2bb8, 0x2bb8, 0x2bb8, 0x2bd0, 0x2be8, 0x2c1a, 0x2c3a, 0x2c52, 0x2c6a, 0x2c6a,
];
pub const DOOR_TYPE_SRC_DATA3: [u16; 48] = [
    0x2c6a, 0x2c82, 0x2c82, 0x2c9a, 0x2c9a, 0x2c9a, 0x2c9a, 0x2c9a, 0x2c9a, 0x2cb2, 0x2cb2, 0x2cb2,
    0x2cb2, 0x2cca, 0x2ce2, 0x2cfa, 0x2cfa, 0x2cfa, 0x2cfa, 0x2cfa, 0x2cfa, 0x2d12, 0x2d12, 0x2d2a,
    0x2d42, 0x2d42, 0x2d42, 0x2d42, 0x2d5a, 0x2d72, 0x2d72, 0x2d72, 0x2d72, 0x2d8a, 0x2da2, 0x2dba,
    0x2dd2, 0x2dea, 0x2e02, 0x2e02, 0x2e02, 0x2e1a, 0x2e32, 0x2e32, 0x2e52, 0x2e6a, 0x2e6a, 0x2e6a,
];
pub const DOOR_TYPE_SRC_DATA4: [u16; 47] = [
    0x2e6a, 0x2e82, 0x2e82, 0x2e9a, 0x2e9a, 0x2e9a, 0x2e9a, 0x2e9a, 0x2e9a, 0x2eb2, 0x2eb2, 0x2eb2,
    0x2eb2, 0x2eca, 0x2ee2, 0x2efa, 0x2efa, 0x2efa, 0x2efa, 0x2efa, 0x2efa, 0x2f12, 0x2f12, 0x2f2a,
    0x2f42, 0x2f42, 0x2f42, 0x2f42, 0x2f5a, 0x2f72, 0x2f72, 0x2f72, 0x2f72, 0x2f8a, 0x2fa2, 0x2fba,
    0x2fd2, 0x2fea, 0x3002, 0x3002, 0x3002, 0x301a, 0x3032, 0x3032, 0x3052, 0x306a, 0x306a,
];
/// How each kind of door looks from the north, south, west and east.
const DOOR_PICTURES: [&[u16]; 4] = [
    &DOOR_TYPE_SRC_DATA,
    &DOOR_TYPE_SRC_DATA2,
    &DOOR_TYPE_SRC_DATA3,
    &DOOR_TYPE_SRC_DATA4,
];
pub const DOOR_POSITION_TO_TILEMAP_OFFS_UP: [u16; 12] = [
    0x21c, 0x23c, 0x25c, 0x39c, 0x3bc, 0x3dc, 0x121c, 0x123c, 0x125c, 0x139c, 0x13bc, 0x13dc,
];
pub const DOOR_POSITION_TO_TILEMAP_OFFS_DOWN: [u16; 12] = [
    0xd1c, 0xd3c, 0xd5c, 0xb9c, 0xbbc, 0xbdc, 0x1d1c, 0x1d3c, 0x1d5c, 0x1b9c, 0x1bbc, 0x1bdc,
];
pub const DOOR_POSITION_TO_TILEMAP_OFFS_LEFT: [u16; 12] = [
    0x784, 0xf84, 0x1784, 0x78a, 0xf8a, 0x178a, 0x7c4, 0xfc4, 0x17c4, 0x7ca, 0xfca, 0x17ca,
];
pub const DOOR_POSITION_TO_TILEMAP_OFFS_RIGHT: [u16; 12] = [
    0x7b4, 0xfb4, 0x17b4, 0x7ae, 0xfae, 0x17ae, 0x7f4, 0xff4, 0x17f4, 0x7ee, 0xfee, 0x17ee,
];
pub const DOOR_TYPE_REMAP: [u8; 40] = [
    0, 2, 0, 0, 0, 0, 0, 0, 0, 18, 0, 0, 80, 0, 80, 80, 96, 98, 100, 102, 82, 90, 80, 82, 84, 86,
    0, 80, 80, 0, 0, 0, 64, 88, 88, 0, 88, 88, 0, 0,
];
pub const SPIRAL_TAB1: [i8; 8] = [0, 1, 1, -1, 1, 1, 1, 1];
pub const LIT_TORCHES_COLOR_PLUS: [u8; 4] = [31, 8, 4, 0];
pub const CAMERA_BOUNDS_X: [u16; 4] = [127, 383, 127, 383];
pub const CAMERA_BOUNDS_Y: [u16; 4] = [120, 376, 136, 392];
pub const WATERGATE_SRCS1: [u16; 4] = [0x12f8, 0x1348, 0x1398, 0x13e8];
pub const BLAST_WALL_TAB2: [u16; 16] = [
    4, 8, 0xc, 0x10, 0x14, 0x18, 0x1c, 0x20, 0x100, 0x200, 0x300, 0x400, 0x500, 0x600, 0x700, 0x800,
];
pub const BLAST_WALL_TAB0: [u8; 5] = [4, 6, 0, 0, 2];
pub const BLAST_WALL_TAB1: [u16; 5] = [0, 0xa, 0, 0, 0x280];
pub const MOVING_WALL_TAB1: [i16; 8] = [-63, -127, -191, -255, -71, -135, -199, -263];
pub const MOVING_WALL_TAB0: [u16; 8] = [0x42, 0x82, 0xc2, 0x102, 0x4a, 0x8a, 0xca, 0x10a];
pub const TURN_OFF_WATER_TAB0: [i8; 16] =
    [-1, -1, -1, 1, -1, -1, -1, 1, -1, -1, -1, 1, -1, -1, -1, 1];
pub const TURN_ON_WATER_TAB2: [i8; 4] = [1, 1, 1, -1];
pub const TURN_ON_WATER_TAB1: [i8; 4] = [1, 2, 1, -1];
pub const TURN_ON_WATER_TAB0: [i8; 4] = [1, -1, 1, -1];
pub const ADJACENT_DOOR_LOOKUP: [u16; 24] = [
    0x00, 0x10, 0x20, 0x30, 0x40, 0x50, 0x61, 0x71, 0x81, 0x91, 0xa1, 0xb1, 0x02, 0x12, 0x22, 0x32,
    0x42, 0x52, 0x63, 0x73, 0x83, 0x93, 0xa3, 0xb3,
];
pub const ADJACENT_DOOR_LOOKUP2: [u16; 24] = [
    0x61, 0x71, 0x81, 0x91, 0xa1, 0xb1, 0x00, 0x10, 0x20, 0x30, 0x40, 0x50, 0x63, 0x73, 0x83, 0x93,
    0xa3, 0xb3, 0x02, 0x12, 0x22, 0x32, 0x42, 0x52,
];
pub const HEADER_ADJUSTMENT: [i16; 2] = [256, -256];
pub const PUSHED_BLOCK_DIR_MASK: [u8; 4] = [0x8, 0x4, 0x2, 0x1];
pub const PUSH_BLOCK_TAB1: [u8; 4] = [0, 0, 0xe0, 0x20];
pub const PUSH_BLOCK_TAB2: [u8; 4] = [0xe0, 0x20, 0, 0];
pub const PUSH_BLOCK_A: [u16; 4] = [0, 0, 8, 8];
pub const PUSH_BLOCK_B: [u16; 4] = [15, 15, 23, 23];
pub const PUSH_BLOCK_D: [u16; 4] = [15, 15, 15, 15];
pub const PUSH_BLOCK_C: [u16; 4] = [0, 0, 0, 0];
pub const PUSH_BLOCK_E: [u16; 4] = [8, 24, 0, 16];
pub const PUSH_BLOCK_F: [u16; 4] = [15, 0, 15, 0];
pub const TELEPORT_PIT_LEVEL1: [i8; 3] = [0, 1, 1];
pub const TELEPORT_PIT_LEVEL2: [i8; 3] = [0, 0, 1];
pub const ORIENT_LAMP_BG_TAB0: [u16; 4] = [0, 256, 0, 256];
pub const ORIENT_LAMP_BG_TAB1: [u16; 4] = [0, 0, 256, 256];
pub const ORIENT_LAMP_BG_TAB2: [i16; 4] = [52, -2, 56, 6];
pub const ORIENT_LAMP_BG_TAB3: [i16; 4] = [64, 64, 82, -176];
pub const ORIENT_LAMP_BG_TAB4: [i16; 4] = [128, 384, 160, 160];
pub const STAIRCASE_TAB2: [i8; 20] = [
    12, 32, 48, 56, 72, -44, -40, -64, -64, -88, 12, 24, 40, 48, 64, -28, -40, -56, -64, -80,
];
pub const STAIRCASE_TAB3: [i8; 4] = [4, -4, 4, -4];
pub const STAIRCASE_TAB4: [i8; 4] = [52, 52, 59, 58];
pub const STAIRCASE_TAB5: [i8; 4] = [32, -64, 32, -32];
pub const MOVING_WALL_SIZES0: [u8; 4] = [5, 7, 11, 15];
pub const MOVING_WALL_SIZES1: [u8; 4] = [8, 16, 24, 32];
pub const WATERGATE_LAYOUT: [u8; 17] = [
    0x1b, 0xa1, 0xc9, 0x51, 0xa1, 0xc9, 0x92, 0xa1, 0xc9, 0xa1, 0x33, 0xc9, 0xa1, 0x72, 0xc9, 0xff,
    0xff,
];
pub const CHEST_OPEN_MASKS: [u16; 6] = [0x100, 0x200, 0x400, 0x800, 0x1000, 0x2000];
pub const LAYOUT_QUADRANT_FLAGS: [u8; 32] = [
    0xf, 0xf, 0xf, 0xf, 0xb, 0xb, 7, 7, 0xf, 0xb, 0xf, 7, 0xb, 0xf, 7, 0xf, 0xe, 0xd, 0xe, 0xd,
    0xf, 0xf, 0xe, 0xd, 0xe, 0xd, 0xf, 0xf, 0xa, 9, 6, 5,
];
pub const QUADRANT_VISITING_FLAGS: [u8; 16] = [
    8, 4, 2, 1, 0xc, 0xc, 3, 3, 0xa, 5, 0xa, 5, 0xf, 0xf, 0xf, 0xf,
];
pub const DUNGEON_QUERY_IF_TILE_LIFTABLE_X: [i8; 4] = [7, 7, -3, 16];
pub const DUNGEON_QUERY_IF_TILE_LIFTABLE_Y: [i8; 4] = [3, 24, 14, 14];
pub const DUNGEON_QUERY_IF_TILE_LIFTABLE_RV: [u16; 16] = [
    0x5252, 0x5050, 0x5454, 0, 0x2323, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];
pub const DOOR_BLAST_WALL_UP_DSTS: [u16; 6] = [0xd8a, 0xdaa, 0xdca, 0x2b6, 0xab6, 0x12b6];
pub const DUNG_ANIMATED_TILES: [u8; 24] = [
    0x5d, 0x5d, 0x5d, 0x5d, 0x5d, 0x5d, 0x5d, 0x5f, 0x5d, 0x5f, 0x5f, 0x5e, 0x5f, 0x5e, 0x5e, 0x5d,
    0x5d, 0x5e, 0x5d, 0x5d, 0x5d, 0x5d, 0x5d, 0x5d,
];
pub const DUNGEON_DRAW_OBJECT_OFFSETS_BG1: [u8; 33] = [
    0, 0x20, 0x7e, 2, 0x20, 0x7e, 4, 0x20, 0x7e, 6, 0x20, 0x7e, 0x80, 0x20, 0x7e, 0x82, 0x20, 0x7e,
    0x84, 0x20, 0x7e, 0x86, 0x20, 0x7e, 0, 0x21, 0x7e, 0x80, 0x21, 0x7e, 0, 0x22, 0x7e,
];
pub const DUNGEON_DRAW_OBJECT_OFFSETS_BG2: [u8; 33] = [
    0, 0x40, 0x7e, 2, 0x40, 0x7e, 4, 0x40, 0x7e, 6, 0x40, 0x7e, 0x80, 0x40, 0x7e, 0x82, 0x40, 0x7e,
    0x84, 0x40, 0x7e, 0x86, 0x40, 0x7e, 0, 0x41, 0x7e, 0x80, 0x41, 0x7e, 0, 0x42, 0x7e,
];
pub const UPLOAD_BG_SRCS: [u16; 16] = [
    0, 0x1000, 0, 0x40, 0x40, 0x1040, 0x1000, 0x1040, 0x1000, 0, 0x40, 0, 0x1040, 0x40, 0x1040,
    0x1000,
];
pub const UPLOAD_BG_DSTS: [u8; 16] = [1, 5, 9, 13, 2, 6, 10, 14, 3, 7, 11, 15, 4, 8, 12, 16];
pub const TILE_ATTRS_BY_DOOR: [u16; 40] = [
    0x8080, 0x8484, 0, 0x101, 0x8484, 0x8e8e, 0, 0, 0x8888, 0x8e8e, 0x8080, 0x8080, 0x8282, 0x8080,
    0x8080, 0x8080, 0x8080, 0x8080, 0x8080, 0x8080, 0x8282, 0x8e8e, 0x8080, 0x8282, 0x8080, 0x8080,
    0x8080, 0x8282, 0x8282, 0x8080, 0x8080, 0x8080, 0x8484, 0x8484, 0x8686, 0x8888, 0x8686, 0x8686,
    0x8080, 0x8080,
];
pub const PUSH_BLOCK_MOVE_DISTANCES: [i16; 4] = [-0x100, 0x100, -4, 4];
pub const PREP_SPRITE_INDUCED_TRANSFER_SRCS: [u16; 10] = [
    0xe0, 0xade, 0x5aa, 0x198, 0x210, 0x218, 0x1f3a, 0xeaa, 0xeb2, 0x140,
];
pub const DOOR_ANIM_UP_SRC: [u16; 5] = [0x306a, 0x306a, 0x3082, 0x309a, 0x30b2];
pub const DOOR_ANIM_DOWN_SRC: [u16; 5] = [0x30b2, 0x30ca, 0x30e2, 0x30fa, 0x3112];
pub const DOOR_ANIM_LEFT_SRC: [u16; 5] = [0x3112, 0x312a, 0x3142, 0x315a, 0x3172];
pub const DOOR_ANIM_RIGHT_SRC: [u16; 5] = [0x3172, 0x318a, 0x31a2, 0x31ba, 0x31d2];
const DOORS_HALF_OPEN: [[u16; 5]; 4] = [
    DOOR_ANIM_UP_SRC,
    DOOR_ANIM_DOWN_SRC,
    DOOR_ANIM_LEFT_SRC,
    DOOR_ANIM_RIGHT_SRC,
];
pub const SPIRAL_STAIRCASE_X: [i8; 4] = [-28, -28, 24, 24];
pub const SPIRAL_STAIRCASE_Y: [i8; 4] = [16, -10, -10, -32];

const DUNGEON_QUADRANT_OFFSETS: [u16; 4] = [0, 0x40, 0x1000, 0x1040];
const UPPER_BITMASKS: [u16; 16] = [
    0x8000, 0x4000, 0x2000, 0x1000, 0x800, 0x400, 0x200, 0x100, 0x80, 0x40, 0x20, 0x10, 8, 4, 2, 1,
];
pub const UP_DOWN_SCROLL_X: [u16; 4] = [0, 256, 256, 0];
pub const UP_DOWN_SCROLL_Y: [u16; 4] = [0, 272, 256, 16];

#[cfg(test)]
mod tests;
