//! How every kind of character starts out, and the common creatures and people.
//! From the second part of `c/src/sprite_main.c`, function by function.
//!
//! What other files do for them goes through [`CreaturesRuntime`].

mod beasts;
mod birds;
mod crash;
mod drawing;
mod hazards;
mod hoarders;
mod people;
mod pickups;
mod ponds;
mod preparing;
mod smiths;
mod trees;

use crate::boss_state::*;
use crate::fields as at;
use crate::folk::SPRITE_SIMPLIFIED_TILE_ATTRIBUTE;
use crate::game::Game;
use crate::scene_data::Rescue;
use crate::story_state::StoryAccess;
use z3_engine::characters::sprite::Sprite;
use z3_engine::drawing::cel::CelEnt;
use z3_kit::natives::Mind;
use z3_kit::natives::gifts::{Player, Secret, Tune};
use z3_kit::natives::ponds::{Pond, WellSays};
use z3_kit::natives::trades::{Offer, Smith, SmithSays, Smithy};
use z3_kit::natives::trails;

pub const DASH_TREE_TOP_CHAR_FLAGS: [u16; 16] = [
    0x3100, 0x3102, 0x7102, 0x7100, 0x3120, 0x3122, 0x7122, 0x7120, 0x3104, 0x3106, 0x7106, 0x7104,
    0x3124, 0x3126, 0x7126, 0x7124,
];
pub const DASH_TREE_TOP_X: [i8; 16] = [10, 22, 30, 1, 34, 5, 13, 29, 0, 17, 27, 44, 15, 33, 18, 26];
pub const DASH_TREE_TOP_Y: [i8; 16] = [0, 4, 2, 7, 10, 16, 24, 23, 34, 35, 30, 31, 46, 42, 10, 11];
pub const BOTTLE_VENDOR_FISH_REWARD_TYPE: [u8; 5] = [0xdb, 0xe0, 0xde, 0xe2, 0xd9];
pub const BOTTLE_VENDOR_FISH_REWARD_XV: [i8; 5] = [-6, -3, 0, 4, 7];
pub const BOTTLE_VENDOR_FISH_REWARD_YV: [i8; 5] = [11, 14, 16, 14, 11];
pub const TROUGH_BOY_DRAW: [(i8, i8, u16, u8); 8] = [
    (0, -8, 0x0882, 2),
    (0, 0, 0x0aaa, 2),
    (0, -8, 0x0882, 2),
    (0, 0, 0x0aaa, 2),
    (0, -8, 0x4880, 2),
    (0, 0, 0x0aaa, 2),
    (0, -8, 0x0880, 2),
    (0, 0, 0x0aaa, 2),
];
pub const MOBLIN_DRAW: [(i8, i8, u16, u8); 48] = [
    (-2, 3, 0x8091, 0),
    (-2, 11, 0x8090, 0),
    (0, -10, 0x0086, 2),
    (0, 0, 0x008a, 2),
    (-2, 7, 0x8091, 0),
    (-2, 15, 0x8090, 0),
    (0, -10, 0x0086, 2),
    (0, 0, 0x408a, 2),
    (0, -9, 0x0084, 2),
    (0, 0, 0x00a0, 2),
    (11, -5, 0x0090, 0),
    (11, 3, 0x0091, 0),
    (0, -9, 0x0084, 2),
    (0, 0, 0x40a0, 2),
    (11, -8, 0x0090, 0),
    (11, 0, 0x0091, 0),
    (-4, 8, 0x0080, 0),
    (4, 8, 0x0081, 0),
    (0, -9, 0x0088, 2),
    (0, 0, 0x00a6, 2),
    (-9, 6, 0x0080, 0),
    (-1, 6, 0x0081, 0),
    (0, -8, 0x0088, 2),
    (0, 0, 0x00a4, 2),
    (12, 8, 0x4080, 0),
    (4, 8, 0x4081, 0),
    (0, -9, 0x4088, 2),
    (0, 0, 0x40a6, 2),
    (17, 6, 0x4080, 0),
    (9, 6, 0x4081, 0),
    (0, -8, 0x4088, 2),
    (0, 0, 0x40a4, 2),
    (-3, -5, 0x8091, 0),
    (-3, 3, 0x8090, 0),
    (0, -10, 0x0086, 2),
    (0, 0, 0x00a8, 2),
    (11, -11, 0x0090, 0),
    (11, -3, 0x0091, 0),
    (0, -9, 0x0084, 2),
    (0, 0, 0x4082, 2),
    (-2, -3, 0x0080, 0),
    (6, -3, 0x0081, 0),
    (0, -9, 0x0088, 2),
    (0, 0, 0x00a2, 2),
    (10, -3, 0x4080, 0),
    (2, -3, 0x4081, 0),
    (0, -9, 0x4088, 2),
    (0, 0, 0x40a2, 2),
];
pub const SNAPDRAGON_DRAW: [(i8, i8, u16, u8); 32] = [
    (4, -8, 0x008f, 0),
    (12, -8, 0x009f, 0),
    (-4, 0, 0x008c, 2),
    (4, 0, 0x008d, 2),
    (4, -8, 0x002b, 0),
    (12, -8, 0x003b, 0),
    (-4, 0, 0x0028, 2),
    (4, 0, 0x0029, 2),
    (-4, -8, 0x003c, 0),
    (4, -8, 0x003d, 0),
    (-4, 0, 0x00aa, 2),
    (4, 0, 0x00ab, 2),
    (-4, -8, 0x003e, 0),
    (4, -8, 0x003f, 0),
    (-4, 0, 0x00ad, 2),
    (4, 0, 0x00ae, 2),
    (-4, -8, 0x409f, 0),
    (4, -8, 0x408f, 0),
    (-4, 0, 0x408d, 2),
    (4, 0, 0x408c, 2),
    (-4, -8, 0x403b, 0),
    (4, -8, 0x402b, 0),
    (-4, 0, 0x4029, 2),
    (4, 0, 0x4028, 2),
    (4, -8, 0x403d, 0),
    (12, -8, 0x403c, 0),
    (-4, 0, 0x40ab, 2),
    (4, 0, 0x40aa, 2),
    (4, -8, 0x403f, 0),
    (12, -8, 0x403e, 0),
    (-4, 0, 0x40ae, 2),
    (4, 0, 0x40ad, 2),
];
pub const HINOX_DRAW: [(i8, i8, u16, u8); 46] = [
    (0, -13, 0x0600, 2),
    (-8, -5, 0x0624, 2),
    (8, -5, 0x4624, 2),
    (0, 1, 0x0606, 2),
    (0, -13, 0x0600, 2),
    (-8, -5, 0x0624, 2),
    (8, -5, 0x4624, 2),
    (0, 1, 0x4606, 2),
    (-8, -6, 0x0624, 2),
    (8, -6, 0x4624, 2),
    (0, 0, 0x0606, 2),
    (0, -13, 0x0604, 2),
    (-8, -6, 0x0624, 2),
    (8, -6, 0x4624, 2),
    (0, 0, 0x4606, 2),
    (0, -13, 0x0604, 2),
    (-3, -13, 0x0602, 2),
    (0, -8, 0x060c, 2),
    (0, 0, 0x061c, 2),
    (-3, -12, 0x0602, 2),
    (0, -8, 0x060e, 2),
    (0, 0, 0x061e, 2),
    (3, -13, 0x4602, 2),
    (0, -8, 0x460c, 2),
    (0, 0, 0x461c, 2),
    (3, -12, 0x4602, 2),
    (0, -8, 0x460e, 2),
    (0, 0, 0x461e, 2),
    (-13, -16, 0x056e, 2),
    (0, -13, 0x0600, 2),
    (-8, -5, 0x0620, 2),
    (8, -5, 0x4624, 2),
    (0, 1, 0x0606, 2),
    (-8, -5, 0x0624, 2),
    (8, -5, 0x4620, 2),
    (0, 1, 0x0606, 2),
    (0, -13, 0x0604, 2),
    (13, -16, 0x056e, 2),
    (-8, -11, 0x056e, 2),
    (-3, -13, 0x0602, 2),
    (0, 0, 0x0622, 2),
    (0, -8, 0x060c, 2),
    (8, -11, 0x056e, 2),
    (3, -13, 0x4602, 2),
    (0, 0, 0x4622, 2),
    (0, -8, 0x460c, 2),
];
pub const FLUTE_BOY_DRAW: [(i8, i8, u16, u8); 16] = [
    (-1, -1, 0x0abe, 0),
    (0, 0, 0x0aaa, 2),
    (0, -10, 0x0aa8, 2),
    (0, 0, 0x0aaa, 2),
    (-1, -1, 0x0abe, 0),
    (0, 8, 0x0abf, 0),
    (0, -10, 0x0aa8, 2),
    (0, 0, 0x0aaa, 2),
    (-1, -1, 0x0abe, 0),
    (0, 0, 0x0aaa, 2),
    (0, -10, 0x0aa8, 2),
    (0, 0, 0x0aaa, 2),
    (-1, -1, 0x0abe, 0),
    (0, 8, 0x0abf, 0),
    (0, -10, 0x0aa8, 2),
    (0, 0, 0x0aaa, 2),
];
pub const FLUTE_AARDVARK_DRAW: [(i8, i8, u16, u8); 8] = [
    (0, -16, 0x06e6, 2),
    (0, -8, 0x06c8, 2),
    (0, -16, 0x06e6, 2),
    (0, -8, 0x06ca, 2),
    (0, -16, 0x06e8, 2),
    (0, -8, 0x06ca, 2),
    (0, -16, 0x00cc, 2),
    (0, -8, 0x00dc, 2),
];

const SMITH_SAYS: SmithSays = SmithSays {
    asks: 0xd8,
    offers: 0xd9,
    names_price: 0xda,
    knows_none: 0xdb,
    no: 0xdc,
    yes: 0xdd,
    done: 0xde,
    misses: 0xdf,
    greets: 0xe0,
    works: 0xe2,
    thanks: 0xe3,
    complains: 0xe4,
};

pub trait CreaturesRuntime: z3_engine::characters::sprite::SpriteHooks {
    fn draw_single_large(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn sfx2_with_pan(&mut self, _game: &mut Game<'_>, _k: usize, _sound: u8) {}
    fn random_number(&mut self, _game: &mut Game<'_>) -> u8 {
        0
    }
    fn prep_cel(&mut self, _game: &mut Game<'_>, _k: usize) -> Option<(u8, u8)> {
        None
    }
    fn prep_cel_wide(&mut self, _game: &mut Game<'_>, _k: usize) -> Option<(u16, u16)> {
        None
    }
    fn prep_cel_with_flags(&mut self, _game: &mut Game<'_>, _k: usize) -> Option<(u8, u8, u8)> {
        None
    }
    fn prep_cel_with_flags_wide(
        &mut self,
        _game: &mut Game<'_>,
        _k: usize,
    ) -> Option<(u16, u16, u8)> {
        None
    }
    fn emit_cel_wide(
        &mut self,
        _game: &mut Game<'_>,
        _k: usize,
        _x: u16,
        _y: u16,
        _char: u8,
        _flags: u8,
    ) {
    }
    fn repel_dash(&mut self, _game: &mut Game<'_>) {}
    fn spawn_dynamic(&mut self, _game: &mut Game<'_>, _source: usize, _kind: u8) -> Option<usize> {
        None
    }
    fn set_spawned_coordinates(&mut self, _game: &mut Game<'_>, _slot: usize) {}
    fn spawn_dynamic_xy(
        &mut self,
        _game: &mut Game<'_>,
        _source: usize,
        _kind: u8,
    ) -> Option<usize> {
        None
    }
    fn draw_multiple(&mut self, _game: &mut Game<'_>, _k: usize, _pieces: &[(i8, i8, u16, u8)]) {}
    fn draw_shadow(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn fish_overlaps_merchant(
        &mut self,
        _game: &mut Game<'_>,
        _merchant: usize,
        _fish: usize,
    ) -> bool {
        false
    }
    fn sfx3_with_pan(&mut self, _game: &mut Game<'_>, _k: usize, _sound: u8) {}
    fn decode_animated_sprite_tile(&mut self, _game: &mut Game<'_>, _tile: u8) {}
    fn sprite_init_bump_damage(&mut self, _kind: u8) -> u8 {
        0
    }
    fn is_right_of_link(&mut self, _game: &mut Game<'_>, _k: usize) -> bool {
        false
    }
    fn initialized_segmented(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn swamola_initialize_segments(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn blind_prepare_battle(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn ganon_animation_idle(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn cutscene_agahnim_spawn_zelda(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn vitreous_spawn_smaller_eyes(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn spawn_bully(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn trinexx_components_initialize(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn helmasaur_king_initialize(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn prep_snitches(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn heart_upgrade_check_obtained(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn load_follower_graphics(&mut self, _game: &mut Game<'_>) {}
    fn follower_initialize(&mut self, _game: &mut Game<'_>) {}
    fn arrghus_handle_puffs(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn talking_tree_spawn_eyeball(&mut self, _game: &mut Game<'_>, _k: usize, _direction: u8) {}
    fn shopkeeper_spawn_item(&mut self, _game: &mut Game<'_>, _k: usize, _position: u8, _what: u8) {
    }
    fn active_cross_bank(&mut self, _game: &mut Game<'_>, _k: usize, _kind: u8) {}
    fn priest_spawn_mantle(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn prep_cross_bank(&mut self, _game: &mut Game<'_>, _k: usize, _kind: u8) {}
    fn vulture_draw(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn project_speed_towards_link(
        &mut self,
        _game: &mut Game<'_>,
        _k: usize,
        _speed: u8,
    ) -> (i8, i8, i16, i16) {
        (0, 0, 0, 0)
    }
    fn spawn_dynamic_ex(
        &mut self,
        _game: &mut Game<'_>,
        _source: usize,
        _kind: u8,
        _slot: usize,
    ) -> Option<usize> {
        None
    }
    fn moldorm_draw(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn giant_moldorm_draw(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn calculate_sfx_pan(&mut self, _game: &mut Game<'_>, _k: usize) -> u8 {
        0
    }
    fn misc_bug_fixes_enabled(&self) -> bool {
        false
    }
    fn hide_cel_piece_if_small(&mut self, _game: &mut Game<'_>, _piece: usize) {}
    fn set_cel_piece_char_and_hflip(
        &mut self,
        _game: &mut Game<'_>,
        _piece: usize,
        _character: u8,
        _hflip: u8,
    ) {
    }
    fn antfairy_draw(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn chicken_incr_subtype2(&mut self, _game: &mut Game<'_>, _k: usize, _amount: u8) {}
    fn return_if_lifted(&mut self, _game: &mut Game<'_>, _k: usize) -> bool {
        false
    }
    fn direction_to_face_link_with_differences(
        &mut self,
        _game: &mut Game<'_>,
        _k: usize,
    ) -> (u8, i8, i8) {
        (0, 0, 0)
    }
    fn set_cel_piece_character_and_low_flags(
        &mut self,
        _game: &mut Game<'_>,
        _piece: usize,
        _character: u8,
        _low_flags: u8,
        _flag_mask: u8,
    ) {
    }
    fn draw_multiple_player_deferred(
        &mut self,
        _game: &mut Game<'_>,
        _k: usize,
        _pieces: &[(i8, i8, u16, u8)],
    ) {
    }
    fn draw_multiple_and_get_offscreen(
        &mut self,
        _game: &mut Game<'_>,
        _k: usize,
        _pieces: &[(i8, i8, u16, u8)],
    ) -> u8 {
        0
    }
    fn flute_boy_check_if_player_close(&mut self, _game: &mut Game<'_>, _k: usize) -> bool {
        false
    }
    fn palette_assert_translucency_swap(&mut self, _game: &mut Game<'_>) {}
    fn palette_filter_sp5f(&mut self, _game: &mut Game<'_>) {}
    fn palette_filter_restore_sp5f(&mut self, _game: &mut Game<'_>) {}
    fn palette_revert_translucency_swap(&mut self, _game: &mut Game<'_>) {}
    fn become_follower(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn garnish_spawn_sparkle(&mut self, _game: &mut Game<'_>, _k: usize, _a: u8, _b: u8) {}
    fn hobo_draw(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn elder_wife_draw(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn elder_draw(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn sprite_sahasrahla(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn sprite_aginah(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn emit_cel_sized(&mut self, _game: &mut Game<'_>, _k: usize, _piece: (u8, u8, u8, u8, u8)) {}
    fn spawn_small_splash(&mut self, _game: &mut Game<'_>, _k: usize) -> Option<usize> {
        None
    }
    fn garnish_alloc(&mut self, _game: &mut Game<'_>) -> usize {
        0
    }
    fn garnish_alloc_force(&mut self, _game: &mut Game<'_>) -> usize {
        0
    }
    fn link_reset_properties_c(&mut self, _game: &mut Game<'_>) {}
    fn landmine_check_detonation_from_hammer(&mut self, _game: &mut Game<'_>, _k: usize) -> bool {
        false
    }
    fn spawn_bomb(&mut self, _game: &mut Game<'_>, _k: usize) -> Option<usize> {
        None
    }
    fn overworld_draw_map16_persist(&mut self, _game: &mut Game<'_>, _pos: u16, _tile: u16) {}
    fn thief_draw(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn fortune_teller_light_or_dark_world(&mut self, _game: &mut Game<'_>, _k: usize, _dark: bool) {
    }
    fn prep_and_draw_single_large_no_prep(
        &mut self,
        _game: &mut Game<'_>,
        _k: usize,
        _x: u16,
        _y: u16,
        _flags: u8,
    ) {
    }
    fn octoballoon_find(&mut self, _game: &mut Game<'_>) -> bool {
        false
    }
    fn sprite_uncle(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn sprite_priest(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn sprite_sanctuary_mantle(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn sprite_evil_barrier(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn tutorial_soldier_draw(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn medallion_tablet_main(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn sprite_dust_cloud(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn rupee_pull_spawn_prize(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn spawn_poof_garnish(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn open_gargoyles_domain(&mut self, _game: &mut Game<'_>) {}
    fn spawn_dust_cloud(&mut self, _game: &mut Game<'_>, _k: usize) -> Option<usize> {
        None
    }
    fn talking_tree_mouth(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn talking_tree_eye(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn sprite_mad_batter_bolt(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn palette_restore_bg_and_hud(&mut self, _game: &mut Game<'_>) {}
    fn hud_refresh_icon(&mut self, _game: &mut Game<'_>) {}
    fn check_player_hitbox_overlap(
        &mut self,
        _game: &mut Game<'_>,
        _x: u16,
        _y: u16,
        _width: u8,
        _height: u8,
    ) -> bool {
        false
    }
    fn ancilla_add_gt_cutscene(&mut self, _game: &mut Game<'_>) {}
    fn ancilla_add_waterfall_splash(&mut self, _game: &mut Game<'_>) {}
    fn create_pyramid_hole(&mut self, _game: &mut Game<'_>) {}
    fn garnish_spawn_pyramid_debris(
        &mut self,
        _game: &mut Game<'_>,
        _x: i8,
        _y: i8,
        _x_vel: i8,
        _y_vel: i8,
    ) {
    }
    fn faerie_handle_movement(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn find_empty_bottle(&mut self, _game: &mut Game<'_>) -> Option<usize> {
        None
    }
    fn get_tile_attribute(&mut self, _game: &mut Game<'_>, _floor: u8, _x: u16, _y: u16) -> u8 {
        0
    }
    fn overworld_read_tile_attribute(&mut self, _game: &mut Game<'_>, _x: u16, _y: u16) -> u8 {
        0
    }
    fn project_speed_towards_location(
        &mut self,
        _game: &mut Game<'_>,
        _k: usize,
        _x: u16,
        _y: u16,
        _speed: u8,
    ) -> (i8, i8) {
        (0, 0)
    }
    fn fish_draw(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn draw_single_small(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn sprite_wish_pond3(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn link_reset_properties_a(&mut self, _game: &mut Game<'_>) {}
    fn ancilla_terminate_sparkle_objects(&mut self, _game: &mut Game<'_>) {}
    fn add_happiness_pond_rupees(&mut self, _game: &mut Game<'_>, _choice: u8) {}
    fn palette_filter_wish_ponds(&mut self, _game: &mut Game<'_>) {}
    fn wish_pond_item_cel_flag(&mut self, _graphics: u8) -> u8 {
        5
    }
    fn receive_item_draw_kind(&mut self, _graphics: u8) -> u8 {
        0
    }
}

pub struct Creatures<'a, 'r, R: CreaturesRuntime> {
    pub game: &'a mut Game<'r>,
    pub runtime: &'a mut R,
}

impl<'a, 'r, R: CreaturesRuntime> Creatures<'a, 'r, R> {
    /// Asks the engine about the characters.
    fn body(&mut self) -> Sprite<'_, '_, R> {
        Sprite::new(self.game.bytes_mut(), self.runtime)
    }

    /// What everyone can do.
    fn mind(&mut self) -> Mind<'_, 'r, R> {
        Mind::new(self.game, self.runtime)
    }

    /// The original's own part of what the kit's routines do.
    const fn of(mind: &'a mut Mind<'_, 'r, R>) -> Self {
        Self {
            game: mind.game,
            runtime: mind.host,
        }
    }
}

impl<R: CreaturesRuntime> Creatures<'_, '_, R> {
    fn sprite_x(&self, k: usize) -> u16 {
        u16::from_le_bytes([self.game.sprite(k).x_low(), self.game.sprite(k).x_high()])
    }

    fn sprite_y(&self, k: usize) -> u16 {
        u16::from_le_bytes([self.game.sprite(k).y_low(), self.game.sprite(k).y_high()])
    }

    fn set_sprite_x(&mut self, k: usize, value: u16) {
        let [lo, hi] = value.to_le_bytes();
        self.game.set_sprite_x_low(k, lo);
        self.game.set_sprite_x_high(k, hi);
    }

    fn set_sprite_y(&mut self, k: usize, value: u16) {
        let [lo, hi] = value.to_le_bytes();
        self.game.set_sprite_y_low(k, lo);
        self.game.set_sprite_y_high(k, hi);
    }

    pub fn sprite_active_main(&mut self, k: usize) {
        let kind = self.game.sprite(k).kind();
        if !self.dispatch_active_local(k, kind) {
            self.runtime.active_cross_bank(self.game, k, kind);
        }
    }

    /// Dispatches active-table entries owned by this source bank, allowing the
    /// whole-game router to continue into subsequent banks without a callback.
    pub fn dispatch_active_local(&mut self, k: usize, kind: u8) -> bool {
        match kind {
            0x01 => self.sprite_01_vulture_bounce(k),
            0x02 => self.sprite_02_stalfos_head(k),
            0x08 | 0x0a => self.sprite_08_octorok(k),
            0x09 => self.sprite_09_giant_moldorm(k),
            0x0b => self.sprite_0b_cucco(k),
            0x0c => self.sprite_0c_octorok_stone(k),
            0x0d => self.sprite_0d_buzzblob(k),
            0x0e => self.sprite_0e_snapdragon(k),
            0x0f => self.sprite_0f_octoballoon(k),
            0x10 => self.sprite_10_octoballoon_baby(k),
            0x11 => self.sprite_11_hinox(k),
            0x12 => self.sprite_12_moblin(k),
            0x13 => self.sprite_13_mini_helmasaur(k),
            0x14 => self.sprite_14_thieves_town_grate(k),
            0x15 | 0x77 => self.sprite_15_antifairy(k),
            0x16 => self.sprite_16_elder_bounce(k),
            0x17 => self.sprite_17_hoarder(k),
            0x18 => self.sprite_18_mini_moldorm(k),
            0x19 => self.sprite_19_poe(k),
            0x1a => self.sprite_1a_smithy(k),
            0x1b => self.sprite_1b_arrow(k),
            0x1c => self.sprite_1c_statue(k),
            0x1d => self.sprite_1d_flute_quest(k),
            0x1e => self.sprite_1e_crystal_switch(k),
            0x1f => self.sprite_1f_sick_kid(k),
            0x20 => self.sprite_20_sluggula(k),
            0x21 => self.sprite_21_water_switch(k),
            0x22 => self.sprite_22_ropa(k),
            0x23 | 0x24 => self.sprite_23_red_bari(k),
            0x25 => self.sprite_25_talking_tree(k),
            0x26 => self.sprite_26_hardhat_beetle(k),
            0x27 => self.sprite_27_deadrock(k),
            0x28 => self.sprite_28_dark_world_hint_npc(k),
            0x29 => self.sprite_human_multi_1(k),
            0x2a => self.sprite_sweeping_lady(k),
            0x2b => self.sprite_2b_hobo(k),
            0x2c => self.sprite_lumberjacks(k),
            0x2d => self.sprite_2d_telepathic_tile(k),
            0x2e => self.sprite_2e_flute_kid(k),
            0x2f => self.sprite_maze_game_lady(k),
            0x30 => self.sprite_maze_game_guy(k),
            0x31 => self.sprite_fortune_teller(k),
            0x33 => self.sprite_33_rupee_pull(k),
            0x37 => self.sprite_37_waterfall(k),
            0x38 => self.sprite_38_eye_statue(k),
            0x39 => self.sprite_39_locksmith(k),
            0x3a => self.sprite_3a_magic_bat(k),
            0x3c => self.sprite_trough_boy(k),
            0x3e => self.sprite_17_hoarder(k),
            0x3f | 0x40 => self.sprite_tutorial_guard_or_barrier(k),
            0x71 => self.sprite_71_leever(k),
            0x72 => self.sprite_72_fairy_pond(k),
            0x73 => self.sprite_73_uncle_and_priest(k),
            0x78 => self.sprite_78_mrs_sahasrahla(k),
            0xd3 => self.sprite_d3_stal(k),
            0xd4 => self.sprite_d4_landmine(k),
            0xd8 => self.sprite_d8_heart(k),
            0xd2 => self.sprite_d2_flopping_fish(k),
            0xd9..=0xe2 | 0xe6 => self.sprite_d9_green_rupee(k),
            0xe3 => self.sprite_e3_fairy(k),
            0xe4 | 0xe5 => self.sprite_e4_small_key(k),
            0xf2 => self.sprite_f2_medallion_tablet(k),
            0xec => self.sprite_ec_thrown_item(k),
            _ => return false,
        }
        true
    }

    pub fn sprite_d2_flopping_fish(&mut self, k: usize) {
        if self.game.look().loaded_characters < 3 {
            self.runtime.fish_draw(self.game, k);
        }
        if self.game.sprite(k).state() == 10 {
            self.game.set_sprite_ai_state(k, 4);
            self.game
                .set_sprite_graphics(k, (self.game.scene().frame >> 4 & 1) + 3);
        }
        Mind::new(self.game, self.runtime).fish(
            k,
            &mut |mind, k| CreaturesRuntime::spawn_small_splash(mind.host, mind.game, k),
            &mut |mind, source, kind| {
                CreaturesRuntime::spawn_dynamic(mind.host, mind.game, source, kind)
            },
            &mut |mind, slot| CreaturesRuntime::set_spawned_coordinates(mind.host, mind.game, slot),
        );
    }

    pub fn sprite_transmute_to_bomb(&mut self, k: usize) {
        self.game.set_sprite_kind(k, 0x4a);
        self.game.set_sprite_scratch_c(k, 1);
        self.game.set_sprite_aux1_delay(k, 255);
        self.game.set_sprite_flags3(k, 0x18);
        self.game.set_sprite_cel_flags(k, 8);
        self.game.set_sprite_health(k, 0);
    }

    pub fn pipe_validate_entry(&mut self) -> bool {
        for k in (0..5).rev() {
            if self.game.ancilla(k).kind() == 0x31 {
                self.game.hero_mut().item_pose = 0;
                self.game.hero_mut().keeps_facing = 0;
                self.game.set_ancilla_kind(k, 0);
                break;
            }
        }
        (self.game.hero().carries & 0x80) | self.game.hero().recoil != 0
    }

    pub fn ancilla_terminate_sparkle_objects(&mut self) {
        for i in (0..5).rev() {
            if matches!(
                self.game.ancilla(i).kind(),
                0x2a | 0x2b | 0x30 | 0x31 | 0x18 | 0x19 | 0x0c
            ) {
                self.game.set_ancilla_kind(i, 0);
            }
        }
    }

    pub fn sprite_spawn_superficial_bomb_blast(&mut self, k: usize) -> Option<usize> {
        let j = self.runtime.spawn_dynamic(self.game, k, 0x4a)?;
        self.game.set_sprite_state(j, 6);
        self.game.set_sprite_aux1_delay(j, 31);
        self.game.set_sprite_scratch_c(j, 3);
        self.game.set_sprite_flags2(j, 3);
        self.game.set_sprite_cel_flags(j, 4);
        self.runtime.sfx2_with_pan(self.game, k, 0x15);
        self.runtime.set_spawned_coordinates(self.game, j);
        Some(j)
    }

    pub fn sprite_spawn_dummy_death_animation(&mut self, k: usize) {
        let Some(j) = self.runtime.spawn_dynamic(self.game, k, 0x0b) else {
            return;
        };
        self.runtime.set_spawned_coordinates(self.game, j);
        self.game.set_sprite_state(j, 6);
        self.game.set_sprite_main_delay(j, 15);
        self.runtime.sfx2_with_pan(self.game, k, 0x14);
        self.game.set_sprite_floor(j, 2);
    }

    pub fn fireball_spawn_trail_garnish(&mut self, k: usize) {
        if (k as u8 ^ self.game.scene().frame) & 3 != 0 {
            return;
        }
        let j = self.runtime.garnish_alloc(self.game);
        self.game.set_garnish_kind(j, 8);
        self.game.set_garnish_active_marker(8);
        self.game.set_garnish_countdown(j, 11);
        let x = self.game.cast().x;
        let y = self.game.cast().y.wrapping_add(16);
        self.game.set_garnish_x_low(j, x as u8);
        self.game.set_garnish_x_high(j, (x >> 8) as u8);
        self.game.set_garnish_y_low(j, y as u8);
        self.game.set_garnish_y_high(j, (y >> 8) as u8);
        self.game.set_garnish_source_sprite(j, k as u8);
    }

    pub fn shop_keeper_rapid_terminate_receive_item(&mut self) {
        for i in (0..5).rev() {
            if self.game.ancilla(i).kind() == 0x22 {
                self.game.set_ancilla_aux_timer(i, 1);
            }
        }
    }

    pub fn sprite_initialize_secondary_item_minigame(&mut self, what: u8) {
        self.game.hero_mut().plays_game = what;
        self.runtime.link_reset_properties_c(self.game);
        for k in (0..5).rev() {
            let kind = self.game.ancilla(k).kind();
            if kind == 0x30 || kind == 0x31 {
                self.game.set_ancilla_kind(k, 0);
            } else if kind == 5 {
                self.game.hero_mut().boomerang_is_out = 0;
                self.game.set_ancilla_kind(k, 0);
            }
        }
    }

    pub fn player_bee_hone_in_on_target(&mut self, j: usize, k: usize) {
        if self.game.sprite(j).kind() != 0x88 && self.game.sprite(j).flags() & 2 != 0 {
            return;
        }
        if self
            .sprite_x(k)
            .wrapping_sub(self.sprite_x(j))
            .wrapping_add(16)
            >= 24
            || self
                .sprite_y(k)
                .wrapping_sub(self.sprite_y(j))
                .wrapping_sub(8)
                >= 24
        {
            return;
        }
        if self.game.sprite(j).kind() == 0x75 {
            self.game.set_sprite_scratch_e(j, (k + 1) as u8);
            return;
        }
        self.body().ancilla_check_damage_to_sprite_preset(j, 1);
        self.game.set_sprite_scratch_f(j, 15);
        self.game
            .set_sprite_recoil_x(j, self.game.sprite(k).velocity_x() << 1);
        self.game
            .set_sprite_recoil_y(j, self.game.sprite(k).velocity_y() << 1);
        self.game
            .set_sprite_scratch_b(k, self.game.sprite(k).scratch_b().wrapping_add(1));
    }

    pub fn sprite_spawn_fireball(&mut self, k: usize) -> Option<usize> {
        self.runtime.sfx3_with_pan(self.game, k, 0x19);
        let j = self.runtime.spawn_dynamic_ex(self.game, k, 0x55, 13)?;
        self.set_sprite_x(j, self.sprite_x(k).wrapping_add(4));
        self.set_sprite_y(
            j,
            self.sprite_y(k)
                .wrapping_add(4)
                .wrapping_sub(u16::from(self.game.sprite(k).z())),
        );
        self.game
            .set_sprite_flags3(j, (self.game.sprite(j).flags3() & 0xfe) | 0x40);
        self.game.set_sprite_cel_flags(j, 6);
        self.game.set_sprite_flags4(j, 0x54);
        self.game.set_sprite_scratch_e(j, 0x54);
        self.game.set_sprite_flags2(j, 0x20);
        self.body().sprite_apply_speed_towards_link(j, 0x20);
        self.game.set_sprite_main_delay(j, 20);
        self.game.set_sprite_aux1_delay(j, 16);
        self.game.set_sprite_flags5(j, 0);
        self.game.set_sprite_deflection_bits(j, 0x48);
        Some(j)
    }

    pub fn lanmola_spawn_shrapnel(&mut self, k: usize) {
        const YV: [i8; 8] = [28, -28, 28, -28, 0, 36, 0, -36];
        const XV: [i8; 8] = [-28, -28, 28, 28, -36, 0, 36, 0];
        let mut i = if self.game.sprite(0).state()
            + self.game.sprite(1).state()
            + self.game.sprite(2).state()
            < 10
        {
            7
        } else {
            3
        };
        loop {
            if let Some(j) = self.runtime.spawn_dynamic(self.game, k, 0xc2) {
                self.runtime.set_spawned_coordinates(self.game, j);
                self.game
                    .set_sprite_x_low(j, self.game.sprite(j).x_low().wrapping_add(4));
                self.game
                    .set_sprite_y_low(j, self.game.sprite(j).y_low().wrapping_add(4));
                self.game.set_sprite_ignore_projectile(j, 1);
                self.game.set_sprite_bump_damage(j, 1);
                self.game.set_sprite_flags4(j, 1);
                self.game.set_sprite_z(j, 0);
                self.game.set_sprite_flags2(j, 0x20);
                self.game.set_sprite_velocity_x(j, XV[i] as u8);
                self.game.set_sprite_velocity_y(j, YV[i] as u8);
                let g = self.runtime.random_number(self.game) & 1;
                self.game.set_sprite_graphics(j, g);
            }
            if i == 0 {
                break;
            }
            i -= 1;
        }
    }

    pub fn probe_check_tile_solidity(&mut self, k: usize) -> bool {
        let floor = self.game.sprite(k).floor();
        // The C routine intentionally tests the coordinates captured before
        // Probe advances the sprite, not the sprite's newly-written position.
        let x = self.game.cast().x;
        let y = self.game.cast().y;
        let tile = if self.game.scene().indoors != 0 {
            self.runtime.get_tile_attribute(self.game, floor, x, y)
        } else {
            self.runtime
                .overworld_read_tile_attribute(self.game, x >> 3, y)
        };
        self.game.cast_mut().tile_kind = tile;
        SPRITE_SIMPLIFIED_TILE_ATTRIBUTE[usize::from(tile)] >= 1
    }
}

#[cfg(test)]
mod tests;
