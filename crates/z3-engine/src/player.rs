//! Player control, movement, items, and collision logic ported from `player.c`.
//!
//! Byte and word arithmetic is explicitly wrapping, as in the original.

use crate::fields::{self as at, Field};
use crate::game::Game;
use crate::numbers::Amount;
use crate::quest::{Celebration, MirroredFollower, SystemMessage};
use crate::swim_state::SwimAxis;

pub const SWIMMING_TAB1: [u8; 4] = [2, 0, 1, 0];
pub const SWIMMING_TAB2: [u8; 2] = [32, 8];
pub const SPIN_ATTACK_DELAYS: [u8; 18] = [1, 0, 0, 0, 0, 3, 0, 0, 1, 0, 3, 3, 3, 3, 4, 4, 1, 5];
pub const FIRE_BEAM_SOUNDS: [u8; 8] = [1, 2, 3, 4, 0, 9, 18, 27];
pub const LINK_SPIN_GRAPHICS_BY_DIR: [u8; 48] = [
    10, 11, 10, 6, 7, 8, 9, 2, 3, 4, 5, 10, 0, 1, 0, 2, 3, 4, 5, 6, 7, 8, 9, 0, 12, 13, 12, 4, 5,
    6, 7, 8, 9, 2, 3, 12, 14, 15, 14, 8, 9, 2, 3, 4, 5, 6, 7, 14,
];
pub const LINK_SPIN_DELAYS: [u8; 12] = [1, 5, 1, 1, 1, 1, 1, 1, 1, 1, 1, 5];
pub const GRAB_WALL_DIRS: [u8; 4] = [4, 8, 1, 2];
pub const GRAB_WALL_ANIM_STEPS: [u8; 7] = [0, 1, 2, 3, 1, 2, 3];
pub const GRAB_WALL_ANIM_TIMER: [u8; 7] = [0, 5, 5, 12, 5, 5, 12];
pub const CAPE_DEPLETION_TIMERS: [u8; 3] = [4, 8, 8];
const BOMBOS_ANIM_DELAYS: [u8; 20] = [5, 5, 5, 5, 5, 5, 5, 5, 3, 3, 3, 3, 3, 7, 1, 1, 1, 1, 1, 13];
const BOMBOS_ANIM_STATES: [u8; 20] = [
    0, 1, 2, 3, 0, 1, 2, 3, 8, 9, 10, 11, 12, 10, 8, 13, 14, 15, 16, 17,
];
const ETHER_ANIM_DELAYS: [u8; 12] = [5, 5, 5, 5, 5, 5, 5, 5, 7, 7, 3, 3];
const ETHER_ANIM_DELAYS_NO_FLASH: [u8; 12] = [5, 5, 5, 5, 5, 5, 5, 5, 7, 7, 24, 24];
const ETHER_ANIM_STATES: [u8; 12] = [0, 1, 2, 3, 0, 1, 2, 3, 4, 5, 6, 7];
const QUAKE_ANIM_DELAYS: [u8; 12] = [5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 19];
const QUAKE_ANIM_STATES: [u8; 12] = [0, 1, 2, 3, 0, 1, 2, 3, 18, 19, 20, 22];
pub const LINK_ITEM_MAGIC_COSTS: [u8; 27] = [
    16, 8, 4, 32, 16, 8, 8, 4, 2, 8, 4, 2, 8, 4, 2, 16, 8, 4, 4, 2, 2, 8, 4, 2, 16, 8, 4,
];
pub const AVOID_JUDDER: [i8; 32] = [
    0, 1, 2, 3, 4, 5, 6, 7, 7, 6, 5, 4, 3, 2, 1, 0, 7, 6, 5, 4, 3, 2, 1, 0, 0, 1, 2, 3, 4, 5, 6, 7,
];
pub const PUSH_BLOCK_TILE_SOLID: [u8; 256] = [
    0, 1, 2, 3, 2, 0, 0, 0, 0, 1, 0, 1, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 1, 1, 1,
    0, 1, 1, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 1, 1, 1, 1,
    0, 1, 1, 1, 1, 1, 1, 1, 0, 1, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    0, 0, 0, 1, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
];

fn add_i8(value: u16, delta: i8) -> u16 {
    value.wrapping_add(delta as i16 as u16)
}

fn recoil_z_velocity(copy: u8, counter: u8) -> u8 {
    let mut velocity = copy >> 1;
    if counter == 1 {
        velocity >>= 1;
    }
    velocity
}

#[inline]
pub const fn bit_sum4(value: u8) -> u8 {
    (value & 1) + ((value >> 1) & 1) + ((value >> 2) & 1) + ((value >> 3) & 1)
}

#[repr(u8)]
pub enum PlayerState {
    Ground = 0,
    FallingIntoHole = 1,
    RecoilWall = 2,
    SpinAttacking = 3,
    Swimming = 4,
    OnMovingPlatform = 5,
    RecoilOther = 6,
    Electrocution = 7,
    Ether = 8,
    Bombos = 9,
    Quake = 10,
    FallOfLeftRightLedge = 12,
    JumpOffLedgeDiag = 14,
    StartDash = 17,
    StopDash = 18,
    Hookshot = 19,
    Mirror = 20,
    HoldUpItem = 21,
    AsleepInBed = 22,
    PermaBunny = 23,
    ReceivingEther = 25,
    ReceivingBombos = 26,
    Praying = 27,
    TempBunny = 28,
    PullForRupees = 29,
    SpinAttackMotion = 30,
}

pub trait PlayerRuntime {
    /// Called when the player digs with a borrowed shovel.
    fn dig_for_prize(&mut self, _game: &mut Game<'_>) {}
    /// Called when the player digs where the quest has buried something.
    fn dig_up_buried_item(&mut self, _game: &mut Game<'_>) {}
    fn set_and_save_visited_quadrant_flags(&mut self, _game: &mut Game<'_>) {}
    fn dungeon_flag_room_data_quadrants(&mut self, _game: &mut Game<'_>) {}
    fn overworld_get_pit_destination(&mut self, _game: &mut Game<'_>) {}
    fn take_damage_from_pit(&mut self, _game: &mut Game<'_>) {}
    fn link_cel_main(&mut self, _game: &mut Game<'_>) {}
    fn follower_initialize(&mut self, _game: &mut Game<'_>) {}
    fn dungeon_start_inter_room_transition(&mut self, _game: &mut Game<'_>, _direction: u8) {}
    fn adjust_quadrant_and_camera(&mut self, _game: &mut Game<'_>, _direction: u8) {}
    fn load_gear_palettes_bunny(&mut self, _game: &mut Game<'_>) {}
    fn ancilla_add_gravestone(&mut self, _game: &mut Game<'_>) {}
    fn ancilla_add_dash_tremor(&mut self, _game: &mut Game<'_>) {}
    fn prepare_apply_rumble_to_sprites(&mut self, _game: &mut Game<'_>) {}
    fn mirror_save_room_data(&mut self, _game: &mut Game<'_>) {}
    fn ancilla_move_y(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn ancilla_move_x(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn ancilla_move_z(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn ancilla_check_link_collision(&mut self, _game: &mut Game<'_>, _k: usize, _kind: u8) -> bool {
        false
    }
    fn ancilla_check_tile_collision_class2(&mut self, _game: &mut Game<'_>, _k: usize) -> bool {
        false
    }
    fn ancilla_sfx2_pan(&mut self, _game: &mut Game<'_>, _k: usize, _sound: u8) {}
    fn ancilla_sfx3_pan(&mut self, _game: &mut Game<'_>, _k: usize, _sound: u8) {}
    fn sprite_nullify_hookshot_drag(&mut self, _game: &mut Game<'_>) {}
    fn overworld_do_map_update_32x32_b(&mut self, _game: &mut Game<'_>) {}
    fn tile_detect_movement_vertical_slopes(&mut self, _game: &mut Game<'_>, _direction: u8) {}
    fn tile_detect_movement_horizontal_slopes(&mut self, _game: &mut Game<'_>, _direction: u8) {}
    fn tile_detect_movement_x(&mut self, _game: &mut Game<'_>, _direction: u8) {}
    fn tile_detect_movement_y(&mut self, _game: &mut Game<'_>, _direction: u8) {}
    fn player_tile_detect_nearby(&mut self, _game: &mut Game<'_>) {}
    fn tile_detect_reset_state(&mut self, _game: &mut Game<'_>) {}
    fn tile_detection_execute(&mut self, _game: &mut Game<'_>, _x: u16, _y: u16, _bits: u8) {}
    fn handle_item_tile_action_overworld(&mut self, _game: &mut Game<'_>, _x: u16, _y: u16) -> u8 {
        0
    }
    fn tile_detect_execute_inner(
        &mut self,
        _game: &mut Game<'_>,
        _tile: u8,
        _arg1: u8,
        _arg2: u8,
        _arg3: bool,
    ) {
    }
    fn enhanced_features0(&self) -> u32 {
        0
    }
    fn ancilla_add_splash(&mut self, _game: &mut Game<'_>, _type_: u8, _arg: u8) -> bool {
        false
    }
    fn handle_nudging_in_a_door(&mut self, _game: &mut Game<'_>, _speed: i8) {}
    fn ancilla_sfx2_near(&mut self, _game: &mut Game<'_>, _sound: u8) -> u8 {
        0
    }
    fn ancilla_sfx3_near(&mut self, _game: &mut Game<'_>, _sound: u8) {}
    fn dungeon_delete_rupee_tile(&mut self, _game: &mut Game<'_>, _x: u16, _y: u16) {}
    fn open_chest_for_item(&mut self, _game: &mut Game<'_>, _tile_type: u16) {}
    fn draw_push_block_cel(&mut self, _game: &mut Game<'_>, _x: i16, _y: i16, _character: u8) {}
    fn overworld_smash_rock_pile(
        &mut self,
        _game: &mut Game<'_>,
        _second: bool,
    ) -> Option<(u8, u16, u16)> {
        None
    }
    fn sprite_spawn_immediately_smashed_terrain(
        &mut self,
        _game: &mut Game<'_>,
        _kind: u8,
        _x: u16,
        _y: u16,
    ) {
    }
    fn ancilla_add_ether_spell(&mut self, _game: &mut Game<'_>, _type_: u8, _arg: u8) {}
    fn ancilla_add_bombos_spell(&mut self, _game: &mut Game<'_>, _type_: u8, _arg: u8) {}
    fn ancilla_add_quake_spell(&mut self, _game: &mut Game<'_>, _type_: u8, _arg: u8) {}
    fn ancilla_add_cape_poof(&mut self, _game: &mut Game<'_>, _type_: u8, _arg: u8) {}
    fn link_zap_handle_mosaic(&mut self, _game: &mut Game<'_>) {}
    fn palette_electro_themed_gear(&mut self, _game: &mut Game<'_>) {}
    fn player_set_custom_mosaic_level(&mut self, _game: &mut Game<'_>, _level: u8) {}
    fn ancilla_add_item_receipt(
        &mut self,
        _game: &mut Game<'_>,
        _type_: u8,
        _arg: u8,
        _chest_position: i32,
    ) {
    }
    fn hud_refresh_icon(&mut self, _game: &mut Game<'_>) {}
    fn ancilla_add_blanket(&mut self, _game: &mut Game<'_>, _type_: u8) {}
    fn ancilla_add_snoring(&mut self, _game: &mut Game<'_>, _type_: u8, _arg: u8) {}
    fn ancilla_add(&mut self, _game: &mut Game<'_>, _type_: u8, _arg: u8) -> Option<usize> {
        None
    }
    fn decode_animated_sprite_tile_variable(&mut self, _game: &mut Game<'_>, _tile: u8) {}
    fn ancilla_set_xy(&mut self, _game: &mut Game<'_>, _k: usize, _x: u16, _y: u16) {}
    fn ancilla_terminate_select_interactives(&mut self, _game: &mut Game<'_>, _arg: u8) {}
    fn ancilla_add_bomb(&mut self, _game: &mut Game<'_>, _type_: u8, _arg: u8) {}
    fn release_fairy(&mut self, _game: &mut Game<'_>) -> bool {
        false
    }
    fn release_bee_from_bottle(&mut self, _game: &mut Game<'_>, _index: usize) -> bool {
        false
    }
    fn hud_rebuild(&mut self, _game: &mut Game<'_>) {}
    fn ancilla_add_magic_powder(&mut self, _game: &mut Game<'_>, _type_: u8, _arg: u8) {}
    fn dungeon_light_torch(&mut self, _game: &mut Game<'_>) {}
    fn ancilla_add_lamp_flame(&mut self, _game: &mut Game<'_>, _type_: u8, _arg: u8) {}
    fn ancilla_add_exploding_landmark(&mut self, _game: &mut Game<'_>, _type_: u8, _arg: u8) {}
    fn ancilla_add_duck_take_off(&mut self, _game: &mut Game<'_>, _type_: u8, _arg: u8) {}
    fn dungeon_get_tele_msg(&mut self, _game: &mut Game<'_>, _room: u16) -> u16 {
        0
    }
    fn overworld_get_sign_text(&mut self, _game: &mut Game<'_>, _screen: u16) -> u16 {
        0
    }
    fn tile_check_for_mirror_bonk(&mut self, _game: &mut Game<'_>) {}
    fn load_follower_graphics(&mut self, _game: &mut Game<'_>) {}
    fn ancilla_add_vanishing_character(&mut self, _game: &mut Game<'_>, _type_: u8, _arg: u8) {}
    fn ancilla_add_bunny_poof(&mut self, _game: &mut Game<'_>, _type_: u8, _arg: u8) {}
    fn ancilla_add_fire_rod_shot(&mut self, _game: &mut Game<'_>, _type_: u8, _arg: u8) {}
    fn ancilla_add_ice_rod_shot(&mut self, _game: &mut Game<'_>, _type_: u8, _arg: u8) {}
    fn ancilla_add_arrow(
        &mut self,
        _game: &mut Game<'_>,
        _type_: u8,
        _direction: u8,
        _arg: u8,
        _x: u16,
        _y: u16,
    ) -> Option<usize> {
        None
    }
    fn ancilla_add_boomerang(&mut self, _game: &mut Game<'_>, _type_: u8, _arg: u8) -> i32 {
        -1
    }
    fn ancilla_add_hit_stars(&mut self, _game: &mut Game<'_>, _type_: u8, _arg: u8) {}
    fn overworld_read_tile_attribute(&mut self, _game: &mut Game<'_>, _x: u16, _y: u16) -> u8 {
        0
    }
    fn sprite_spawn_small_splash(&mut self, _game: &mut Game<'_>, _arg: u8) -> Option<usize> {
        None
    }
    fn sprite_set_x(&mut self, _game: &mut Game<'_>, _slot: usize, _x: u16) {}
    fn sprite_set_y(&mut self, _game: &mut Game<'_>, _slot: usize, _y: u16) {}
    fn ancilla_add_somaria_block(&mut self, _game: &mut Game<'_>, _type_: u8, _arg: u8) -> bool {
        false
    }
    fn random_number(&mut self, _game: &mut Game<'_>) -> u8 {
        0
    }
    fn sprite_spawn_dynamically(
        &mut self,
        _game: &mut Game<'_>,
        _source: usize,
        _kind: u8,
    ) -> Option<usize> {
        None
    }
    fn sprite_sfx3_with_pan(&mut self, _game: &mut Game<'_>, _slot: usize, _sound: u8) {}
    fn current_item_button_override(
        &mut self,
        _game: &mut Game<'_>,
    ) -> Option<(u8, Option<u8>, bool)> {
        None
    }
    fn add_sword_beam(&mut self, _game: &mut Game<'_>, _arg: u8) {}
    fn calculate_sfx_pan(&mut self, _game: &mut Game<'_>) -> u8 {
        0
    }
    fn calculate_sword_hit_box(&mut self, _game: &mut Game<'_>) {}
    fn ancilla_spawn_sword_charge_sparkle(&mut self, _game: &mut Game<'_>) {}
    fn ancilla_add_charged_spin_attack_sparkle(&mut self, _game: &mut Game<'_>) {}
    fn ancilla_add_wall_tap_spark(&mut self, _game: &mut Game<'_>, _type_: u8, _arg: u8) {}
    fn tile_detect_sword_swing_deep_in_door(&mut self, _game: &mut Game<'_>, _doorway: u8) {}
    fn ancilla_add_sword_swing_sparkle(&mut self, _game: &mut Game<'_>, _type_: u8, _arg: u8) {}
    fn ancilla_add_spin_attack_init_spark(&mut self, _game: &mut Game<'_>, _type_: u8, _arg: u8) {}
    fn ancilla_add_dash_dust(
        &mut self,
        _game: &mut Game<'_>,
        _charging: bool,
        _type_: u8,
        _arg: u8,
    ) {
    }
    fn dungeon_is_pit_that_hurts_player(&mut self, _game: &mut Game<'_>) -> bool {
        false
    }
    fn liftable_probe_offset(&self, _direction: usize) -> (i8, i8) {
        (0, 0)
    }
    fn dungeon_check_for_liftable_tile(&mut self, _game: &mut Game<'_>) -> u8 {
        0xff
    }
    fn open_chest(&mut self, _game: &mut Game<'_>, _tile: u8) -> Option<(u8, i32)> {
        None
    }
    /// Uses a tool in the quest's own way. False leaves it to the engine.
    fn use_quest_tool(&mut self, _game: &mut Game<'_>, _tool: u8) -> bool {
        false
    }
    fn receipt_item_present(&self, game: &Game<'_>, _item: u8) -> bool {
        // Preserve the old hook default (address0), not the native item rule.
        game.get_u8(at::WORK) != 0
    }
    fn lift_and_replace_tile(&mut self, _game: &mut Game<'_>, _indoors: bool) -> (u8, u16, u16) {
        (0xff, 0, 0)
    }
    fn sprite_spawn_throwable_terrain(
        &mut self,
        _game: &mut Game<'_>,
        _kind: usize,
        _x: u16,
        _y: u16,
    ) {
    }
    fn ancilla_add_falling_prize(&mut self, _game: &mut Game<'_>, _type_: u8, _arg: u8, _arg2: u8) {
    }
    fn load_actual_gear_palettes(&mut self, _game: &mut Game<'_>) {}
    fn main_show_text_message(&mut self, _game: &mut Game<'_>) {}
}

pub struct Player<'a, 'r, R: PlayerRuntime> {
    pub game: &'a mut Game<'r>,
    pub runtime: &'a mut R,
    pub applied_movement_to_camera: bool,
}

impl<R: PlayerRuntime> Player<'_, '_, R> {
    fn inc8(&mut self, a: Field) -> u8 {
        let v = self.game.get_u8(a).wrapping_add(1);
        self.game.set_u8(a, v);
        v
    }
    pub fn dungeon_handle_layer_change(&mut self) {
        self.game.set_u8(at::LINK_IS_ON_LOWER_LEVEL_MIRROR, 1);
        if self.game.get_u8(at::KIND_OF_IN_ROOM_STAIRCASE) == 0 {
            // One floor down.
            self.game.set_u8(
                at::DUNGEON_ROOM_INDEX,
                self.game.get_u8(at::DUNGEON_ROOM_INDEX).wrapping_add(16),
            );
        }
        if self.game.get_u8(at::KIND_OF_IN_ROOM_STAIRCASE) != 2 {
            self.game.set_u8(at::LINK_IS_ON_LOWER_LEVEL, 1)
        }
        self.game.set_u8(at::ABOUT_TO_JUMP_OFF_LEDGE, 0);
        self.runtime.set_and_save_visited_quadrant_flags(self.game)
    }
    pub fn cache_camera_properties(&mut self) {
        const WORDS: [(Field, Field); 13] = [
            (at::BACK_SCROLL_X_CACHED, at::BACK_SCROLL_X),
            (at::BACK_SCROLL_Y_CACHED, at::BACK_SCROLL_Y),
            (at::LINK_Y_COORD_CACHED, at::LINK_Y_COORD),
            (at::LINK_X_COORD_CACHED, at::LINK_X_COORD),
            (at::ROOM_SCROLL_VARS_Y_FRONT_CACHED, at::ROOM_BOUNDS_Y),
            (
                at::ROOM_SCROLL_VARS_Y_BACK_CACHED,
                at::ROOM_BOUNDS_Y.at(0x4),
            ),
            (at::ROOM_SCROLL_VARS_X_FRONT_CACHED, at::ROOM_BOUNDS_X),
            (
                at::ROOM_SCROLL_VARS_X_BACK_CACHED,
                at::ROOM_BOUNDS_X.at(0x4),
            ),
            (at::UP_DOWN_SCROLL_TARGET_CACHED, at::UP_DOWN_SCROLL_TARGET),
            (
                at::UP_DOWN_SCROLL_TARGET_END_CACHED,
                at::UP_DOWN_SCROLL_TARGET_END,
            ),
            (
                at::LEFT_RIGHT_SCROLL_TARGET_CACHED,
                at::LEFT_RIGHT_SCROLL_TARGET,
            ),
            (
                at::LEFT_RIGHT_SCROLL_TARGET_END_CACHED,
                at::LEFT_RIGHT_SCROLL_TARGET_END,
            ),
            (
                at::CAMERA_Y_COORD_SCROLL_LOW_CACHED,
                at::CAMERA_Y_COORD_SCROLL_LOW,
            ),
        ];
        for (dst, src) in WORDS {
            self.game.set_u16(dst, self.game.get_u16(src))
        }
        self.game.set_u16(
            at::CAMERA_X_COORD_SCROLL_LOW_CACHED,
            self.game.get_u16(at::CAMERA_X_COORD_SCROLL_LOW),
        );
        for (dst, src) in [
            (at::QUADRANT_FULLSIZE_X_CACHED, at::QUADRANT_FULLSIZE_X),
            (at::QUADRANT_FULLSIZE_Y_CACHED, at::QUADRANT_FULLSIZE_Y),
            (at::LINK_QUADRANT_X_CACHED, at::LINK_QUADRANT_X),
            (at::LINK_QUADRANT_Y_CACHED, at::LINK_QUADRANT_Y),
            (at::LINK_DIRECTION_FACING_CACHED, at::LINK_DIRECTION_FACING),
            (
                at::LINK_IS_ON_LOWER_LEVEL_CACHED,
                at::LINK_IS_ON_LOWER_LEVEL,
            ),
            (
                at::LINK_IS_ON_LOWER_LEVEL_MIRROR_CACHED,
                at::LINK_IS_ON_LOWER_LEVEL_MIRROR,
            ),
            (at::IS_STANDING_IN_DOORWAY_CAHED, at::IS_STANDING_IN_DOORWAY),
            (at::DUNG_CUR_FLOOR_CACHED, at::DUNG_CUR_FLOOR),
        ] {
            self.game.set_u8(dst, self.game.get_u8(src))
        }
    }
    pub fn check_ability_to_swim(&mut self) {
        if self.game.get_u8(at::LINK_IS_BUNNY_MIRROR) == 0 && self.game.player().flippers() != 0 {
            return;
        }
        if self.game.hero_keeps_shape() {
            self.game.set_u8(at::LINK_IS_BUNNY_MIRROR, 0)
        }
        self.game.set_u8(at::LINK_VISIBILITY_STATUS, 0xc);
        self.game.set_u8(
            at::SUBMODULE_INDEX,
            if self.game.get_u8(at::PLAYER_IS_INDOORS) != 0 {
                20
            } else {
                42
            },
        )
    }
    pub fn link_main(&mut self) {
        self.game
            .set_u16(at::LINK_X_COORD_PREV, self.game.player().x());
        self.game
            .set_u16(at::LINK_Y_COORD_PREV, self.game.player().y());
        self.game.set_u8(at::FLAG_UNK1, 0);
        if self.game.get_u8(at::FLAG_IS_LINK_IMMOBILIZED) == 0 {
            self.link_control_handler()
        }
        self.handle_somaria_and_graves()
    }
    pub fn handle_somaria_and_graves(&mut self) {
        if self.game.get_u8(at::PLAYER_IS_INDOORS) == 0
            && self.game.get_u8(at::LINK_SOMETHING_WITH_HOOKSHOT) != 0
        {
            for k in (0..5).rev() {
                if self.game.get_u8(at::ANCILLA_TYPE + k) == 0x24 {
                    self.gravestone_move(k)
                }
            }
        }
        for k in (0..5).rev() {
            if self.game.get_u8(at::ANCILLA_TYPE + k) == 0x2c {
                self.somaria_block_handle_player_interaction(k);
                return;
            }
        }
    }

    pub fn somaria_block_handle_player_interaction(&mut self, k: usize) {
        const YV: [i8; 4] = [-40, 40, 0, 0];
        const XV: [i8; 4] = [0, 0, -40, 40];
        const ZV: [u8; 4] = [48, 24, 16, 8];
        self.game.set_u8(at::CUR_OBJECT_INDEX, k as u8);
        if self.game.get_u8(at::ANCILLA_G + k) != 0 {
            return;
        }
        if self.game.get_u8(at::ANCILLA_H + k) == 0 {
            let z = self.game.get_u8(at::ANCILLA_Z + k);
            if self.game.get_u8(at::LINK_AUXILIARY_STATE) != 0
                || self.game.get_u8(at::LINK_STATE_BITS) & 1 != 0
                || !matches!(z, 0 | 0xff)
                || self.game.get_u8(at::ANCILLA_K + k) != 0
                || self.game.get_u8(at::ANCILLA_L + k) != 0
            {
                return;
            }
            let input = self.game.get_u8(at::BUTTONS_HELD) & 0xf;
            if input == 0 {
                self.game.set_u8(at::ANCILLA_ARR3 + k, 0);
                self.game.set_u8(at::BITMASK_OF_DRAGSTATE, 0);
                self.game.set_u8(at::ANCILLA_A + k, 0xff);
                if self.game.get_u8(at::LINK_IS_RUNNING) == 0 {
                    self.game.set_u8(at::LINK_SPEED_SETTING, 0);
                    return;
                }
            } else if input == self.game.get_u8(at::ANCILLA_ARR3 + k) {
                if self.game.get_u8(at::LINK_SPEED_SETTING) == 18 {
                    self.game.set_u8(
                        at::BITMASK_OF_DRAGSTATE,
                        self.game.get_u8(at::BITMASK_OF_DRAGSTATE) | 0x81,
                    );
                }
            } else {
                self.game.set_u8(at::ANCILLA_ARR3 + k, input);
                self.game.set_u8(at::LINK_SPEED_SETTING, 0);
            }
            if !self.runtime.ancilla_check_link_collision(self.game, k, 4)
                || self.game.get_u8(at::ANCILLA_FLOOR + k)
                    != self.game.get_u8(at::LINK_IS_ON_LOWER_LEVEL)
            {
                return;
            }
            if self.game.get_u8(at::LINK_IS_RUNNING) == 0
                || self.game.get_u8(at::LINK_DASH_CTR) == 64
            {
                self.game.set_u8(at::ANCILLA_X_VEL + k, 0);
                self.game.set_u8(at::ANCILLA_Y_VEL + k, 0);
                self.game.set_u8(at::ANCILLA_ARR3 + k, input);
                if input & 3 != 0 {
                    self.game.set_u8(
                        at::ANCILLA_X_VEL + k,
                        if input & 1 != 0 { 16 } else { 0xf0 },
                    );
                    self.game
                        .set_u8(at::ANCILLA_DIR + k, if input & 1 != 0 { 3 } else { 2 });
                } else {
                    self.game.set_u8(
                        at::ANCILLA_Y_VEL + k,
                        if input & 8 != 0 { 0xf0 } else { 16 },
                    );
                    self.game
                        .set_u8(at::ANCILLA_DIR + k, if input & 8 != 0 { 0 } else { 1 });
                }
                if self.game.player().actual_velocity_y() == 0
                    || self.game.player().actual_velocity_x() == 0
                {
                    if !self
                        .runtime
                        .ancilla_check_tile_collision_class2(self.game, k)
                    {
                        self.runtime.ancilla_move_y(self.game, k);
                        self.runtime.ancilla_move_x(self.game, k);
                        let a = self.game.get_u8(at::ANCILLA_A + k).wrapping_add(1);
                        self.game.set_u8(at::ANCILLA_A + k, a);
                        if self.game.get_u8(at::LINK_STATE_BITS) & 0x80 == 0 && a & 7 == 0 {
                            self.runtime.ancilla_sfx2_pan(self.game, k, 0x22);
                        }
                    }
                    self.game.set_u8(at::BITMASK_OF_DRAGSTATE, 0x81);
                    self.game.set_u8(at::LINK_SPEED_SETTING, 0x12);
                }
                self.runtime.sprite_nullify_hookshot_drag(self.game);
                return;
            }
            if self.game.get_u8(at::FLAG_IS_ANCILLA_TO_PICK_UP) == (k + 1) as u8 {
                self.game.set_u8(at::FLAG_IS_ANCILLA_TO_PICK_UP, 0);
            }
            self.link_cancel_dash();
            self.runtime.ancilla_sfx3_pan(self.game, k, 0x32);
            let d = usize::from(self.game.player().facing() >> 1);
            self.game.set_u8(at::ANCILLA_DIR + k, d as u8);
            self.game.set_u8(at::ANCILLA_Y_VEL + k, YV[d] as u8);
            self.game.set_u8(at::ANCILLA_X_VEL + k, XV[d] as u8);
            self.game.set_u8(at::ANCILLA_Z_VEL + k, 48);
            self.game.set_u8(at::ANCILLA_H + k, 1);
            self.game.set_u8(at::ANCILLA_Z + k, 0);
        }
        self.game.set_u8(
            at::ANCILLA_Z_VEL + k,
            self.game.get_u8(at::ANCILLA_Z_VEL + k).wrapping_sub(2),
        );
        self.runtime.ancilla_move_y(self.game, k);
        self.runtime.ancilla_move_x(self.game, k);
        self.runtime.ancilla_move_z(self.game, k);
        let z = self.game.get_u8(at::ANCILLA_Z + k);
        if z != 0 && z < 252 {
            return;
        }
        self.runtime.ancilla_sfx2_pan(self.game, k, 0x21);
        self.game.set_u8(at::ANCILLA_Z + k, 0);
        let phase = self.game.get_u8(at::ANCILLA_H + k);
        self.game.set_u8(at::ANCILLA_H + k, phase.wrapping_add(1));
        if phase == 3 {
            self.game.set_u8(at::ANCILLA_ARR4 + k, 0);
            self.game.set_u8(at::ANCILLA_H + k, 0);
        } else {
            self.game
                .set_u8(at::ANCILLA_Z_VEL + k, ZV[usize::from(phase - 1)]);
            self.game.set_u8(
                at::ANCILLA_Y_VEL + k,
                (self.game.get_u8(at::ANCILLA_Y_VEL + k) as i8 / 2) as u8,
            );
            self.game.set_u8(
                at::ANCILLA_X_VEL + k,
                (self.game.get_u8(at::ANCILLA_X_VEL + k) as i8 / 2) as u8,
            );
        }
    }

    pub fn sprite_dungeon_draw_single_push_block(&mut self, index: u8) {
        const KIND: [u8; 9] = [0, 1, 2, 3, 4, 0, 0, 0, 0];
        const CHARACTER: [u8; 4] = [0xc, 0xc, 0xc, 0xff];
        let slot = usize::from(index >> 1);
        let y = u16::from_le_bytes([
            self.game.get_u16(at::PUSHEDBLOCKS_Y_LO + slot * 2) as u8,
            self.game.get_u16(at::PUSHEDBLOCKS_Y_HI + slot * 2) as u8,
        ])
        .wrapping_sub(self.game.get_u16(at::BACK_SCROLL_Y).wrapping_add(1));
        let x = u16::from_le_bytes([
            self.game.get_u16(at::PUSHEDBLOCKS_X_LO + slot * 2) as u8,
            self.game.get_u16(at::PUSHEDBLOCKS_X_HI + slot * 2) as u8,
        ])
        .wrapping_sub(self.game.get_u16(at::BACK_SCROLL_X));
        let character = CHARACTER
            [usize::from(KIND[usize::from(self.game.get_u8(at::PUSHEDBLOCKS_SOME_INDEX))])];
        if character != 0xff {
            self.runtime
                .draw_push_block_cel(self.game, x as i16, y as i16, character);
        }
    }

    pub fn gravestone_move(&mut self, k: usize) {
        if self.game.get_u8(at::SUBMODULE_INDEX) != 0 {
            return;
        }
        self.game.set_u8(at::ANCILLA_Y_VEL + k, (-8i8) as u8);
        self.runtime.ancilla_move_y(self.game, k);
        self.gravestone_act_as_barrier(k);
        let target = u16::from_be_bytes([
            self.game.get_u8(at::ANCILLA_B + k),
            self.game.get_u8(at::ANCILLA_A + k),
        ]);
        let current = u16::from_le_bytes([
            self.game.get_u8(at::ANCILLA_Y_LO + k),
            self.game.get_u8(at::ANCILLA_Y_HI + k),
        ]);
        if current >= target {
            return;
        }
        self.game.set_u8(at::ANCILLA_TYPE + k, 0);
        self.game.set_u8(at::LINK_SOMETHING_WITH_HOOKSHOT, 0);
        self.game.set_u8(
            at::BITMASK_OF_DRAGSTATE,
            self.game.get_u8(at::BITMASK_OF_DRAGSTATE) & !4,
        );
        let starting_address = u16::from_le_bytes([
            self.game.get_u8(at::DOOR_DEBRIS_Y + k),
            self.game.get_u8(at::DOOR_DEBRIS_X + k),
        ]);
        self.game.set_u16(at::SCRATCH_B, starting_address);
        self.game
            .set_u16(at::BIG_ROCK_STARTING_ADDRESS, starting_address);
        self.game.set_u16(
            at::DOOR_OPEN_CLOSED_COUNTER,
            match starting_address {
                0x532 => 0x48,
                0x488 => 0x60,
                _ => 0x40,
            },
        );
        self.runtime.overworld_do_map_update_32x32_b(self.game)
    }

    pub fn gravestone_act_as_barrier(&mut self, k: usize) {
        let x = u16::from_le_bytes([
            self.game.get_u8(at::ANCILLA_X_LO + k),
            self.game.get_u8(at::ANCILLA_X_HI + k),
        ]);
        let y = u16::from_le_bytes([
            self.game.get_u8(at::ANCILLA_Y_LO + k),
            self.game.get_u8(at::ANCILLA_Y_HI + k),
        ]);
        let right = x.wrapping_add(0x20);
        let bottom = y.wrapping_add(0x18);
        let link_x = self.game.player().x().wrapping_add(8);
        let link_y = self.game.player().y().wrapping_add(8);
        if link_y >= y && link_y < bottom && link_x >= x && link_x < right {
            let displacement = link_y.abs_diff(bottom);
            self.game
                .set_player_y(self.game.player().y().wrapping_add(displacement));
            self.game.set_player_velocity_y(
                self.game
                    .player()
                    .velocity_y()
                    .wrapping_add(displacement as u8),
            );
            self.game.set_u8(
                at::BITMASK_OF_DRAGSTATE,
                self.game.get_u8(at::BITMASK_OF_DRAGSTATE) | 4,
            )
        }
        if self.game.player().facing() != 0 {
            self.game
                .set_player_facing(self.game.player().facing() & !4)
        }
    }

    pub fn ancilla_add_cane_of_byrna_init_spark(&mut self, type_: u8, arg: u8) {
        for k in (0..5).rev() {
            if self.game.get_u8(at::ANCILLA_TYPE + k) == 0x31 {
                self.game.set_u8(at::ANCILLA_TYPE + k, 0)
            }
        }
        if let Some(k) = self.runtime.ancilla_add(self.game, type_, arg) {
            self.game.set_u8(at::ANCILLA_ITEM_TO_LINK + k, 0);
            self.game.set_u8(at::ANCILLA_AUX_TIMER + k, 9);
            self.game.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 1);
            self.game.set_u8(at::ANCILLA_ARR3 + k, 2)
        }
    }

    pub fn ancilla_add_shovel_dirt(&mut self, type_: u8, arg: u8) {
        if let Some(k) = self.runtime.ancilla_add(self.game, type_, arg) {
            self.game.set_u8(at::ANCILLA_ITEM_TO_LINK + k, 0);
            self.game.set_u8(at::ANCILLA_TIMER + k, 20);
            let x = self.game.player().x();
            let y = self.game.player().y();
            self.runtime.ancilla_set_xy(self.game, k, x, y)
        }
    }

    pub fn ancilla_add_hookshot(&mut self, type_: u8, arg: u8) {
        const Y_VELOCITY: [i8; 4] = [-64, 64, 0, 0];
        const X_VELOCITY: [i8; 4] = [0, 0, -64, 64];
        const Y_OFFSET: [i8; 4] = [4, 20, 8, 8];
        const X_OFFSET: [i8; 4] = [0, 0, -4, 11];
        let Some(k) = self.runtime.ancilla_add(self.game, type_, arg) else {
            return;
        };
        self.game.set_u8(at::ANCILLA_AUX_TIMER + k, 3);
        self.game.set_u8(at::ANCILLA_ITEM_TO_LINK + k, 0);
        self.game.set_u8(at::ANCILLA_STEP + k, 0);
        self.game.set_u8(at::ANCILLA_L + k, 0);
        self.game.set_u8(at::RELATED_TO_HOOKSHOT, 0);
        self.game.set_u8(at::HOOKSHOT_EFFECT_INDEX, k as u8);
        self.game.set_u8(at::ANCILLA_K + k, 0);
        self.game.set_u8(at::ANCILLA_G + k, 0xff);
        self.game.set_u8(at::ANCILLA_ARR1 + k, 0);
        self.game.set_u8(at::ANCILLA_TIMER + k, 0);
        let direction = usize::from(self.game.player().facing() >> 1);
        self.game.set_u8(at::ANCILLA_DIR + k, direction as u8);
        self.game
            .set_u8(at::ANCILLA_X_VEL + k, X_VELOCITY[direction] as u8);
        self.game
            .set_u8(at::ANCILLA_Y_VEL + k, Y_VELOCITY[direction] as u8);
        let x = add_i8(self.game.player().x(), X_OFFSET[direction]);
        let y = add_i8(self.game.player().y(), Y_OFFSET[direction]);
        self.runtime.ancilla_set_xy(self.game, k, x, y)
    }

    pub fn reset_some_things_after_death(&mut self, speed: u8) {
        for address in [
            at::LINK_IS_IN_DEEP_WATER,
            at::LINK_ON_CONVEYOR_BELT,
            at::MOVE_CHECK_FLAGS,
            at::FLAG_IS_LINK_IMMOBILIZED,
            at::PALETTE_SWAP_FLAG,
            at::PLAYER_UNK1,
            at::LINK_GIVE_DAMAGE,
            at::LINK_ACTUAL_VEL_Y,
            at::LINK_ACTUAL_VEL_X,
            at::LINK_ACTUAL_VEL_Z,
            at::LINK_Z_COORD,
            at::DRAW_WATER_RIPPLES_OR_GRASS,
            at::LEFT_CONVEYOR_BITS,
            at::COUNTDOWN_FOR_BLINK,
            at::LINK_PLAYER_HANDLER_STATE,
            at::LINK_VISIBILITY_STATUS,
        ] {
            self.game.set_u8(address, 0)
        }
        self.game.set_u8(at::LINK_SPEED_SETTING, speed);
        self.runtime
            .ancilla_terminate_select_interactives(self.game, 0);
        self.link_reset_properties_a()
    }

    pub fn link_item_bombs(&mut self) {
        if self.game.get_u8(at::IS_STANDING_IN_DOORWAY) != 0
            || self
                .game
                .quest()
                .bomb_follower(self.game.get_u8(at::FOLLOWER_INDICATOR))
            || !self.check_y_button_press()
        {
            return;
        }
        self.game.set_u8(
            at::BUTTON_MASK_B_Y,
            self.game.get_u8(at::BUTTON_MASK_B_Y) & !0x40,
        );
        let count = if self.runtime.enhanced_features0() & 512 != 0 {
            3
        } else {
            1
        };
        self.runtime.ancilla_add_bomb(self.game, 7, count);
        self.game.set_u8(at::LINK_ITEM_IN_HAND, 0)
    }

    pub fn link_item_bottle(&mut self) {
        if !self.check_y_button_press() {
            return;
        }
        self.game.set_u8(
            at::BUTTON_MASK_B_Y,
            self.game.get_u8(at::BUTTON_MASK_B_Y) & !0x40,
        );
        let index = usize::from(self.game.get_u8(at::LINK_ITEM_BOTTLE_INDEX).wrapping_sub(1));
        let contents = self.game.get_u8(at::LINK_BOTTLE_INFO + index);
        if contents == 0 {
            return;
        }
        let health = self.game.amount(Amount::Health);
        let healthy = self.game.amount(Amount::MaxHealth) == health;
        let full_of_magic = self.game.amount(Amount::Magic) == self.game.magic_limit();
        let fail = match contents {
            0..=2 => true,
            3 if healthy => true,
            4 if full_of_magic => true,
            5 if healthy && full_of_magic => true,
            3..=5 => {
                self.game.set_u8(at::LINK_BOTTLE_INFO + index, 2);
                self.game.set_u8(at::LINK_ITEM_IN_HAND, 0);
                self.game.set_u8(
                    at::SUBMODULE_INDEX,
                    match contents {
                        3 => 4,
                        4 => 8,
                        _ => 9,
                    },
                );
                self.game.set_u8(
                    at::SAVED_MODULE_FOR_MENU,
                    self.game.get_u8(at::MAIN_MODULE_INDEX),
                );
                self.game.set_u8(at::MAIN_MODULE_INDEX, 14);
                self.game.set_u8(at::ANIMATE_HEART_REFILL_COUNTDOWN, 7);
                self.runtime.hud_rebuild(self.game);
                false
            }
            6 => {
                self.game.set_u8(at::LINK_ITEM_IN_HAND, 0);
                if !self.runtime.release_fairy(self.game) {
                    true
                } else {
                    self.game.set_u8(at::LINK_BOTTLE_INFO + index, 2);
                    self.runtime.hud_rebuild(self.game);
                    false
                }
            }
            7 | 8 => {
                if !self.runtime.release_bee_from_bottle(self.game, index) {
                    true
                } else {
                    self.game.set_u8(at::LINK_BOTTLE_INFO + index, 2);
                    self.runtime.hud_rebuild(self.game);
                    false
                }
            }
            _ => false,
        };
        if fail {
            self.runtime.ancilla_sfx2_near(self.game, 60);
        }
    }

    pub fn link_item_lamp(&mut self) {
        if self.game.get_u8(at::IS_STANDING_IN_DOORWAY) != 0 || !self.check_y_button_press() {
            return;
        }
        if self.game.get_u8(at::LINK_ITEM_TORCH) != 0 && self.link_check_magic_cost(6) {
            self.runtime.ancilla_add_magic_powder(self.game, 0x1a, 0);
            self.runtime.dungeon_light_torch(self.game);
            self.runtime.ancilla_add_lamp_flame(self.game, 0x2f, 2)
        }
        self.game.set_u8(at::LINK_ITEM_IN_HAND, 0);
        self.game.set_u8(at::BUTTON_MASK_B_Y, 0);
        self.game.set_u8(at::BUTTON_B_FRAMES, 0);
        self.game.set_u8(at::LINK_CANT_CHANGE_DIRECTION, 0)
    }

    pub fn link_item_book(&mut self) {
        if self.game.get_u8(at::BUTTON_MASK_B_Y) & 0x40 != 0
            || self.game.get_u8(at::IS_STANDING_IN_DOORWAY) != 0
            || !self.check_y_button_press()
        {
            return;
        }
        self.game.set_u8(
            at::BUTTON_MASK_B_Y,
            self.game.get_u8(at::BUTTON_MASK_B_Y) & !0x40,
        );
        if self.game.get_u8(at::ABOVE_CLIMBABLE) != 0 {
            self.link_perform_prayer()
        } else {
            self.runtime.ancilla_sfx2_near(self.game, 60);
        }
    }

    pub fn link_item_powder(&mut self) {
        const ANIMATION_DELAYS: [u8; 10] = [2, 1, 1, 3, 2, 2, 2, 2, 6, 0];
        if self.game.get_u8(at::BUTTON_MASK_B_Y) & 0x40 == 0 {
            if self.game.get_u8(at::IS_STANDING_IN_DOORWAY) != 0 || !self.check_y_button_press() {
                return;
            }
            if self.game.get_u8(at::LINK_ITEM_MUSHROOM) != 2 {
                self.runtime.ancilla_sfx2_near(self.game, 60);
                self.link_item_powder_finish();
                return;
            }
            if !self.link_check_magic_cost(2) {
                self.link_item_powder_finish();
                return;
            }
            self.game
                .set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, ANIMATION_DELAYS[0]);
            self.game.set_u8(at::PLAYER_HANDLER_TIMER, 0);
            self.game.set_u8(at::LINK_ANIMATION_STEPS, 0);
            self.game.set_u8(
                at::LINK_DIRECTION,
                self.game.get_u8(at::LINK_DIRECTION) & !0xf,
            );
            self.game.set_u8(at::LINK_ITEM_IN_HAND, 0x40)
        }
        for address in [
            at::LINK_X_VEL,
            at::LINK_Y_VEL,
            at::LINK_DIRECTION,
            at::LINK_SUBPIXEL_X,
            at::LINK_SUBPIXEL_Y,
            at::LINK_MOVING_AGAINST_DIAG_TILE,
        ] {
            self.game.set_u8(address, 0)
        }
        let delay = self
            .game
            .get_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK)
            .wrapping_sub(1);
        self.game.set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, delay);
        if (delay as i8) >= 0 {
            return;
        }
        let phase = self.inc8(at::PLAYER_HANDLER_TIMER);
        self.game.set_u8(
            at::LINK_DELAY_TIMER_SPIN_ATTACK,
            ANIMATION_DELAYS[usize::from(phase)],
        );
        if phase == 4 {
            self.runtime.ancilla_add_magic_powder(self.game, 26, 0)
        }
        if phase != 9 {
            return;
        }
        if self.game.get_u8(at::SUBMODULE_INDEX) == 0 {
            self.tile_detect_main_handler(1)
        }
        self.link_item_powder_finish()
    }

    fn link_item_powder_finish(&mut self) {
        self.game.set_u8(at::LINK_ITEM_IN_HAND, 0);
        self.game.set_u8(at::PLAYER_HANDLER_TIMER, 0);
        self.game.set_u8(
            at::BUTTON_MASK_B_Y,
            self.game.get_u8(at::BUTTON_MASK_B_Y) & !0x40,
        )
    }

    pub fn link_item_flute(&mut self) {
        if self.game.get_u8(at::BUTTON_MASK_B_Y) & 0x40 != 0 {
            let countdown = self.game.get_u8(at::FLUTE_COUNTDOWN).wrapping_sub(1);
            self.game.set_u8(at::FLUTE_COUNTDOWN, countdown);
            if countdown != 0 {
                return;
            }
            self.game.set_u8(
                at::BUTTON_MASK_B_Y,
                self.game.get_u8(at::BUTTON_MASK_B_Y) & !0x40,
            )
        }
        if !self.check_y_button_press() {
            return;
        }
        self.game.set_u8(at::FLUTE_COUNTDOWN, 128);
        self.runtime.ancilla_sfx2_near(self.game, 19);
        if self.game.get_u8(at::PLAYER_IS_INDOORS) != 0
            || self.game.get_u16(at::OVERWORLD_SCREEN_INDEX) & 0x40 != 0
            || self.game.get_u8(at::MAIN_MODULE_INDEX) == 11
        {
            return;
        }
        for i in (0..5).rev() {
            if self.game.get_u8(at::ANCILLA_TYPE + i) == 0x27 {
                return;
            }
        }
        if self.game.get_u8(at::LINK_ITEM_FLUTE) == 2 {
            let y = self.game.player().y();
            let x = self.game.player().x();
            let screen = self.game.get_u16(at::OVERWORLD_SCREEN_INDEX);
            if self.game.quest().flute_opens_landmark(screen, x, y) {
                self.game.set_u8(at::SUBMODULE_INDEX, 45);
                self.runtime
                    .ancilla_add_exploding_landmark(self.game, 55, 0)
            }
        } else {
            self.runtime.ancilla_add_duck_take_off(self.game, 39, 4);
            self.game.set_u8(at::LINK_NEED_FOR_PULLFORRUPEES_SPRITE, 0)
        }
    }

    pub fn link_perform_dash(&mut self) {
        if self.game.get_u8(at::PLAYER_ON_SOMARIA_PLATFORM) != 0
            || self.game.get_u8(at::FLAG_IS_SPRITE_TO_PICK_UP)
                | self.game.get_u8(at::FLAG_IS_ANCILLA_TO_PICK_UP)
                != 0
            || self.game.get_u8(at::LINK_STATE_BITS) & 0x80 != 0
        {
            return;
        }
        self.game.set_u8(at::BITFIELD_FOR_A_BUTTON, 0);
        self.game.set_u8(at::LINK_COUNTDOWN_FOR_DASH, 29);
        self.game.set_u8(at::LINK_DASH_CTR, 64);
        self.game
            .set_player_action_state(PlayerState::StartDash as u8);
        self.game.set_u8(at::LINK_IS_RUNNING, 1);
        self.game.set_u8(
            at::BUTTON_MASK_B_Y,
            self.game.get_u8(at::BUTTON_MASK_B_Y) & 0x80,
        );
        for address in [
            at::LINK_STATE_BITS,
            at::LINK_ITEM_IN_HAND,
            at::BITMASK_OF_DRAGSTATE,
            at::LINK_MOVING_AGAINST_DIAG_TILE,
        ] {
            self.game.set_u8(address, 0)
        }
        let follower = self.game.get_u8(at::FOLLOWER_INDICATOR);
        if self
            .game
            .quest()
            .follower_shaken_off_by_dash(follower)
            .is_some()
        {
            self.game.set_u8(at::LINK_SPEED_SETTING, 0);
            self.game.set_u8(at::TIMER_FOLLOWER_REACQUIRE, 64)
        }
    }

    pub fn link_perform_grab(&mut self) {
        if self.game.get_u8(at::BUTTON_MASK_B_Y) & 0x80 != 0
            && self.game.get_u8(at::BUTTON_B_FRAMES) >= 9
        {
            return;
        }
        self.game.set_u8(at::LINK_GRABBING_WALL, 1);
        self.game.set_u8(
            at::LINK_CANT_CHANGE_DIRECTION,
            self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) | 1,
        );
        for address in [
            at::LINK_ANIMATION_STEPS,
            at::SOME_ANIMATION_TIMER_STEPS,
            at::SOME_ANIMATION_TIMER,
            at::LINK_VAR30D,
        ] {
            self.game.set_u8(address, 0)
        }
    }

    pub fn link_a_press_pull_object(&mut self) {
        self.game.set_u8(
            at::LINK_DIRECTION,
            self.game.get_u8(at::LINK_DIRECTION) & !0xf,
        );
        let index = usize::from(self.game.player().facing() >> 1);
        if self.game.get_u8(at::BUTTONS_HELD) & GRAB_WALL_DIRS[index] == 0 {
            self.game.set_u8(at::LINK_VAR30D, 0);
            self.set_grab_animation()
        } else {
            let timer = self.game.get_u8(at::SOME_ANIMATION_TIMER).wrapping_sub(1);
            self.game.set_u8(at::SOME_ANIMATION_TIMER, timer);
            if (timer as i8) < 0 {
                let next = self.game.get_u8(at::LINK_VAR30D).wrapping_add(1);
                self.game
                    .set_u8(at::LINK_VAR30D, if next == 7 { 1 } else { next });
                self.set_grab_animation()
            }
        }
        if self.game.get_u8(at::BUTTONS_HELD_2) & 0x80 == 0 {
            self.game.set_u8(at::LINK_VAR30D, 0);
            self.game.set_u8(at::SOME_ANIMATION_TIMER_STEPS, 0);
            self.game.set_u8(at::LINK_GRABBING_WALL, 0);
            self.game.set_u8(at::BITFIELD_FOR_A_BUTTON, 0);
            self.game.set_u8(
                at::LINK_CANT_CHANGE_DIRECTION,
                self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) & !1,
            )
        }
    }

    fn set_grab_animation(&mut self) {
        let index = usize::from(self.game.get_u8(at::LINK_VAR30D));
        self.game
            .set_u8(at::SOME_ANIMATION_TIMER_STEPS, GRAB_WALL_ANIM_STEPS[index]);
        self.game
            .set_u8(at::SOME_ANIMATION_TIMER, GRAB_WALL_ANIM_TIMER[index])
    }

    pub fn link_perform_statue_drag(&mut self) {
        self.game.set_u8(at::LINK_GRABBING_WALL, 2);
        self.game.set_u8(
            at::LINK_CANT_CHANGE_DIRECTION,
            self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) | 1,
        );
        self.game.set_u8(at::LINK_ANIMATION_STEPS, 0);
        self.game.set_u8(at::SOME_ANIMATION_TIMER_STEPS, 0);
        self.game
            .set_u8(at::SOME_ANIMATION_TIMER, GRAB_WALL_ANIM_TIMER[0]);
        self.game.set_u8(at::LINK_VAR30D, 0)
    }

    pub fn link_a_press_statue_drag(&mut self) {
        self.game.set_u8(at::LINK_SPEED_SETTING, 20);
        let index = usize::from(self.game.player().facing() >> 1);
        let direction = self.game.get_u8(at::BUTTONS_HELD) & GRAB_WALL_DIRS[index];
        let mut set_animation = true;
        if direction == 0 {
            self.game.set_u8(at::LINK_DIRECTION, 0);
            self.game.set_player_velocity_x(0);
            self.game.set_player_velocity_y(0);
            self.game.set_u8(at::LINK_ANIMATION_STEPS, 0);
            self.game.set_u8(at::LINK_VAR30D, 0)
        } else {
            self.game.set_u8(at::LINK_DIRECTION, direction);
            let timer = self.game.get_u8(at::SOME_ANIMATION_TIMER).wrapping_sub(1);
            self.game.set_u8(at::SOME_ANIMATION_TIMER, timer);
            if (timer as i8) >= 0 {
                set_animation = false
            } else {
                let next = self.game.get_u8(at::LINK_VAR30D).wrapping_add(1);
                self.game
                    .set_u8(at::LINK_VAR30D, if next == 7 { 1 } else { next })
            }
        }
        if set_animation {
            self.set_grab_animation()
        }
        if self.game.get_u8(at::BUTTONS_HELD_2) & 0x80 == 0 {
            for address in [
                at::LINK_SPEED_SETTING,
                at::LINK_IS_NEAR_MOVEABLE_STATUE,
                at::LINK_VAR30D,
                at::SOME_ANIMATION_TIMER_STEPS,
                at::LINK_GRABBING_WALL,
                at::BITFIELD_FOR_A_BUTTON,
            ] {
                self.game.set_u8(address, 0)
            }
            self.game.set_u8(
                at::LINK_CANT_CHANGE_DIRECTION,
                self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) & !1,
            )
        }
    }

    pub fn link_perform_rupee_pull(&mut self) {
        if self.game.player().facing() != 0 {
            return;
        }
        self.link_reset_properties_a();
        self.game.set_u8(at::LINK_GRABBING_WALL, 2);
        self.game.set_u8(
            at::LINK_CANT_CHANGE_DIRECTION,
            self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) | 2,
        );
        self.game.set_u8(at::LINK_ANIMATION_STEPS, 0);
        self.game.set_u8(at::SOME_ANIMATION_TIMER_STEPS, 0);
        self.game
            .set_u8(at::SOME_ANIMATION_TIMER, GRAB_WALL_ANIM_TIMER[0]);
        self.game.set_u8(at::LINK_VAR30D, 0);
        self.game
            .set_player_action_state(PlayerState::PullForRupees as u8);
        self.game.set_player_actual_velocity_y(0);
        self.game.set_player_actual_velocity_x(0);
        self.game.set_u8(at::BUTTON_MASK_B_Y, 0)
    }

    pub fn link_perform_read(&mut self) {
        let message = if self.game.get_u8(at::PLAYER_IS_INDOORS) != 0 {
            let room = self.game.get_u16(at::DUNGEON_ROOM_INDEX);
            self.runtime.dungeon_get_tele_msg(self.game, room)
        } else if self.game.quest().is_raining(self.game.memory()) {
            self.game.quest().system_message(SystemMessage::WetSign)
        } else {
            let screen = self.game.get_u16(at::OVERWORLD_SCREEN_INDEX);
            self.runtime.overworld_get_sign_text(self.game, screen)
        };
        self.game.set_u16(at::DIALOGUE_MESSAGE_INDEX, message);
        self.runtime.main_show_text_message(self.game);
        self.game.set_u8(at::BITFIELD_FOR_A_BUTTON, 0)
    }

    pub fn link_hop_hopping_south_ow(&mut self) {
        self.game.set_u8(at::LINK_LAST_DIRECTION_MOVED_TOWARDS, 1);
        self.game.set_u8(at::LINK_CANT_CHANGE_DIRECTION, 0);
        self.game.set_player_actual_velocity_x(0);
        self.game.set_player_actual_velocity_y(0);
        self.game.set_u8(at::DRAW_WATER_RIPPLES_OR_GRASS, 0);
        if self.game.get_u8(at::LINK_INCAPACITATED_TIMER) == 0
            && self.game.get_u8(at::LINK_ACTUAL_VEL_Z_MIRROR) == 0
        {
            self.runtime.ancilla_sfx2_near(self.game, 32);
            self.link_hop_find_tile_to_land_on_south();
            if self.game.get_u8(at::PLAYER_IS_INDOORS) == 0 {
                self.game.set_u8(at::LINK_IS_ON_LOWER_LEVEL, 2)
            }
        }
        self.game
            .set_player_actual_velocity_z(self.game.get_u8(at::LINK_ACTUAL_VEL_Z_MIRROR));
        self.game.set_u8(
            at::LINK_ACTUAL_VEL_Z_COPY,
            self.game.get_u8(at::LINK_ACTUAL_VEL_Z_COPY_MIRROR),
        );
        self.game
            .set_player_z(self.game.get_u16(at::LINK_Z_COORD_MIRROR));
        self.game
            .set_player_actual_velocity_z(self.game.player().actual_velocity_z().wrapping_sub(2));
        self.link_move_position();
        if (self.game.player().actual_velocity_z() as i8) < 0 {
            if self.game.player().actual_velocity_z() < 0xa0 {
                self.game.set_player_actual_velocity_z(0xa0)
            }
            if self.game.player().z() >= 0xfff0 {
                self.game.set_player_z(0);
                self.link_splash_upon_landing();
                if self.game.get_u8(at::PLAYER_NEAR_PIT_STATE) != 0 {
                    self.game
                        .set_player_action_state(PlayerState::FallingIntoHole as u8)
                }
                if self.game.player().action_state() != PlayerState::Swimming as u8
                    && self.game.player().action_state() != PlayerState::FallingIntoHole as u8
                    && self.game.get_u8(at::LINK_IS_IN_DEEP_WATER) == 0
                {
                    self.runtime.ancilla_sfx2_near(self.game, 33);
                }
                self.game.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 0);
                self.game.set_u8(at::ALLOW_SCROLL_Z, 0);
                self.game.set_u8(at::LINK_AUXILIARY_STATE, 0);
                self.game.set_player_actual_velocity_z(0xff);
                self.game.set_player_z(0xffff);
                self.game.set_u8(at::LINK_INCAPACITATED_TIMER, 0);
                if self.game.get_u8(at::PLAYER_IS_INDOORS) == 0 {
                    self.game.set_u8(at::LINK_IS_ON_LOWER_LEVEL, 0)
                }
            } else {
                self.game.set_player_velocity_y(
                    self.game
                        .get_u16(at::LINK_Z_COORD_MIRROR)
                        .wrapping_sub(self.game.player().z()) as u8,
                )
            }
        } else {
            self.game.set_player_velocity_y(
                self.game
                    .get_u16(at::LINK_Z_COORD_MIRROR)
                    .wrapping_sub(self.game.player().z()) as u8,
            )
        }
        self.game.set_u8(
            at::LINK_ACTUAL_VEL_Z_MIRROR,
            self.game.player().actual_velocity_z(),
        );
        self.game.set_u8(
            at::LINK_ACTUAL_VEL_Z_COPY_MIRROR,
            self.game.get_u8(at::LINK_ACTUAL_VEL_Z_COPY),
        );
        self.game
            .set_u16(at::LINK_Z_COORD_MIRROR, self.game.player().z())
    }

    pub fn link_state_crossing_worlds(&mut self) {
        self.link_reset_properties_b();
        self.runtime.tile_check_for_mirror_bonk(self.game);
        let changed_world = (self.game.get_u16(at::OVERWORLD_SCREEN_INDEX) as u8 & 0x40)
            != self.game.get_u8(at::LAST_LIGHT_VS_DARK_WORLD);
        let diagonal = self.game.get_u16(at::WORK + 12) | self.game.get_u16(at::WORK + 14);
        if changed_world && diagonal & 0xc != 0 && bit_sum4(diagonal as u8) >= 2 {
            self.link_crossing_worlds_restart_mirror();
            return;
        }
        if bit_sum4(self.game.get_u8(at::TILEDETECT_DEEPWATER)) >= 2 {
            if self.game.player().flippers() != 0 {
                self.game.set_u8(at::LINK_IS_IN_DEEP_WATER, 1);
                self.game.set_u8(
                    at::LINK_SOME_DIRECTION_BITS,
                    self.game.get_u8(at::LINK_DIRECTION_LAST),
                );
                self.link_reset_swimming_state();
                self.game
                    .set_player_action_state(PlayerState::Swimming as u8);
                self.link_force_unequip_cape_quietly();
                self.game.set_u8(at::LINK_SPEED_SETTING, 0);
                return;
            }
            if changed_world {
                self.link_crossing_worlds_restart_mirror();
                return;
            }
            self.check_ability_to_swim()
        }
        if self.game.get_u8(at::LINK_IS_IN_DEEP_WATER) != 0 {
            self.game.set_u8(at::LINK_IS_IN_DEEP_WATER, 0);
            self.game.set_u8(
                at::LINK_DIRECTION_LAST,
                self.game.get_u8(at::LINK_SOME_DIRECTION_BITS),
            )
        }
        for address in [
            at::LINK_COUNTDOWN_FOR_DASH,
            at::LINK_IS_RUNNING,
            at::LINK_SPEED_SETTING,
            at::BUTTON_MASK_B_Y,
            at::BUTTON_B_FRAMES,
            at::LINK_CANT_CHANGE_DIRECTION,
            at::LINK_ACTUAL_VEL_Y,
        ] {
            self.game.set_u8(address, 0)
        }
        self.game.set_swim_acceleration_mode(
            SwimAxis::Vertical,
            self.game.swim_axis(SwimAxis::Vertical).acceleration_mode() & 0xff00,
        );
        if changed_world {
            self.game.set_u16(at::NUM_MEMORIZED_TILES, 0)
        }
        self.game.set_player_action_state(
            if self.game.hero_keeps_shape()
                || self.game.get_u16(at::OVERWORLD_SCREEN_INDEX) & 0x40 == 0
            {
                PlayerState::Ground as u8
            } else {
                PlayerState::PermaBunny as u8
            },
        )
    }

    fn link_crossing_worlds_restart_mirror(&mut self) {
        self.game.set_u8(at::SUBMODULE_INDEX, 44);
        self.game.set_u8(at::LINK_NEED_FOR_PULLFORRUPEES_SPRITE, 0);
        self.game.set_u8(at::LINK_TRIGGERED_BY_WHIRLPOOL_SPRITE, 1);
        self.game.set_u8(at::SUBSUBMODULE_INDEX, 0);
        self.game.set_player_actual_velocity_x(0);
        self.game.set_player_actual_velocity_y(0);
        self.game.set_player_action_state(PlayerState::Mirror as u8)
    }

    pub fn handle_followers_after_mirroring(&mut self) {
        self.tile_detect_main_handler(0);
        self.game.set_u8(at::LINK_ANIMATION_STEPS, 0);
        let follower = self.game.get_u8(at::FOLLOWER_INDICATOR);
        let quest = self.game.quest();
        if quest.bomb_follower(follower) {
            self.game.set_u8(at::SUPER_BOMB_INDICATOR_UNK2, 0xfe);
            self.game.set_u8(at::SUPER_BOMB_INDICATOR_UNK1, 0)
        }
        match quest.follower_after_mirror(follower) {
            MirroredFollower::Same => {}
            MirroredFollower::Leaves => self.game.set_u8(at::FOLLOWER_INDICATOR, 0),
            MirroredFollower::LeavesIfSetDown => {
                if self.game.get_u8(at::FOLLOWER_DROPPED) != 0 {
                    self.game.set_u8(at::FOLLOWER_DROPPED, 0);
                    self.game.set_u8(at::FOLLOWER_INDICATOR, 0)
                }
            }
            MirroredFollower::Becomes(other) => {
                self.game.set_u8(at::FOLLOWER_INDICATOR, other);
                self.runtime.load_follower_graphics(self.game);
                self.runtime
                    .ancilla_add_vanishing_character(self.game, 0x40, 4)
            }
        }
        if !self.game.hero_keeps_shape() {
            self.runtime.ancilla_add_bunny_poof(self.game, 0x23, 4);
            self.link_force_unequip_cape_quietly();
            self.game.set_u8(at::LINK_BUNNY_TRANSFORM_TIMER, 0)
        } else if self.game.get_u8(at::LINK_CAPE_MODE) != 0 {
            self.link_force_unequip_cape();
            self.game.set_u8(at::LINK_BUNNY_TRANSFORM_TIMER, 0)
        }
    }

    pub fn link_item_rod(&mut self) {
        const DELAYS: [u8; 3] = [3, 3, 5];
        if self.game.get_u8(at::BUTTON_MASK_B_Y) & 0x40 == 0 {
            if self.game.get_u8(at::IS_STANDING_IN_DOORWAY) != 0 || !self.check_y_button_press() {
                return;
            }
            if !self.link_check_magic_cost(0) {
                self.game.set_u8(
                    at::BUTTON_MASK_B_Y,
                    self.game.get_u8(at::BUTTON_MASK_B_Y) & !0x40,
                );
                return;
            }
            self.game.set_u8(at::LINK_DEBUG_VALUE_2, 1);
            if self.game.get_u8(at::EQ_SELECTED_ROD) == 1 {
                self.runtime.ancilla_add_fire_rod_shot(self.game, 2, 1)
            } else {
                self.runtime.ancilla_add_ice_rod_shot(self.game, 11, 1)
            }
            self.game
                .set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, DELAYS[0]);
            self.game.set_u8(at::LINK_ANIMATION_STEPS, 0);
            self.game.set_u8(at::PLAYER_HANDLER_TIMER, 0);
            self.game.set_u8(at::LINK_ITEM_IN_HAND, 1)
        }
        self.halt_link_when_using_items();
        self.game.set_u8(
            at::LINK_DIRECTION,
            self.game.get_u8(at::LINK_DIRECTION) & !0xf,
        );
        let delay = self
            .game
            .get_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK)
            .wrapping_sub(1);
        self.game.set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, delay);
        if (delay as i8) >= 0 {
            return;
        }
        let phase = self.inc8(at::PLAYER_HANDLER_TIMER);
        if phase != 3 {
            self.game
                .set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, DELAYS[usize::from(phase)]);
            return;
        }
        self.game.set_u8(at::LINK_DEBUG_VALUE_2, 0);
        self.game.set_u8(at::LINK_SPEED_SETTING, 0);
        self.game.set_u8(at::PLAYER_HANDLER_TIMER, 0);
        self.game.set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, 0);
        self.game.set_u8(
            at::LINK_ITEM_IN_HAND,
            self.game.get_u8(at::LINK_ITEM_IN_HAND) & !1,
        );
        self.game.set_u8(
            at::BUTTON_MASK_B_Y,
            self.game.get_u8(at::BUTTON_MASK_B_Y) & !0x40,
        )
    }

    pub fn link_item_bow(&mut self) {
        const DELAYS: [u8; 3] = [3, 3, 8];
        if self.game.get_u8(at::BUTTON_MASK_B_Y) & 0x40 == 0 {
            if self.game.get_u8(at::IS_STANDING_IN_DOORWAY) != 0 || !self.check_y_button_press() {
                return;
            }
            self.game.set_u8(
                at::LINK_CANT_CHANGE_DIRECTION,
                self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) | 1,
            );
            self.game
                .set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, DELAYS[0]);
            self.game.set_u8(at::LINK_ANIMATION_STEPS, 0);
            self.game.set_u8(at::PLAYER_HANDLER_TIMER, 0);
            self.game.set_u8(at::LINK_ITEM_IN_HAND, 16)
        }
        self.halt_link_when_using_items();
        self.game.set_u8(
            at::LINK_DIRECTION,
            self.game.get_u8(at::LINK_DIRECTION) & !0xf,
        );
        let delay = self
            .game
            .get_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK)
            .wrapping_sub(1);
        self.game.set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, delay);
        if (delay as i8) >= 0 {
            return;
        }
        let phase = self.inc8(at::PLAYER_HANDLER_TIMER);
        if phase != 3 {
            self.game
                .set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, DELAYS[usize::from(phase)]);
            return;
        }
        let direction = self.game.player().facing();
        let x = self.game.player().x();
        let y = self.game.player().y();
        if let Some(object) = self
            .runtime
            .ancilla_add_arrow(self.game, 9, direction, 2, x, y)
        {
            if self.game.get_u8(at::BORROWED_ARROWS_LEFT) != 0 {
                self.game.set_u8(
                    at::BORROWED_ARROWS_LEFT,
                    self.game.get_u8(at::BORROWED_ARROWS_LEFT).wrapping_sub(1),
                );
                // The original's game of archery resets the count every turn.
                let lent = if self.game.limits().is_some() { 1 } else { 2 };
                self.game.add_amount(Amount::Arrows, lent)
            }
            if self.game.get_u8(at::BORROWED_ARROWS_GONE) == 0
                && self.game.amount(Amount::Arrows) != 0
            {
                let arrows = self.game.amount(Amount::Arrows) - 1;
                self.game.set_amount(Amount::Arrows, arrows);
                if arrows == 0 {
                    self.runtime.hud_refresh_icon(self.game)
                }
            } else {
                self.game.set_u8(at::ANCILLA_TYPE + object, 0);
                self.runtime.ancilla_sfx2_near(self.game, 60);
            }
        }
        self.game.set_u8(at::PLAYER_HANDLER_TIMER, 0);
        self.game.set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, 0);
        self.game.set_u8(
            at::BUTTON_MASK_B_Y,
            self.game.get_u8(at::BUTTON_MASK_B_Y) & !0x40,
        );
        self.game.set_u8(
            at::LINK_CANT_CHANGE_DIRECTION,
            self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) & !1,
        );
        self.game.set_u8(
            at::LINK_ITEM_IN_HAND,
            self.game.get_u8(at::LINK_ITEM_IN_HAND) & !0x10,
        );
        if self.game.get_u8(at::BUTTON_B_FRAMES) >= 9 {
            self.game.set_u8(at::BUTTON_B_FRAMES, 9)
        }
    }

    pub fn link_item_boomerang(&mut self) {
        if self.game.get_u8(at::BUTTON_MASK_B_Y) & 0x40 == 0 {
            if self.game.get_u8(at::IS_STANDING_IN_DOORWAY) != 0
                || !self.check_y_button_press()
                || self.game.get_u8(at::FLAG_FOR_BOOMERANG_IN_PLACE) != 0
            {
                return;
            }
            self.game.set_u8(at::LINK_ANIMATION_STEPS, 0);
            self.game.set_u8(at::LINK_ITEM_IN_HAND, 0x80);
            self.game.set_u8(at::PLAYER_HANDLER_TIMER, 0);
            self.game.set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, 7);
            let result = self.runtime.ancilla_add_boomerang(self.game, 5, 0);
            if self.game.get_u8(at::BUTTON_B_FRAMES) >= 9 {
                self.link_reset_boomerang_y_stuff();
                return;
            }
            if result == 0 {
                self.game.set_u8(
                    at::LINK_DIRECTION_LAST,
                    self.game.get_u8(at::BUTTONS_HELD) & 0xf,
                )
            } else {
                self.game.set_u8(
                    at::LINK_CANT_CHANGE_DIRECTION,
                    self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) | 1,
                )
            }
        } else {
            self.game.set_u8(
                at::LINK_CANT_CHANGE_DIRECTION,
                self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) | 1,
            )
        }
        if self.game.get_u8(at::LINK_ITEM_IN_HAND) != 0 {
            self.halt_link_when_using_items();
            self.game.set_u8(
                at::LINK_DIRECTION,
                self.game.get_u8(at::LINK_DIRECTION) & !0xf,
            );
            let delay = self
                .game
                .get_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK)
                .wrapping_sub(1);
            self.game.set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, delay);
            if (delay as i8) >= 0 {
                return;
            }
            self.game.set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, 5);
            if self.inc8(at::PLAYER_HANDLER_TIMER) != 2 {
                return;
            }
        }
        self.link_reset_boomerang_y_stuff()
    }

    pub fn link_item_hammer(&mut self) {
        const DELAYS: [u8; 3] = [3, 3, 16];
        if self.game.get_u8(at::LINK_ITEM_IN_HAND) & 0x10 != 0 {
            return;
        }
        if self.game.get_u8(at::BUTTON_MASK_B_Y) & 0x40 == 0 {
            if self.game.get_u8(at::IS_STANDING_IN_DOORWAY) != 0
                || self.game.get_u8(at::BUTTONS_PRESSED) & 0x40 == 0
            {
                return;
            }
            self.game.set_u8(
                at::BUTTON_MASK_B_Y,
                self.game.get_u8(at::BUTTON_MASK_B_Y) | 0x40,
            );
            self.game
                .set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, DELAYS[0]);
            self.game.set_u8(
                at::LINK_CANT_CHANGE_DIRECTION,
                self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) | 1,
            );
            self.game.set_u8(at::LINK_ANIMATION_STEPS, 0);
            self.game.set_u8(at::PLAYER_HANDLER_TIMER, 0);
            self.game.set_u8(at::LINK_ITEM_IN_HAND, 2)
        }
        self.halt_link_when_using_items();
        self.game.set_u8(
            at::LINK_DIRECTION,
            self.game.get_u8(at::LINK_DIRECTION) & !0xf,
        );
        let delay = self
            .game
            .get_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK)
            .wrapping_sub(1);
        self.game.set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, delay);
        if (delay as i8) >= 0 {
            return;
        }
        let phase = self.inc8(at::PLAYER_HANDLER_TIMER);
        if phase < 3 {
            self.game
                .set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, DELAYS[usize::from(phase)])
        }
        if phase == 1 {
            self.tile_detect_main_handler(3);
            self.runtime.ancilla_add_hit_stars(self.game, 22, 0);
            if self.game.get_u8(at::SOUND_EFFECT_1) == 0 {
                self.runtime.ancilla_sfx2_near(self.game, 16);
                self.spawn_hammer_water_splash()
            }
        } else if phase == 3 {
            self.game.set_u8(at::PLAYER_HANDLER_TIMER, 0);
            self.game.set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, 0);
            self.game.set_u8(
                at::BUTTON_MASK_B_Y,
                self.game.get_u8(at::BUTTON_MASK_B_Y) & !0x40,
            );
            self.game.set_u8(
                at::LINK_CANT_CHANGE_DIRECTION,
                self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) & !1,
            );
            self.game.set_u8(
                at::LINK_ITEM_IN_HAND,
                self.game.get_u8(at::LINK_ITEM_IN_HAND) & !2,
            )
        }
    }

    pub fn spawn_hammer_water_splash(&mut self) {
        const X_OFFSET: [i8; 4] = [0, 12, -8, 24];
        const Y_OFFSET: [i8; 4] = [8, 32, 24, 24];
        if self.game.get_u8(at::SUBMODULE_INDEX)
            | self.game.get_u8(at::FLAG_IS_LINK_IMMOBILIZED)
            | self.game.get_u8(at::FLAG_UNK1)
            != 0
        {
            return;
        }
        let direction = usize::from(self.game.player().facing() >> 1);
        let x = add_i8(self.game.player().x(), X_OFFSET[direction]);
        let y = add_i8(self.game.player().y(), Y_OFFSET[direction]);
        let tile = if self.game.get_u8(at::PLAYER_IS_INDOORS) != 0 {
            let mut index = if self.game.get_u8(at::LINK_IS_ON_LOWER_LEVEL) >= 1 {
                0x1000
            } else {
                0
            };
            index += usize::from((x & 0x1f8) >> 3);
            index += usize::from((y & 0x1f8) << 3);
            self.game.get_u8(at::DUNG_BG2_ATTR_TABLE + index)
        } else {
            self.runtime
                .overworld_read_tile_attribute(self.game, x >> 3, y)
        };
        if matches!(tile, 8 | 9)
            && let Some(slot) = self.runtime.sprite_spawn_small_splash(self.game, 0)
        {
            self.runtime
                .sprite_set_x(self.game, slot, x.wrapping_sub(8));
            self.runtime
                .sprite_set_y(self.game, slot, y.wrapping_sub(16));
            self.game.set_u8(
                at::SPRITE_FLOOR + slot,
                self.game.get_u8(at::LINK_IS_ON_LOWER_LEVEL),
            );
            self.game.set_u8(at::SPRITE_Z + slot, 0)
        }
    }

    fn begin_medallion_cast(&mut self) -> bool {
        if self.game.get_u8(at::IS_STANDING_IN_DOORWAY) != 0
            || self.game.get_u8(at::FLAG_BLOCK_LINK_MENU) != 0
            || self.game.get_u16(at::DUNG_SAVEGAME_STATE_BITS) & 0x8000 != 0
            || self.game.player().sword().wrapping_add(1) & !1 == 0
            || (self.game.get_u8(at::FOLLOWER_DROPPED) != 0
                && self
                    .game
                    .quest()
                    .bomb_follower(self.game.get_u8(at::FOLLOWER_INDICATOR)))
        {
            self.runtime.ancilla_sfx2_near(self.game, 60);
            return false;
        }
        if self.game.get_u8(at::ANCILLA_TYPE)
            | self.game.get_u8(at::ANCILLA_TYPE + 0x1)
            | self.game.get_u8(at::ANCILLA_TYPE + 0x2)
            != 0
        {
            return false;
        }
        self.link_check_magic_cost(1)
    }

    pub fn link_item_ether(&mut self) {
        if !self.check_y_button_press() {
            return;
        }
        self.game.set_u8(
            at::BUTTON_MASK_B_Y,
            self.game.get_u8(at::BUTTON_MASK_B_Y) & !0x40,
        );
        if !self.begin_medallion_cast() {
            return;
        }
        self.game.set_player_action_state(PlayerState::Ether as u8);
        self.game.set_u8(
            at::LINK_CANT_CHANGE_DIRECTION,
            self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) | 1,
        );
        self.game
            .set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, ETHER_ANIM_DELAYS[0]);
        self.game.set_u8(at::STATE_FOR_SPIN_ATTACK, 0);
        self.game.set_u8(at::STEP_COUNTER_FOR_SPIN_ATTACK, 0);
        self.game.set_u8(at::MEDALLION_STARTED, 0);
        self.runtime.ancilla_sfx3_near(self.game, 35)
    }

    pub fn link_state_using_ether(&mut self) {
        self.inc8(at::FLAG_UNK1);
        let delay = self
            .game
            .get_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK)
            .wrapping_sub(1);
        self.game.set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, delay);
        if (delay as i8) >= 0 {
            return;
        }
        let mut step = self.inc8(at::STEP_COUNTER_FOR_SPIN_ATTACK);
        match step {
            4 => self.runtime.ancilla_sfx3_near(self.game, 35),
            9 => {
                self.runtime.ancilla_sfx2_near(self.game, 44);
            }
            12 => {
                step = 10;
                self.game.set_u8(at::STEP_COUNTER_FOR_SPIN_ATTACK, step)
            }
            _ => {}
        }
        let delays = if self.runtime.enhanced_features0() & 65536 != 0 {
            &ETHER_ANIM_DELAYS_NO_FLASH
        } else {
            &ETHER_ANIM_DELAYS
        };
        self.game
            .set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, delays[usize::from(step)]);
        self.game.set_u8(
            at::STATE_FOR_SPIN_ATTACK,
            ETHER_ANIM_STATES[usize::from(step)],
        );
        if self.game.get_u8(at::MEDALLION_STARTED) == 0 && step == 10 {
            self.game.set_u8(at::MEDALLION_STARTED, 1);
            self.runtime.ancilla_add_ether_spell(self.game, 24, 0);
            self.game.set_u8(at::LINK_AUXILIARY_STATE, 0);
            self.game.set_u8(at::LINK_INCAPACITATED_TIMER, 0)
        }
    }

    pub fn link_item_bombos(&mut self) {
        if !self.check_y_button_press() {
            return;
        }
        self.game.set_u8(
            at::BUTTON_MASK_B_Y,
            self.game.get_u8(at::BUTTON_MASK_B_Y) & !0x40,
        );
        if !self.begin_medallion_cast() {
            return;
        }
        self.game.set_player_action_state(PlayerState::Bombos as u8);
        self.game.set_u8(
            at::LINK_CANT_CHANGE_DIRECTION,
            self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) | 1,
        );
        self.game
            .set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, BOMBOS_ANIM_DELAYS[0]);
        self.game
            .set_u8(at::STATE_FOR_SPIN_ATTACK, BOMBOS_ANIM_STATES[0]);
        self.game.set_u8(at::STEP_COUNTER_FOR_SPIN_ATTACK, 0);
        self.game.set_u8(at::MEDALLION_STARTED, 0);
        self.runtime.ancilla_sfx3_near(self.game, 35)
    }

    pub fn link_state_using_bombos(&mut self) {
        self.inc8(at::FLAG_UNK1);
        let delay = self
            .game
            .get_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK)
            .wrapping_sub(1);
        self.game.set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, delay);
        if (delay as i8) >= 0 {
            return;
        }
        let mut step = self.inc8(at::STEP_COUNTER_FOR_SPIN_ATTACK);
        match step {
            4 => self.runtime.ancilla_sfx3_near(self.game, 35),
            10 => {
                self.runtime.ancilla_sfx2_near(self.game, 44);
            }
            20 => {
                step = 19;
                self.game.set_u8(at::STEP_COUNTER_FOR_SPIN_ATTACK, step)
            }
            _ => {}
        }
        self.game.set_u8(
            at::LINK_DELAY_TIMER_SPIN_ATTACK,
            BOMBOS_ANIM_DELAYS[usize::from(step)],
        );
        self.game.set_u8(
            at::STATE_FOR_SPIN_ATTACK,
            BOMBOS_ANIM_STATES[usize::from(step)],
        );
        if self.game.get_u8(at::MEDALLION_STARTED) == 0 && step == 19 {
            self.game.set_u8(at::MEDALLION_STARTED, 1);
            self.runtime.ancilla_add_bombos_spell(self.game, 25, 0);
            self.game.set_u8(at::LINK_AUXILIARY_STATE, 0);
            self.game.set_u8(at::LINK_INCAPACITATED_TIMER, 0)
        }
    }

    pub fn link_item_quake(&mut self) {
        if !self.check_y_button_press() {
            return;
        }
        self.game.set_u8(
            at::BUTTON_MASK_B_Y,
            self.game.get_u8(at::BUTTON_MASK_B_Y) & !0x40,
        );
        if !self.begin_medallion_cast() {
            return;
        }
        self.game.set_player_action_state(PlayerState::Quake as u8);
        self.game.set_u8(
            at::LINK_CANT_CHANGE_DIRECTION,
            self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) | 1,
        );
        self.game
            .set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, QUAKE_ANIM_DELAYS[0]);
        self.game
            .set_u8(at::STATE_FOR_SPIN_ATTACK, QUAKE_ANIM_STATES[0]);
        self.game.set_u8(at::STEP_COUNTER_FOR_SPIN_ATTACK, 0);
        self.game.set_u8(at::MEDALLION_STARTED, 0);
        self.game.set_u8(at::LINK_ACTUAL_VEL_Z_MIRROR, 40);
        self.game.set_u8(at::LINK_ACTUAL_VEL_Z_COPY_MIRROR, 40);
        self.game.set_u8(at::LINK_Z_COORD_MIRROR, 0);
        self.runtime.ancilla_sfx3_near(self.game, 35)
    }

    pub fn link_state_using_quake(&mut self) {
        self.inc8(at::FLAG_UNK1);
        self.game.set_player_actual_velocity_x(0);
        self.game.set_player_actual_velocity_y(0);
        let mut step = self.game.get_u8(at::STEP_COUNTER_FOR_SPIN_ATTACK);
        if step == 10 {
            self.game
                .set_player_actual_velocity_z(self.game.get_u8(at::LINK_ACTUAL_VEL_Z_MIRROR));
            self.game.set_u8(
                at::LINK_ACTUAL_VEL_Z_COPY,
                self.game.get_u8(at::LINK_ACTUAL_VEL_Z_COPY_MIRROR),
            );
            self.game
                .set_player_z_low(self.game.get_u8(at::LINK_Z_COORD_MIRROR));
            self.game.set_u8(at::LINK_AUXILIARY_STATE, 2);
            self.player_change_z(2);
            self.link_move_position();
            self.game.set_u8(
                at::LINK_ACTUAL_VEL_Z_MIRROR,
                self.game.player().actual_velocity_z(),
            );
            self.game.set_u8(
                at::LINK_ACTUAL_VEL_Z_COPY_MIRROR,
                self.game.get_u8(at::LINK_ACTUAL_VEL_Z_COPY),
            );
            self.game
                .set_u8(at::LINK_Z_COORD_MIRROR, self.game.player().z_low());
            if (self.game.player().z_low() as i8) >= 0 {
                self.game.set_u8(
                    at::STATE_FOR_SPIN_ATTACK,
                    if (self.game.player().actual_velocity_z() as i8) < 0 {
                        21
                    } else {
                        20
                    },
                );
                return;
            }
        } else {
            let delay = self
                .game
                .get_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK)
                .wrapping_sub(1);
            self.game.set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, delay);
            if (delay as i8) >= 0 {
                return;
            }
        }
        step = self.inc8(at::STEP_COUNTER_FOR_SPIN_ATTACK);
        match step {
            4 => self.runtime.ancilla_sfx3_near(self.game, 35),
            10 => {
                self.runtime.ancilla_sfx2_near(self.game, 44);
            }
            11 => {
                self.runtime.ancilla_sfx2_near(self.game, 12);
            }
            12 => {
                step = 11;
                self.game.set_u8(at::STEP_COUNTER_FOR_SPIN_ATTACK, step)
            }
            _ => {}
        }
        self.game.set_u8(
            at::LINK_DELAY_TIMER_SPIN_ATTACK,
            QUAKE_ANIM_DELAYS[usize::from(step)],
        );
        self.game.set_u8(
            at::STATE_FOR_SPIN_ATTACK,
            QUAKE_ANIM_STATES[usize::from(step)],
        );
        if self.game.get_u8(at::MEDALLION_STARTED) == 0 && step == 11 {
            self.game.set_u8(at::MEDALLION_STARTED, 1);
            self.runtime.ancilla_add_quake_spell(self.game, 28, 0);
            self.game.set_u8(at::LINK_AUXILIARY_STATE, 0);
            self.game.set_u8(at::LINK_INCAPACITATED_TIMER, 0)
        }
    }

    pub fn link_item_mirror(&mut self) {
        if self.game.get_u8(at::BUTTON_MASK_B_Y) & 0x40 == 0 {
            if !self.check_y_button_press() {
                return;
            }
            let follower = self.game.get_u8(at::FOLLOWER_INDICATOR);
            if let Some(message) = self.game.quest().mirror_refusal(follower) {
                self.game.set_u16(at::DIALOGUE_MESSAGE_INDEX, message);
                self.runtime.main_show_text_message(self.game);
                return;
            }
        }
        self.game.set_u8(
            at::BUTTON_MASK_B_Y,
            self.game.get_u8(at::BUTTON_MASK_B_Y) & !0x40,
        );
        if self.game.get_u8(at::IS_STANDING_IN_DOORWAY) != 0
            || (self.game.get_u8(at::CHEATWALKTHROUGHWALLS) == 0
                && self.runtime.enhanced_features0() & 8 == 0
                && self.game.get_u8(at::PLAYER_IS_INDOORS) == 0
                && self.game.get_u16(at::OVERWORLD_SCREEN_INDEX) & 0x40 == 0)
        {
            self.runtime.ancilla_sfx2_near(self.game, 60);
            return;
        }
        self.do_sword_interaction_with_tiles_mirror()
    }

    pub fn link_item_hookshot(&mut self) {
        if self.game.get_u8(at::BUTTON_MASK_B_Y) & 0x40 != 0
            || self.game.get_u8(at::IS_STANDING_IN_DOORWAY) != 0
            || self.game.get_u8(at::BITMASK_OF_DRAGSTATE) & 2 != 0
            || !self.check_y_button_press()
        {
            return;
        }
        self.reset_all_acceleration();
        self.game.set_u8(at::PLAYER_HANDLER_TIMER, 0);
        self.game.set_u8(
            at::LINK_CANT_CHANGE_DIRECTION,
            self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) | 1,
        );
        self.game.set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, 7);
        self.game.set_u8(at::LINK_ANIMATION_STEPS, 0);
        self.game.set_u8(
            at::LINK_DIRECTION,
            self.game.get_u8(at::LINK_DIRECTION) & !0xf,
        );
        self.game.set_u8(at::LINK_POSITION_MODE, 4);
        self.game
            .set_player_action_state(PlayerState::Hookshot as u8);
        self.game.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 1);
        self.ancilla_add_hookshot(31, 3)
    }

    pub fn link_item_cane_of_somaria(&mut self) {
        const DELAYS: [u8; 3] = [3, 3, 5];
        if self.game.get_u8(at::BUTTON_MASK_B_Y) & 0x40 == 0 {
            if self.game.get_u8(at::PLAYER_ON_SOMARIA_PLATFORM) != 0
                || self.game.get_u8(at::IS_STANDING_IN_DOORWAY) != 0
                || !self.check_y_button_press()
            {
                return;
            }
            let existing = (0..5)
                .rev()
                .any(|i| self.game.get_u8(at::ANCILLA_TYPE + i) == 0x2c);
            let mut charged = false;
            if !existing {
                if !self.link_check_magic_cost(4) {
                    if self.runtime.enhanced_features0() & 4096 != 0 {
                        self.game.set_u8(
                            at::BUTTON_MASK_B_Y,
                            self.game.get_u8(at::BUTTON_MASK_B_Y) & !0x40,
                        )
                    }
                    return;
                }
                charged = true
            }
            self.game.set_u8(at::LINK_DEBUG_VALUE_2, 1);
            if !self.runtime.ancilla_add_somaria_block(self.game, 0x2c, 1)
                && (charged || self.runtime.enhanced_features0() & 4096 == 0)
            {
                self.refund_magic(4)
            }
            self.game
                .set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, DELAYS[0]);
            self.game.set_u8(at::LINK_ANIMATION_STEPS, 0);
            self.game.set_u8(at::PLAYER_HANDLER_TIMER, 0);
            self.game.set_u8(at::LINK_ITEM_IN_HAND, 0);
            self.game.set_u8(
                at::LINK_POSITION_MODE,
                self.game.get_u8(at::LINK_POSITION_MODE) | 8,
            )
        }
        self.halt_link_when_using_items();
        self.game.set_u8(
            at::LINK_DIRECTION,
            self.game.get_u8(at::LINK_DIRECTION) & !0xf,
        );
        let delay = self
            .game
            .get_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK)
            .wrapping_sub(1);
        self.game.set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, delay);
        if (delay as i8) >= 0 {
            return;
        }
        let phase = self.inc8(at::PLAYER_HANDLER_TIMER);
        if phase != 3 {
            self.game
                .set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, DELAYS[usize::from(phase)]);
            return;
        }
        self.game.set_u8(at::LINK_SPEED_SETTING, 0);
        self.game.set_u8(at::PLAYER_HANDLER_TIMER, 0);
        self.game.set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, 0);
        self.game.set_u8(at::LINK_DEBUG_VALUE_2, 0);
        self.game.set_u8(
            at::LINK_POSITION_MODE,
            self.game.get_u8(at::LINK_POSITION_MODE) & !8,
        );
        self.game.set_u8(
            at::BUTTON_MASK_B_Y,
            self.game.get_u8(at::BUTTON_MASK_B_Y) & !0x40,
        )
    }

    pub fn link_item_cane_of_byrna(&mut self) {
        const DELAYS: [u8; 4] = [19, 7, 13, 32];
        if self.search_for_byrna_spark() {
            return;
        }
        if self.game.get_u8(at::BUTTON_MASK_B_Y) & 0x40 == 0 {
            if self.game.get_u8(at::IS_STANDING_IN_DOORWAY) != 0 || !self.check_y_button_press() {
                return;
            }
            if !self.link_check_magic_cost(8) {
                self.link_item_byrna_finish();
                return;
            }
            self.ancilla_add_cane_of_byrna_init_spark(48, 0);
            self.game.set_u8(at::LINK_SPIN_ATTACK_STEP_COUNTER, 0);
            self.game
                .set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, DELAYS[0]);
            self.game.set_u8(at::LINK_VAR30D, 0);
            self.game.set_u8(at::PLAYER_HANDLER_TIMER, 0);
            self.game.set_u8(at::LINK_POSITION_MODE, 8);
            self.game.set_u8(
                at::LINK_CANT_CHANGE_DIRECTION,
                self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) | 1,
            );
            self.game.set_u8(at::LINK_ANIMATION_STEPS, 0)
        }
        self.halt_link_when_using_items();
        self.game.set_u8(
            at::LINK_DIRECTION,
            self.game.get_u8(at::LINK_DIRECTION) & !0xf,
        );
        let delay = self
            .game
            .get_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK)
            .wrapping_sub(1);
        self.game.set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, delay);
        if (delay as i8) >= 0 {
            return;
        }
        let phase = self.inc8(at::PLAYER_HANDLER_TIMER);
        self.game
            .set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, DELAYS[usize::from(phase)]);
        if phase == 1 {
            self.runtime.ancilla_sfx3_near(self.game, 42)
        } else if phase == 3 {
            self.link_item_byrna_finish()
        }
    }

    fn link_item_byrna_finish(&mut self) {
        self.game.set_u8(at::LINK_VAR30D, 0);
        self.game.set_u8(at::PLAYER_HANDLER_TIMER, 0);
        self.game.set_u8(
            at::BUTTON_MASK_B_Y,
            self.game.get_u8(at::BUTTON_MASK_B_Y) & 0x80,
        );
        self.game.set_u8(at::LINK_POSITION_MODE, 0);
        self.game.set_u8(
            at::LINK_CANT_CHANGE_DIRECTION,
            self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) & !1,
        )
    }

    pub fn search_for_byrna_spark(&self) -> bool {
        if self.game.get_u8(at::LINK_POSITION_MODE) & 8 != 0 {
            return false;
        }
        (0..5)
            .rev()
            .any(|i| self.game.get_u8(at::ANCILLA_TYPE + i) == 0x31)
    }

    pub fn link_item_net(&mut self) {
        const TIMERS: [u8; 40] = [
            11, 6, 7, 8, 1, 2, 3, 4, 5, 6, 1, 2, 3, 4, 5, 6, 7, 8, 1, 2, 9, 4, 5, 6, 7, 8, 1, 2, 3,
            4, 10, 8, 1, 2, 3, 4, 5, 6, 7, 8,
        ];
        let base = usize::from(self.game.player().facing() >> 1) * 10;
        if self.game.get_u8(at::BUTTON_MASK_B_Y) & 0x40 == 0 {
            if self.game.get_u8(at::IS_STANDING_IN_DOORWAY) != 0 || !self.check_y_button_press() {
                return;
            }
            self.game.set_u8(at::PLAYER_HANDLER_TIMER, TIMERS[base]);
            self.game.set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, 3);
            self.game.set_u8(at::LINK_VAR30D, 0);
            self.game.set_u8(at::LINK_POSITION_MODE, 16);
            self.game.set_u8(
                at::LINK_CANT_CHANGE_DIRECTION,
                self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) | 1,
            );
            self.game.set_u8(at::LINK_ANIMATION_STEPS, 0);
            self.runtime.ancilla_sfx2_near(self.game, 50);
        }
        self.halt_link_when_using_items();
        self.game.set_u8(
            at::LINK_DIRECTION,
            self.game.get_u8(at::LINK_DIRECTION) & !0xf,
        );
        let delay = self
            .game
            .get_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK)
            .wrapping_sub(1);
        self.game.set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, delay);
        if (delay as i8) >= 0 {
            return;
        }
        let phase = self.inc8(at::LINK_VAR30D);
        self.game.set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, 3);
        // C reads one byte past kBugNetTimers for the final facing/phase,
        // then immediately clears this timer below; that transient read is unobservable.
        if phase != 10 {
            self.game
                .set_u8(at::PLAYER_HANDLER_TIMER, TIMERS[base + usize::from(phase)]);
        }
        if phase == 10 {
            self.game.set_u8(at::LINK_VAR30D, 0);
            self.game.set_u8(at::PLAYER_HANDLER_TIMER, 0);
            self.game.set_u8(
                at::BUTTON_MASK_B_Y,
                self.game.get_u8(at::BUTTON_MASK_B_Y) & 0x80,
            );
            self.game.set_u8(at::LINK_POSITION_MODE, 0);
            self.game.set_u8(
                at::LINK_CANT_CHANGE_DIRECTION,
                self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) & !1,
            );
            self.game.set_u8(at::PLAYER_CEL_X_OFFSET, 0x80);
            self.game.set_u8(at::PLAYER_CEL_Y_OFFSET, 0x80)
        }
    }

    pub fn link_item_shovel_and_flute(&mut self) {
        match self.game.get_u8(at::LINK_ITEM_FLUTE) {
            1 => self.link_item_shovel(),
            2..=u8::MAX => self.link_item_flute(),
            _ => {}
        }
    }

    pub fn link_item_shovel(&mut self) {
        const DELAYS: [u8; 6] = [7, 18, 16, 7, 18, 16];
        const POSES: [u8; 6] = [0, 1, 2, 0, 1, 2];
        if self.game.get_u8(at::BUTTON_MASK_B_Y) & 0x40 == 0 {
            if self.game.get_u8(at::IS_STANDING_IN_DOORWAY) != 0 || !self.check_y_button_press() {
                return;
            }
            self.game
                .set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, DELAYS[0]);
            self.game.set_u8(at::LINK_VAR30D, 0);
            self.game.set_u8(at::PLAYER_HANDLER_TIMER, 0);
            self.game.set_u8(at::LINK_POSITION_MODE, 1);
            self.game.set_u8(
                at::LINK_CANT_CHANGE_DIRECTION,
                self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) | 1,
            );
            self.game.set_u8(at::LINK_ANIMATION_STEPS, 0);
        }
        self.halt_link_when_using_items();
        self.game.set_u8(
            at::LINK_DIRECTION,
            self.game.get_u8(at::LINK_DIRECTION) & !0xf,
        );
        let timer = self
            .game
            .get_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK)
            .wrapping_sub(1);
        self.game.set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, timer);
        if (timer as i8) >= 0 {
            return;
        }
        let phase = self.inc8(at::LINK_VAR30D);
        self.game
            .set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, DELAYS[usize::from(phase)]);
        self.game
            .set_u8(at::PLAYER_HANDLER_TIMER, POSES[usize::from(phase)]);
        if self.game.get_u8(at::PLAYER_HANDLER_TIMER) == 1 {
            self.tile_detect_main_handler(2);
            if self.game.get_u8(at::DIG_FIND) != 0 {
                self.runtime.ancilla_sfx3_near(self.game, 27);
                self.runtime.dig_up_buried_item(self.game);
            }
            if (self.game.get_u16(at::TILEDETECT_THICK_GRASS)
                | self.game.get_u16(at::TILEDETECT_DESTRUCTION_AFTERMATH))
                & 1
                == 0
            {
                self.runtime.ancilla_add_hit_stars(self.game, 22, 0);
                self.runtime.ancilla_sfx2_near(self.game, 5);
            } else {
                self.ancilla_add_shovel_dirt(23, 0);
                if self.game.get_u8(at::IS_ARCHER_OR_SHOVEL_GAME) != 0 {
                    self.runtime.dig_for_prize(self.game);
                }
                self.runtime.ancilla_sfx2_near(self.game, 18);
            }
        }
        if phase == 3 {
            self.game.set_u8(at::LINK_VAR30D, 0);
            self.game.set_u8(at::PLAYER_HANDLER_TIMER, 0);
            self.game.set_u8(
                at::BUTTON_MASK_B_Y,
                self.game.get_u8(at::BUTTON_MASK_B_Y) & 0x80,
            );
            self.game.set_u8(at::LINK_POSITION_MODE, 0);
            self.game.set_u8(
                at::LINK_CANT_CHANGE_DIRECTION,
                self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) & !1,
            );
        }
    }

    pub fn link_handle_y_item(&mut self) {
        if (1..9).contains(&self.game.get_u8(at::BUTTON_B_FRAMES)) {
            return;
        }
        let mut item = self.game.get_u8(at::CURRENT_ITEM_Y);
        if self.game.get_u8(at::LINK_IS_BUNNY_MIRROR) != 0 && !matches!(item, 11 | 20) {
            return;
        }
        if self.game.get_u8(at::IS_ARCHER_OR_SHOVEL_GAME) != 0
            && self.game.get_u8(at::LINK_IS_BUNNY_MIRROR) == 0
        {
            if self.game.get_u8(at::IS_ARCHER_OR_SHOVEL_GAME) == 2 {
                self.link_item_bow()
            } else {
                self.link_item_shovel()
            }
            return;
        }
        let old_down = self.game.get_u8(at::BUTTONS_HELD);
        let old_pressed = self.game.get_u8(at::BUTTONS_PRESSED);
        let old_bottle = self.game.get_u8(at::LINK_ITEM_BOTTLE_INDEX);
        if self.game.get_u8(at::LINK_ITEM_IN_HAND) | self.game.get_u8(at::LINK_POSITION_MODE) == 0
            && old_down & 0x40 == 0
            && let Some((override_item, bottle, pressed)) =
                self.runtime.current_item_button_override(self.game)
        {
            item = override_item;
            if let Some(index) = bottle {
                self.game.set_u8(at::LINK_ITEM_BOTTLE_INDEX, index);
            }
            self.game.set_u8(at::BUTTONS_HELD, old_down | 0x40);
            self.game.set_u8(
                at::BUTTONS_PRESSED,
                old_pressed | if pressed { 0x40 } else { 0 },
            );
        }
        if item != self.game.get_u8(at::CURRENT_ITEM_ACTIVE) {
            if self.game.get_u8(at::CURRENT_ITEM_ACTIVE) == 8
                && self.game.get_u8(at::LINK_ITEM_FLUTE) & 2 != 0
            {
                self.game.set_u8(
                    at::BUTTON_MASK_B_Y,
                    self.game.get_u8(at::BUTTON_MASK_B_Y) & !0x40,
                );
            }
            if self.game.get_u8(at::CURRENT_ITEM_ACTIVE) == 19
                && self.game.get_u8(at::LINK_CAPE_MODE) != 0
            {
                self.link_force_unequip_cape();
            }
        }
        if self.game.get_u8(at::LINK_ITEM_IN_HAND) | self.game.get_u8(at::LINK_POSITION_MODE) == 0 {
            self.game.set_u8(at::CURRENT_ITEM_ACTIVE, item);
        }
        let active = self.game.get_u8(at::CURRENT_ITEM_ACTIVE);
        if matches!(active, 5 | 6) {
            self.game.set_u8(at::EQ_SELECTED_ROD, active - 4);
        }
        match active {
            0 => {}
            _ if self.runtime.use_quest_tool(self.game, active) => {}
            1 => self.link_item_bombs(),
            2 => self.link_item_boomerang(),
            3 => self.link_item_bow(),
            4 => self.link_item_hammer(),
            5 | 6 => self.link_item_rod(),
            7 => self.link_item_net(),
            8 => self.link_item_shovel_and_flute(),
            9 => self.link_item_lamp(),
            10 => self.link_item_powder(),
            11 => self.link_item_bottle(),
            12 => self.link_item_book(),
            13 => self.link_item_cane_of_byrna(),
            14 => self.link_item_hookshot(),
            15 => self.link_item_bombos(),
            16 => self.link_item_ether(),
            17 => self.link_item_quake(),
            18 => self.link_item_cane_of_somaria(),
            19 => self.link_item_cape(),
            20 => self.link_item_mirror(),
            21 => self.link_item_shovel(),
            _ => panic!("invalid active item"),
        }
        self.game.set_u8(at::BUTTONS_HELD, old_down);
        self.game.set_u8(at::BUTTONS_PRESSED, old_pressed);
        self.game.set_u8(at::LINK_ITEM_BOTTLE_INDEX, old_bottle);
    }
    pub fn handle_sword_sfx_and_beam(&mut self) {
        self.game.set_u8(
            at::LINK_DIRECTION,
            self.game.get_u8(at::LINK_DIRECTION) & !0xf,
        );
        self.game.set_u8(at::BUTTON_B_FRAMES, 0);
        self.game.set_u8(at::LINK_SPIN_ATTACK_STEP_COUNTER, 0);
        let sword = self.game.player().sword();
        let healthy_from = self.game.amount(Amount::MaxHealth) - 4;
        // Without any health the original's threshold wraps around.
        if healthy_from >= 0
            && healthy_from < self.game.amount(Amount::Health)
            && sword.wrapping_add(1) & 0xfe != 0
            && sword >= 2
            && !(0..5)
                .rev()
                .any(|i| self.game.get_u8(at::ANCILLA_TYPE + i) == 0x31)
        {
            self.runtime.add_sword_beam(self.game, 0);
        }
        let index = sword.wrapping_sub(1);
        if !matches!(index, 0xfe | 0xff) {
            let pan = self.runtime.calculate_sfx_pan(self.game);
            self.game.set_u8(
                at::SOUND_EFFECT_1,
                FIRE_BEAM_SOUNDS[usize::from(index)] | pan,
            );
        }
        self.game.set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, 1);
    }

    pub fn link_handle_sword_cooldown(&mut self) {
        let delay = self.game.get_u8(at::LINK_SWORD_DELAY_TIMER).wrapping_sub(1);
        self.game.set_u8(at::LINK_SWORD_DELAY_TIMER, delay);
        if (delay as i8) >= 0 {
            return;
        }
        self.game.set_u8(at::LINK_SWORD_DELAY_TIMER, 0);
        if self.game.get_u8(at::LINK_ITEM_IN_HAND) | self.game.get_u8(at::LINK_POSITION_MODE) != 0 {
            return;
        }
        if self.game.get_u8(at::BUTTON_B_FRAMES) < 9 {
            if self.game.get_u8(at::LINK_IS_RUNNING) == 0 {
                self.link_check_for_sword_swing();
            }
        } else {
            self.handle_sword_controls();
        }
    }

    pub fn link_check_for_sword_swing(&mut self) {
        if self.game.get_u8(at::BITFIELD_FOR_A_BUTTON) & 0x10 != 0 {
            return;
        }
        if self.game.get_u8(at::BUTTON_MASK_B_Y) & 0x80 == 0 {
            if self.game.get_u8(at::BUTTONS_PRESSED) & 0x80 == 0 {
                return;
            }
            let doorway = self.game.get_u8(at::IS_STANDING_IN_DOORWAY);
            if doorway != 0 {
                self.runtime
                    .tile_detect_sword_swing_deep_in_door(self.game, doorway);
                if self.game.get_u16(at::WORK + 14) & 0x30 == 0x30 {
                    return;
                }
            }
            self.game.set_u8(
                at::BUTTON_MASK_B_Y,
                self.game.get_u8(at::BUTTON_MASK_B_Y) | 0x80,
            );
            self.handle_sword_sfx_and_beam();
            self.game.set_u8(
                at::LINK_CANT_CHANGE_DIRECTION,
                self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) | 1,
            );
            self.game.set_u8(at::LINK_ANIMATION_STEPS, 0);
        }
        if self.game.get_u8(at::BUTTONS_HELD) & 0x80 == 0 {
            self.game.set_u8(
                at::BUTTON_MASK_B_Y,
                self.game.get_u8(at::BUTTON_MASK_B_Y) | 1,
            );
        }
        self.halt_link_when_using_items();
        self.game.set_u8(
            at::LINK_DIRECTION,
            self.game.get_u8(at::LINK_DIRECTION) & !0xf,
        );
        let delay = self
            .game
            .get_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK)
            .wrapping_sub(1);
        self.game.set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, delay);
        if (delay as i8) < 0 {
            let frame = self.inc8(at::BUTTON_B_FRAMES);
            if frame >= 9 {
                self.handle_sword_controls();
                return;
            }
            self.game.set_u8(
                at::LINK_DELAY_TIMER_SPIN_ATTACK,
                SPIN_ATTACK_DELAYS[usize::from(frame)],
            );
            if frame == 5 {
                let sword = self.game.player().sword();
                if !matches!(sword, 0 | 1 | 0xff) {
                    self.runtime
                        .ancilla_add_sword_swing_sparkle(self.game, 0x26, 4);
                }
                if !matches!(sword, 0 | 0xff) {
                    self.tile_detect_main_handler(if sword == 1 { 1 } else { 6 });
                }
            } else if frame >= 4
                && self.game.get_u8(at::BUTTON_MASK_B_Y) & 1 != 0
                && self.game.get_u8(at::BUTTONS_HELD) & 0x80 != 0
            {
                self.game.set_u8(
                    at::BUTTON_MASK_B_Y,
                    self.game.get_u8(at::BUTTON_MASK_B_Y) & !1,
                );
                self.handle_sword_sfx_and_beam();
                return;
            }
        }
        self.runtime.calculate_sword_hit_box(self.game);
    }

    pub fn handle_sword_controls(&mut self) {
        if self.game.get_u8(at::BUTTONS_HELD) & 0x80 != 0 {
            self.player_sword_spin_attack_jerks_hold_down();
        } else if self.game.get_u8(at::LINK_SPIN_ATTACK_STEP_COUNTER) < 48 {
            self.link_reset_sword_and_item_usage();
        } else {
            self.link_reset_sword_and_item_usage();
            self.game.set_u8(at::LINK_SPIN_ATTACK_STEP_COUNTER, 0);
            self.link_activate_spin_attack();
        }
    }

    pub fn link_activate_spin_attack(&mut self) {
        self.runtime
            .ancilla_add_spin_attack_init_spark(self.game, 42, 0);
        self.link_animate_victory_spin();
    }

    pub fn link_animate_victory_spin(&mut self) {
        self.game
            .set_player_action_state(PlayerState::SpinAttacking as u8);
        let offset = (self.game.player().facing() >> 1).wrapping_mul(12);
        self.game.set_u8(at::LINK_SPIN_OFFSETS, offset);
        self.game.set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, 3);
        self.game.set_u8(
            at::STATE_FOR_SPIN_ATTACK,
            LINK_SPIN_GRAPHICS_BY_DIR[usize::from(offset)],
        );
        self.game.set_u8(at::STEP_COUNTER_FOR_SPIN_ATTACK, 0);
        self.game.set_u8(at::BUTTON_B_FRAMES, 144);
        self.game.set_u8(
            at::LINK_CANT_CHANGE_DIRECTION,
            self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) | 1,
        );
        self.game.set_u8(at::BUTTON_MASK_B_Y, 0x80);
        self.link_state_spin_attack();
    }

    pub fn link_state_spin_attack(&mut self) {
        self.cache_camera_properties_if_outdoors();
        if self.game.get_u8(at::LINK_AUXILIARY_STATE) != 0 {
            for i in (0..5).rev() {
                if matches!(self.game.get_u8(at::ANCILLA_TYPE + i), 0x2a | 0x2b) {
                    self.game.set_u8(at::ANCILLA_TYPE + i, 0);
                }
            }
            self.game.set_player_z(self.game.player().z() & 0xff);
            self.game.set_u8(
                at::LINK_CANT_CHANGE_DIRECTION,
                self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) & !1,
            );
            for address in [
                at::LINK_DELAY_TIMER_SPIN_ATTACK,
                at::BUTTON_B_FRAMES,
                at::BUTTON_MASK_B_Y,
                at::BITFIELD_FOR_A_BUTTON,
                at::STATE_FOR_SPIN_ATTACK,
                at::STEP_COUNTER_FOR_SPIN_ATTACK,
                at::LINK_SPEED_SETTING,
            ] {
                self.game.set_u8(address, 0);
            }
            if self.game.get_u8(at::LINK_ELECTROCUTE_ON_TOUCH) != 0 {
                if self.game.get_u8(at::LINK_CAPE_MODE) != 0 {
                    self.link_force_unequip_cape_quietly();
                }
                self.link_reset_sword_and_item_usage();
                self.game.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 1);
                self.game.set_u8(at::PLAYER_HANDLER_TIMER, 0);
                self.game.set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, 2);
                self.game.set_u8(at::LINK_ANIMATION_STEPS, 0);
                self.game.set_u8(
                    at::LINK_DIRECTION,
                    self.game.get_u8(at::LINK_DIRECTION) & !0xf,
                );
                self.runtime.ancilla_sfx3_near(self.game, 43);
                self.game
                    .set_player_action_state(PlayerState::Electrocution as u8);
                self.link_state_zapped();
            } else {
                self.game
                    .set_player_action_state(PlayerState::RecoilWall as u8);
                self.link_state_recoil();
            }
            return;
        }
        if self.game.get_u8(at::LINK_INCAPACITATED_TIMER) != 0 {
            self.link_handle_recoil_and_timer(false);
        } else {
            self.game.set_u8(at::LINK_DIRECTION, 0);
            self.link_handle_velocity();
            self.link_handle_cardinal_collision();
            self.game
                .set_player_action_state(PlayerState::SpinAttacking as u8);
            self.game.set_u8(at::FALLHOLE_VAR1, 0);
            self.handle_indoor_camera_and_doors();
        }
        let delay = self
            .game
            .get_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK)
            .wrapping_sub(1);
        self.game.set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, delay);
        if (delay as i8) >= 0 {
            return;
        }
        let step = self.inc8(at::STEP_COUNTER_FOR_SPIN_ATTACK);
        if step == 2 {
            self.runtime.ancilla_sfx3_near(self.game, 35);
        }
        if step == 12 {
            self.game.set_u8(
                at::LINK_CANT_CHANGE_DIRECTION,
                self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) & !1,
            );
            for address in [
                at::LINK_DELAY_TIMER_SPIN_ATTACK,
                at::BUTTON_B_FRAMES,
                at::STATE_FOR_SPIN_ATTACK,
                at::STEP_COUNTER_FOR_SPIN_ATTACK,
            ] {
                self.game.set_u8(address, 0);
            }
            if self.game.player().action_state() != PlayerState::SpinAttackMotion as u8 {
                self.game.set_u8(at::BUTTON_MASK_B_Y, 0);
            }
            self.game.set_player_action_state(PlayerState::Ground as u8);
        } else {
            let index = usize::from(step.wrapping_add(self.game.get_u8(at::LINK_SPIN_OFFSETS)));
            self.game
                .set_u8(at::STATE_FOR_SPIN_ATTACK, LINK_SPIN_GRAPHICS_BY_DIR[index]);
            self.game.set_u8(
                at::LINK_DELAY_TIMER_SPIN_ATTACK,
                LINK_SPIN_DELAYS[usize::from(step)],
            );
            self.tile_detect_main_handler(8);
        }
    }

    pub fn player_sword_spin_attack_jerks_hold_down(&mut self) {
        if (self.game.get_u8(at::BITMASK_OF_DRAGSTATE) & 0x80 != 0
            || self.game.get_u8(at::BITMASK_OF_DRAGSTATE) & 9 == 0)
            && self.game.get_u8(at::SET_WHEN_DAMAGING_ENEMIES) == 0
        {
            self.game.set_u8(at::BUTTON_B_FRAMES, 9);
            self.game.set_u8(
                at::LINK_CANT_CHANGE_DIRECTION,
                self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) | 1,
            );
            self.game.set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, 0);
            if !matches!(self.game.get_u8(at::LINK_SPEED_SETTING), 4 | 16) {
                self.game.set_u8(at::LINK_SPEED_SETTING, 12);
                if self.game.player().sword().wrapping_add(1) & !1 == 0 {
                    return;
                }
                if (0..5)
                    .rev()
                    .any(|i| matches!(self.game.get_u8(at::ANCILLA_TYPE + i), 0x30 | 0x31))
                {
                    return;
                }
                if self.game.get_u8(at::LINK_SPIN_ATTACK_STEP_COUNTER) >= 6
                    && self.game.get_u8(at::FRAME_COUNTER) & 3 == 0
                {
                    self.runtime.ancilla_spawn_sword_charge_sparkle(self.game)
                }
                if self.game.get_u8(at::LINK_SPIN_ATTACK_STEP_COUNTER) < 64
                    && self.inc8(at::LINK_SPIN_ATTACK_STEP_COUNTER) == 48
                {
                    self.runtime.ancilla_sfx2_near(self.game, 55);
                    self.runtime
                        .ancilla_add_charged_spin_attack_sparkle(self.game)
                }
            } else {
                self.runtime.calculate_sword_hit_box(self.game)
            }
            return;
        } else if self.game.get_u8(at::SET_WHEN_DAMAGING_ENEMIES) == 1 {
            self.link_reset_sword_and_item_usage();
            return;
        }
        if self.game.get_u8(at::BUTTON_B_FRAMES) == 9 {
            self.game.set_u8(at::BUTTON_B_FRAMES, 10);
            self.game
                .set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, SPIN_ATTACK_DELAYS[10])
        }
        let delay = self
            .game
            .get_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK)
            .wrapping_sub(1);
        self.game.set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, delay);
        if (delay as i8) < 0 {
            let mut frame = self.game.get_u8(at::BUTTON_B_FRAMES).wrapping_add(1);
            if frame == 13 {
                if self.game.player().sword().wrapping_add(1) & !1 != 0
                    && self.game.get_u8(at::BITMASK_OF_DRAGSTATE) & 9 != 0
                {
                    self.runtime.ancilla_add_wall_tap_spark(self.game, 27, 1);
                    let sound = if self.game.get_u8(at::BITMASK_OF_DRAGSTATE) & 8 != 0 {
                        6
                    } else {
                        5
                    };
                    self.runtime.ancilla_sfx2_near(self.game, sound);
                    self.tile_detect_main_handler(1)
                }
                frame = 10
            }
            self.game.set_u8(at::BUTTON_B_FRAMES, frame);
            self.game.set_u8(
                at::LINK_DELAY_TIMER_SPIN_ATTACK,
                SPIN_ATTACK_DELAYS[usize::from(frame)],
            )
        }
        self.runtime.calculate_sword_hit_box(self.game)
    }

    pub fn link_handle_liftables(&mut self) -> u8 {
        const REQUIRED_GLOVES: [u8; 7] = [0, 1, 0, 0, 2, 1, 2];
        const TILE_KIND: [u8; 7] = [2, 3, 1, 4, 0, 5, 6];
        self.game.set_u16(at::TILEDETECT_PIT_TILE, 0);
        self.runtime.tile_detect_reset_state(self.game);
        let direction = usize::from(self.game.player().facing() >> 1);
        let (x_offset, y_offset) = self.runtime.liftable_probe_offset(direction);
        let mask = self.game.get_u16(at::TILEMAP_LOCATION_CALC_MASK);
        let y0 = add_i8(self.game.player().y(), y_offset) & mask;
        let y1 = self.game.player().y().wrapping_add(20) & mask;
        let x0 = (add_i8(self.game.player().x(), x_offset) & mask) >> 3;
        let x1 = (self.game.player().x().wrapping_add(8) & mask) >> 3;
        self.runtime.tile_detection_execute(self.game, x0, y0, 1);
        self.runtime.tile_detection_execute(self.game, x1, y1, 2);
        let mut action = if (self.game.get_u16(at::WORK + 14)
            | u16::from(self.game.get_u8(at::TILEDETECT_VERTICAL_LEDGE)))
            & 1
            != 0
        {
            3
        } else {
            2
        };
        if self.game.get_u8(at::PLAYER_IS_INDOORS) != 0 {
            let tile = self.runtime.dungeon_check_for_liftable_tile(self.game);
            if tile != 0xff {
                self.game.set_u8(
                    at::INTERACTING_WITH_LIFTABLE_TILE_X1,
                    TILE_KIND[usize::from(tile & 0xf)],
                );
            } else {
                if self.game.get_u16(at::TILEDETECT_READ_SOMETHING) & 1 != 0
                    && self.game.player().facing() == 0
                    && self.game.get_u8(at::INTERACTING_WITH_LIFTABLE_TILE_X2) == 0
                {
                    action = 4;
                }
                if self.game.get_u16(at::TILEDETECT_CHEST) & 1 != 0 {
                    action = 5;
                }
                return action;
            }
        } else {
            if self.game.get_u16(at::TILEDETECT_READ_SOMETHING) & 1 == 0 {
                if self.game.get_u16(at::TILEDETECT_CHEST) & 1 != 0 {
                    action = 5;
                }
                return action;
            }
            if self.game.player().facing() == 0
                && self.game.get_u8(at::INTERACTING_WITH_LIFTABLE_TILE_X2) == 0
            {
                action = 4;
                if self.game.get_u16(at::TILEDETECT_CHEST) & 1 != 0 {
                    action = 5;
                }
                return action;
            }
            self.game.set_u8(
                at::INTERACTING_WITH_LIFTABLE_TILE_X1,
                self.game.get_u8(at::INTERACTING_WITH_LIFTABLE_TILE_X2) >> 1,
            );
        }
        let kind = usize::from(self.game.get_u8(at::INTERACTING_WITH_LIFTABLE_TILE_X1));
        if REQUIRED_GLOVES[kind] <= self.game.player().gloves() {
            action = 1;
        }
        if self.game.get_u16(at::TILEDETECT_CHEST) & 1 != 0 {
            action = 5;
        }
        action
    }

    pub fn link_perform_open_chest(&mut self) {
        if self.game.player().facing() != 0
            || self.game.get_u8(at::ITEM_RECEIPT_METHOD) != 0
            || self.game.get_u8(at::LINK_AUXILIARY_STATE) != 0
        {
            return;
        }
        self.game.set_u8(at::BITFIELD_FOR_A_BUTTON, 0);
        let tile = self.game.get_u8(at::INDEX_OF_INTERACTING_TILE);
        let Some((mut item, chest_position)) = self.runtime.open_chest(self.game, tile) else {
            self.game.set_u8(at::ITEM_RECEIPT_METHOD, 0);
            return;
        };
        self.game.set_u8(at::ITEM_RECEIPT_METHOD, 1);
        let alternate = match item {
            12 => 68,
            18 => 53,
            42 => 70,
            _ => 0xff,
        };
        if alternate != 0xff && self.runtime.receipt_item_present(self.game, item) {
            item = alternate;
        }
        self.link_receive_item(item, chest_position)
    }

    pub fn link_perform_throw(&mut self) {
        const LIFT_TILES: [u8; 9] = [0x54, 0x52, 0x50, 0xff, 0x51, 0x53, 0x55, 0x56, 0x57];
        if self.game.get_u8(at::FLAG_IS_SPRITE_TO_PICK_UP)
            | self.game.get_u8(at::FLAG_IS_ANCILLA_TO_PICK_UP)
            == 0
        {
            self.link_reset_sword_and_item_usage();
            self.game.set_u8(at::BITFIELD_FOR_A_BUTTON, 0);
            if !(0..16)
                .rev()
                .any(|i| self.game.get_u8(at::SPRITE_STATE + i) == 0)
            {
                return;
            }
            if matches!(
                self.game.get_u8(at::INTERACTING_WITH_LIFTABLE_TILE_X1),
                5 | 6
            ) {
                self.game.set_u8(at::PLAYER_HANDLER_TIMER, 1)
            } else {
                let indoors = self.game.get_u8(at::PLAYER_IS_INDOORS) != 0;
                let (attribute, x, y) = self.runtime.lift_and_replace_tile(self.game, indoors);
                let Some(kind) = LIFT_TILES.iter().rposition(|&v| v == attribute) else {
                    return;
                };
                self.game.set_u8(at::FLAG_IS_SPRITE_TO_PICK_UP, 1);
                self.runtime
                    .sprite_spawn_throwable_terrain(self.game, kind, x, y);
                self.game.set_u8(
                    at::BUTTONS_PRESSED_2,
                    self.game.get_u8(at::BUTTONS_PRESSED_2) & !0x80,
                );
                self.game.set_u8(at::PLAYER_HANDLER_TIMER, 0)
            }
        } else {
            self.game.set_u8(at::PLAYER_HANDLER_TIMER, 0)
        }
        self.game.set_u8(at::BUTTON_MASK_B_Y, 0);
        self.game.set_u8(at::SOME_ANIMATION_TIMER, 6);
        self.game.set_u8(at::LINK_PICKING_THROW_STATE, 1);
        self.game.set_u8(at::LINK_STATE_BITS, 0x80);
        self.game.set_u8(at::SOME_ANIMATION_TIMER_STEPS, 0);
        self.game.set_u8(at::LINK_SPEED_SETTING, 12);
        self.game.set_u8(at::LINK_ANIMATION_STEPS, 0);
        self.game.set_u8(
            at::LINK_DIRECTION,
            self.game.get_u8(at::LINK_DIRECTION) & 0xf0,
        );
        self.game.set_u8(
            at::LINK_CANT_CHANGE_DIRECTION,
            self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) | 1,
        )
    }

    pub fn link_a_press_perform_basic(&mut self, action_x2: u8) {
        match action_x2 >> 1 {
            0 => self.link_perform_prayer(),
            1 => self.link_perform_throw(),
            2 => self.link_perform_dash(),
            3 => self.link_perform_grab(),
            4 => self.link_perform_read(),
            5 => self.link_perform_open_chest(),
            6 => self.link_perform_statue_drag(),
            7 => self.link_perform_rupee_pull(),
            _ => panic!("invalid A-button action"),
        }
    }

    pub fn link_a_press_lift_carry_throw(&mut self) {
        const TIMER: [u8; 10] = [8, 24, 8, 24, 8, 32, 6, 8, 13, 13];
        const POSE: [u8; 10] = [0, 1, 0, 1, 0, 1, 0, 1, 2, 3];
        const CARRY_TIMER: [u8; 29] = [
            6, 7, 7, 5, 10, 0, 23, 0, 18, 0, 18, 0, 8, 0, 8, 0, 254, 255, 17, 0, 0x54, 0x52, 0x50,
            0xff, 0x51, 0x53, 0x55, 0x56, 0x57,
        ];
        if self.game.get_u8(at::LINK_STATE_BITS) == 0 {
            return;
        }
        if self.game.get_u8(at::LINK_PICKING_THROW_STATE) & 2 != 0
            && self.game.get_u8(at::SOME_ANIMATION_TIMER) >= 5
        {
            self.game.set_u8(at::SOME_ANIMATION_TIMER, 5);
        }
        if self.game.get_u8(at::LINK_PICKING_THROW_STATE) != 0 {
            self.halt_link_when_using_items();
        }
        if self.game.get_u8(at::LINK_PICKING_THROW_STATE) & 1 != 0 {
            self.game.set_u8(at::LINK_ANIMATION_STEPS, 0);
            self.game.set_u8(at::LINK_COUNTER_VAR1, 0);
            self.game.set_u8(
                at::LINK_DIRECTION,
                self.game.get_u8(at::LINK_DIRECTION) & !0xf,
            );
        }
        let timer = self.game.get_u8(at::SOME_ANIMATION_TIMER).wrapping_sub(1);
        self.game.set_u8(at::SOME_ANIMATION_TIMER, timer);
        if timer != 0 {
            return;
        }
        if self.game.get_u8(at::LINK_PICKING_THROW_STATE) & 2 != 0 {
            self.game.set_u8(at::LINK_STATE_BITS, 0);
            self.game.set_u8(at::BITMASK_OF_DRAGSTATE, 0);
            self.game.set_u8(at::LINK_SPEED_SETTING, 0);
            if self.game.player().action_state() == 24 {
                self.game.set_player_action_state(0);
            }
        } else if self.game.get_u8(at::PLAYER_HANDLER_TIMER) != 0 {
            let phase = self.game.get_u8(at::PLAYER_HANDLER_TIMER);
            if phase.wrapping_add(1) != 9 {
                let phase = phase.wrapping_add(1);
                self.game.set_u8(at::PLAYER_HANDLER_TIMER, phase);
                self.game
                    .set_u8(at::SOME_ANIMATION_TIMER, TIMER[usize::from(phase)]);
                self.game
                    .set_u8(at::SOME_ANIMATION_TIMER_STEPS, POSE[usize::from(phase)]);
                if phase == 6 {
                    self.game.set_u8(at::DUNG_SECRETS_UNK1, 0);
                    let indoors = self.game.get_u8(at::PLAYER_IS_INDOORS) != 0;
                    let (kind, x, y) = self.runtime.lift_and_replace_tile(self.game, indoors);
                    self.game.set_player_action_state(24);
                    self.game.set_u8(at::FLAG_IS_SPRITE_TO_PICK_UP, 1);
                    self.runtime.sprite_spawn_throwable_terrain(
                        self.game,
                        usize::from((kind & 0xf) + 1),
                        x,
                        y,
                    );
                    self.game.set_u8(
                        at::BUTTONS_PRESSED_2,
                        self.game.get_u8(at::BUTTONS_PRESSED_2) & !0x80,
                    );
                }
                return;
            }
        } else {
            let step = self.game.get_u8(at::SOME_ANIMATION_TIMER_STEPS);
            if usize::from(step) >= CARRY_TIMER.len() - 1 {
                return;
            }
            let next = step.wrapping_add(1);
            self.game.set_u8(at::SOME_ANIMATION_TIMER_STEPS, next);
            self.game
                .set_u8(at::SOME_ANIMATION_TIMER, CARRY_TIMER[usize::from(next)]);
            if next != 3 {
                return;
            }
        }
        self.game.set_u8(at::LINK_PICKING_THROW_STATE, 0);
        self.game.set_u8(
            at::LINK_CANT_CHANGE_DIRECTION,
            self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) & !1,
        );
    }

    pub fn link_handle_a_press(&mut self) {
        const ABILITY: [u8; 8] = [0xe0, 0x40, 4, 0xe0, 0xe0, 0xe0, 0xe0, 0xe0];
        self.game.set_u8(at::FLAG_IS_SPRITE_TO_PICK_UP_CACHED, 0);
        if self.game.get_u8(at::LINK_ITEM_IN_HAND) != 0
            || self.game.get_u8(at::LINK_POSITION_MODE) & 0x1f != 0
            || self.game.get_u8(at::LIFT_BLOCKED) != 0
        {
            return;
        }
        if self.game.get_u8(at::BUTTON_B_FRAMES) < 9
            && self.game.get_u8(at::BUTTON_MASK_B_Y) & 0x80 != 0
        {
            return;
        }
        if self.game.get_u8(at::LINK_STATE_BITS) | self.game.get_u8(at::LINK_GRABBING_WALL) == 0 {
            let action;
            if !self.link_check_new_a_press() {
                self.game.set_u8(at::BITFIELD_FOR_A_BUTTON, 0);
                return;
            }
            if self.game.get_u8(at::LINK_NEED_FOR_PULLFORRUPEES_SPRITE) != 0
                && self.game.player().facing() == 0
            {
                action = 7;
            } else if self.game.get_u8(at::LINK_IS_NEAR_MOVEABLE_STATUE) != 0 {
                action = 6;
            } else {
                if self.game.get_u8(at::FLAG_IS_ANCILLA_TO_PICK_UP) == 0 {
                    if self.game.get_u8(at::FLAG_IS_SPRITE_TO_PICK_UP) == 0 {
                        action = self.link_handle_liftables();
                    } else {
                        self.game.set_u8(
                            at::FLAG_IS_SPRITE_TO_PICK_UP_CACHED,
                            self.game.get_u8(at::FLAG_IS_SPRITE_TO_PICK_UP),
                        );
                        action = 1;
                    }
                } else {
                    action = 1;
                }
                if action == 1 {
                    if self.game.get_u8(at::BUTTON_B_FRAMES) != 0 {
                        self.link_reset_sword_and_item_usage();
                    }
                    if self.game.get_u8(at::LINK_ITEM_IN_HAND)
                        | self.game.get_u8(at::LINK_POSITION_MODE)
                        != 0
                    {
                        self.game.set_u8(at::LINK_ITEM_IN_HAND, 0);
                        self.game.set_u8(at::LINK_POSITION_MODE, 0);
                        self.link_reset_boomerang_y_stuff();
                        self.game.set_u8(at::FLAG_FOR_BOOMERANG_IN_PLACE, 0);
                        if self.game.get_u8(at::ANCILLA_TYPE) == 5 {
                            self.game.set_u8(at::ANCILLA_TYPE, 0);
                        }
                    }
                }
            }
            if ABILITY[usize::from(action)] & self.game.get_u8(at::LINK_ABILITY_FLAGS) == 0 {
                self.game.set_u8(at::BITFIELD_FOR_A_BUTTON, 0);
                return;
            }
            self.game.set_u8(at::TILE_ACTION_INDEX, action);
            self.link_a_press_perform_basic(action.wrapping_mul(2));
        }
        self.game
            .set_u8(at::UNUSED_2, self.game.get_u8(at::TILE_ACTION_INDEX));
        match self.game.get_u8(at::TILE_ACTION_INDEX) {
            1 => self.link_a_press_lift_carry_throw(),
            3 => self.link_a_press_pull_object(),
            6 => self.link_a_press_statue_drag(),
            _ => {}
        }
    }

    pub fn link_state_recoil(&mut self) {
        self.save_safe_return_coordinates();
        self.link_handle_change_in_z_velocity();
        self.game.set_u8(at::LINK_CANT_CHANGE_DIRECTION, 0);
        self.game.set_u8(at::DRAW_WATER_RIPPLES_OR_GRASS, 0);
        if (self.game.player().z_low() as i8) >= 0
            || (self.game.player().actual_velocity_z() as i8) >= 0
        {
            self.link_handle_recoil_and_timer(false);
            return;
        }
        self.tile_detect_main_handler(5);
        if self.game.get_u16(at::TILEDETECT_DEEPWATER) & 1 != 0 {
            self.game
                .set_player_action_state(PlayerState::Swimming as u8);
            self.link_set_to_deep_water();
            self.link_reset_sword_and_item_usage();
            self.runtime.ancilla_add_splash(self.game, 21, 0);
            self.link_handle_recoil_and_timer(true);
        } else {
            let recoil = self.inc8(at::LINK_RECOILMODE_TIMER);
            if recoil != 4 {
                // Preserve C's unusual `do ... while (!--s)` exactly. It
                // shifts twice only when the starting counter is one, and
                // once for every other nonzero value.
                self.game.set_player_actual_velocity_z(recoil_z_velocity(
                    self.game.get_u8(at::LINK_ACTUAL_VEL_Z_COPY),
                    recoil,
                ))
            } else {
                self.game.set_u8(at::LINK_RECOILMODE_TIMER, 3)
            }
            self.link_handle_recoil_and_timer(false)
        }
    }

    pub fn link_handle_recoil_and_timer(&mut self, jump_into_middle: bool) {
        let mut finish_landing = jump_into_middle;
        if !jump_into_middle {
            self.game.set_u8(at::LINK_X_PAGE_MOVEMENT_DELTA, 0);
            self.game.set_u8(at::LINK_Y_PAGE_MOVEMENT_DELTA, 0);
            self.game.set_u8(at::LINK_NUM_ORTHOGONAL_DIRECTIONS, 0);
            self.link_handle_recoiling();
            let timer = self
                .game
                .get_u8(at::LINK_INCAPACITATED_TIMER)
                .wrapping_sub(1);
            self.game.set_u8(at::LINK_INCAPACITATED_TIMER, timer);
            if timer == 0 {
                self.game.set_u8(at::LINK_INCAPACITATED_TIMER, 1);
                let z = (self.game.player().z_low() & 0xfe) as i8;
                if z <= 0 && (self.game.player().actual_velocity_z() as i8) < 0 {
                    if self.game.get_u8(at::LINK_AUXILIARY_STATE) != 0 {
                        self.game.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 0);
                        let previous = self.game.player().action_state();
                        self.game.set_u16(at::SCRATCH_B, u16::from(previous));
                        if previous != 6 {
                            for a in [
                                at::BUTTON_B_FRAMES,
                                at::BUTTON_MASK_B_Y,
                                at::LINK_DELAY_TIMER_SPIN_ATTACK,
                                at::LINK_SPIN_ATTACK_STEP_COUNTER,
                            ] {
                                self.game.set_u8(a, 0);
                            }
                        }
                        self.link_splash_upon_landing();
                        if self.game.get_u8(at::LINK_IS_BUNNY_MIRROR) == 0
                            || self.game.get_u8(at::LINK_IS_IN_DEEP_WATER) == 0
                        {
                            if self.game.get_u8(at::LINK_WANT_MAKE_NOISE_WHEN_DASHED) != 0 {
                                self.game.set_u8(at::LINK_WANT_MAKE_NOISE_WHEN_DASHED, 0);
                                self.runtime.ancilla_sfx2_near(self.game, 33);
                            } else if previous != 2 && self.game.player().action_state() != 4 {
                                self.runtime.ancilla_sfx2_near(self.game, 33);
                            }
                            if self.game.player().action_state() == 4 {
                                self.link_force_unequip_cape_quietly();
                                if self.game.get_u8(at::PLAYER_IS_INDOORS) != 0
                                    && previous != 2
                                    && self.game.player().flippers() != 0
                                {
                                    self.game.set_u8(at::LINK_IS_ON_LOWER_LEVEL, 1);
                                }
                                self.runtime.ancilla_add_splash(self.game, 21, 0);
                            }
                            self.tile_detect_main_handler(0);
                            if self.game.get_u16(at::TILEDETECT_THICK_GRASS) & 1 != 0 {
                                self.runtime.ancilla_sfx2_near(self.game, 26);
                            }
                            if self.game.get_u16(at::TILEDETECT_SHALLOW_WATER) & 1 != 0
                                && self.game.get_u8(at::SOUND_EFFECT_1) != 36
                            {
                                self.runtime.ancilla_sfx2_near(self.game, 28);
                            }
                            if self.game.get_u16(at::TILEDETECT_DEEPWATER) & 1 != 0 {
                                self.game.set_player_action_state(4);
                                self.link_set_to_deep_water();
                                self.link_reset_sword_and_item_usage();
                                self.runtime.ancilla_add_splash(self.game, 21, 0);
                            }
                        }
                        if self.game.get_u8(at::LINK_IS_ON_LOWER_LEVEL) == 2 {
                            self.game.set_u8(at::LINK_IS_ON_LOWER_LEVEL, 0);
                        }
                        if self.game.get_u8(at::ABOUT_TO_JUMP_OFF_LEDGE) != 0 {
                            self.dungeon_handle_layer_change();
                        }
                        finish_landing = true;
                    }
                    self.game.set_u8(at::LINK_ANIMATION_STEPS, 0);
                    self.game.set_u8(at::LINK_INCAPACITATED_TIMER, 0);
                }
            }
        } else {
            if self.game.get_u8(at::LINK_IS_ON_LOWER_LEVEL) == 2 {
                self.game.set_u8(at::LINK_IS_ON_LOWER_LEVEL, 0);
            }
            if self.game.get_u8(at::ABOUT_TO_JUMP_OFF_LEDGE) != 0 {
                self.dungeon_handle_layer_change();
            }
            self.game.set_u8(at::LINK_ANIMATION_STEPS, 0);
            self.game.set_u8(at::LINK_INCAPACITATED_TIMER, 0);
        }
        if finish_landing {
            self.game.set_player_z(0);
            self.game.set_u8(at::LINK_AUXILIARY_STATE, 0);
            self.game.set_u8(at::LINK_SPEED_SETTING, 0);
            self.game.set_u8(at::LINK_CANT_CHANGE_DIRECTION, 0);
            for a in [
                at::LINK_ITEM_IN_HAND,
                at::LINK_POSITION_MODE,
                at::PLAYER_HANDLER_TIMER,
                at::LINK_DISABLE_SPRITE_DAMAGE,
                at::LINK_ELECTROCUTE_ON_TOUCH,
                at::LINK_ACTUAL_VEL_X,
                at::LINK_ACTUAL_VEL_Y,
            ] {
                self.game.set_u8(a, 0);
            }
        }
        if self.game.player().action_state() != 5
            && self.game.get_u8(at::LINK_INCAPACITATED_TIMER) >= 33
        {
            let t = self.game.get_u8(at::RECOIL_START_Z).wrapping_sub(1);
            self.game.set_u8(at::RECOIL_START_Z, t);
            if (t as i8) >= 0 {
                self.link_recoil_finish();
                return;
            }
            self.game.set_u8(
                at::RECOIL_START_Z,
                self.game.get_u8(at::LINK_INCAPACITATED_TIMER) >> 4,
            );
        }
        self.flag67_with_directions();
        if self.game.player().action_state() != 6 {
            self.link_handle_diagonal_collision();
            if self.game.get_u8(at::LINK_DIRECTION) & 3 == 0 {
                self.game.set_player_actual_velocity_x(0);
            }
            if self.game.get_u8(at::LINK_DIRECTION) & 0xc == 0 {
                self.game.set_player_actual_velocity_y(0);
            }
        }
        self.link_move_position();
        self.link_recoil_finish();
    }

    fn link_recoil_finish(&mut self) {
        if self.game.player().action_state() != 6 {
            self.link_handle_cardinal_collision();
            self.game.set_u8(at::FALLHOLE_VAR1, 0);
        }
        self.handle_indoor_camera_and_doors();
        if matches!(self.game.player().z_low(), 0 | 0xe0..=0xff) {
            self.runtime.player_tile_detect_nearby(self.game);
            if self.game.get_u16(at::TILEDETECT_PIT_TILE) & 0xf == 0xf {
                self.game.set_player_action_state(1);
                self.game.set_u8(at::LINK_SPEED_SETTING, 4);
            }
        }
        self.game.set_player_z_high(0)
    }

    pub fn link_state_default(&mut self) {
        self.cache_camera_properties_if_outdoors();
        if self.link_handle_bunny_transformation() {
            if self.game.player().action_state() == PlayerState::PermaBunny as u8 {
                self.player_handler_17_bunny();
            }
            return;
        }
        self.game.set_u8(at::FALLHOLE_VAR2, 0);
        if self.game.get_u8(at::LINK_AUXILIARY_STATE) != 0 {
            self.handle_link_from_1d();
        } else {
            self.player_handler_00_ground_3();
        }
    }

    pub fn player_handler_00_ground_3(&mut self) {
        self.applied_movement_to_camera = false;
        self.game.set_player_z(0xffff);
        self.game.set_player_actual_velocity_z(0xff);
        self.game.set_u8(at::LINK_RECOILMODE_TIMER, 0);
        if !self.link_handle_toss() {
            self.link_handle_a_press();
            if self.game.get_u8(at::LINK_STATE_BITS) | self.game.get_u8(at::LINK_GRABBING_WALL) == 0
                && self.game.get_u8(at::SWORD_RAISED_POSE) == 0
                && self.game.player().action_state() != PlayerState::StartDash as u8
            {
                self.link_handle_y_item();
                if self.runtime.enhanced_features0() & 4096 != 0
                    && ((self.game.get_u8(at::MAIN_MODULE_INDEX) == 14
                        && self.game.get_u8(at::SUBMODULE_INDEX) != 2)
                        || matches!(self.game.player().action_state(), 8..=10))
                {
                    return self.stop_and_follow_with_camera();
                }
                if self.game.quest().hero_is_armed(self.game.memory()) {
                    self.link_handle_sword_cooldown();
                    if self.game.player().action_state() == PlayerState::SpinAttacking as u8 {
                        return self.stop_and_follow_with_camera();
                    }
                }
            }
        }
        self.link_handle_cape_passive_lift_check();
        if self.game.get_u8(at::LINK_INCAPACITATED_TIMER) != 0 {
            self.game.set_u8(at::LINK_MOVING_AGAINST_DIAG_TILE, 0);
            for address in [
                at::LINK_VAR30D,
                at::LINK_VAR30E,
                at::SOME_ANIMATION_TIMER_STEPS,
                at::BITFIELD_FOR_A_BUTTON,
                at::LINK_PICKING_THROW_STATE,
                at::LINK_STATE_BITS,
                at::LINK_GRABBING_WALL,
            ] {
                self.game.set_u8(address, 0);
            }
            if self.game.get_u8(at::BUTTON_MASK_B_Y) & 0x80 == 0 {
                self.game.set_u8(
                    at::LINK_CANT_CHANGE_DIRECTION,
                    self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) & !1,
                );
            }
            self.link_handle_recoil_and_timer(false);
            return;
        }
        if self.game.get_u8(at::SWORD_RAISED_POSE) != 0 {
            self.game.set_u8(at::LINK_DIRECTION, 0);
        } else if self.game.get_u8(at::LINK_IS_TRANSFORMING) == 0
            && self.game.get_u8(at::LINK_GRABBING_WALL) & !2 == 0
            && self.game.get_u8(at::LINK_STATE_BITS) & 0x7f == 0
            && (self.game.get_u8(at::LINK_STATE_BITS) & 0x80 == 0
                || self.game.get_u8(at::LINK_PICKING_THROW_STATE) & 1 == 0)
            && self.game.get_u8(at::LINK_ITEM_IN_HAND) == 0
            && self.game.get_u8(at::LINK_POSITION_MODE) == 0
            && (self.game.get_u8(at::BUTTON_B_FRAMES) >= 9
                || self.game.get_u8(at::BUTTON_MASK_B_Y) & 0x20 != 0
                || self.game.get_u8(at::BUTTON_MASK_B_Y) & 0x80 == 0)
        {
            if self.game.get_u8(at::LINK_FLAG_MOVING) != 0 {
                self.game.set_swim_speed_limit(SwimAxis::Vertical, 0x180);
                self.game.set_swim_speed_limit(SwimAxis::Horizontal, 0x180);
                self.link_handle_swim_movements();
                return;
            }
            self.reset_all_acceleration();
            let mut direction = self.game.get_u16(at::FORCE_MOVE_ANY_DIRECTION) as u8 & 0xf;
            if direction == 0 && self.game.get_u8(at::LINK_GRABBING_WALL) & 2 == 0 {
                direction = self.game.get_u8(at::BUTTONS_HELD) & 0xf;
                if direction == 0 {
                    for address in [
                        at::LINK_X_VEL,
                        at::LINK_Y_VEL,
                        at::LINK_DIRECTION,
                        at::LINK_DIRECTION_LAST,
                        at::LINK_ANIMATION_STEPS,
                    ] {
                        self.game.set_u8(address, 0);
                    }
                    self.game.set_u8(
                        at::BITMASK_OF_DRAGSTATE,
                        self.game.get_u8(at::BITMASK_OF_DRAGSTATE) & !0xf,
                    );
                    self.game.set_u8(at::LINK_TIMER_PUSH_GET_TIRED, 32);
                    self.game.set_u8(at::LINK_TIMER_JUMP_LEDGE, 19);
                }
            }
            if direction != 0 {
                self.game.set_u8(at::LINK_DIRECTION, direction);
                if direction != self.game.get_u8(at::LINK_DIRECTION_LAST) {
                    self.game.set_u8(at::LINK_DIRECTION_LAST, direction);
                    self.game.set_u8(at::LINK_MOVING_AGAINST_DIAG_TILE, 0);
                    for address in [
                        at::LINK_SUBPIXEL_X,
                        at::LINK_SUBPIXEL_Y,
                        at::BITMASK_OF_DRAGSTATE,
                    ] {
                        self.game.set_u8(address, 0);
                    }
                    self.game.set_u8(at::LINK_TIMER_PUSH_GET_TIRED, 32);
                    self.game.set_u8(at::LINK_TIMER_JUMP_LEDGE, 19);
                }
            }
        }
        self.link_handle_diagonal_collision();
        self.link_handle_velocity();
        self.link_handle_cardinal_collision();
        self.link_handle_moving_animation_full_long_entry();
        if self.game.get_u8(at::SWORD_RAISED_POSE) != 0 {
            self.stop_and_follow_with_camera();
        } else {
            self.follow_with_camera();
        }
    }

    fn stop_and_follow_with_camera(&mut self) {
        self.game.set_player_velocity_y(0);
        self.game.set_player_velocity_x(0);
        self.follow_with_camera();
    }

    fn follow_with_camera(&mut self) {
        self.game.set_u8(at::FALLHOLE_VAR1, 0);
        // Moving the picture twice in one turn puts it in the wrong place.
        if self.applied_movement_to_camera && self.runtime.enhanced_features0() & 4096 != 0 {
            return;
        }
        self.handle_indoor_camera_and_doors();
    }

    pub fn handle_link_from_1d(&mut self) {
        for address in [
            at::LINK_ITEM_IN_HAND,
            at::LINK_POSITION_MODE,
            at::LINK_DEBUG_VALUE_1,
            at::LINK_DEBUG_VALUE_2,
            at::LINK_VAR30D,
            at::LINK_VAR30E,
            at::SOME_ANIMATION_TIMER_STEPS,
            at::BITFIELD_FOR_A_BUTTON,
            at::LINK_STATE_BITS,
            at::LINK_PICKING_THROW_STATE,
            at::LINK_GRABBING_WALL,
            at::BITMASK_OF_DRAGSTATE,
        ] {
            self.game.set_u8(address, 0);
        }
        self.game.set_u8(
            at::BUTTON_MASK_B_Y,
            self.game.get_u8(at::BUTTON_MASK_B_Y) & !0x40,
        );
        self.link_reset_swimming_state();
        self.game.set_u8(
            at::LINK_CANT_CHANGE_DIRECTION,
            self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) & !1,
        );
        self.game.set_player_z(self.game.player().z() & 0xff);
        if self.game.get_u8(at::LINK_ELECTROCUTE_ON_TOUCH) != 0 {
            if self.game.get_u8(at::LINK_CAPE_MODE) != 0 {
                self.link_force_unequip_cape_quietly();
            }
            self.link_reset_sword_and_item_usage();
            self.game.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 1);
            self.game.set_u8(at::PLAYER_HANDLER_TIMER, 0);
            self.game.set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, 2);
            self.game.set_u8(at::LINK_ANIMATION_STEPS, 0);
            self.game.set_u8(
                at::LINK_DIRECTION,
                self.game.get_u8(at::LINK_DIRECTION) & !0xf,
            );
            self.runtime.ancilla_sfx3_near(self.game, 43);
            self.game
                .set_player_action_state(PlayerState::Electrocution as u8);
            self.link_state_zapped();
        } else {
            self.game.set_u8(at::LINK_MOVING_AGAINST_DIAG_TILE, 0);
            self.game
                .set_player_action_state(PlayerState::RecoilWall as u8);
            self.link_state_recoil();
        }
    }

    pub fn link_state_temporary_bunny(&mut self) {
        let timer = self.game.get_u16(at::LINK_TIMER_TEMPBUNNY);
        if timer == 0 {
            self.runtime.ancilla_add_cape_poof(self.game, 0x23, 4);
            self.runtime.ancilla_sfx2_near(self.game, 0x15);
            self.game.set_u8(at::LINK_BUNNY_TRANSFORM_TIMER, 32);
            self.game.set_player_action_state(PlayerState::Ground as u8);
            self.link_reset_properties_c();
            self.game.set_u8(at::LINK_NEED_FOR_POOF_FOR_TRANSFORM, 0);
            self.game.set_u8(at::LINK_IS_BUNNY, 0);
            self.game.set_u8(at::LINK_IS_BUNNY_MIRROR, 0);
            self.runtime.load_actual_gear_palettes(self.game);
            self.game.set_u8(at::LINK_NEED_FOR_POOF_FOR_TRANSFORM, 0);
            self.link_state_default();
        } else {
            self.game
                .set_u16(at::LINK_TIMER_TEMPBUNNY, timer.wrapping_sub(1));
            self.player_handler_17_bunny();
        }
    }

    pub fn player_handler_17_bunny(&mut self) {
        self.cache_camera_properties_if_outdoors();
        self.game.set_u8(at::FALLHOLE_VAR2, 0);
        if self.game.get_u8(at::LINK_IS_IN_DEEP_WATER) == 0 {
            if self.game.get_u8(at::LINK_AUXILIARY_STATE) == 0 {
                self.link_temp_bunny_func2();
                return;
            }
            if self.game.hero_keeps_shape() {
                self.game.set_u8(at::LINK_IS_BUNNY_MIRROR, 0);
            }
        }
        self.link_state_bunny_recache();
    }

    pub fn link_temp_bunny_func2(&mut self) {
        if self.game.get_u8(at::LINK_INCAPACITATED_TIMER) != 0 {
            self.link_handle_recoil_and_timer(false);
            return;
        }
        self.game.set_player_z(0xffff);
        self.game.set_player_actual_velocity_z(0xff);
        self.game.set_u8(at::LINK_RECOILMODE_TIMER, 0);
        if self.game.get_u8(at::LINK_FLAG_MOVING) != 0 {
            self.game.set_swim_speed_limit(SwimAxis::Vertical, 0x180);
            self.game.set_swim_speed_limit(SwimAxis::Horizontal, 0x180);
            self.link_handle_swim_movements();
            return;
        }
        self.reset_all_acceleration();
        self.link_handle_y_item();
        let mut direction = self.game.get_u16(at::FORCE_MOVE_ANY_DIRECTION) as u8 & 0xf;
        if direction == 0 {
            direction = self.game.get_u8(at::BUTTONS_HELD) & 0xf;
        }
        if direction == 0 {
            for address in [
                at::LINK_X_VEL,
                at::LINK_Y_VEL,
                at::LINK_DIRECTION,
                at::LINK_DIRECTION_LAST,
                at::LINK_ANIMATION_STEPS,
            ] {
                self.game.set_u8(address, 0);
            }
            self.game.set_u8(
                at::BITMASK_OF_DRAGSTATE,
                self.game.get_u8(at::BITMASK_OF_DRAGSTATE) & !9,
            );
            self.game.set_u8(at::LINK_TIMER_PUSH_GET_TIRED, 32);
            self.game.set_u8(at::LINK_TIMER_JUMP_LEDGE, 19);
        } else {
            self.game.set_u8(at::LINK_DIRECTION, direction);
            if direction != self.game.get_u8(at::LINK_DIRECTION_LAST) {
                self.game.set_u8(at::LINK_DIRECTION_LAST, direction);
                for address in [
                    at::LINK_SUBPIXEL_X,
                    at::LINK_SUBPIXEL_Y,
                    at::LINK_MOVING_AGAINST_DIAG_TILE,
                    at::BITMASK_OF_DRAGSTATE,
                ] {
                    self.game.set_u8(address, 0);
                }
                self.game.set_u8(at::LINK_TIMER_PUSH_GET_TIRED, 32);
                self.game.set_u8(at::LINK_TIMER_JUMP_LEDGE, 19);
            }
        }
        self.link_handle_diagonal_collision();
        self.link_handle_velocity();
        self.link_handle_cardinal_collision();
        self.link_handle_moving_animation_full_long_entry();
        self.game.set_u8(at::FALLHOLE_VAR1, 0);
        self.handle_indoor_camera_and_doors();
    }

    pub fn link_state_holding_big_rock(&mut self) {
        if self.game.get_u8(at::LINK_AUXILIARY_STATE) != 0 {
            for address in [
                at::LINK_ITEM_IN_HAND,
                at::LINK_POSITION_MODE,
                at::LINK_DEBUG_VALUE_1,
                at::LINK_DEBUG_VALUE_2,
                at::LINK_VAR30D,
                at::LINK_VAR30E,
                at::SOME_ANIMATION_TIMER_STEPS,
                at::BITFIELD_FOR_A_BUTTON,
                at::LINK_STATE_BITS,
                at::LINK_PICKING_THROW_STATE,
                at::LINK_GRABBING_WALL,
                at::BITMASK_OF_DRAGSTATE,
            ] {
                self.game.set_u8(address, 0);
            }
            self.game.set_u8(
                at::LINK_CANT_CHANGE_DIRECTION,
                self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) & !1,
            );
            self.game.set_player_z(self.game.player().z() & 0xff00);
            if self.game.get_u8(at::LINK_ELECTROCUTE_ON_TOUCH) != 0 {
                self.link_reset_sword_and_item_usage();
                self.game.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 1);
                self.game.set_u8(at::PLAYER_HANDLER_TIMER, 0);
                self.game.set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, 2);
                self.game.set_u8(at::LINK_ANIMATION_STEPS, 0);
                self.game.set_u8(
                    at::LINK_DIRECTION,
                    self.game.get_u8(at::LINK_DIRECTION) & !0xf,
                );
                self.runtime.ancilla_sfx3_near(self.game, 43);
                self.game
                    .set_player_action_state(PlayerState::Electrocution as u8);
                self.link_state_zapped();
            } else {
                self.game
                    .set_player_action_state(PlayerState::RecoilWall as u8);
                self.link_state_recoil();
            }
            return;
        }
        self.game.set_player_z(0xffff);
        self.game.set_player_actual_velocity_z(0xff);
        self.game.set_u8(at::LINK_RECOILMODE_TIMER, 0);
        if self.game.get_u8(at::LINK_INCAPACITATED_TIMER) != 0 {
            for address in [
                at::LINK_VAR30D,
                at::LINK_VAR30E,
                at::SOME_ANIMATION_TIMER_STEPS,
                at::BITFIELD_FOR_A_BUTTON,
                at::LINK_STATE_BITS,
                at::LINK_PICKING_THROW_STATE,
                at::LINK_GRABBING_WALL,
            ] {
                self.game.set_u8(address, 0);
            }
            if self.game.get_u8(at::BUTTON_MASK_B_Y) & 0x80 == 0 {
                self.game.set_u8(
                    at::LINK_CANT_CHANGE_DIRECTION,
                    self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) & !1,
                );
            }
            self.link_handle_recoil_and_timer(false);
            return;
        }
        self.link_handle_a_press();
        let direction = self.game.get_u8(at::BUTTONS_HELD) & 0xf;
        if direction == 0 {
            for address in [
                at::LINK_Y_VEL,
                at::LINK_X_VEL,
                at::LINK_DIRECTION,
                at::LINK_DIRECTION_LAST,
                at::LINK_ANIMATION_STEPS,
            ] {
                self.game.set_u8(address, 0);
            }
            self.game.set_u8(
                at::BITMASK_OF_DRAGSTATE,
                self.game.get_u8(at::BITMASK_OF_DRAGSTATE) & !9,
            );
            self.game.set_u8(at::LINK_TIMER_PUSH_GET_TIRED, 32);
            self.game.set_u8(at::LINK_TIMER_JUMP_LEDGE, 19);
        } else {
            self.game.set_u8(at::LINK_DIRECTION, direction);
            if direction != self.game.get_u8(at::LINK_DIRECTION_LAST) {
                self.game.set_u8(at::LINK_DIRECTION_LAST, direction);
                for address in [
                    at::LINK_SUBPIXEL_X,
                    at::LINK_SUBPIXEL_Y,
                    at::LINK_MOVING_AGAINST_DIAG_TILE,
                    at::BITMASK_OF_DRAGSTATE,
                ] {
                    self.game.set_u8(address, 0);
                }
                self.game.set_u8(at::LINK_TIMER_PUSH_GET_TIRED, 32);
                self.game.set_u8(at::LINK_TIMER_JUMP_LEDGE, 19);
            }
        }
        self.link_handle_moving_animation_full_long_entry();
        self.game.set_u8(at::FALLHOLE_VAR1, 0);
        self.handle_indoor_camera_and_doors();
    }

    pub fn player_handler_04_swimming(&mut self) {
        if self.game.get_u8(at::LINK_AUXILIARY_STATE) != 0 {
            self.game
                .set_player_action_state(PlayerState::RecoilWall as u8);
            self.game.set_player_z(self.game.player().z() & 0xff);
            self.reset_all_acceleration();
            self.game.set_u8(at::LINK_MAYBE_SWIM_FASTER, 0);
            self.game.set_u8(at::LINK_SWIM_HARD_STROKE, 0);
            self.game.set_u8(
                at::LINK_CANT_CHANGE_DIRECTION,
                self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) & !1,
            );
            self.link_state_recoil();
            return;
        }
        for address in [
            at::BUTTON_MASK_B_Y,
            at::BUTTON_B_FRAMES,
            at::LINK_DELAY_TIMER_SPIN_ATTACK,
            at::LINK_SPIN_ATTACK_STEP_COUNTER,
            at::LINK_STATE_BITS,
            at::LINK_PICKING_THROW_STATE,
        ] {
            self.game.set_u8(address, 0);
        }
        if self.game.player().flippers() == 0 {
            return;
        }
        if self.game.swim_axis(SwimAxis::Vertical).speed()
            | self.game.swim_axis(SwimAxis::Horizontal).speed()
            == 0
        {
            if self.game.swim_axis(SwimAxis::Vertical).mode_low() != 2
                && self.game.swim_axis(SwimAxis::Horizontal).mode_low() != 2
            {
                self.reset_all_acceleration();
            }
            self.game.set_u8(
                at::LINK_ANIMATION_STEPS,
                self.game.get_u8(at::LINK_ANIMATION_STEPS) & 1,
            );
            if self.inc8(at::LINK_COUNTER_VAR1) >= 16 {
                self.game.set_u8(at::LINK_COUNTER_VAR1, 0);
                self.game.set_u8(at::SWIM_ARM_FRAME, 0);
                self.game.set_u8(
                    at::LINK_ANIMATION_STEPS,
                    (self.game.get_u8(at::LINK_ANIMATION_STEPS) & 1) ^ 1,
                );
            }
        } else if self.inc8(at::LINK_COUNTER_VAR1) >= 8 {
            self.game.set_u8(at::LINK_COUNTER_VAR1, 0);
            let frame = self.game.get_u8(at::LINK_ANIMATION_STEPS).wrapping_add(1) & 3;
            self.game.set_u8(at::LINK_ANIMATION_STEPS, frame);
            self.game
                .set_u8(at::SWIM_ARM_FRAME, SWIMMING_TAB1[usize::from(frame)]);
        }
        if self.game.get_u8(at::LINK_SWIM_HARD_STROKE) == 0 {
            // A, not X, beside B and Y.
            let stroke = (self.game.get_u8(at::BUTTONS_PRESSED_2) & 0x80
                | self.game.get_u8(at::BUTTONS_PRESSED))
                & 0xc0;
            if self.game.swim_axis(SwimAxis::Vertical).speed()
                | self.game.swim_axis(SwimAxis::Horizontal).speed()
                == 0
                || stroke == 0
            {
                self.link_handle_swim_movements();
                return;
            }
            self.game.set_u8(at::LINK_SWIM_HARD_STROKE, stroke);
            self.runtime.ancilla_sfx2_near(self.game, 37);
            self.game.set_u8(at::LINK_MAYBE_SWIM_FASTER, 1);
            self.game.set_u8(at::SWIMMING_COUNTDOWN, 7);
            self.link_handle_swim_accels();
        }
        let countdown = self.game.get_u8(at::SWIMMING_COUNTDOWN).wrapping_sub(1);
        self.game.set_u8(at::SWIMMING_COUNTDOWN, countdown);
        if (countdown as i8) < 0 {
            self.game.set_u8(at::SWIMMING_COUNTDOWN, 7);
            if self.inc8(at::LINK_MAYBE_SWIM_FASTER) == 5 {
                self.game.set_u8(at::LINK_MAYBE_SWIM_FASTER, 0);
                self.game.set_u8(
                    at::LINK_SWIM_HARD_STROKE,
                    self.game.get_u8(at::LINK_SWIM_HARD_STROKE) & !0xc0,
                );
            }
        }
        self.link_handle_swim_movements();
    }

    pub fn link_state_exiting_dash(&mut self) {
        self.cache_camera_properties_if_outdoors();
        if self.game.get_u8(at::BUTTONS_HELD) & 0xf != 0
            || self.game.get_u8(at::LINK_COUNTDOWN_FOR_DASH) >= 16
        {
            self.game.set_u8(at::LINK_COUNTDOWN_FOR_DASH, 0);
            self.game.set_u8(at::LINK_SPEED_SETTING, 0);
            self.game.set_player_action_state(PlayerState::Ground as u8);
            self.game.set_u8(at::LINK_IS_RUNNING, 0);
            self.game.set_swim_acceleration_mode(
                SwimAxis::Vertical,
                self.game.swim_axis(SwimAxis::Vertical).acceleration_mode() & 0xff00,
            );
            if self.game.get_u8(at::BUTTON_B_FRAMES) < 9 {
                self.game.set_u8(at::LINK_CANT_CHANGE_DIRECTION, 0);
            }
        } else {
            self.inc8(at::LINK_COUNTDOWN_FOR_DASH);
        }
        self.link_handle_moving_animation_full_long_entry();
    }

    pub fn link_state_tree_pull(&mut self) {
        const STEPS2: [u8; 10] = [0, 1, 2, 3, 4, 0, 1, 2, 3, 0x20];
        self.cache_camera_properties_if_outdoors();
        if self.game.get_u8(at::LINK_AUXILIARY_STATE) != 0 {
            self.handle_link_from_1d();
            return;
        }
        if self.game.get_u8(at::LINK_GRABBING_WALL) != 0 {
            if self.game.get_u8(at::BUTTON_MASK_B_Y) == 0 {
                if self.game.get_u8(at::BUTTONS_HELD_2) & 0x80 == 0 {
                    self.game.set_u8(at::LINK_GRABBING_WALL, 0);
                    self.game.set_u8(at::LINK_VAR30D, 0);
                    self.game.set_u8(at::SOME_ANIMATION_TIMER, 2);
                    self.game.set_u8(at::SOME_ANIMATION_TIMER_STEPS, 0);
                    self.game.set_u8(at::LINK_CANT_CHANGE_DIRECTION, 0);
                    self.game.set_player_action_state(PlayerState::Ground as u8);
                    self.link_state_default();
                    return;
                }
                if self.game.get_u8(at::BUTTONS_HELD) & 4 != 0 {
                    self.game.set_u8(at::BUTTON_MASK_B_Y, 4);
                    self.runtime.ancilla_sfx2_near(self.game, 0x22);
                } else {
                    self.link_move_position();
                    self.link_handle_cardinal_collision();
                    self.handle_indoor_camera_and_doors();
                    return;
                }
            }
            if self.game.get_u8(at::BUTTON_MASK_B_Y) != 0 {
                let timer = self.game.get_u8(at::SOME_ANIMATION_TIMER).wrapping_sub(1);
                self.game.set_u8(at::SOME_ANIMATION_TIMER, timer);
                if (timer as i8) < 0 {
                    let step = self.inc8(at::LINK_VAR30D);
                    self.game.set_u8(
                        at::SOME_ANIMATION_TIMER_STEPS,
                        if step == 7 {
                            GRAB_WALL_ANIM_TIMER[0]
                        } else {
                            GRAB_WALL_ANIM_STEPS[usize::from(step)]
                        },
                    );
                    self.game.set_u8(
                        at::SOME_ANIMATION_TIMER,
                        if step == 7 {
                            CAPE_DEPLETION_TIMERS[0]
                        } else {
                            GRAB_WALL_ANIM_TIMER[usize::from(step)]
                        },
                    );
                    if step == 7 {
                        self.game.set_u8(at::LINK_GRABBING_WALL, 0);
                        self.game.set_u8(at::LINK_VAR30D, 0);
                        self.game.set_u8(at::SOME_ANIMATION_TIMER, 2);
                        self.game.set_u8(at::SOME_ANIMATION_TIMER_STEPS, 0);
                        self.game.set_u8(at::LINK_STATE_BITS, 1);
                        self.game.set_u8(at::LINK_PICKING_THROW_STATE, 0);
                    } else {
                        self.link_move_position();
                        self.link_handle_cardinal_collision();
                        self.handle_indoor_camera_and_doors();
                        return;
                    }
                } else {
                    self.link_move_position();
                    self.link_handle_cardinal_collision();
                    self.handle_indoor_camera_and_doors();
                    return;
                }
            }
        }
        if self.game.get_u8(at::BITMASK_OF_DRAGSTATE) & 9 != 0 {
            self.game.set_player_facing(0);
            self.game.set_u8(at::LINK_STATE_BITS, 0);
            self.game.set_u8(at::LINK_CANT_CHANGE_DIRECTION, 0);
            self.game.set_player_action_state(PlayerState::Ground as u8);
            return;
        }
        if self.game.get_u8(at::LINK_VAR30D) == 9 {
            if self.game.get_u8(at::BUTTONS_PRESSED) & 0xf != 0 {
                self.game.set_player_action_state(PlayerState::Ground as u8);
                self.link_state_default();
                return;
            }
        } else {
            self.runtime.ancilla_add_dash_dust(self.game, true, 0x1e, 0);
            let timer = self.game.get_u8(at::SOME_ANIMATION_TIMER).wrapping_sub(1);
            self.game.set_u8(at::SOME_ANIMATION_TIMER, timer);
            if (timer as i8) < 0 {
                let step = self.inc8(at::LINK_VAR30D);
                self.game
                    .set_u8(at::SOME_ANIMATION_TIMER_STEPS, STEPS2[usize::from(step)]);
                self.game.set_u8(at::SOME_ANIMATION_TIMER, 2);
                self.game.set_player_actual_velocity_y(48);
                if step == 9 {
                    self.game.set_player_facing(0);
                    self.game.set_u8(at::LINK_STATE_BITS, 0);
                    self.game.set_u8(at::LINK_CANT_CHANGE_DIRECTION, 0);
                    self.game.set_player_action_state(PlayerState::Ground as u8);
                    return;
                }
            }
            self.flag67_with_directions();
            if self.game.get_u8(at::LINK_DIRECTION) & 3 == 0 {
                self.game.set_player_actual_velocity_x(0);
            }
            if self.game.get_u8(at::LINK_DIRECTION) & 0xc == 0 {
                self.game.set_player_actual_velocity_y(0);
            }
            self.link_move_position();
        }
        self.link_handle_cardinal_collision();
        self.handle_indoor_camera_and_doors();
    }

    pub fn link_state_handling_jump(&mut self) {
        self.game
            .set_player_actual_velocity_z(self.game.get_u8(at::LINK_ACTUAL_VEL_Z_MIRROR));
        self.game.set_u8(
            at::LINK_ACTUAL_VEL_Z_COPY,
            self.game.get_u8(at::LINK_ACTUAL_VEL_Z_COPY_MIRROR),
        );
        self.game
            .set_player_z_low(self.game.get_u8(at::LINK_Z_COORD_MIRROR));
        let vz = self.game.player().actual_velocity_z().wrapping_sub(2);
        self.game.set_player_actual_velocity_z(vz);
        self.link_move_position();
        if (vz as i8) < 0 {
            if vz < 0xa0 {
                self.game.set_player_actual_velocity_z(0xa0);
            }
            if self.game.player().z_low() >= 0xf0 {
                self.game.set_player_z(0);
                if matches!(self.game.player().action_state(), 12 | 14) {
                    self.tile_detect_main_handler(0);
                    if self.game.get_u16(at::TILEDETECT_DEEPWATER) & 1 != 0 {
                        self.game
                            .set_player_action_state(PlayerState::Swimming as u8);
                        self.link_set_to_deep_water();
                        self.link_reset_sword_and_item_usage();
                        self.runtime.ancilla_add_splash(self.game, 21, 0);
                    } else if self.game.get_u16(at::TILEDETECT_PIT_TILE) & 1 != 0 {
                        self.game.set_u8(at::FALL_FRAME_TIMER, 9);
                        self.game.set_u8(at::LINK_THIS_CONTROLS_SPRITE_CEL, 0);
                        self.game.set_u8(at::PLAYER_NEAR_PIT_STATE, 1);
                        self.game
                            .set_player_action_state(PlayerState::FallingIntoHole as u8);
                        self.link_finish_jump_landing();
                        return;
                    }
                }
                self.link_splash_upon_landing();
                if self.game.player().action_state() != PlayerState::Swimming as u8
                    && self.game.get_u8(at::LINK_IS_IN_DEEP_WATER) == 0
                {
                    self.runtime.ancilla_sfx2_near(self.game, 33);
                }
                self.link_finish_jump_landing();
                return;
            }
        }
        self.game.set_player_velocity_y(
            self.game
                .get_u8(at::LINK_Z_COORD_MIRROR)
                .wrapping_sub(self.game.player().z_low()),
        );
        self.game.set_u8(
            at::LINK_ACTUAL_VEL_Z_MIRROR,
            self.game.player().actual_velocity_z(),
        );
        self.game.set_u8(
            at::LINK_ACTUAL_VEL_Z_COPY_MIRROR,
            self.game.get_u8(at::LINK_ACTUAL_VEL_Z_COPY),
        );
        self.game
            .set_u8(at::LINK_Z_COORD_MIRROR, self.game.player().z_low());
    }

    fn link_finish_jump_landing(&mut self) {
        if self.game.player().action_state() != PlayerState::Swimming as u8
            || self.game.get_u8(at::LINK_IS_BUNNY_MIRROR) == 0
        {
            self.game.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 0);
        }
        self.game.set_u8(at::ALLOW_SCROLL_Z, 0);
        self.game.set_u8(at::LINK_AUXILIARY_STATE, 0);
        self.game.set_player_actual_velocity_z(0xff);
        self.game.set_player_z(0xffff);
        self.game.set_u8(at::LINK_INCAPACITATED_TIMER, 0);
        if self.game.get_u8(at::PLAYER_IS_INDOORS) == 0 {
            self.game.set_u8(at::LINK_IS_ON_LOWER_LEVEL, 0);
        }
        self.game.set_u8(
            at::LINK_ACTUAL_VEL_Z_MIRROR,
            self.game.player().actual_velocity_z(),
        );
        self.game.set_u8(
            at::LINK_ACTUAL_VEL_Z_COPY_MIRROR,
            self.game.get_u8(at::LINK_ACTUAL_VEL_Z_COPY),
        );
        self.game
            .set_u8(at::LINK_Z_COORD_MIRROR, self.game.player().z_low());
    }

    pub fn link_state_hopping_horizontally_ow(&mut self) {
        self.game.set_u8(
            at::LINK_DIRECTION,
            if (self.game.player().actual_velocity_x() as i8) < 0 {
                6
            } else {
                5
            },
        );
        self.game.set_u8(at::LINK_CANT_CHANGE_DIRECTION, 0);
        self.game.set_player_actual_velocity_y(0);
        self.game.set_u8(at::DRAW_WATER_RIPPLES_OR_GRASS, 0);
        self.link_state_handling_jump();
    }

    pub fn link_state_0f(&mut self) {
        panic!("unreachable player state 0x0f")
    }

    pub fn link_state_hopping_diagonally_up_ow(&mut self) {
        self.game.set_u8(at::DRAW_WATER_RIPPLES_OR_GRASS, 0);
        self.player_change_z(2);
        self.link_move_position();
        if (self.game.player().z_low() as i8) < 0 {
            self.link_splash_upon_landing();
            if self.game.player().action_state() != PlayerState::Swimming as u8
                && self.game.get_u8(at::LINK_IS_IN_DEEP_WATER) == 0
            {
                self.runtime.ancilla_sfx2_near(self.game, 33);
            }
            self.game.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 0);
            self.game.set_u8(at::LINK_AUXILIARY_STATE, 0);
            self.game.set_player_actual_velocity_z(0xff);
            self.game.set_player_z(0xffff);
            self.game.set_u8(at::LINK_INCAPACITATED_TIMER, 0);
            self.game.set_u8(at::LINK_CANT_CHANGE_DIRECTION, 0);
        }
    }

    pub fn link_state_hopping_diagonally_down_ow(&mut self) {
        const VX: [u8; 24] = [
            4, 4, 4, 10, 10, 10, 11, 18, 18, 18, 20, 20, 20, 20, 22, 22, 26, 26, 26, 26, 28, 28,
            28, 28,
        ];
        let direction = if (self.game.player().actual_velocity_x() as i8) < 0 {
            2
        } else {
            3
        };
        self.game
            .set_u8(at::LINK_LAST_DIRECTION_MOVED_TOWARDS, direction);
        self.game.set_u8(at::LINK_CANT_CHANGE_DIRECTION, 0);
        self.game.set_player_actual_velocity_y(0);
        self.game.set_u8(at::DRAW_WATER_RIPPLES_OR_GRASS, 0);
        if self.game.get_u8(at::LINK_INCAPACITATED_TIMER) == 0
            && self.game.get_u8(at::LINK_ACTUAL_VEL_Z_MIRROR) == 0
        {
            self.game.set_u8(at::LINK_LAST_DIRECTION_MOVED_TOWARDS, 1);
            let old_x = self.game.player().x();
            self.runtime.ancilla_sfx2_near(self.game, 32);
            self.link_hop_find_landing_spot_diagonally_down();
            self.game.set_player_x(old_x);
            let distance = self
                .game
                .player()
                .y()
                .wrapping_sub(self.game.get_u16(at::LINK_Y_COORD_ORIGINAL));
            let velocity = VX[usize::from(((distance >> 3).min(23)) as u8)];
            self.game.set_player_actual_velocity_x(if direction != 2 {
                velocity
            } else {
                0u8.wrapping_sub(velocity)
            });
            if self.game.get_u8(at::PLAYER_IS_INDOORS) == 0 {
                self.game.set_u8(at::LINK_IS_ON_LOWER_LEVEL, 2);
            }
        }
        self.link_state_handling_jump();
    }

    pub fn link_state_hookshotting(&mut self) {
        const YA: [i8; 4] = [-8, -16, 0, 0];
        const XA: [i8; 4] = [0, 0, 4, -12];
        const YV: [i8; 4] = [-64, 64, 0, 0];
        const XV: [i8; 4] = [0, 0, -64, 64];
        self.game.set_u8(at::LINK_GIVE_DAMAGE, 0);
        self.game.set_u8(at::LINK_AUXILIARY_STATE, 0);
        self.game.set_u8(at::LINK_INCAPACITATED_TIMER, 0);
        let slot = (0..5)
            .rev()
            .find(|&i| self.game.get_u8(at::ANCILLA_TYPE + i) == 0x1f);
        let Some(_slot) = slot else {
            let delay = self
                .game
                .get_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK)
                .wrapping_sub(1);
            self.game.set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, delay);
            if (delay as i8) >= 0 {
                return;
            }
            self.game.set_u8(at::PLAYER_HANDLER_TIMER, 0);
            self.game.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 0);
            self.game.set_u8(
                at::BUTTON_MASK_B_Y,
                self.game.get_u8(at::BUTTON_MASK_B_Y) & !0x40,
            );
            self.game.set_u8(
                at::LINK_CANT_CHANGE_DIRECTION,
                self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) & !1,
            );
            self.game.set_u8(
                at::LINK_POSITION_MODE,
                self.game.get_u8(at::LINK_POSITION_MODE) & !4,
            );
            self.game.set_player_action_state(PlayerState::Ground as u8);
            if self.game.get_u8(at::BUTTON_B_FRAMES) >= 9 {
                self.game.set_u8(at::BUTTON_B_FRAMES, 9);
            }
            return;
        };
        let delay = self
            .game
            .get_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK)
            .wrapping_sub(1);
        self.game.set_u8(
            at::LINK_DELAY_TIMER_SPIN_ATTACK,
            if (delay as i8) < 0 { 0 } else { delay },
        );
        if self.game.get_u8(at::RELATED_TO_HOOKSHOT) == 0 {
            let [x, y] = [self.game.player().x(), self.game.player().y()];
            self.game.set_u8(at::LINK_Y_COORD_SAFE_RETURN_LO, y as u8);
            self.game.set_u8(at::LINK_X_COORD_SAFE_RETURN_LO, x as u8);
            self.game.set_player_velocity_y(0);
            self.game.set_player_velocity_x(0);
            self.link_handle_cardinal_collision();
            return;
        }
        self.game.set_u8(at::PLAYER_ON_SOMARIA_PLATFORM, 0);
        let effect = usize::from(self.game.get_u8(at::HOOKSHOT_EFFECT_INDEX));
        let timer = self
            .game
            .get_u8(at::ANCILLA_ITEM_TO_LINK + effect)
            .wrapping_sub(1);
        self.game.set_u8(at::ANCILLA_ITEM_TO_LINK + effect, timer);
        if (timer as i8) >= 0 {
            let direction = usize::from(self.game.get_u8(at::ANCILLA_DIR + effect));
            let x = u16::from_le_bytes([
                self.game.get_u8(at::ANCILLA_X_LO + effect),
                self.game.get_u8(at::ANCILLA_X_HI + effect),
            ]);
            let y = u16::from_le_bytes([
                self.game.get_u8(at::ANCILLA_Y_LO + effect),
                self.game.get_u8(at::ANCILLA_Y_HI + effect),
            ]);
            self.game.set_player_actual_velocity_y(0);
            self.game.set_player_actual_velocity_x(0);
            let yd = add_i8(y, YA[direction]).wrapping_sub(self.game.player().y()) as i16;
            if yd.unsigned_abs() >= 2 {
                self.game.set_player_actual_velocity_y(YV[direction] as u8);
            }
            let xd = add_i8(x, XA[direction]).wrapping_sub(self.game.player().x()) as i16;
            if xd.unsigned_abs() >= 2 {
                self.game.set_player_actual_velocity_x(XV[direction] as u8);
            }
            if self.game.player().actual_velocity_y() | self.game.player().actual_velocity_x() != 0
            {
                self.link_move_position();
                self.tile_detect_main_handler(5);
                if self.game.get_u8(at::PLAYER_IS_INDOORS) != 0 {
                    let ledges = (self.game.get_u8(at::TILEDETECT_VERTICAL_LEDGE) >> 4)
                        | self.game.get_u8(at::TILEDETECT_VERTICAL_LEDGE)
                        | self.game.get_u8(at::DETECTION_OF_LEDGE_TILES_HORIZ_UPHORIZ);
                    if ledges & 1 != 0 {
                        let t = self.game.get_u8(at::HOOKSHOT_VAR1).wrapping_sub(1);
                        self.game.set_u8(at::HOOKSHOT_VAR1, t);
                        if (t as i8) < 0 {
                            self.game.set_u8(at::HOOKSHOT_VAR1, 3);
                            self.game.set_u8(
                                at::RELATED_TO_HOOKSHOT,
                                self.game.get_u8(at::RELATED_TO_HOOKSHOT) ^ 2,
                            );
                        }
                    }
                }
                self.game.set_u8(at::DRAW_WATER_RIPPLES_OR_GRASS, 0);
                if self.game.get_u8(at::RELATED_TO_HOOKSHOT) & 2 == 0 {
                    if self.game.get_u16(at::TILEDETECT_THICK_GRASS) & 1 != 0 {
                        self.game.set_u8(at::DRAW_WATER_RIPPLES_OR_GRASS, 2);
                        if !self.link_permission_for_slosh_sounds() {
                            self.runtime.ancilla_sfx2_near(self.game, 26);
                        }
                    } else if (self.game.get_u16(at::TILEDETECT_SHALLOW_WATER)
                        | self.game.get_u16(at::TILEDETECT_DEEPWATER))
                        & 1
                        != 0
                    {
                        self.game.set_u8(at::DRAW_WATER_RIPPLES_OR_GRASS, 1);
                        self.runtime.ancilla_sfx2_near(
                            self.game,
                            if self
                                .game
                                .quest()
                                .is_swamp(self.game.get_u8(at::OVERWORLD_SCREEN_INDEX))
                            {
                                27
                            } else {
                                28
                            },
                        );
                    }
                }
                self.handle_indoor_camera_and_doors();
                return;
            }
        } else {
            self.game.set_u8(at::ANCILLA_ITEM_TO_LINK + effect, 0);
        }
        self.game.set_u8(at::ANCILLA_TYPE + effect, 0);
        self.game
            .set_u8(at::FOLLOWER_VAR7, self.game.get_u8(at::FOLLOWER_VAR1));
        for address in [
            at::PLAYER_HANDLER_TIMER,
            at::LINK_DELAY_TIMER_SPIN_ATTACK,
            at::RELATED_TO_HOOKSHOT,
            at::LINK_DISABLE_SPRITE_DAMAGE,
        ] {
            self.game.set_u8(address, 0);
        }
        self.game.set_player_action_state(PlayerState::Ground as u8);
        self.game.set_u8(
            at::BUTTON_MASK_B_Y,
            self.game.get_u8(at::BUTTON_MASK_B_Y) & !0x40,
        );
        self.game.set_u8(
            at::LINK_CANT_CHANGE_DIRECTION,
            self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) & !1,
        );
        self.game.set_u8(
            at::LINK_POSITION_MODE,
            self.game.get_u8(at::LINK_POSITION_MODE) & !4,
        );
        if self.game.get_u8(at::ANCILLA_ARR1 + effect) != 0 {
            self.game.set_u8(
                at::LINK_IS_ON_LOWER_LEVEL_MIRROR,
                self.game.get_u8(at::LINK_IS_ON_LOWER_LEVEL_MIRROR) ^ 1,
            );
            self.game.set_u8(
                at::DUNG_CUR_FLOOR,
                self.game.get_u8(at::DUNG_CUR_FLOOR).wrapping_sub(1),
            );
            if self.game.get_u16(at::KIND_OF_IN_ROOM_STAIRCASE) == 0 {
                self.game.set_u8(
                    at::DUNGEON_ROOM_INDEX2,
                    self.game.get_u8(at::DUNGEON_ROOM_INDEX),
                );
                self.game.set_u8(
                    at::DUNGEON_ROOM_INDEX,
                    self.game.get_u8(at::DUNGEON_ROOM_INDEX).wrapping_add(0x10),
                );
            }
            if self.game.get_u16(at::KIND_OF_IN_ROOM_STAIRCASE) != 2 {
                self.game.set_u8(
                    at::LINK_IS_ON_LOWER_LEVEL,
                    self.game.get_u8(at::LINK_IS_ON_LOWER_LEVEL) ^ 1,
                );
            }
            self.runtime.dungeon_flag_room_data_quadrants(self.game);
        }
        self.runtime.player_tile_detect_nearby(self.game);
        if self.game.get_u16(at::TILEDETECT_DEEPWATER) & 0xf != 0
            && self.game.get_u8(at::LINK_IS_IN_DEEP_WATER) == 0
        {
            self.game.set_u8(at::LINK_IS_IN_DEEP_WATER, 1);
            self.game.set_u8(
                at::LINK_SOME_DIRECTION_BITS,
                self.game.get_u8(at::LINK_DIRECTION_LAST),
            );
            self.link_reset_swimming_state();
            self.runtime.ancilla_add_splash(self.game, 21, 0);
            self.game
                .set_player_action_state(PlayerState::Swimming as u8);
            self.link_force_unequip_cape_quietly();
            for address in [
                at::LINK_STATE_BITS,
                at::LINK_PICKING_THROW_STATE,
                at::LINK_GRABBING_WALL,
                at::LINK_SPEED_SETTING,
            ] {
                self.game.set_u8(address, 0);
            }
            if self.game.get_u8(at::PLAYER_IS_INDOORS) != 0 {
                self.game.set_u8(at::LINK_IS_ON_LOWER_LEVEL, 1);
            }
            if self.game.get_u8(at::BUTTON_B_FRAMES) >= 9 {
                self.game.set_u8(at::BUTTON_B_FRAMES, 9);
            }
        } else if self.game.get_u16(at::TILEDETECT_PIT_TILE) & 0xf != 0 {
            self.game.set_u8(at::FALL_FRAME_TIMER, 9);
            self.game.set_u8(at::LINK_THIS_CONTROLS_SPRITE_CEL, 0);
            self.game.set_u8(at::PLAYER_NEAR_PIT_STATE, 1);
            self.game
                .set_player_action_state(PlayerState::FallingIntoHole as u8);
            if self.game.get_u8(at::BUTTON_B_FRAMES) >= 9 {
                self.game.set_u8(at::BUTTON_B_FRAMES, 9);
            }
        } else {
            self.save_safe_return_coordinates();
            self.link_handle_cardinal_collision();
            self.handle_indoor_camera_and_doors();
        }
    }

    pub fn link_state_dashing(&mut self) {
        const FACING: [u8; 4] = [8, 4, 2, 1];
        const SOUND_MASK: [u8; 3] = [7, 15, 15];
        const TURN: [u8; 16] = [0, 1, 2, 0, 4, 4, 4, 0, 8, 8, 8, 0, 0, 0, 0, 0];
        self.cache_camera_properties_if_outdoors();
        if self.link_handle_bunny_transformation() {
            if self.game.player().action_state() == 23 {
                self.player_handler_17_bunny();
            }
            return;
        }
        if self.game.get_u8(at::LINK_IS_RUNNING) == 0 {
            for a in [
                at::LINK_DISABLE_SPRITE_DAMAGE,
                at::LINK_COUNTDOWN_FOR_DASH,
                at::LINK_SPEED_SETTING,
                at::LINK_CANT_CHANGE_DIRECTION,
            ] {
                self.game.set_u8(a, 0);
            }
            self.game.set_player_action_state(0);
            return;
        }
        if self.game.get_u8(at::BUTTON_MASK_B_Y) & 0x80 != 0
            && self.game.get_u8(at::BUTTON_B_FRAMES) >= 9
        {
            self.game.set_u8(at::BUTTON_B_FRAMES, 9);
        }
        self.game.set_u8(at::FALLHOLE_VAR2, 0);
        if self.game.get_u8(at::LINK_AUXILIARY_STATE) != 0 {
            for a in [
                at::LINK_DISABLE_SPRITE_DAMAGE,
                at::LINK_COUNTDOWN_FOR_DASH,
                at::LINK_SPEED_SETTING,
                at::LINK_CANT_CHANGE_DIRECTION,
                at::LINK_IS_RUNNING,
                at::BITMASK_OF_DRAGSTATE,
            ] {
                self.game.set_u8(a, 0);
            }
            if self.game.get_u8(at::LINK_ELECTROCUTE_ON_TOUCH) != 0 {
                if self.game.get_u8(at::LINK_CAPE_MODE) != 0 {
                    self.link_force_unequip_cape_quietly();
                }
                self.link_reset_sword_and_item_usage();
                self.game.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 1);
                self.game.set_u8(at::PLAYER_HANDLER_TIMER, 0);
                self.game.set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, 2);
                self.game.set_u8(at::LINK_ANIMATION_STEPS, 0);
                self.game.set_u8(
                    at::LINK_DIRECTION,
                    self.game.get_u8(at::LINK_DIRECTION) & !0xf,
                );
                self.runtime.ancilla_sfx3_near(self.game, 43);
                self.game.set_player_action_state(7);
                self.link_state_zapped();
            } else {
                self.game.set_player_action_state(2);
                self.link_state_recoil();
            }
            return;
        }
        let countdown = self.game.get_u8(at::LINK_COUNTDOWN_FOR_DASH);
        let mut sound = countdown;
        if sound == 0 {
            sound = self.game.get_u8(at::INDEX_OF_DASHING_SFX);
            self.game
                .set_u8(at::INDEX_OF_DASHING_SFX, sound.wrapping_sub(1));
        }
        if SOUND_MASK[usize::from(countdown >> 4)] & sound == 0 {
            self.runtime.ancilla_sfx2_near(self.game, 35);
        }
        let countdown = countdown.wrapping_sub(1);
        self.game.set_u8(at::LINK_COUNTDOWN_FOR_DASH, countdown);
        if (countdown as i8) >= 0 {
            self.game.set_u8(at::INDEX_OF_DASHING_SFX, 0);
            if self.game.get_u8(at::BUTTONS_HELD_2) & 0x80 == 0 {
                for a in [
                    at::LINK_ANIMATION_STEPS,
                    at::LINK_COUNTDOWN_FOR_DASH,
                    at::LINK_SPEED_SETTING,
                    at::LINK_IS_RUNNING,
                ] {
                    self.game.set_u8(a, 0);
                }
                self.game.set_player_action_state(0);
                if self.game.get_u8(at::BUTTON_MASK_B_Y) & 0x80 == 0 {
                    self.game.set_u8(at::LINK_CANT_CHANGE_DIRECTION, 0);
                }
                return;
            }
            self.runtime.ancilla_add_dash_dust(self.game, true, 30, 0);
            self.game.set_player_velocity_y(0);
            self.game.set_player_velocity_x(0);
            self.game.set_u8(at::LINK_DASH_CTR, 64);
            self.game.set_u8(at::LINK_SPEED_SETTING, 16);
            let mut d = self.game.get_u8(at::BUTTONS_HELD) & 0xf;
            if self.game.get_u8(at::BUTTON_MASK_B_Y) & 0x80 != 0
                || self.game.get_u8(at::IS_STANDING_IN_DOORWAY) != 0
                || d == 0
            {
                d = FACING[usize::from(self.game.player().facing() >> 1)];
            }
            self.game.set_u8(at::LINK_SOME_DIRECTION_BITS, d);
            self.game.set_u8(at::LINK_DIRECTION, d);
            self.game.set_u8(at::LINK_DIRECTION_LAST, d);
            self.game.set_u8(at::LINK_MOVING_AGAINST_DIAG_TILE, 0);
            self.link_handle_moving_animation_full_long_entry();
            let ox = self.game.player().x();
            let oy = self.game.player().y();
            self.save_safe_return_coordinates();
            self.link_handle_moving_floor();
            self.link_apply_conveyor();
            if self.game.get_u8(at::PLAYER_ON_SOMARIA_PLATFORM) != 0 {
                self.link_handle_velocity_and_sand_drag(ox, oy);
            }
            self.game.set_player_velocity_y(
                self.game
                    .player()
                    .y()
                    .wrapping_sub(u16::from(self.game.get_u8(at::LINK_Y_COORD_SAFE_RETURN_LO)))
                    as u8,
            );
            self.game.set_player_velocity_x(
                self.game
                    .player()
                    .x()
                    .wrapping_sub(u16::from(self.game.get_u8(at::LINK_X_COORD_SAFE_RETURN_LO)))
                    as u8,
            );
            self.link_handle_cardinal_collision();
            self.handle_indoor_camera_and_doors();
            return;
        }
        self.game.set_u8(at::LINK_COUNTDOWN_FOR_DASH, 0);
        let follower = self.game.get_u8(at::FOLLOWER_INDICATOR);
        if let Some(left_behind) = self.game.quest().follower_shaken_off_by_dash(follower) {
            self.game.set_u8(at::FOLLOWER_INDICATOR, left_behind);
        }
        if self.game.get_u8(at::LINK_ANIMATION_STEPS) >= 6 {
            self.game.set_u8(at::LINK_ANIMATION_STEPS, 0);
        }
        let dash = self.game.get_u8(at::LINK_DASH_CTR).wrapping_sub(1);
        self.game.set_u8(at::LINK_DASH_CTR, dash.max(32));
        self.runtime.ancilla_add_dash_dust(self.game, false, 30, 0);
        self.game.set_u8(at::LINK_SPIN_ATTACK_STEP_COUNTER, 0);
        if self.game.player().sword().wrapping_add(1) & 0xfe != 0 {
            self.tile_detect_main_handler(7);
        }
        if self.game.quest().hero_is_armed(self.game.memory()) {
            self.game.set_u8(
                at::BUTTON_MASK_B_Y,
                self.game.get_u8(at::BUTTON_MASK_B_Y) | 0x80,
            );
            self.game.set_u8(at::BUTTON_B_FRAMES, 9);
        }
        self.game.set_u8(at::LINK_INCAPACITATED_TIMER, 0);
        let turning = self.runtime.enhanced_features0() & 4 != 0;
        let stop = if turning {
            if self.game.get_u8(at::BUTTONS_HELD_2) & 0x80 == 0 {
                self.game.set_u8(at::LINK_COUNTDOWN_FOR_DASH, 0x11);
                true
            } else {
                let d = TURN[usize::from(self.game.get_u8(at::BUTTONS_HELD) & 0xf)];
                if d != 0 && d != self.game.get_u8(at::LINK_DIRECTION_LAST) {
                    self.game.set_u8(at::LINK_DIRECTION, d);
                    self.game.set_u8(at::LINK_DIRECTION_LAST, d);
                    self.game.set_u8(at::LINK_SOME_DIRECTION_BITS, d);
                    self.link_handle_moving_animation_full_long_entry();
                }
                false
            }
        } else {
            let d = self.game.get_u8(at::BUTTONS_HELD) & 0xf;
            d != 0 && d != FACING[usize::from(self.game.player().facing() >> 1)]
        };
        if stop {
            self.game.set_player_action_state(18);
            self.game.set_u8(
                at::BUTTON_MASK_B_Y,
                self.game.get_u8(at::BUTTON_MASK_B_Y) & !0x80,
            );
            self.game.set_u8(at::BUTTON_B_FRAMES, 0);
            self.game.set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, 0);
            self.link_state_exiting_dash();
            return;
        }
        if self.game.get_u8(at::LINK_SPEED_SETTING) == 0 && turning {
            self.game.set_u8(at::LINK_SPEED_SETTING, 16);
        }
        let mut d = self.game.get_u16(at::FORCE_MOVE_ANY_DIRECTION) as u8 & 0xf;
        if d == 0 {
            d = FACING[usize::from(self.game.player().facing() >> 1)];
        }
        self.game.set_u8(at::LINK_DIRECTION, d);
        self.game.set_u8(at::LINK_DIRECTION_LAST, d);
        self.link_handle_diagonal_collision();
        self.link_handle_velocity();
        self.link_handle_cardinal_collision();
        self.link_handle_moving_animation_full_long_entry();
        self.game.set_u8(at::FALLHOLE_VAR1, 0);
        self.handle_indoor_camera_and_doors();
    }

    pub fn link_state_pits(&mut self) {
        const PIT_DIRS: [u8; 4] = [12, 3, 10, 5];
        const DIRS: [u8; 8] = [5, 6, 9, 10, 4, 8, 1, 2];
        const DIRS2: [u8; 8] = [10, 9, 6, 5, 8, 4, 2, 1];
        self.game.set_u8(at::LINK_DIRECTION, 0);
        if self.game.get_u8(at::FALLHOLE_VAR1) != 0 && self.inc8(at::FALLHOLE_VAR2) == 0x20 {
            self.game.set_u8(at::FALLHOLE_VAR2, 31);
        } else if self.game.get_u8(at::LINK_IS_RUNNING) != 0 {
            if self.game.get_u8(at::LINK_COUNTDOWN_FOR_DASH) != 0
                && (self.runtime.enhanced_features0() & 4096 == 0
                    || self.game.get_u8(at::BUTTONS_HELD_2) & 0x80 != 0)
            {
                self.link_state_dashing();
                return;
            }
            let input = self.game.get_u8(at::BUTTONS_HELD) & 0xf;
            if input != 0 {
                self.link_cancel_dash();
                if self.game.get_u8(at::LINK_AUXILIARY_STATE) != 1 {
                    self.game.set_u8(at::LINK_DIRECTION, input);
                }
            }
        } else if self.game.get_u8(at::LINK_AUXILIARY_STATE) != 1 {
            self.game
                .set_u8(at::LINK_DIRECTION, self.game.get_u8(at::BUTTONS_HELD) & 0xf);
        }
        self.tile_detect_main_handler(4);
        if self.game.get_u16(at::TILEDETECT_PIT_TILE) & 1 == 0 {
            if self.runtime.enhanced_features0() & 4096 != 0 {
                self.game.set_u8(at::PLAYER_NEAR_PIT_STATE, 0);
            }
            if self.game.get_u8(at::LINK_IS_RUNNING) != 0 {
                self.link_state_dashing();
                return;
            }
            self.game.set_u8(at::LINK_SPEED_SETTING, 0);
            self.link_cancel_dash();
            if self.game.get_u8(at::BUTTON_MASK_B_Y) & 0x80 == 0 {
                self.game.set_u8(
                    at::LINK_CANT_CHANGE_DIRECTION,
                    self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) & !1,
                );
            }
            self.game.set_u8(at::PLAYER_NEAR_PIT_STATE, 0);
            let state = if self.game.get_u8(at::LINK_IS_BUNNY_MIRROR) == 0 {
                0
            } else if self.game.hero_keeps_shape() {
                28
            } else {
                23
            };
            self.game.set_player_action_state(state);
            match state {
                23 => self.player_handler_17_bunny(),
                28 => self.link_state_temporary_bunny(),
                _ => self.link_state_default(),
            }
            return;
        }
        self.runtime.player_tile_detect_nearby(self.game);
        self.game.set_u8(at::LINK_SPEED_SETTING, 4);
        let pit = self.game.get_u16(at::TILEDETECT_PIT_TILE) as u8 & 0xf;
        if pit == 0 {
            self.game.set_u8(at::PLAYER_NEAR_PIT_STATE, 0);
            self.game.set_u8(at::LINK_SPEED_SETTING, 0);
            self.game
                .set_player_action_state(if self.game.get_u8(at::LINK_IS_BUNNY_MIRROR) == 0 {
                    0
                } else if self.game.hero_keeps_shape() {
                    28
                } else {
                    23
                });
            self.link_cancel_dash();
            if self.game.get_u8(at::BUTTON_MASK_B_Y) & 0x80 == 0 {
                self.game.set_u8(
                    at::LINK_CANT_CHANGE_DIRECTION,
                    self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) & !1,
                );
            }
            return;
        }
        if pit != 0xf {
            let mut index = PIT_DIRS.iter().position(|&v| v == pit).map_or_else(
                || {
                    let mut i = 3usize;
                    let mut p = pit;
                    while p & 1 == 0 {
                        i -= 1;
                        p >>= 1;
                    }
                    i
                },
                |i| i + 4,
            );
            self.game.set_u8(at::FALL_DIRECTION, index as u8);
            if self.game.get_u8(at::LINK_DIRECTION) & DIRS[index] != 0 {
                self.game.set_u8(
                    at::LINK_DIRECTION_LAST,
                    self.game.get_u8(at::LINK_DIRECTION),
                );
                self.game.set_u8(at::LINK_SPEED_SETTING, 6);
                self.link_handle_moving_animation_full_long_entry();
            } else {
                let old = self.game.get_u8(at::LINK_DIRECTION);
                index = usize::from(self.game.get_u8(at::FALL_DIRECTION));
                self.game.set_u8(at::LINK_DIRECTION, old | DIRS2[index]);
                if old != 0 {
                    self.link_handle_moving_animation_full_long_entry();
                }
            }
            self.link_handle_diagonal_collision();
            self.link_handle_velocity();
            self.link_handle_cardinal_collision();
            self.apply_links_movement_to_camera();
            return;
        }
        if self.game.get_u8(at::PLAYER_NEAR_PIT_STATE) != 2 {
            if self.game.hero_keeps_shape() {
                for a in [
                    at::LINK_NEED_FOR_POOF_FOR_TRANSFORM,
                    at::LINK_IS_BUNNY,
                    at::LINK_IS_BUNNY_MIRROR,
                ] {
                    self.game.set_u8(a, 0);
                }
                self.game.set_u16(at::LINK_TIMER_TEMPBUNNY, 0);
            }
            self.game.set_u8(at::LINK_DIRECTION, 0);
            self.game.set_u8(at::PLAYER_NEAR_PIT_STATE, 2);
            self.game.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 1);
            for a in [
                at::BUTTON_MASK_B_Y,
                at::BUTTON_B_FRAMES,
                at::LINK_ITEM_IN_HAND,
                at::LINK_POSITION_MODE,
                at::LINK_INCAPACITATED_TIMER,
                at::LINK_AUXILIARY_STATE,
            ] {
                self.game.set_u8(a, 0);
            }
            self.runtime.ancilla_sfx3_near(self.game, 31);
        }
        for a in [
            at::LINK_CANT_CHANGE_DIRECTION,
            at::LINK_INCAPACITATED_TIMER,
            at::LINK_Z_COORD,
            at::LINK_Z_COORD + 0x1,
            at::LINK_ACTUAL_VEL_Z,
            at::LINK_AUXILIARY_STATE,
            at::LINK_GIVE_DAMAGE,
            at::LINK_IS_TRANSFORMING,
        ] {
            self.game.set_u8(a, 0);
        }
        self.link_force_unequip_cape_quietly();
        self.inc8(at::LINK_DISABLE_SPRITE_DAMAGE);
        let timer = self.game.get_u8(at::FALL_FRAME_TIMER).wrapping_sub(1);
        self.game.set_u8(at::FALL_FRAME_TIMER, timer);
        if (timer as i8) >= 0 {
            return;
        }
        let frame = self.inc8(at::LINK_THIS_CONTROLS_SPRITE_CEL);
        self.game.set_u8(at::FALL_FRAME_TIMER, 9);
        if !self
            .game
            .quest()
            .bomb_follower(self.game.get_u8(at::FOLLOWER_INDICATOR))
            && frame == 1
        {
            self.game.set_u8(at::FOLLOWER_VAR5, frame);
        }
        if frame == 6 {
            self.link_cancel_dash();
            self.game.set_u8(at::SUBMODULE_INDEX, 7);
            self.game.set_u8(at::LINK_THIS_CONTROLS_SPRITE_CEL, 6);
            self.game.set_u8(at::PLAYER_NEAR_PIT_STATE, 3);
            self.game.set_u8(at::LINK_VISIBILITY_STATUS, 12);
            self.game.set_u8(at::LINK_SPEED_MODIFIER, 16);
            let y = (self
                .game
                .player()
                .y()
                .wrapping_sub(self.game.get_u16(at::BACK_SCROLL_Y))) as u8;
            for a in [
                at::LINK_STATE_BITS,
                at::LINK_PICKING_THROW_STATE,
                at::LINK_GRABBING_WALL,
                at::SOME_ANIMATION_TIMER,
            ] {
                self.game.set_u8(a, 0);
            }
            if self.game.get_u8(at::PLAYER_IS_INDOORS) != 0 {
                self.game.set_u8(
                    at::DUNGEON_ROOM_INDEX_PREV,
                    self.game.get_u8(at::DUNGEON_ROOM_INDEX),
                );
                self.runtime.dungeon_flag_room_data_quadrants(self.game);
                if self.runtime.dungeon_is_pit_that_hurts_player(self.game) {
                    self.game.set_u8(at::SUBMODULE_INDEX, 20);
                    self.game.lose_health(8);
                    return;
                }
            }
            if self.game.memory().current_land().is_some() {
                // Nothing lies below a land; the hero climbs out again.
                self.runtime.take_damage_from_pit(self.game);
                return;
            }
            self.game.set_u8(
                at::DUNGEON_ROOM_INDEX_PREV,
                self.game.get_u8(at::DUNGEON_ROOM_INDEX),
            );
            self.game.set_u8(
                at::DUNGEON_ROOM_INDEX,
                self.game.get_u8(at::DUNG_HDR_TRAVEL_DESTINATIONS),
            );
            self.game
                .set_u16(at::TILEDETECT_WHICH_Y_POS, self.game.player().y());
            self.game.set_player_y(
                self.game
                    .player()
                    .y()
                    .wrapping_sub(u16::from(y))
                    .wrapping_sub(0x10),
            );
            if self.game.get_u8(at::PLAYER_IS_INDOORS) != 0 {
                self.handle_layer_of_destination();
            } else if !self
                .game
                .quest()
                .pits_only_hurt(self.game.get_u8(at::OVERWORLD_SCREEN_INDEX))
            {
                self.runtime.overworld_get_pit_destination(self.game);
                self.game.set_u8(at::MAIN_MODULE_INDEX, 17);
                self.game.set_u8(at::SUBMODULE_INDEX, 0);
                self.game.set_u8(at::SUBSUBMODULE_INDEX, 0);
            } else {
                self.runtime.take_damage_from_pit(self.game);
            }
        }
    }

    pub fn handle_dungeon_landing_from_pit(&mut self) {
        self.runtime.link_cel_main(self.game);
        self.game
            .set_u16(at::LINK_X_COORD_PREV, self.game.player().x());
        self.game
            .set_u16(at::LINK_Y_COORD_PREV, self.game.player().y());
        if self.game.get_u8(at::SUBMODULE_INDEX) == 7 {
            self.game.set_u8(at::LINK_VISIBILITY_STATUS, 0);
        }
        if self.game.get_u8(at::FRAME_COUNTER) & 3 == 0
            && self.inc8(at::LINK_THIS_CONTROLS_SPRITE_CEL) == 10
        {
            self.game.set_u8(at::LINK_THIS_CONTROLS_SPRITE_CEL, 6);
        }
        self.game.set_u8(at::LINK_DIRECTION, 4);
        self.link_handle_velocity();
        let y = self.game.player().y();
        let target = self.game.get_u16(at::TILEDETECT_WHICH_Y_POS);
        let landed = if (y as i16) < 0 && (target as i16) >= 0 {
            (target.wrapping_sub(y) as i16) < 0
        } else {
            target < y
        };
        if !landed {
            return;
        }
        if self.runtime.enhanced_features0() & 4096 != 0 {
            self.game.set_u8(at::ABOUT_TO_JUMP_OFF_LEDGE, 0);
        }
        self.game.set_player_y(target);
        for a in [
            at::LINK_ANIMATION_STEPS,
            at::LINK_SPEED_MODIFIER,
            at::LINK_THIS_CONTROLS_SPRITE_CEL,
            at::PLAYER_NEAR_PIT_STATE,
            at::LINK_SPEED_SETTING,
            at::SUBSUBMODULE_INDEX,
            at::SUBMODULE_INDEX,
            at::LINK_DISABLE_SPRITE_DAMAGE,
        ] {
            self.game.set_u8(a, 0);
        }
        let follower = self.game.get_u8(at::FOLLOWER_INDICATOR);
        if follower != 0 && !self.game.quest().follower_is_waiting(follower) {
            self.game.set_u8(at::FOLLOWER_VAR5, 0);
            if self.game.quest().bomb_follower(follower) {
                for a in [
                    at::FOLLOWER_INDICATOR,
                    at::SUPER_BOMB_INDICATOR_UNK2,
                    at::SUPER_BOMB_INDICATOR_UNK1,
                    at::FOLLOWER_DROPPED,
                ] {
                    self.game.set_u8(a, 0);
                }
            } else {
                self.runtime.follower_initialize(self.game);
            }
        }
        self.tile_detect_main_handler(0);
        if self.game.get_u16(at::TILEDETECT_SHALLOW_WATER) & 1 != 0 {
            self.runtime.ancilla_sfx2_near(self.game, 0x24);
        }
        self.runtime.player_tile_detect_nearby(self.game);
        if self.game.get_u8(at::SOUND_EFFECT_1) & 0x3f != 0x24 {
            self.runtime.ancilla_sfx2_near(self.game, 0x21);
        }
        if self.game.get_u8(at::DUNG_HDR_COLLISION_2) == 2
            && self.game.get_u16(at::TILEDETECT_WATER_STAIRCASE) & 0xf != 0
        {
            self.game.set_u8(at::MOVE_CHECK_FLAGS, 3);
        }
        if self.game.get_u16(at::TILEDETECT_DEEPWATER) & 0xf == 0xf {
            self.game.set_u8(at::LINK_IS_IN_DEEP_WATER, 1);
            self.game.set_u8(
                at::LINK_SOME_DIRECTION_BITS,
                self.game.get_u8(at::LINK_DIRECTION_LAST),
            );
            self.link_reset_swimming_state();
            self.game.set_u8(at::LINK_IS_ON_LOWER_LEVEL, 1);
            self.runtime.ancilla_add_splash(self.game, 0x15, 1);
            self.game.set_player_action_state(4);
            self.link_force_unequip_cape_quietly();
            for a in [
                at::LINK_STATE_BITS,
                at::LINK_PICKING_THROW_STATE,
                at::LINK_GRABBING_WALL,
                at::LINK_SPEED_SETTING,
            ] {
                self.game.set_u8(a, 0);
            }
        } else {
            self.game.set_player_action_state(
                if self.game.get_u16(at::TILEDETECT_PIT_TILE) & 0xf != 0 {
                    1
                } else {
                    0
                },
            );
        }
    }

    pub fn link_handle_diagonal_collision(&mut self) {
        if self.check_if_room_needs_double_layer_check() {
            self.player_limit_directions_inner();
            self.create_velocity_from_moving_background()
        }
        self.game.set_u8(
            at::LINK_DIRECTION,
            self.game.get_u8(at::LINK_DIRECTION) & 0xf,
        );
        self.player_limit_directions_inner()
    }
    pub fn player_limit_directions_inner(&mut self) {
        const MASK: [u8; 4] = [7, 0xb, 0xd, 0xe];
        self.game.set_u8(at::LINK_DIRECTION_MASK_A, 0xf);
        self.game.set_u8(at::LINK_DIRECTION_MASK_B, 0xf);
        self.game.set_u8(at::LINK_NUM_ORTHOGONAL_DIRECTIONS, 0);
        let mut dir = self.game.get_u8(at::LINK_DIRECTION);
        if dir & 0xc != 0 {
            self.inc8(at::LINK_NUM_ORTHOGONAL_DIRECTIONS);
            let toward = if dir & 8 != 0 { 0 } else { 1 };
            self.game
                .set_u8(at::LINK_LAST_DIRECTION_MOVED_TOWARDS, toward);
            self.runtime
                .tile_detect_movement_vertical_slopes(self.game, toward);
            let r14 = self.game.get_u16(at::WORK + 14);
            if r14 & 0x30 != 0
                && self.game.get_u16(at::TILEDETECT_VAR1) & 2 == 0
                && (((r14 & 0x30) >> 4) as u8 & dir) == 0
                && dir & 3 != 0
            {
                self.game.set_u8(
                    at::LINK_DIRECTION_MASK_A,
                    MASK[if dir & 2 != 0 { 2 } else { 3 }],
                )
            } else {
                // Whoever is thrown back keeps to the slope.
                let thrown = self.game.get_u8(at::DUNG_HDR_COLLISION) == 0
                    && self.game.get_u8(at::LINK_AUXILIARY_STATE) != 0
                    && self.game.get_u16(at::WORK + 12) & 3 != 0;
                if thrown || r14 & 3 != 0 {
                    if !thrown {
                        self.game.set_u8(at::LINK_MOVING_AGAINST_DIAG_TILE, 0);
                        if self.game.get_u8(at::LINK_FLAG_MOVING) != 0
                            && self.game.get_u8(at::BITFIELD_SPIKE_CACTUS_TILES) & 3 == 0
                            && dir & 3 != 0
                        {
                            self.game.clear_blocked_swim_axis(SwimAxis::Vertical);
                        }
                    }
                    self.game.set_u8(at::FALLHOLE_VAR1, 1);
                    self.game
                        .set_u8(at::LINK_DIRECTION_MASK_A, MASK[toward as usize])
                }
            }
            if dir & 3 != 0 {
                self.inc8(at::LINK_NUM_ORTHOGONAL_DIRECTIONS);
                let toward = if dir & 2 != 0 { 2 } else { 3 };
                self.game
                    .set_u8(at::LINK_LAST_DIRECTION_MOVED_TOWARDS, toward);
                self.runtime
                    .tile_detect_movement_horizontal_slopes(self.game, toward);
                let r14 = self.game.get_u16(at::WORK + 14);
                if r14 & 0x30 != 0
                    && self.game.get_u16(at::TILEDETECT_VAR1) & 2 != 0
                    && (((r14 & 0x30) >> 2) as u8 & dir) == 0
                    && dir & 0xc != 0
                {
                    self.game.set_u8(
                        at::LINK_DIRECTION_MASK_B,
                        MASK[if dir & 8 != 0 { 0 } else { 1 }],
                    )
                } else {
                    // Whoever is thrown back keeps to the slope.
                    let thrown = self.game.get_u8(at::DUNG_HDR_COLLISION) == 0
                        && self.game.get_u8(at::LINK_AUXILIARY_STATE) != 0
                        && self.game.get_u16(at::WORK + 12) & 3 != 0;
                    if thrown || r14 & 3 != 0 {
                        if !thrown {
                            self.game.set_u8(at::LINK_MOVING_AGAINST_DIAG_TILE, 0);
                            if self.game.get_u8(at::LINK_FLAG_MOVING) != 0
                                && self.game.get_u8(at::BITFIELD_SPIKE_CACTUS_TILES) & 3 == 0
                                && dir & 0xc != 0
                            {
                                self.game.clear_blocked_swim_axis(SwimAxis::Horizontal);
                            }
                        }
                        self.game.set_u8(at::FALLHOLE_VAR1, 1);
                        self.game
                            .set_u8(at::LINK_DIRECTION_MASK_B, MASK[toward as usize])
                    }
                }
                dir &= self.game.get_u8(at::LINK_DIRECTION_MASK_A)
                    & self.game.get_u8(at::LINK_DIRECTION_MASK_B);
                self.game.set_u8(at::LINK_DIRECTION, dir)
            }
        }
        dir = self.game.get_u8(at::LINK_DIRECTION);
        let diag = self.game.get_u8(at::LINK_MOVING_AGAINST_DIAG_TILE);
        if dir & 0xf != 0 && diag & 0xf != 0 {
            self.game.set_u8(at::LINK_DIRECTION, diag & 0xf)
        }
        if self.game.get_u8(at::LINK_NUM_ORTHOGONAL_DIRECTIONS) == 2 {
            self.game.set_u8(
                at::LINK_NUM_ORTHOGONAL_DIRECTIONS,
                if self.game.player().facing() & 4 != 0 {
                    2
                } else {
                    1
                },
            )
        } else {
            self.game.set_u8(at::LINK_NUM_ORTHOGONAL_DIRECTIONS, 0)
        }
    }
    pub fn check_if_room_needs_double_layer_check(&mut self) -> bool {
        let c = self.game.get_u8(at::DUNG_HDR_COLLISION);
        if c == 0 || c == 4 {
            return false;
        }
        if c >= 2 {
            self.game.set_player_y(
                self.game.player().y().wrapping_add(
                    self.game
                        .get_u16(at::FRONT_SCROLL_Y)
                        .wrapping_sub(self.game.get_u16(at::BACK_SCROLL_Y)),
                ),
            );
            self.game
                .set_u16(at::RELATED_TO_MOVING_FLOOR_Y, self.game.player().y());
            self.game.set_player_x(
                self.game.player().x().wrapping_add(
                    self.game
                        .get_u16(at::FRONT_SCROLL_X)
                        .wrapping_sub(self.game.get_u16(at::BACK_SCROLL_X)),
                ),
            );
            self.game
                .set_u16(at::RELATED_TO_MOVING_FLOOR_X, self.game.player().x())
        }
        self.game.set_u8(at::LINK_IS_ON_LOWER_LEVEL, 1);
        true
    }
    pub fn create_velocity_from_moving_background(&mut self) {
        if self.game.get_u8(at::DUNG_HDR_COLLISION) != 1 {
            let x = self
                .game
                .player()
                .x()
                .wrapping_sub(self.game.get_u16(at::RELATED_TO_MOVING_FLOOR_X));
            let y = self
                .game
                .player()
                .y()
                .wrapping_sub(self.game.get_u16(at::RELATED_TO_MOVING_FLOOR_Y));
            self.game.set_player_y(
                self.game.player().y().wrapping_add(
                    self.game
                        .get_u16(at::BACK_SCROLL_Y)
                        .wrapping_sub(self.game.get_u16(at::FRONT_SCROLL_Y)),
                ),
            );
            self.game.set_player_x(
                self.game.player().x().wrapping_add(
                    self.game
                        .get_u16(at::BACK_SCROLL_X)
                        .wrapping_sub(self.game.get_u16(at::FRONT_SCROLL_X)),
                ),
            );
            if self.game.get_u8(at::LINK_DIRECTION) != 0 {
                self.game
                    .set_player_velocity_x(self.game.player().velocity_x().wrapping_add(x as u8));
                self.game
                    .set_player_velocity_y(self.game.player().velocity_y().wrapping_add(y as u8))
            }
        }
        self.game.set_u8(at::LINK_IS_ON_LOWER_LEVEL, 0)
    }
    pub fn link_state_on_ice(&self) {
        panic!("LinkState_OnIce is an unreachable original-code stub")
    }

    pub fn link_handle_change_in_z_velocity(&mut self) {
        self.player_change_z(
            if self.game.player().action_state() == PlayerState::OnMovingPlatform as u8 {
                1
            } else {
                2
            },
        )
    }

    pub fn player_change_z(&mut self, amount: u8) {
        let velocity = self.game.player().actual_velocity_z();
        if (velocity as i8) < 0 {
            if self.game.player().z_low() == 0 {
                return;
            }
            if (self.game.player().z_low() as i8) < 0 {
                self.game.set_player_z(0xffff);
                self.game.set_player_actual_velocity_z(0xff);
                return;
            }
        }
        self.game
            .set_player_actual_velocity_z(velocity.wrapping_sub(amount))
    }

    pub fn link_set_to_deep_water(&mut self) {
        self.game.set_u8(at::LINK_IS_IN_DEEP_WATER, 1);
        self.game.set_u8(
            at::LINK_SOME_DIRECTION_BITS,
            self.game.get_u8(at::LINK_DIRECTION_LAST),
        );
        self.link_reset_swimming_state();
        self.game.set_u8(at::LINK_GRABBING_WALL, 0);
        self.game.set_u8(at::LINK_SPEED_SETTING, 0)
    }

    pub fn ether_tablet_start_cutscene(&mut self) {
        self.game.set_u8(at::BUTTON_B_FRAMES, 0xc0);
        self.game.set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, 0);
        self.game
            .set_player_action_state(PlayerState::ReceivingEther as u8);
        self.game.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 1);
        self.game.set_u8(at::FLAG_BLOCK_LINK_MENU, 1)
    }

    pub fn link_state_receiving_ether(&mut self) {
        self.game.set_u8(at::LINK_AUXILIARY_STATE, 0);
        self.game.set_u8(at::LINK_INCAPACITATED_TIMER, 0);
        self.game.set_u8(at::LINK_GIVE_DAMAGE, 0);
        let timer = self.game.get_u16(at::BUTTON_B_FRAMES).wrapping_sub(1);
        self.game.set_u16(at::BUTTON_B_FRAMES, timer);
        if (timer as i16) < 0 {
            self.game.set_u8(at::BUTTON_B_FRAMES, 0);
            self.game.set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, 0)
        } else if timer == 0xbf {
            self.game.set_u8(at::LINK_FORCE_HOLD_SWORD_UP, 1)
        } else if timer == 160 {
            let x = self.game.player().x();
            let y = self.game.player().y();
            self.game.set_player_x(0x6b0);
            self.game.set_player_y(0x37);
            self.runtime.ancilla_add_ether_spell(self.game, 0x18, 0);
            self.game.set_player_x(x);
            self.game.set_player_y(y)
        } else if timer == 0 {
            self.runtime
                .ancilla_add_falling_prize(self.game, 0x29, 0, 4);
            self.game.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, 1);
            self.game.set_u8(at::FLAG_BLOCK_LINK_MENU, 0)
        }
    }

    pub fn bombos_tablet_start_cutscene(&mut self) {
        self.game.set_u8(at::BUTTON_B_FRAMES, 0xe0);
        self.game.set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, 0);
        self.game
            .set_player_action_state(PlayerState::ReceivingBombos as u8);
        self.game.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 1);
        self.game.set_u8(at::FLAG_CUSTOM_SPELL_ANIM_ACTIVE, 1)
    }

    pub fn link_state_receiving_bombos(&mut self) {
        self.game.set_u8(at::LINK_AUXILIARY_STATE, 0);
        self.game.set_u8(at::LINK_INCAPACITATED_TIMER, 0);
        self.game.set_u8(at::LINK_GIVE_DAMAGE, 0);
        let timer = self.game.get_u16(at::BUTTON_B_FRAMES).wrapping_sub(1);
        self.game.set_u16(at::BUTTON_B_FRAMES, timer);
        if (timer as i16) < 0 {
            self.game.set_u8(at::BUTTON_B_FRAMES, 0);
            self.game.set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, 0)
        } else if timer == 223 {
            self.game.set_u8(at::LINK_FORCE_HOLD_SWORD_UP, 1)
        } else if timer == 160 {
            let x = self.game.player().x();
            let y = self.game.player().y();
            self.game.set_player_x(0x378);
            self.game.set_player_y(0xeb0);
            self.runtime.ancilla_add_bombos_spell(self.game, 0x19, 0);
            self.game.set_player_x(x);
            self.game.set_player_y(y)
        } else if timer == 0 {
            self.runtime
                .ancilla_add_falling_prize(self.game, 0x29, 5, 4);
            self.game.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, 1)
        }
    }

    pub fn link_state_praying(&mut self) {
        let timer = self.game.get_u8(at::BUTTON_B_FRAMES).wrapping_sub(1);
        self.game.set_u8(at::BUTTON_B_FRAMES, timer);
        if timer == 0 {
            self.game.set_player_action_state(PlayerState::Ground as u8);
            self.link_perform_prayer()
        }
    }

    pub fn link_perform_prayer(&mut self) {
        self.game.set_u8(at::SUBMODULE_INDEX, 5);
        self.game.set_u8(
            at::SAVED_MODULE_FOR_MENU,
            self.game.get_u8(at::MAIN_MODULE_INDEX),
        );
        self.game.set_u8(at::MAIN_MODULE_INDEX, 14);
        self.game.set_u8(at::FLAG_UNK1, 1);
        self.game.set_u8(at::SOME_ANIMATION_TIMER, 22);
        self.game.set_u8(at::SOME_ANIMATION_TIMER_STEPS, 0);
        self.game.set_u8(at::LINK_STATE_BITS, 2);
        self.game.set_u8(
            at::LINK_CANT_CHANGE_DIRECTION,
            self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) | 1,
        );
        self.game.set_u8(at::LINK_ANIMATION_STEPS, 0);
        self.game.set_u8(
            at::LINK_DIRECTION,
            self.game.get_u8(at::LINK_DIRECTION) & !0xf,
        );
        self.game.set_u8(at::SOUND_EFFECT_AMBIENT, 17);
        self.game.set_u8(at::MUSIC_CONTROL, 242);
    }

    pub fn link_state_bunny_recache(&mut self) {
        self.game.set_u8(at::LINK_NEED_FOR_POOF_FOR_TRANSFORM, 0);
        self.game.set_u16(at::LINK_TIMER_TEMPBUNNY, 0);
        if self.game.hero_keeps_shape() {
            self.game.set_u8(at::LINK_IS_BUNNY, 0);
            self.game.set_u8(at::LINK_AUXILIARY_STATE, 0)
        }
        self.game.set_u8(at::LINK_ANIMATION_STEPS, 0);
        self.game.set_u8(at::LINK_IS_TRANSFORMING, 0);
        self.game.set_u8(at::LINK_CANT_CHANGE_DIRECTION, 0);
        self.link_reset_swimming_state();
        self.game
            .set_player_action_state(PlayerState::RecoilWall as u8);
        if self.game.hero_keeps_shape() {
            self.game.set_player_action_state(PlayerState::Ground as u8);
            self.runtime.load_actual_gear_palettes(self.game)
        }
    }

    pub fn link_splash_upon_landing(&mut self) {
        if self.game.get_u8(at::LINK_IS_BUNNY_MIRROR) != 0 {
            if self.game.get_u8(at::LINK_IS_IN_DEEP_WATER) != 0 {
                self.runtime.ancilla_add_splash(self.game, 21, 0);
                self.link_state_bunny_recache();
                return;
            }
            self.game
                .set_player_action_state(if self.game.hero_keeps_shape() {
                    PlayerState::TempBunny as u8
                } else {
                    PlayerState::PermaBunny as u8
                })
        } else if self.game.get_u8(at::LINK_IS_IN_DEEP_WATER) != 0 {
            if self.game.player().action_state() != PlayerState::RecoilOther as u8 {
                self.runtime.ancilla_add_splash(self.game, 21, 0);
            }
            self.link_force_unequip_cape_quietly();
            self.game
                .set_player_action_state(PlayerState::Swimming as u8)
        } else {
            self.game.set_player_action_state(PlayerState::Ground as u8)
        }
    }

    pub fn sprite_repel_dash(&mut self) {
        self.game.set_u8(
            at::LINK_LAST_DIRECTION_MOVED_TOWARDS,
            self.game.player().facing() >> 1,
        );
        self.repel_dash()
    }

    pub fn flag67_with_directions(&mut self) {
        let mut direction = 0;
        let y = self.game.player().actual_velocity_y();
        if y != 0 {
            direction |= if (y as i8) < 0 { 8 } else { 4 }
        }
        let x = self.game.player().actual_velocity_x();
        if x != 0 {
            direction |= if (x as i8) < 0 { 2 } else { 1 }
        }
        self.game.set_u8(at::LINK_DIRECTION, direction)
    }

    pub fn dungeon_pit_do_damage(&mut self) {
        self.game.set_u8(at::SUBMODULE_INDEX, 20);
        self.game.lose_health(8);
    }

    pub fn link_flag_max_accels(&mut self) {
        if self.game.get_u8(at::LINK_FLAG_MOVING) == 0 {
            return;
        }
        for axis in SwimAxis::FORWARD {
            let acceleration = self.game.swim_axis(axis).speed();
            if acceleration != 0 {
                self.game.set_swim_speed_limit(axis, acceleration);
                self.game.set_swim_acceleration_mode(axis, 1)
            }
        }
    }

    pub fn link_set_ice_max_accel(&mut self) {
        if self.game.get_u8(at::LINK_FLAG_MOVING) != 0 {
            self.game.set_swim_speed_limit(SwimAxis::Vertical, 0x180);
            self.game.set_swim_speed_limit(SwimAxis::Horizontal, 0x180)
        }
    }

    pub fn link_set_momentum(&mut self) {
        let joy = self.game.get_u8(at::BUTTONS_HELD) & 0xf;
        let mut mask = 12;
        let mut bit = 8;
        for axis in SwimAxis::FORWARD {
            if joy & mask != 0 {
                let moving = self.game.get_u8(at::LINK_FLAG_MOVING);
                self.game.set_swim_hold_timer(
                    axis,
                    u16::from(if moving != 0 {
                        SWIMMING_TAB2[usize::from(moving - 1)]
                    } else {
                        32
                    }),
                );
                if (self.game.get_u8(at::LINK_SOME_DIRECTION_BITS)
                    | self.game.get_u8(at::LINK_DIRECTION))
                    & mask
                    == mask
                {
                    self.game.set_swim_acceleration_mode(axis, 2)
                } else {
                    self.game
                        .set_swim_direction_selector(axis, u16::from(joy & bit == 0));
                    self.game.set_swim_acceleration_mode(axis, 0)
                }
                if self.game.swim_axis(axis).speed_limit() == 0 {
                    self.game.set_swim_speed_limit(axis, 240)
                }
            }
            mask >>= 2;
            bit >>= 2;
        }
    }

    pub fn link_handle_swim_movements(&mut self) {
        let mut direction = self.game.get_u8(at::FORCE_MOVE_ANY_DIRECTION) & 0xf;
        if direction == 0 {
            direction = self.game.get_u8(at::BUTTONS_HELD) & 0xf
        }
        if direction == 0 {
            self.game.set_player_velocity_x(0);
            self.game.set_player_velocity_y(0);
            self.link_flag_max_accels();
            if self.game.get_u8(at::LINK_FLAG_MOVING) != 0 {
                if self.game.get_u8(at::LINK_IS_RUNNING) != 0 {
                    direction = self.game.get_u8(at::LINK_SOME_DIRECTION_BITS)
                } else {
                    if self.game.swim_axis(SwimAxis::Vertical).speed()
                        | self.game.swim_axis(SwimAxis::Horizontal).speed()
                        == 0
                    {
                        self.game.set_u8(at::BITMASK_OF_DRAGSTATE, 0);
                        self.link_reset_swimming_state()
                    }
                    self.link_handle_swim_movements_finish();
                    return;
                }
            } else {
                if self.game.player().action_state() != PlayerState::Swimming as u8 {
                    self.game.set_u8(at::LINK_ANIMATION_STEPS, 0)
                }
                self.link_handle_swim_movements_finish();
                return;
            }
        }
        if direction != self.game.get_u8(at::LINK_SOME_DIRECTION_BITS) {
            self.game.set_u8(at::LINK_SOME_DIRECTION_BITS, direction);
            self.game.set_player_subpixel_x(0);
            self.game.set_player_subpixel_y(0);
            self.game.set_u8(at::LINK_MOVING_AGAINST_DIAG_TILE, 0);
            self.game.set_u8(at::BITMASK_OF_DRAGSTATE, 0)
        }
        self.link_set_ice_max_accel();
        self.link_set_momentum();
        self.link_set_the_max_accel();
        self.link_handle_swim_movements_finish()
    }

    fn link_handle_swim_movements_finish(&mut self) {
        self.link_handle_diagonal_collision();
        self.link_handle_velocity();
        self.link_handle_cardinal_collision();
        self.link_handle_moving_animation_full_long_entry();
        self.game.set_u8(at::FALLHOLE_VAR1, 0);
        self.handle_indoor_camera_and_doors()
    }

    pub fn link_handle_swim_accels(&mut self) {
        const ACCELERATION_STEPS: [u16; 9] = [128, 160, 192, 224, 256, 288, 320, 352, 384];
        let mut mask = 12;
        for axis in SwimAxis::FORWARD {
            if self.game.get_u8(at::BUTTONS_HELD) & mask != 0 {
                let velocity = self.game.swim_axis(axis).speed();
                let maximum = self.game.swim_axis(axis).speed_limit();
                if velocity != 0 && maximum >= 384 {
                    let mut step = ACCELERATION_STEPS[8];
                    for candidate in ACCELERATION_STEPS {
                        step = candidate;
                        if candidate >= velocity {
                            break;
                        }
                    }
                    self.game.set_swim_speed_limit(axis, step)
                } else if maximum != 0 {
                    self.game
                        .set_swim_speed_limit(axis, maximum.wrapping_add(160).min(384))
                } else {
                    self.game.set_swim_speed(axis, 1);
                    self.game.set_swim_speed_limit(axis, 240)
                }
            }
            mask >>= 2;
        }
    }

    pub fn link_set_the_max_accel(&mut self) {
        if self.game.get_u8(at::LINK_FLAG_MOVING) != 0
            || self.game.get_u8(at::LINK_SWIM_HARD_STROKE) != 0
        {
            return;
        }
        let mut mask = 12;
        for axis in SwimAxis::FORWARD {
            if self.game.get_u8(at::BUTTONS_HELD) & mask != 0
                && self.game.swim_axis(axis).acceleration_mode() != 2
            {
                let velocity = self.game.swim_axis(axis).speed();
                if self.game.swim_axis(axis).acceleration_latch() != 0
                    || (velocity >= 240 && velocity >= self.game.swim_axis(axis).speed_limit())
                {
                    self.game.set_swim_acceleration_mode(axis, 0);
                    if velocity >= 240 {
                        self.game.set_swim_acceleration_latch(axis, 1);
                        self.game.set_swim_acceleration_mode(axis, 1)
                    } else {
                        self.game.set_swim_speed_limit(axis, 240);
                        self.game.set_swim_acceleration_latch(axis, 0)
                    }
                }
            } else {
                self.game.set_swim_speed_limit(axis, 240);
                self.game.set_swim_acceleration_latch(axis, 0)
            }
            mask >>= 2;
        }
    }

    pub fn link_reset_state_after_damaging_pit(&mut self) {
        self.link_reset_swimming_state();
        self.game.set_player_action_state(
            if self.game.get_u8(at::LINK_IS_BUNNY) != 0 && !self.game.hero_keeps_shape() {
                PlayerState::PermaBunny as u8
            } else {
                PlayerState::Ground as u8
            },
        );
        self.game.set_u8(
            at::LINK_DIRECTION_LAST,
            self.game.get_u8(at::LINK_SOME_DIRECTION_BITS),
        );
        self.game.set_u8(at::LINK_IS_IN_DEEP_WATER, 0);
        self.game.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 0);
        self.game.set_u8(at::LINK_THIS_CONTROLS_SPRITE_CEL, 0);
        self.game.set_u8(at::PLAYER_NEAR_PIT_STATE, 0)
    }

    pub fn link_reset_boomerang_y_stuff(&mut self) {
        self.game.set_u8(at::LINK_ITEM_IN_HAND, 0);
        self.game.set_u8(at::PLAYER_HANDLER_TIMER, 0);
        self.game.set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, 0);
        self.game.set_u8(
            at::BUTTON_MASK_B_Y,
            self.game.get_u8(at::BUTTON_MASK_B_Y) & !0x40,
        );
        if self.game.get_u8(at::BUTTON_MASK_B_Y) & 0x80 == 0 {
            self.game.set_u8(
                at::LINK_CANT_CHANGE_DIRECTION,
                self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) & !1,
            )
        }
    }

    pub fn check_y_button_press(&mut self) -> bool {
        if self.game.get_u8(at::BUTTON_MASK_B_Y) & 0x40 != 0
            || self.game.get_u8(at::LINK_INCAPACITATED_TIMER) != 0
            || self.game.get_u8(at::BUTTONS_PRESSED) & 0x40 == 0
        {
            false
        } else {
            self.game.set_u8(
                at::BUTTON_MASK_B_Y,
                self.game.get_u8(at::BUTTON_MASK_B_Y) | 0x40,
            );
            true
        }
    }

    pub fn link_check_magic_cost(&mut self, item: u8) -> bool {
        let cost = LINK_ITEM_MAGIC_COSTS
            [usize::from(item) * 3 + usize::from(self.game.get_u8(at::LINK_MAGIC_CONSUMPTION))];
        if self.game.use_magic(cost) {
            return true;
        }
        if item != 3 {
            self.runtime.ancilla_sfx2_near(self.game, 60);
            let message = self.game.quest().system_message(SystemMessage::NoMagic);
            self.game.set_u16(at::DIALOGUE_MESSAGE_INDEX, message);
            self.runtime.main_show_text_message(self.game)
        }
        false
    }

    pub fn refund_magic(&mut self, item: u8) {
        let cost = LINK_ITEM_MAGIC_COSTS
            [usize::from(item) * 3 + usize::from(self.game.get_u8(at::LINK_MAGIC_CONSUMPTION))];
        let mut magic = self.game.amount(Amount::Magic) + i64::from(cost);
        if self.runtime.enhanced_features0() & 4096 != 0 {
            magic = magic.min(self.game.magic_limit());
        }
        self.game.set_amount(Amount::Magic, magic);
    }

    pub fn link_item_reset_from_overworld_things(&mut self) {
        self.game.set_u8(at::SOME_ANIMATION_TIMER_STEPS, 0);
        self.game.set_u8(at::BITFIELD_FOR_A_BUTTON, 0);
        self.game.set_u8(at::LINK_STATE_BITS, 0);
        self.game.set_u8(at::LINK_PICKING_THROW_STATE, 0);
        self.game.set_u8(at::LINK_GRABBING_WALL, 0);
        self.game.set_u8(
            at::LINK_CANT_CHANGE_DIRECTION,
            self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) & !1,
        )
    }

    pub fn link_check_new_a_press(&mut self) -> bool {
        if self.game.get_u8(at::BITFIELD_FOR_A_BUTTON) & 0x80 != 0
            || self.game.get_u8(at::LINK_INCAPACITATED_TIMER) != 0
            || self.game.get_u8(at::BUTTONS_PRESSED_2) & 0x80 == 0
        {
            false
        } else {
            self.game.set_u8(
                at::BITFIELD_FOR_A_BUTTON,
                self.game.get_u8(at::BITFIELD_FOR_A_BUTTON) | 0x80,
            );
            true
        }
    }

    pub fn link_handle_toss(&mut self) -> bool {
        if self.game.get_u8(at::BITFIELD_FOR_A_BUTTON) & 0x80 == 0
            || self.game.get_u8(at::BUTTONS_PRESSED_2) & 0x80 == 0
            || self.game.get_u8(at::LINK_PICKING_THROW_STATE) & 1 != 0
        {
            return false;
        }
        self.game.set_u8(at::LINK_VAR30D, 0);
        self.game.set_u8(at::LINK_VAR30E, 0);
        self.game.set_u8(at::SOME_ANIMATION_TIMER_STEPS, 0);
        self.game.set_u8(at::BITFIELD_FOR_A_BUTTON, 0);
        self.game.set_u8(
            at::LINK_CANT_CHANGE_DIRECTION,
            self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) & !1,
        );
        true
    }

    pub fn link_handle_velocity_and_sand_drag(&mut self, old_x: u16, old_y: u16) {
        self.game.set_player_y(
            self.game
                .player()
                .y()
                .wrapping_add(self.game.get_u16(at::DRAG_PLAYER_Y)),
        );
        self.game.set_player_x(
            self.game
                .player()
                .x()
                .wrapping_add(self.game.get_u16(at::DRAG_PLAYER_X)),
        );
        self.game
            .set_player_velocity_y(self.game.player().y().wrapping_sub(old_y) as u8);
        self.game
            .set_player_velocity_x(self.game.player().x().wrapping_sub(old_x) as u8)
    }

    pub fn link_apply_moving_floor_velocity(&mut self) {
        self.game.set_u8(at::LINK_NUM_ORTHOGONAL_DIRECTIONS, 0);
        self.game.set_player_y(
            self.game
                .player()
                .y()
                .wrapping_add(self.game.get_u16(at::DUNG_FLOOR_Y_VEL)),
        );
        self.game.set_player_x(
            self.game
                .player()
                .x()
                .wrapping_add(self.game.get_u16(at::DUNG_FLOOR_X_VEL)),
        )
    }

    pub fn link_handle_recoiling(&mut self) {
        self.game.set_u8(at::LINK_DIRECTION, 0);
        let y = self.game.player().actual_velocity_y();
        if y != 0 {
            let direction = if (y as i8) < 0 { 8 } else { 4 };
            self.game.set_u8(
                at::LINK_DIRECTION,
                self.game.get_u8(at::LINK_DIRECTION) | direction,
            );
            self.game.set_u8(
                at::LINK_DIRECTION_LAST,
                self.game.get_u8(at::LINK_DIRECTION),
            );
            self.player_handle_incapacitated_inner2()
        }
        let x = self.game.player().actual_velocity_x();
        if x != 0 {
            let direction = if (x as i8) < 0 { 2 } else { 1 };
            self.game.set_u8(
                at::LINK_DIRECTION,
                self.game.get_u8(at::LINK_DIRECTION) | direction,
            );
            self.game.set_u8(
                at::LINK_DIRECTION_LAST,
                self.game.get_u8(at::LINK_DIRECTION),
            )
        }
        self.player_handle_incapacitated_inner2()
    }

    pub fn player_handle_incapacitated_inner2(&mut self) {
        let diagonal = self.game.get_u8(at::LINK_MOVING_AGAINST_DIAG_TILE);
        if diagonal & 0xc != 0
            && diagonal & 3 != 0
            && self.game.player().action_state() == PlayerState::RecoilWall as u8
        {
            self.game.set_player_actual_velocity_x(
                0u8.wrapping_sub(self.game.player().actual_velocity_x()),
            );
            self.game.set_player_actual_velocity_y(
                0u8.wrapping_sub(self.game.player().actual_velocity_y()),
            )
        }
        if self.game.get_u8(at::IS_STANDING_IN_DOORWAY) == 1 {
            self.game.set_u8(
                at::LINK_DIRECTION_LAST,
                self.game.get_u8(at::LINK_DIRECTION_LAST) & 0xc,
            );
            self.game.set_u8(
                at::LINK_DIRECTION,
                self.game.get_u8(at::LINK_DIRECTION) & 0xc,
            );
            self.game.set_player_actual_velocity_x(0)
        } else if self.game.get_u8(at::IS_STANDING_IN_DOORWAY) == 2 {
            self.game.set_u8(
                at::LINK_DIRECTION_LAST,
                self.game.get_u8(at::LINK_DIRECTION_LAST) & 3,
            );
            self.game
                .set_u8(at::LINK_DIRECTION, self.game.get_u8(at::LINK_DIRECTION) & 3);
            self.game.set_player_actual_velocity_y(0)
        }
    }

    fn save_safe_return_coordinates(&mut self) {
        let y = self.game.player().y();
        let x = self.game.player().x();
        self.game.set_u8(at::LINK_Y_COORD_SAFE_RETURN_LO, y as u8);
        self.game
            .set_u8(at::LINK_Y_COORD_SAFE_RETURN_HI, (y >> 8) as u8);
        self.game.set_u8(at::LINK_X_COORD_SAFE_RETURN_LO, x as u8);
        self.game
            .set_u8(at::LINK_X_COORD_SAFE_RETURN_HI, (x >> 8) as u8)
    }

    pub fn link_handle_velocity(&mut self) {
        const SPEED_MOD: [u8; 27] = [
            24, 16, 10, 24, 16, 8, 8, 4, 12, 16, 9, 25, 20, 13, 16, 8, 64, 42, 16, 8, 4, 2, 48, 24,
            32, 21, 0,
        ];

        if (self.game.get_u8(at::SUBMODULE_INDEX) == 2
            && self.game.get_u8(at::MAIN_MODULE_INDEX) == 14)
            || self.game.get_u8(at::LINK_PREVENT_FROM_MOVING) != 0
        {
            let x = self.game.player().x();
            let y = self.game.player().y();
            self.save_safe_return_coordinates();
            self.link_handle_velocity_and_sand_drag(x, y);
            return;
        }
        if self.game.player().action_state() == PlayerState::Swimming as u8 {
            self.handle_swim_stroke_and_subpixels();
            return;
        }

        let mut speed_index;
        if self.game.get_u8(at::LINK_FLAG_MOVING) != 0 {
            if self.game.get_u8(at::LINK_IS_RUNNING) == 0 {
                self.handle_swim_stroke_and_subpixels();
                return;
            }
            speed_index = 24;
        } else {
            if self.game.get_u8(at::LINK_IS_RUNNING) != 0 {
                self.game.set_u8(at::LINK_SPEED_MODIFIER, 0);
                debug_assert!(self.game.get_u8(at::LINK_DASH_CTR) >= 32);
            }
            if self.game.get_u8(at::LEFT_CONVEYOR_BITS) | self.game.get_u8(at::RIGHT_CONVEYOR_BITS)
                == 0xf
            {
                return;
            }
            speed_index = self.game.get_u8(at::LINK_SPEED_SETTING);
            if self.game.get_u8(at::DRAW_WATER_RIPPLES_OR_GRASS) != 0 {
                speed_index = match speed_index {
                    16 => 22,
                    12 => 14,
                    _ => 12,
                }
            }
        }

        self.game.set_player_actual_velocity_x(0);
        self.game.set_player_actual_velocity_y(0);
        self.game.set_u8(at::LINK_Y_PAGE_MOVEMENT_DELTA, 0);
        self.game.set_u8(at::LINK_X_PAGE_MOVEMENT_DELTA, 0);
        if self.game.get_u8(at::LINK_DIRECTION) & 0xc != 0
            && self.game.get_u8(at::LINK_DIRECTION) & 3 != 0
        {
            speed_index = speed_index.wrapping_add(1)
        }

        if self.game.get_u8(at::PLAYER_NEAR_PIT_STATE) != 0 {
            if self.game.get_u8(at::PLAYER_NEAR_PIT_STATE) == 3 {
                let modifier = self.game.get_u8(at::LINK_SPEED_MODIFIER);
                self.game.set_u8(
                    at::LINK_SPEED_MODIFIER,
                    if modifier < 48 {
                        modifier.wrapping_add(8)
                    } else {
                        32
                    },
                )
            }
        } else if self.game.get_u8(at::LINK_SPEED_MODIFIER) != 0 {
            speed_index = if matches!(self.game.get_u8(at::SUBMODULE_INDEX), 8 | 16) {
                10
            } else {
                2
            };
            let modifier = self.game.get_u8(at::LINK_SPEED_MODIFIER);
            if modifier != 1 {
                if modifier < 16 {
                    self.game
                        .set_u8(at::LINK_SPEED_MODIFIER, modifier.wrapping_add(1));
                    speed_index = 26
                } else {
                    self.game.set_u8(at::LINK_SPEED_MODIFIER, 0);
                    self.game.set_u8(at::LINK_SPEED_SETTING, 0)
                }
            }
        }

        let velocity = self
            .game
            .get_u8(at::LINK_SPEED_MODIFIER)
            .wrapping_add(SPEED_MOD[speed_index as usize]);
        let direction = self.game.get_u8(at::LINK_DIRECTION);
        if direction & 3 != 0 {
            self.game
                .set_player_actual_velocity_x(if direction & 2 != 0 {
                    0u8.wrapping_sub(velocity)
                } else {
                    velocity
                })
        }
        if direction & 0xc != 0 {
            self.game
                .set_player_actual_velocity_y(if direction & 8 != 0 {
                    0u8.wrapping_sub(velocity)
                } else {
                    velocity
                })
        }
        self.game.set_player_actual_velocity_z(0xff);
        self.game.set_player_z(0xffff);
        self.game.set_player_subpixel_z(0);
        self.link_move_position()
    }

    pub fn link_move_position(&mut self) {
        let old_x = self.game.player().x();
        let old_y = self.game.player().y();
        self.save_safe_return_coordinates();
        if self.game.player().action_state() != PlayerState::Quake as u8
            && self.game.get_u8(at::PLAYER_ON_SOMARIA_PLATFORM) == 2
        {
            self.link_handle_velocity_and_sand_drag(old_x, old_y);
            return;
        }

        let x_fixed = i32::from(self.game.player().x()) * 256
            + i32::from(self.game.player().subpixel_x())
            + i32::from(self.game.player().actual_velocity_x() as i8) * 16;
        self.game.set_player_subpixel_x(x_fixed as u8);
        self.game.set_player_x(((x_fixed as u32) >> 8) as u16);
        let y_fixed = i32::from(self.game.player().y()) * 256
            + i32::from(self.game.player().subpixel_y())
            + i32::from(self.game.player().actual_velocity_y() as i8) * 16;
        self.game.set_player_subpixel_y(y_fixed as u8);
        self.game.set_player_y(((y_fixed as u32) >> 8) as u16);
        if self.game.get_u8(at::LINK_AUXILIARY_STATE) != 0 {
            let z_fixed = i32::from(self.game.player().z()) * 256
                + i32::from(self.game.player().subpixel_z())
                + i32::from(self.game.player().actual_velocity_z() as i8) * 16;
            self.game.set_player_subpixel_z(z_fixed as u8);
            self.game.set_player_z(((z_fixed as u32) >> 8) as u16)
        }
        self.link_handle_moving_floor();
        self.link_apply_conveyor();
        self.link_handle_velocity_and_sand_drag(old_x, old_y)
    }

    pub fn handle_swim_stroke_and_subpixels(&mut self) {
        const SWIMMING_ACCELERATION: [i8; 12] = [8, -12, -8, -16, 4, -6, -12, -6, 10, -16, -12, -6];
        const DIRECTION_MASK: [u8; 2] = [!0xc, !3];
        const DIRECTION_BIT: [u8; 4] = [8, 4, 2, 1];

        self.game.set_player_actual_velocity_x(0);
        self.game.set_player_actual_velocity_y(0);
        let mut velocity = [0u16; 2];
        for axis in SwimAxis::REVERSE {
            let countdown = self.game.swim_axis(axis).hold_timer().wrapping_sub(1);
            self.game.set_swim_hold_timer(axis, countdown);
            if (countdown as i16) < 0 {
                self.game.set_swim_hold_timer(axis, 0);
                self.game.set_swim_acceleration_mode(axis, 1)
            }
            let mut table_index = self.game.swim_axis(axis).acceleration_mode();
            if self.game.get_u8(at::LINK_FLAG_MOVING) != 0 {
                table_index = table_index
                    .wrapping_add(u16::from(self.game.get_u8(at::LINK_FLAG_MOVING)).wrapping_mul(4))
            }
            let mut sum = self
                .game
                .swim_axis(axis)
                .speed()
                .wrapping_add(SWIMMING_ACCELERATION[table_index as usize] as i16 as u16);
            if (sum as i16) <= 0 {
                let direction = self.game.get_u8(at::LINK_DIRECTION) & DIRECTION_MASK[axis.index()];
                self.game.set_u8(at::LINK_DIRECTION, direction);
                self.game.set_u8(at::LINK_DIRECTION_LAST, direction);
                if self.game.swim_axis(axis).acceleration_mode() == 2 {
                    self.game.set_swim_acceleration_mode(axis, 0);
                    self.game.set_swim_speed_limit(axis, 240);
                    self.game.set_swim_speed(axis, 2)
                } else {
                    self.game.set_swim_acceleration_mode(axis, 0);
                    self.game.set_swim_speed_limit(axis, 0);
                    self.game.set_swim_speed(axis, 0)
                }
            } else {
                let direction_index =
                    self.game.swim_axis(axis).direction_selector() as usize + axis.index() * 2;
                self.game.set_u8(
                    at::LINK_DIRECTION,
                    self.game.get_u8(at::LINK_DIRECTION) | DIRECTION_BIT[direction_index],
                );
                if sum >= self.game.swim_axis(axis).speed_limit() {
                    sum = self.game.swim_axis(axis).speed_limit()
                }
                self.game.set_swim_speed(axis, sum)
            }
            velocity[axis.index()] = self.game.swim_axis(axis).speed();
            if self.game.get_u8(at::LINK_NUM_ORTHOGONAL_DIRECTIONS)
                | self.game.get_u8(at::LINK_MOVING_AGAINST_DIAG_TILE)
                != 0
            {
                velocity[axis.index()] =
                    velocity[axis.index()].wrapping_sub(velocity[axis.index()] >> 2)
            }
            if self.game.swim_axis(axis).direction_selector() == 0 {
                velocity[axis.index()] = 0u16.wrapping_sub(velocity[axis.index()])
            }
        }
        self.player_something_with_velocity_tired_or_swim(velocity[1], velocity[0])
    }

    pub fn player_something_with_velocity_tired_or_swim(
        &mut self,
        x_velocity: u16,
        y_velocity: u16,
    ) {
        let old_x = self.game.player().x();
        let old_y = self.game.player().y();
        self.save_safe_return_coordinates();

        let x_fixed = i32::from(old_x) * 256
            + i32::from(self.game.player().subpixel_x())
            + i32::from(x_velocity as i16);
        self.game.set_player_subpixel_x(x_fixed as u8);
        self.game.set_player_x(((x_fixed as u32) >> 8) as u16);
        let x_high = (x_velocity >> 8) as u8;
        self.game.set_player_actual_velocity_x(
            (if (x_high as i8) < 0 {
                0u8.wrapping_sub(x_high)
            } else {
                x_high
            })
            .wrapping_shl(4)
                | (x_velocity as u8 >> 4),
        );

        let y_fixed = i32::from(old_y) * 256
            + i32::from(self.game.player().subpixel_y())
            + i32::from(y_velocity as i16);
        self.game.set_player_subpixel_y(y_fixed as u8);
        self.game.set_player_y(((y_fixed as u32) >> 8) as u16);
        let y_high = (y_velocity >> 8) as u8;
        self.game.set_player_actual_velocity_y(
            (if (y_high as i8) < 0 {
                0u8.wrapping_sub(y_high)
            } else {
                y_high
            })
            .wrapping_shl(4)
                | (y_velocity as u8 >> 4),
        );

        if self.game.get_u8(at::DUNG_HDR_COLLISION) == 4 {
            self.link_apply_moving_floor_velocity()
        }
        self.game.set_u8(at::LINK_X_PAGE_MOVEMENT_DELTA, 0);
        self.game.set_u8(at::LINK_Y_PAGE_MOVEMENT_DELTA, 0);
        self.link_handle_velocity_and_sand_drag(old_x, old_y)
    }

    pub fn link_handle_moving_floor(&mut self) {
        if self.game.get_u8(at::DUNG_HDR_COLLISION) == 0
            || !matches!(self.game.player().z_low(), 0 | 0xff)
            || self.game.get_u8(at::MOVE_CHECK_FLAGS) & 3 != 3
            || self.game.player().action_state() == PlayerState::Hookshot as u8
        {
            return;
        }
        let floor_y = self.game.get_u16(at::DUNG_FLOOR_Y_VEL);
        if floor_y != 0 {
            self.game.set_u8(
                at::LINK_DIRECTION,
                self.game.get_u8(at::LINK_DIRECTION)
                    | if (floor_y as u8 as i8) < 0 { 8 } else { 4 },
            )
        }
        let floor_x = self.game.get_u16(at::DUNG_FLOOR_X_VEL);
        if floor_x != 0 {
            self.game.set_u8(
                at::LINK_DIRECTION,
                self.game.get_u8(at::LINK_DIRECTION)
                    | if (floor_x as u8 as i8) < 0 { 2 } else { 1 },
            )
        }
        self.link_apply_moving_floor_velocity()
    }

    pub fn link_apply_conveyor(&mut self) {
        const DIRECTION_FLAG: [u8; 4] = [8, 4, 2, 1];
        const BELT_Y: [i8; 4] = [-8, 8, 0, 0];
        const BELT_X: [i8; 4] = [0, 0, -8, 8];

        let conveyor = self.game.get_u8(at::LINK_ON_CONVEYOR_BELT);
        if conveyor == 0
            || !matches!(self.game.player().z_low(), 0 | 0xff)
            || self.game.get_u8(at::LINK_GRABBING_WALL) & 1 != 0
            || self.game.player().action_state() == PlayerState::Hookshot as u8
            || self.game.get_u8(at::LINK_AUXILIARY_STATE) != 0
        {
            return;
        }
        let index = usize::from(conveyor - 1);
        if self.game.get_u8(at::LINK_IS_RUNNING) != 0
            && self.game.get_u8(at::LINK_DASH_CTR) == 32
            && self.game.get_u8(at::LINK_DIRECTION) & DIRECTION_FLAG[index] != 0
        {
            return;
        }
        self.game.set_u8(at::LINK_NUM_ORTHOGONAL_DIRECTIONS, 0);
        self.game.set_u8(
            at::LINK_DIRECTION,
            self.game.get_u8(at::LINK_DIRECTION) | DIRECTION_FLAG[index],
        );
        let y_fixed = i32::from(self.game.player().y()) * 256
            + i32::from(self.game.get_u8(at::DUNG_SOME_SUBPIXEL))
            + i32::from(BELT_Y[index]) * 16;
        self.game.set_u8(at::DUNG_SOME_SUBPIXEL, y_fixed as u8);
        self.game.set_player_y(((y_fixed as u32) >> 8) as u16);
        let x_fixed = i32::from(self.game.player().x()) * 256
            + i32::from(self.game.get_u8(at::DUNG_SOME_SUBPIXEL + 0x1))
            + i32::from(BELT_X[index]) * 16;
        self.game
            .set_u8(at::DUNG_SOME_SUBPIXEL + 0x1, x_fixed as u8);
        self.game.set_player_x(((x_fixed as u32) >> 8) as u16)
    }

    pub fn link_handle_moving_animation_full_long_entry(&mut self) {
        const FACING_BITS: [u8; 4] = [8, 4, 2, 1];
        if self.game.player().action_state() == PlayerState::Swimming as u8 {
            self.link_handle_moving_animation_swimming();
            return;
        }
        let mut direction = self.game.get_u8(at::LINK_DIRECTION_LAST);
        if direction == 0 {
            return;
        }
        if self.game.get_u8(at::LINK_FLAG_MOVING) != 0 {
            direction = self.game.get_u8(at::LINK_SOME_DIRECTION_BITS)
        }
        if self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) == 0 {
            let facing = if self.game.get_u8(at::LINK_NUM_ORTHOGONAL_DIRECTIONS) == 0 {
                if direction & 0xc != 0 { 0 } else { 4 }
            } else if self.game.get_u8(at::IS_STANDING_IN_DOORWAY) != 0 {
                self.game.get_u8(at::IS_STANDING_IN_DOORWAY).wrapping_mul(2) & !3
            } else {
                if direction & FACING_BITS[usize::from(self.game.player().facing() >> 1)] != 0 {
                    self.link_handle_moving_animation_start_with_dash();
                    return;
                }
                if direction & 0xc != 0 { 0 } else { 4 }
            };
            let facing = if facing != 4 {
                facing + if direction & 4 != 0 { 2 } else { 0 }
            } else {
                facing + if direction & 1 != 0 { 2 } else { 0 }
            };
            self.game.set_player_facing(facing)
        }
        self.link_handle_moving_animation_start_with_dash()
    }

    pub fn link_handle_moving_animation_start_with_dash(&mut self) {
        const SLOW_DELAYS: [u8; 16] = [4, 4, 4, 4, 1, 1, 1, 1, 2, 2, 2, 2, 8, 8, 8, 8];
        const WALK_DELAYS: [u8; 24] = [
            1, 2, 3, 2, 2, 2, 3, 2, 1, 1, 2, 1, 1, 1, 2, 1, 2, 2, 3, 2, 2, 2, 3, 2,
        ];
        if self.game.get_u8(at::LINK_IS_RUNNING) != 0 {
            self.link_handle_moving_animation_dash();
            return;
        }
        let mut delay_index = self.game.player().facing() >> 1;
        if self.game.get_u8(at::LINK_SPEED_SETTING) == 6 {
            delay_index = delay_index.wrapping_add(4)
        } else if self.game.get_u8(at::LINK_FLAG_MOVING) != 0 {
            if self.game.get_u8(at::BUTTONS_HELD) & 0xf == 0 {
                self.game.set_u8(at::LINK_ANIMATION_STEPS, 0);
                return;
            }
            delay_index = delay_index.wrapping_add(4)
        }

        let state = self.game.player().action_state();
        if state == PlayerState::PermaBunny as u8
            || (self.runtime.enhanced_features0() & 4096 != 0
                && state == PlayerState::TempBunny as u8)
        {
            if self.game.get_u8(at::LINK_ANIMATION_STEPS) < 4
                && self.game.get_u8(at::PLAYER_ON_SOMARIA_PLATFORM) != 2
            {
                let counter = self.inc8(at::LINK_COUNTER_VAR1);
                if counter >= SLOW_DELAYS[delay_index as usize] {
                    self.game.set_u8(at::LINK_COUNTER_VAR1, 0);
                    if self.inc8(at::LINK_ANIMATION_STEPS) == 4 {
                        self.game.set_u8(at::LINK_ANIMATION_STEPS, 0)
                    }
                }
            } else {
                self.game.set_u8(at::LINK_ANIMATION_STEPS, 0)
            }
            return;
        }

        if matches!(self.game.get_u8(at::SUBMODULE_INDEX), 18 | 19) {
            delay_index = 12
        } else if self.game.get_u8(at::SUBMODULE_INDEX) != PlayerState::JumpOffLedgeDiag as u8
            && self.game.get_u8(at::LINK_STATE_BITS) & 0x80 == 0
        {
            if self.game.get_u8(at::BITMASK_OF_DRAGSTATE) & 0x8d != 0 {
                delay_index = 12
            } else if self.game.get_u8(at::DRAW_WATER_RIPPLES_OR_GRASS) == 0
                && self.game.get_u8(at::BUTTON_B_FRAMES) == 0
            {
                let mut index = self.game.get_u8(at::LINK_ANIMATION_STEPS);
                if self.game.get_u8(at::LINK_SPEED_SETTING) == 6 {
                    index = index.wrapping_add(8)
                }
                if self.game.get_u8(at::LINK_FLAG_MOVING) != 0 {
                    index = index.wrapping_add(8)
                }
                if self.game.get_u8(at::PLAYER_ON_SOMARIA_PLATFORM) == 2 {
                    return;
                }
                if self.inc8(at::LINK_COUNTER_VAR1) >= WALK_DELAYS[index as usize] {
                    self.game.set_u8(at::LINK_COUNTER_VAR1, 0);
                    if self.inc8(at::LINK_ANIMATION_STEPS) == 9 {
                        self.game.set_u8(at::LINK_ANIMATION_STEPS, 1)
                    }
                }
                return;
            }
        }

        if self.game.get_u8(at::LINK_ANIMATION_STEPS) < 6
            && self.game.get_u8(at::PLAYER_ON_SOMARIA_PLATFORM) != 2
        {
            if self.inc8(at::LINK_COUNTER_VAR1) >= SLOW_DELAYS[delay_index as usize] {
                self.game.set_u8(at::LINK_COUNTER_VAR1, 0);
                if self.inc8(at::LINK_ANIMATION_STEPS) == 6 {
                    self.game.set_u8(at::LINK_ANIMATION_STEPS, 0)
                }
            }
        } else {
            self.game.set_u8(at::LINK_ANIMATION_STEPS, 0)
        }
    }

    pub fn link_handle_moving_animation_swimming(&mut self) {
        const FACING_BITS: [u8; 4] = [8, 4, 2, 1];
        let direction = self.game.get_u8(at::LINK_SOME_DIRECTION_BITS);
        if direction == 0 || self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) != 0 {
            return;
        }
        let mut facing;
        if self.game.get_u8(at::LINK_NUM_ORTHOGONAL_DIRECTIONS) != 0 {
            if self.game.get_u8(at::IS_STANDING_IN_DOORWAY) != 0 {
                facing = self.game.get_u8(at::IS_STANDING_IN_DOORWAY).wrapping_mul(2) & !3
            } else {
                if direction & FACING_BITS[usize::from(self.game.player().facing() >> 1)] != 0 {
                    return;
                }
                facing = if direction & 0xc != 0 { 0 } else { 4 }
            }
        } else {
            facing = if direction & 0xc != 0 { 0 } else { 4 }
        }
        if facing != 4 {
            facing = facing.wrapping_add(if direction & 4 != 0 { 2 } else { 0 })
        } else {
            facing = facing.wrapping_add(if direction & 1 != 0 { 2 } else { 0 })
        }
        self.game.set_player_facing(facing)
    }

    pub fn link_handle_moving_animation_dash(&mut self) {
        const DASH_THRESHOLDS: [u8; 7] = [48, 36, 24, 16, 12, 8, 4];
        const DASH_DELAYS: [u8; 56] = [
            3, 3, 5, 3, 3, 3, 5, 3, 2, 2, 4, 2, 2, 2, 4, 2, 2, 2, 3, 2, 2, 2, 3, 2, 1, 1, 2, 1, 1,
            1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ];
        const FAST_DELAYS: [u8; 7] = [1, 2, 2, 2, 2, 2, 2];
        let mut tier = 6usize;
        while self.game.get_u8(at::LINK_COUNTDOWN_FOR_DASH) >= DASH_THRESHOLDS[tier] && tier != 0 {
            tier -= 1
        }
        if self.game.get_u8(at::BUTTON_B_FRAMES) < 9
            && self.game.get_u8(at::DRAW_WATER_RIPPLES_OR_GRASS) == 0
        {
            if self.inc8(at::LINK_COUNTER_VAR1) >= DASH_DELAYS[tier * 8] {
                self.game.set_u8(at::LINK_COUNTER_VAR1, 0);
                if self.inc8(at::LINK_ANIMATION_STEPS) == 9 {
                    self.game.set_u8(at::LINK_ANIMATION_STEPS, 1)
                }
            }
        } else if self.inc8(at::LINK_COUNTER_VAR1) >= FAST_DELAYS[tier] {
            self.game.set_u8(at::LINK_COUNTER_VAR1, 0);
            if self.inc8(at::LINK_ANIMATION_STEPS) >= 6 {
                self.game.set_u8(at::LINK_ANIMATION_STEPS, 0)
            }
        }
    }

    pub fn handle_indoor_camera_and_doors(&mut self) {
        if self.game.get_u8(at::PLAYER_IS_INDOORS) != 0 {
            if self.game.get_u8(at::IS_STANDING_IN_DOORWAY) != 0 {
                self.handle_door_transitions()
            } else {
                self.apply_links_movement_to_camera()
            }
        }
    }

    pub fn handle_door_transitions(&mut self) {
        self.game.set_u8(at::LINK_X_PAGE_MOVEMENT_DELTA, 0);
        self.game.set_u8(at::LINK_Y_PAGE_MOVEMENT_DELTA, 0);
        if self.runtime.enhanced_features0() & 4096 != 0
            && !(self.game.get_u8(at::MAIN_MODULE_INDEX) == 7
                && self.game.get_u8(at::SUBMODULE_INDEX) == 0)
        {
            return;
        }

        let last_direction = self.game.get_u8(at::LINK_DIRECTION_LAST);
        if last_direction & 0xc != 0 && self.game.get_u8(at::IS_STANDING_IN_DOORWAY) == 1 {
            if last_direction & 4 != 0 {
                let position = self.game.player().y().wrapping_add(28);
                if position & 0xfc == 0 {
                    self.game.set_u8(
                        at::LINK_Y_PAGE_MOVEMENT_DELTA,
                        (position >> 8).wrapping_sub(u16::from(
                            self.game.get_u8(at::LINK_Y_COORD_SAFE_RETURN_HI),
                        )) as u8,
                    )
                }
            } else {
                let position = self.game.player().y().wrapping_sub(18);
                self.game.set_u8(
                    at::LINK_Y_PAGE_MOVEMENT_DELTA,
                    (position >> 8)
                        .wrapping_sub(u16::from(self.game.get_u8(at::LINK_Y_COORD_SAFE_RETURN_HI)))
                        as u8,
                )
            }
        }
        if last_direction & 3 != 0 && self.game.get_u8(at::IS_STANDING_IN_DOORWAY) == 2 {
            if last_direction & 1 != 0 {
                let position = self.game.player().x().wrapping_add(21);
                if position & 0xfc == 0 {
                    self.game.set_u8(
                        at::LINK_X_PAGE_MOVEMENT_DELTA,
                        (position >> 8).wrapping_sub(u16::from(
                            self.game.get_u8(at::LINK_X_COORD_SAFE_RETURN_HI),
                        )) as u8,
                    )
                }
            } else {
                let position = self.game.player().x().wrapping_sub(8);
                self.game.set_u8(
                    at::LINK_X_PAGE_MOVEMENT_DELTA,
                    (position >> 8)
                        .wrapping_sub(u16::from(self.game.get_u8(at::LINK_X_COORD_SAFE_RETURN_HI)))
                        as u8,
                )
            }
        }

        let (delta, negative_direction, positive_direction) =
            if self.game.get_u8(at::LINK_X_PAGE_MOVEMENT_DELTA) != 0 {
                (self.game.get_u8(at::LINK_X_PAGE_MOVEMENT_DELTA), 1, 0)
            } else if self.game.get_u8(at::LINK_Y_PAGE_MOVEMENT_DELTA) != 0 {
                (self.game.get_u8(at::LINK_Y_PAGE_MOVEMENT_DELTA), 3, 2)
            } else {
                return;
            };
        self.game.set_u8(at::SOME_ANIMATION_TIMER, 0);
        self.game.set_u8(at::LINK_STATE_BITS, 0);
        self.game.set_u8(at::LINK_PICKING_THROW_STATE, 0);
        self.game.set_u8(at::LINK_GRABBING_WALL, 0);
        self.runtime.dungeon_start_inter_room_transition(
            self.game,
            if (delta as i8) < 0 {
                negative_direction
            } else {
                positive_direction
            },
        )
    }

    pub fn apply_links_movement_to_camera(&mut self) {
        self.applied_movement_to_camera = true;
        self.game.set_u8(
            at::LINK_Y_PAGE_MOVEMENT_DELTA,
            (self.game.player().y() >> 8)
                .wrapping_sub(u16::from(self.game.get_u8(at::LINK_Y_COORD_SAFE_RETURN_HI)))
                as u8,
        );
        self.game.set_u8(
            at::LINK_X_PAGE_MOVEMENT_DELTA,
            (self.game.player().x() >> 8)
                .wrapping_sub(u16::from(self.game.get_u8(at::LINK_X_COORD_SAFE_RETURN_HI)))
                as u8,
        );
        let x_delta = self.game.get_u8(at::LINK_X_PAGE_MOVEMENT_DELTA);
        if x_delta != 0 {
            self.runtime
                .adjust_quadrant_and_camera(self.game, if (x_delta as i8) < 0 { 1 } else { 0 })
        }
        let y_delta = self.game.get_u8(at::LINK_Y_PAGE_MOVEMENT_DELTA);
        if y_delta != 0 {
            self.runtime
                .adjust_quadrant_and_camera(self.game, if (y_delta as i8) < 0 { 3 } else { 2 })
        }
    }

    pub fn link_initialize(&mut self) {
        self.game.set_player_facing(2);
        for address in [
            at::LINK_DIRECTION_LAST,
            at::LINK_ITEM_IN_HAND,
            at::LINK_POSITION_MODE,
            at::LINK_DEBUG_VALUE_1,
            at::LINK_DEBUG_VALUE_2,
            at::LINK_VAR30D,
            at::LINK_VAR30E,
            at::SOME_ANIMATION_TIMER_STEPS,
            at::LINK_IS_TRANSFORMING,
            at::BITFIELD_FOR_A_BUTTON,
            at::LINK_STATE_BITS,
            at::LINK_PICKING_THROW_STATE,
            at::LINK_GRABBING_WALL,
        ] {
            self.game.set_u8(address, 0)
        }
        self.game.set_u8(
            at::BUTTON_MASK_B_Y,
            self.game.get_u8(at::BUTTON_MASK_B_Y) & !0x40,
        );
        self.link_reset_swimming_state();
        self.game.set_u8(
            at::LINK_CANT_CHANGE_DIRECTION,
            self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) & !1,
        );
        self.game.set_player_z(self.game.player().z() & 0xff);
        for address in [
            at::LINK_AUXILIARY_STATE,
            at::LINK_INCAPACITATED_TIMER,
            at::COUNTDOWN_FOR_BLINK,
            at::LINK_ELECTROCUTE_ON_TOUCH,
            at::LINK_POSE_FOR_ITEM,
            at::LINK_CAPE_MODE,
        ] {
            self.game.set_u8(address, 0)
        }
        self.link_force_unequip_cape_quietly();
        self.link_reset_sword_and_item_usage();
        self.game.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 0);
        self.game.set_u8(at::PLAYER_HANDLER_TIMER, 0);
        self.game.set_u8(
            at::LINK_DIRECTION,
            self.game.get_u8(at::LINK_DIRECTION) & !0xf,
        );
        self.game.set_u8(at::PLAYER_ON_SOMARIA_PLATFORM, 0);
        self.game.set_u8(at::LINK_SPIN_ATTACK_STEP_COUNTER, 0);

        if self.runtime.enhanced_features0() & 4096 != 0 {
            self.game.set_u8(at::ABOUT_TO_JUMP_OFF_LEDGE, 0);
            self.game.set_u8(at::LINK_IS_NEAR_MOVEABLE_STATUE, 0);
            self.game.set_u8(at::LINK_ON_CONVEYOR_BELT, 0);
            self.game.set_u8(at::LINK_FLAG_MOVING, 0);
            self.game.set_u16(at::BG1_Y_OFFSET, 0);
            self.game.set_u16(at::BG1_X_OFFSET, 0);
            if !self.game.hero_keeps_shape() && self.game.world_state().world != 0 {
                self.game
                    .set_player_action_state(PlayerState::PermaBunny as u8);
                self.game.set_u8(at::LINK_IS_BUNNY, 1);
                self.game.set_u8(at::LINK_IS_BUNNY_MIRROR, 1);
                self.runtime.load_gear_palettes_bunny(self.game)
            }
        }
    }

    pub fn link_reset_properties_a(&mut self) {
        self.game.set_u8(at::LINK_DIRECTION_LAST, 0);
        self.game.set_u8(at::LINK_DIRECTION, 0);
        self.game.set_u8(at::LINK_FLAG_MOVING, 0);
        self.link_reset_swimming_state();
        for address in [
            at::LINK_IS_TRANSFORMING,
            at::COUNTDOWN_FOR_BLINK,
            at::ANCILLA_ARR24,
            at::LINK_IS_BUNNY,
            at::LINK_IS_BUNNY_MIRROR,
            at::LINK_TIMER_TEMPBUNNY,
            at::LINK_NEED_FOR_POOF_FOR_TRANSFORM,
            at::IS_ARCHER_OR_SHOVEL_GAME,
            at::LINK_NEED_FOR_PULLFORRUPEES_SPRITE,
            at::BIT9_OF_XCOORD,
            at::LINK_SOMETHING_WITH_HOOKSHOT,
            at::LINK_GIVE_DAMAGE,
            at::LINK_SPIN_OFFSETS,
            at::FOLLOWER_EVENT_FLAGS,
            at::LINK_WANT_MAKE_NOISE_WHEN_DASHED,
            at::TILEDETECT_TILE_TYPE,
            at::ITEM_RECEIPT_METHOD,
            at::LINK_TRIGGERED_BY_WHIRLPOOL_SPRITE,
        ] {
            self.game.set_u8(address, 0)
        }
        self.link_reset_properties_b()
    }

    pub fn link_reset_properties_b(&mut self) {
        for address in [
            at::PLAYER_ON_SOMARIA_PLATFORM,
            at::LINK_SPIN_ATTACK_STEP_COUNTER,
            at::FALLHOLE_VAR1,
            at::FLAG_IS_SPRITE_TO_PICK_UP_CACHED,
            at::BITMASK_OF_DRAGSTATE,
            at::LINK_THIS_CONTROLS_SPRITE_CEL,
            at::PLAYER_NEAR_PIT_STATE,
        ] {
            self.game.set_u8(address, 0)
        }
        self.link_reset_properties_c()
    }

    pub fn link_reset_properties_c(&mut self) {
        if self.runtime.enhanced_features0() & 4096 != 0 {
            self.game.set_u8(at::FLAG_CUSTOM_SPELL_ANIM_ACTIVE, 0)
        }
        for address in [
            at::TILE_ACTION_INDEX,
            at::STATE_FOR_SPIN_ATTACK,
            at::STEP_COUNTER_FOR_SPIN_ATTACK,
            at::TILE_COLL_FLAG,
            at::LINK_FORCE_HOLD_SWORD_UP,
            at::LINK_SWORD_DELAY_TIMER,
            at::LINK_ITEM_IN_HAND,
            at::LINK_POSITION_MODE,
            at::LINK_DEBUG_VALUE_1,
            at::LINK_DEBUG_VALUE_2,
            at::LINK_VAR30D,
            at::LINK_VAR30E,
            at::SOME_ANIMATION_TIMER_STEPS,
            at::BITFIELD_FOR_A_BUTTON,
            at::BUTTON_MASK_B_Y,
            at::BUTTON_B_FRAMES,
            at::LINK_STATE_BITS,
            at::LINK_PICKING_THROW_STATE,
            at::LINK_GRABBING_WALL,
            at::LINK_CANT_CHANGE_DIRECTION,
            at::LINK_AUXILIARY_STATE,
            at::LINK_INCAPACITATED_TIMER,
            at::LINK_ELECTROCUTE_ON_TOUCH,
            at::LINK_POSE_FOR_ITEM,
            at::LINK_CAPE_MODE,
        ] {
            self.game.set_u8(address, 0)
        }
        self.game.set_u16(at::TILEDETECT_MISC_TILES, 0);
        self.link_reset_sword_and_item_usage();
        for address in [
            at::LINK_DISABLE_SPRITE_DAMAGE,
            at::PLAYER_HANDLER_TIMER,
            at::RELATED_TO_HOOKSHOT,
            at::FLAG_IS_ANCILLA_TO_PICK_UP,
            at::FLAG_IS_SPRITE_TO_PICK_UP,
            at::LINK_NEED_FOR_PULLFORRUPEES_SPRITE,
            at::LINK_IS_NEAR_MOVEABLE_STATUE,
        ] {
            self.game.set_u8(address, 0)
        }
    }

    pub fn link_handle_bunny_transformation(&mut self) -> bool {
        if self.game.get_u16(at::LINK_TIMER_TEMPBUNNY) == 0 {
            return false;
        }
        if self.game.get_u8(at::LINK_NEED_FOR_POOF_FOR_TRANSFORM) == 0 {
            if matches!(
                self.game.player().action_state(),
                x if x == PlayerState::PermaBunny as u8 || x == PlayerState::TempBunny as u8
            ) {
                self.game.set_u16(at::LINK_TIMER_TEMPBUNNY, 0);
                return false;
            }
            if self.game.get_u8(at::LINK_PICKING_THROW_STATE) & 2 != 0 {
                self.game.set_u8(at::LINK_STATE_BITS, 0)
            }
            let carrying = self.game.get_u8(at::LINK_STATE_BITS) & 0x80;
            self.link_reset_properties_a();
            self.game.set_u8(at::LINK_STATE_BITS, carrying);
            for i in (0..5).rev() {
                if matches!(self.game.get_u8(at::ANCILLA_TYPE + i), 0x30 | 0x31) {
                    self.game.set_u8(at::ANCILLA_TYPE + i, 0)
                }
            }
            self.link_cancel_dash();
            self.runtime.ancilla_add_cape_poof(self.game, 0x23, 4);
            self.runtime.ancilla_sfx2_near(self.game, 0x14);
            self.game.set_u8(at::LINK_BUNNY_TRANSFORM_TIMER, 20);
            self.game.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 1);
            self.game.set_u8(at::LINK_NEED_FOR_POOF_FOR_TRANSFORM, 1);
            self.game.set_u8(at::LINK_VISIBILITY_STATUS, 12)
        }
        let timer = self
            .game
            .get_u8(at::LINK_BUNNY_TRANSFORM_TIMER)
            .wrapping_sub(1);
        self.game.set_u8(at::LINK_BUNNY_TRANSFORM_TIMER, timer);
        if (timer as i8) < 0 {
            self.game
                .set_player_action_state(PlayerState::TempBunny as u8);
            self.game.set_u8(at::LINK_IS_BUNNY_MIRROR, 1);
            self.game.set_u8(at::LINK_IS_BUNNY, 1);
            self.runtime.load_gear_palettes_bunny(self.game);
            self.game.set_u8(at::LINK_VISIBILITY_STATUS, 0);
            self.game.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 0);
            self.game.set_u8(at::LINK_NEED_FOR_POOF_FOR_TRANSFORM, 0)
        }
        true
    }

    pub fn link_state_zapped(&mut self) {
        self.cache_camera_properties_if_outdoors();
        self.runtime.link_zap_handle_mosaic(self.game);
        let delay = self
            .game
            .get_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK)
            .wrapping_sub(1);
        self.game.set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, delay);
        if (delay as i8) >= 0 {
            return;
        }
        self.game.set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, 2);
        let phase = self.inc8(at::PLAYER_HANDLER_TIMER);
        if phase & 1 != 0 {
            self.runtime.palette_electro_themed_gear(self.game)
        } else {
            self.runtime.load_actual_gear_palettes(self.game)
        }
        if phase == 8 {
            self.game.set_u8(at::PLAYER_HANDLER_TIMER, 0);
            self.game.set_player_action_state(PlayerState::Ground as u8);
            self.game.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 0);
            self.game.set_u8(at::LINK_ELECTROCUTE_ON_TOUCH, 0);
            self.game.set_u8(at::LINK_AUXILIARY_STATE, 0);
            self.runtime.player_set_custom_mosaic_level(self.game, 0)
        }
    }

    pub fn player_handler_15_hold_item(&mut self) {}

    pub fn link_receive_item(&mut self, item: u8, chest_position: i32) {
        if self.game.get_u8(at::LINK_AUXILIARY_STATE) != 0 {
            self.game.set_u8(at::LINK_AUXILIARY_STATE, 0);
            self.game.set_u8(at::LINK_INCAPACITATED_TIMER, 0);
            self.game.set_u8(at::COUNTDOWN_FOR_BLINK, 0);
            self.game.set_u8(at::LINK_STATE_BITS, 0)
        }
        self.game.set_u8(at::LINK_RECEIVEITEM_INDEX, item);
        let prize = self.game.quest().celebration(item);
        if item == 0x3e {
            self.runtime.ancilla_sfx3_near(self.game, 0x2e)
        }
        self.game.set_u8(at::LINK_RECEIVEITEM_VAR1, 0x60);
        if matches!(self.game.get_u8(at::ITEM_RECEIPT_METHOD), 0 | 3) {
            for address in [
                at::LINK_STATE_BITS,
                at::BUTTON_MASK_B_Y,
                at::BITFIELD_FOR_A_BUTTON,
                at::BUTTON_B_FRAMES,
                at::LINK_SPEED_SETTING,
                at::LINK_CANT_CHANGE_DIRECTION,
                at::LINK_ITEM_IN_HAND,
                at::LINK_POSITION_MODE,
                at::PLAYER_HANDLER_TIMER,
            ] {
                self.game.set_u8(address, 0)
            }
            self.game
                .set_player_action_state(PlayerState::HoldUpItem as u8);
            self.game.set_u8(
                at::LINK_POSE_FOR_ITEM,
                if prize == Celebration::GrandPrize {
                    2
                } else {
                    1
                },
            );
            self.game.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 1)
        }
        self.runtime
            .ancilla_add_item_receipt(self.game, 0x22, 4, chest_position);
        if prize == Celebration::Ordinary {
            self.runtime.hud_refresh_icon(self.game)
        }
        self.link_cancel_dash()
    }

    pub fn link_tuck_into_bed(&mut self) {
        let (x, y) = self.game.quest().bed();
        self.game.set_player_y(y);
        self.game.set_player_x(x);
        self.game
            .set_player_action_state(PlayerState::AsleepInBed as u8);
        self.game.set_u8(at::PLAYER_SLEEP_IN_BED_STATE, 0);
        self.game.set_u8(at::LINK_POSE_DURING_OPENING, 0);
        self.game.set_u8(at::LINK_COUNTDOWN_FOR_DASH, 3);
        self.runtime.ancilla_add_blanket(self.game, 0x20)
    }

    pub fn link_state_sleeping(&mut self) {
        match self.game.get_u8(at::PLAYER_SLEEP_IN_BED_STATE) {
            0 => {
                if self.game.get_u8(at::FRAME_COUNTER) & 0x1f == 0 {
                    self.runtime.ancilla_add_snoring(self.game, 0x21, 1)
                }
            }
            1 => {
                if self.game.get_u8(at::SUBMODULE_INDEX) != 0 {
                    return;
                }
                let countdown = self
                    .game
                    .get_u8(at::LINK_COUNTDOWN_FOR_DASH)
                    .wrapping_sub(1);
                self.game.set_u8(at::LINK_COUNTDOWN_FOR_DASH, countdown);
                if (countdown as i8) < 0 {
                    self.game.set_u8(at::LINK_COUNTDOWN_FOR_DASH, 0);
                    let high = self.game.get_u8(at::BUTTONS_PRESSED);
                    if ((high & 0xe0)
                        | high.wrapping_shl(4)
                        | self.game.get_u8(at::BUTTONS_PRESSED_2))
                        & 0xf0
                        != 0
                    {
                        self.inc8(at::LINK_POSE_DURING_OPENING);
                        self.game.set_player_facing(6);
                        self.inc8(at::PLAYER_SLEEP_IN_BED_STATE);
                        self.game.set_u8(at::LINK_COUNTDOWN_FOR_DASH, 4)
                    }
                }
            }
            2 => {
                let countdown = self
                    .game
                    .get_u8(at::LINK_COUNTDOWN_FOR_DASH)
                    .wrapping_sub(1);
                self.game.set_u8(at::LINK_COUNTDOWN_FOR_DASH, countdown);
                if (countdown as i8) < 0 {
                    self.game.set_player_actual_velocity_y(4);
                    self.game.set_player_actual_velocity_x(21);
                    self.game.set_player_actual_velocity_z(24);
                    self.game.set_u8(at::LINK_ACTUAL_VEL_Z_COPY, 24);
                    self.game.set_u8(at::LINK_INCAPACITATED_TIMER, 16);
                    self.game.set_u8(at::LINK_AUXILIARY_STATE, 2);
                    self.game
                        .set_player_action_state(PlayerState::RecoilOther as u8)
                }
            }
            _ => {}
        }
    }

    pub fn link_item_cape(&mut self) {
        if self.game.get_u8(at::LINK_CAPE_MODE) == 0 {
            let timer = self
                .game
                .get_u8(at::LINK_BUNNY_TRANSFORM_TIMER)
                .wrapping_sub(1);
            self.game.set_u8(at::LINK_BUNNY_TRANSFORM_TIMER, timer);
            if (timer as i8) >= 0 {
                self.game.set_u8(
                    at::LINK_DIRECTION,
                    self.game.get_u8(at::LINK_DIRECTION) & !0xf,
                );
                self.halt_link_when_using_items();
                return;
            }
            self.game.set_u8(at::LINK_BUNNY_TRANSFORM_TIMER, 0);
            if self.game.get_u8(at::IS_STANDING_IN_DOORWAY) != 0 || !self.check_y_button_press() {
                return;
            }
            self.game.set_u8(
                at::BUTTON_MASK_B_Y,
                self.game.get_u8(at::BUTTON_MASK_B_Y) & !0x40,
            );
            if self.game.amount(Amount::Magic) == 0 {
                self.runtime.ancilla_sfx2_near(self.game, 60);
                let message = self.game.quest().system_message(SystemMessage::NoMagic);
                self.game.set_u16(at::DIALOGUE_MESSAGE_INDEX, message);
                self.runtime.main_show_text_message(self.game);
                return;
            }
            self.game.set_u8(at::PLAYER_HANDLER_TIMER, 0);
            self.game.set_u8(at::LINK_CAPE_MODE, 1);
            self.game.set_u8(
                at::CAPE_DECREMENT_COUNTER,
                CAPE_DEPLETION_TIMERS[usize::from(self.game.get_u8(at::LINK_MAGIC_CONSUMPTION))],
            );
            self.game.set_u8(at::LINK_BUNNY_TRANSFORM_TIMER, 20);
            self.runtime.ancilla_add_cape_poof(self.game, 35, 4);
            self.runtime.ancilla_sfx2_near(self.game, 20);
        } else {
            self.game.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 1);
            self.halt_link_when_using_items();
            self.game.set_u8(
                at::LINK_DIRECTION,
                self.game.get_u8(at::LINK_DIRECTION) & !0xf,
            );
            let depletion = self.game.get_u8(at::CAPE_DECREMENT_COUNTER).wrapping_sub(1);
            self.game.set_u8(at::CAPE_DECREMENT_COUNTER, depletion);
            if depletion == 0 {
                self.game.set_u8(
                    at::CAPE_DECREMENT_COUNTER,
                    CAPE_DEPLETION_TIMERS
                        [usize::from(self.game.get_u8(at::LINK_MAGIC_CONSUMPTION))],
                );
                let magic = self.game.amount(Amount::Magic);
                let keeps_nothing =
                    self.runtime.enhanced_features0() & 4096 != 0 || self.game.limits().is_some();
                if (magic == 0 && keeps_nothing) || {
                    self.game.set_amount(Amount::Magic, magic - 1);
                    magic == 1
                } {
                    self.link_force_unequip_cape();
                    return;
                }
            }
            let timer = self
                .game
                .get_u8(at::LINK_BUNNY_TRANSFORM_TIMER)
                .wrapping_sub(1);
            self.game.set_u8(at::LINK_BUNNY_TRANSFORM_TIMER, timer);
            if (timer as i8) < 0 {
                self.game.set_u8(at::LINK_BUNNY_TRANSFORM_TIMER, 0);
                if self.game.get_u8(at::BUTTONS_PRESSED) & 0x40 != 0 {
                    self.link_force_unequip_cape()
                }
            }
        }
    }

    pub fn link_force_unequip_cape(&mut self) {
        self.runtime.ancilla_add_cape_poof(self.game, 35, 4);
        self.runtime.ancilla_sfx2_near(self.game, 21);
        self.link_force_unequip_cape_quietly()
    }

    pub fn halt_link_when_using_items(&mut self) {
        if self.game.get_u8(at::DUNG_HDR_COLLISION_2) == 2
            && self.game.get_u8(at::MOVE_CHECK_FLAGS) & 3 == 3
        {
            for address in [
                at::LINK_Y_VEL,
                at::LINK_X_VEL,
                at::LINK_DIRECTION,
                at::LINK_SUBPIXEL_Y,
                at::LINK_SUBPIXEL_X,
                at::LINK_MOVING_AGAINST_DIAG_TILE,
            ] {
                self.game.set_u8(address, 0)
            }
        }
        if self.game.get_u8(at::PLAYER_ON_SOMARIA_PLATFORM) != 0 {
            self.game.set_u8(at::LINK_DIRECTION, 0)
        }
    }

    pub fn link_handle_cape_passive_lift_check(&mut self) {
        if self.game.get_u8(at::LINK_STATE_BITS) & 0x80 != 0
            || (self.runtime.enhanced_features0() & 4096 != 0
                && self.game.get_u8(at::LINK_GRABBING_WALL) != 0)
        {
            self.player_check_handle_cape_stuff()
        }
    }

    pub fn player_check_handle_cape_stuff(&mut self) {
        if self.game.get_u8(at::LINK_CAPE_MODE) == 0
            || self.game.get_u8(at::CURRENT_ITEM_ACTIVE) != 19
        {
            return;
        }
        if self.game.get_u8(at::CURRENT_ITEM_ACTIVE) == self.game.get_u8(at::CURRENT_ITEM_Y) {
            let depletion = self.game.get_u8(at::CAPE_DECREMENT_COUNTER).wrapping_sub(1);
            self.game.set_u8(at::CAPE_DECREMENT_COUNTER, depletion);
            if depletion != 0 {
                return;
            }
            self.game.set_u8(
                at::CAPE_DECREMENT_COUNTER,
                CAPE_DEPLETION_TIMERS[usize::from(self.game.get_u8(at::LINK_MAGIC_CONSUMPTION))],
            );
            let magic = self.game.amount(Amount::Magic);
            if magic == 0 {
                return;
            }
            let magic = magic - 1;
            self.game.set_amount(Amount::Magic, magic);
            if magic != 0 {
                return;
            }
        }
        self.link_force_unequip_cape()
    }

    pub fn link_check_for_edge_screen_transition(&mut self) -> bool {
        let state = self.game.player().action_state();
        if matches!(state, 3 | 8 | 9 | 10) || self.game.get_u8(at::LINK_INCAPACITATED_TIMER) == 0 {
            return false;
        }
        self.game.set_player_actual_velocity_x(0);
        self.game.set_player_actual_velocity_y(0);
        self.game.set_u8(at::LINK_RECOILMODE_TIMER, 3);
        self.game
            .set_player_x(self.game.get_u16(at::LINK_X_COORD_PREV));
        self.game
            .set_player_y(self.game.get_u16(at::LINK_Y_COORD_PREV));
        true
    }

    pub fn cache_camera_properties_if_outdoors(&mut self) {
        if self.game.get_u8(at::PLAYER_IS_INDOORS) == 0 {
            self.cache_camera_properties()
        }
    }
    pub fn link_handle_cardinal_collision(&mut self) {
        self.game.set_u16(at::TILEDETECT_DIAG_STATE, 0);
        self.game.set_u16(at::TILEDETECT_DIAGONAL_TILE, 0);

        let can_check_second_layer =
            if self.game.get_u8(at::LINK_MOVING_AGAINST_DIAG_TILE) & 0x30 != 0 {
                true
            } else {
                self.link_handle_diagonal_kickback();
                self.game.get_u8(at::MOVING_AGAINST_DIAG_DEADLOCKED) == 0
            };
        if can_check_second_layer && self.check_if_room_needs_double_layer_check() {
            let collision = self.game.get_u8(at::DUNG_HDR_COLLISION);
            let vertical_first = if collision < 2 || collision == 3 {
                true
            } else {
                self.game.set_u8(at::TILE_COLL_FLAG, 2);
                self.runtime.player_tile_detect_nearby(self.game);
                let nearby = self.game.get_u8(at::WORK + 14);
                self.game.set_u8(at::LEFT_CONVEYOR_BITS, nearby);
                if nearby == 0 {
                    true
                } else {
                    self.game.set_player_velocity_y(
                        self.game
                            .player()
                            .velocity_y()
                            .wrapping_add(self.game.get_u8(at::DUNG_FLOOR_Y_VEL)),
                    );
                    self.game.set_player_velocity_x(
                        self.game
                            .player()
                            .velocity_x()
                            .wrapping_add(self.game.get_u8(at::DUNG_FLOOR_X_VEL)),
                    );
                    match self.game.get_u8(at::WORK + 14) {
                        12 | 3 => true,
                        10 | 5 => false,
                        a if a & 0xc == 0 && a & 3 == 0 => true,
                        _ if self.game.player().velocity_y() != 0 => false,
                        _ if self.game.player().velocity_x() == 0 => true,
                        _ => (self.game.get_u8(at::DUNG_FLOOR_Y_VEL) as i8) < 0,
                    }
                }
            };
            if vertical_first {
                self.run_slope_collision_checks_vertical_first()
            } else {
                self.run_slope_collision_checks_horizontal_first()
            }
            self.create_velocity_from_moving_background();
        }

        match self.game.get_u8(at::DUNG_HDR_COLLISION) {
            2 => {
                self.runtime.player_tile_detect_nearby(self.game);
                if self.game.get_u8(at::WORK + 14) | self.game.get_u8(at::LEFT_CONVEYOR_BITS) == 0xf
                {
                    if self.game.get_u8(at::COUNTDOWN_FOR_BLINK) == 0 {
                        self.game.set_u8(at::COUNTDOWN_FOR_BLINK, 58)
                    }
                    if self.game.get_u8(at::LINK_DIRECTION) == 0 {
                        if self.game.get_u8(at::DUNG_FLOOR_Y_VEL) != 0 {
                            self.game.set_player_velocity_y(
                                0u8.wrapping_sub(self.game.player().velocity_y()),
                            )
                        }
                        if self.game.get_u8(at::DUNG_FLOOR_X_VEL) != 0 {
                            self.game.set_player_velocity_x(
                                0u8.wrapping_sub(self.game.player().velocity_x()),
                            )
                        }
                    }
                }
                self.game.set_u8(at::TILE_COLL_FLAG, 1);
                self.run_slope_collision_checks_vertical_first()
            }
            3 => {
                self.game.set_u8(at::TILE_COLL_FLAG, 1);
                self.run_slope_collision_checks_horizontal_first()
            }
            4 => {
                self.game.set_u8(at::TILE_COLL_FLAG, 1);
                self.run_slope_collision_checks_vertical_first()
            }
            _ if self.game.player().velocity_x() | self.game.player().velocity_y() != 0 => {
                self.game.set_u8(at::TILE_COLL_FLAG, 1);
                self.run_slope_collision_checks_vertical_first()
            }
            _ => {
                let state = self.game.player().action_state();
                if !matches!(state, 19 | 8 | 9 | 10 | 3) {
                    self.runtime.player_tile_detect_nearby(self.game);
                    if self.game.get_u8(at::TILEDETECT_PIT_TILE) & 0xf != 0 {
                        self.game
                            .set_player_action_state(PlayerState::FallingIntoHole as u8);
                        if self.game.get_u8(at::LINK_IS_RUNNING) == 0 {
                            self.game.set_u8(at::LINK_SPEED_SETTING, 4)
                        }
                    }
                }
            }
        }

        self.tile_detect_main_handler(0);
        if self.game.get_u8(at::LINK_NUM_ORTHOGONAL_DIRECTIONS) != 0 {
            self.game.set_u8(at::LINK_MOVING_AGAINST_DIAG_TILE, 0)
        }
        if self.game.player().action_state() != 11 {
            let vel = self
                .game
                .player()
                .y()
                .wrapping_sub(self.game.get_u8(at::LINK_Y_COORD_SAFE_RETURN_LO) as u16)
                as u8;
            self.game.set_player_velocity_y(vel);
            if vel != 0 {
                self.game.set_u8(
                    at::LINK_DIRECTION,
                    (self.game.get_u8(at::LINK_DIRECTION) & 3)
                        | if (vel as i8) < 0 { 8 } else { 4 },
                )
            }
        }
        let vel = self
            .game
            .player()
            .x()
            .wrapping_sub(self.game.get_u8(at::LINK_X_COORD_SAFE_RETURN_LO) as u16)
            as u8;
        self.game.set_player_velocity_x(vel);
        if vel != 0 {
            self.game.set_u8(
                at::LINK_DIRECTION,
                (self.game.get_u8(at::LINK_DIRECTION) & 0xc) | if (vel as i8) < 0 { 2 } else { 1 },
            )
        }

        if self.game.get_u8(at::PLAYER_IS_INDOORS) == 0
            || self.game.get_u8(at::DUNG_HDR_COLLISION) != 4
            || self.game.player().action_state() != PlayerState::Swimming as u8
        {
            return;
        }
        let floor_y = self.game.get_u8(at::DUNG_FLOOR_Y_VEL);
        if floor_y != 0 && self.game.player().velocity_y().wrapping_sub(floor_y) == 0 {
            let mask = if (floor_y as i8) < 0 { !8 } else { !4 };
            self.game.set_u8(
                at::LINK_DIRECTION,
                self.game.get_u8(at::LINK_DIRECTION) & mask,
            )
        }
        let floor_x = self.game.get_u8(at::DUNG_FLOOR_X_VEL);
        if floor_x != 0 && self.game.player().velocity_x().wrapping_sub(floor_x) == 0 {
            let mask = if (floor_x as i8) < 0 { !2 } else { !1 };
            self.game.set_u8(
                at::LINK_DIRECTION,
                self.game.get_u8(at::LINK_DIRECTION) & mask,
            )
        }
    }

    pub fn run_slope_collision_checks_vertical_first(&mut self) {
        if self.game.get_u8(at::LINK_MOVING_AGAINST_DIAG_TILE) & 0x20 == 0 {
            self.start_movement_collision_checks_y()
        }
        if self.game.get_u8(at::LINK_MOVING_AGAINST_DIAG_TILE) & 0x10 == 0 {
            self.start_movement_collision_checks_x()
        }
    }

    pub fn run_slope_collision_checks_horizontal_first(&mut self) {
        if self.game.get_u8(at::LINK_MOVING_AGAINST_DIAG_TILE) & 0x10 == 0 {
            self.start_movement_collision_checks_x()
        }
        if self.game.get_u8(at::LINK_MOVING_AGAINST_DIAG_TILE) & 0x20 == 0 {
            self.start_movement_collision_checks_y()
        }
    }

    fn start_movement_collision_checks_y(&mut self) {
        let vel = self.game.player().velocity_y();
        if vel == 0 {
            return;
        }
        let direction = if self.game.get_u8(at::IS_STANDING_IN_DOORWAY) == 1 {
            if self.game.player().y_low() < 0x80 {
                0
            } else {
                1
            }
        } else if (vel as i8) < 0 {
            0
        } else {
            1
        };
        self.game
            .set_u8(at::LINK_LAST_DIRECTION_MOVED_TOWARDS, direction);
        self.runtime.tile_detect_movement_y(self.game, direction);
        if self.game.get_u8(at::PLAYER_IS_INDOORS) != 0 {
            self.start_movement_collision_checks_y_handle_indoors()
        } else {
            self.start_movement_collision_checks_y_handle_outdoors()
        }
    }

    fn start_movement_collision_checks_x(&mut self) {
        let vel = self.game.player().velocity_x();
        if vel == 0 {
            return;
        }
        let direction = if self.game.get_u8(at::IS_STANDING_IN_DOORWAY) == 2 {
            if self.game.player().x_low() < 0x80 {
                2
            } else {
                3
            }
        } else if (vel as i8) < 0 {
            2
        } else {
            3
        };
        self.game
            .set_u8(at::LINK_LAST_DIRECTION_MOVED_TOWARDS, direction);
        self.runtime.tile_detect_movement_x(self.game, direction);
        if self.game.get_u8(at::PLAYER_IS_INDOORS) != 0 {
            self.start_movement_collision_checks_x_handle_indoors()
        } else {
            self.start_movement_collision_checks_x_handle_outdoors()
        }
    }

    fn start_movement_collision_checks_y_handle_indoors(&mut self) {
        let mut r14 = self.game.get_u16(at::WORK + 14);
        if (self.game.get_u8(at::LINK_STATE_BITS) as i8) < 0
            || self.game.get_u8(at::LINK_INCAPACITATED_TIMER) != 0
        {
            r14 |= r14 >> 4;
            self.game.set_u16(at::WORK + 14, r14)
        } else {
            if self.game.get_u8(at::IS_STANDING_IN_DOORWAY) == 2 {
                if self.game.get_u8(at::LINK_NUM_ORTHOGONAL_DIRECTIONS) == 0 {
                    if self.game.get_u8(at::DUNG_HDR_COLLISION) != 3
                        || self.game.get_u8(at::LINK_IS_ON_LOWER_LEVEL) == 0
                    {
                        self.link_add_in_velocity_y();
                        self.change_axis_of_perpendicular_door_movement_y();
                        return;
                    }
                    self.finish_indoor_collision_y();
                    return;
                } else if self.game.get_u16(at::TILEDETECT_VAR1) != 0 {
                    self.link_add_in_velocity_y();
                    self.clear_door_axis_state();
                    self.finish_indoor_collision_y();
                    return;
                }
            }
            r14 = self.game.get_u16(at::WORK + 14);
            if r14 & 0x70 != 0 {
                if r14 >> 8 & 7 != 0 {
                    self.game.set_u16(
                        at::FORCE_MOVE_ANY_DIRECTION,
                        if (self.game.player().velocity_y() as i8) < 0 {
                            8
                        } else {
                            4
                        },
                    )
                }
                self.game.set_u8(at::IS_STANDING_IN_DOORWAY, 1);
                self.game.set_u8(at::LINK_ON_CONVEYOR_BELT, 0);
                if r14 & 0x70 != 0x70 {
                    if r14 & 5 != 0 {
                        self.game.set_u8(at::LINK_MOVING_AGAINST_DIAG_TILE, 0);
                        self.link_add_in_velocity_y_falling();
                        self.calculate_snap_scratch_y();
                        self.game.set_u8(at::IS_STANDING_IN_DOORWAY, 0);
                        if r14 & 0x20 != 0 && r14 & 1 == 0 && self.game.player().x() & 7 == 1 {
                            self.game.set_player_x(self.game.player().x() & !7)
                        }
                        if self.game.get_u8(at::TILE_COLL_FLAG) & 2 == 0 {
                            self.game.set_u8(
                                at::LINK_CANT_CHANGE_DIRECTION,
                                self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) & !2,
                            )
                        }
                        return;
                    }
                    if r14 & 0x20 == 0 {
                        self.clear_door_axis_state();
                    } else {
                        if self.game.get_u8(at::TILE_COLL_FLAG) & 2 == 0 {
                            self.game.set_u8(
                                at::LINK_CANT_CHANGE_DIRECTION,
                                self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) & !2,
                            )
                        }
                        return;
                    }
                } else {
                    if self.game.get_u8(at::TILE_COLL_FLAG) & 2 == 0 {
                        self.game.set_u8(
                            at::LINK_CANT_CHANGE_DIRECTION,
                            self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) & !2,
                        )
                    }
                    return;
                }
            }
        }
        if self.game.get_u8(at::TILE_COLL_FLAG) & 2 == 0 {
            self.game.set_u8(at::IS_STANDING_IN_DOORWAY, 0);
            self.clear_door_axis_state()
        }
        self.finish_indoor_collision_y()
    }

    fn clear_door_axis_state(&mut self) {
        if self.game.get_u8(at::TILE_COLL_FLAG) & 2 == 0 {
            self.game.set_u8(
                at::LINK_CANT_CHANGE_DIRECTION,
                self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) & !2,
            );
            self.game.set_u8(at::ROOM_TRANSITIONING_FLAGS, 0);
            self.game.set_u16(at::FORCE_MOVE_ANY_DIRECTION, 0)
        }
    }

    fn finish_indoor_collision_y(&mut self) {
        let r14 = self.game.get_u16(at::WORK + 14);
        if r14 & 7 == 0 && self.game.get_u16(at::WORK + 12) & 5 != 0 {
            self.game.set_u8(at::LINK_ON_CONVEYOR_BELT, 0);
            self.flag_moving_into_slopes_y();
            if self.game.get_u8(at::LINK_MOVING_AGAINST_DIAG_TILE) & 0xf != 0 {
                return;
            }
        }
        self.game.set_u8(at::LINK_MOVING_AGAINST_DIAG_TILE, 0);
        if self.game.get_u8(at::TILEDETECT_KEY_LOCK_GRAVESTONES) & 0x20 != 0 {
            let bak = self.game.get_u16(at::WORK + 14);
            let tile = self.game.get_u16(at::TILEDETECT_TILE_TYPE);
            self.runtime.open_chest_for_item(self.game, tile);
            self.game.set_u16(at::TILEDETECT_TILE_TYPE, 0);
            self.game.set_u16(at::WORK + 14, bak)
        }
        self.handle_indoor_floor_markers();
        let mut hopped = false;
        if self.game.get_u8(at::TILEDETECT_VERTICAL_LEDGE) & 7 == 7 && self.run_ledge_hop_timer() {
            self.link_cancel_dash();
            self.inc8(at::ABOUT_TO_JUMP_OFF_LEDGE);
            self.game.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 1);
            self.game.set_u8(at::LINK_AUXILIARY_STATE, 2);
            self.runtime.ancilla_sfx2_near(self.game, 0x20);
            hopped = true;
        } else if self.game.get_u16(at::TILEDETECT_DEEPWATER) & 7 == 7
            && self.game.get_u8(at::LINK_IS_IN_DEEP_WATER) == 0
        {
            self.link_cancel_dash();
            if self.game.get_u8(at::BLEND_LAYERS) == 0 {
                self.dungeon_handle_layer_change()
            } else {
                self.enter_deep_water();
                self.runtime.ancilla_sfx2_near(self.game, 0x20);
            }
            hopped = true;
        } else if self.game.get_u16(at::TILEDETECT_NORMAL_TILES) & 2 != 0
            && self.game.get_u8(at::LINK_IS_IN_DEEP_WATER) != 0
        {
            if self.game.get_u8(at::LINK_AUXILIARY_STATE) != 0 {
                self.game.set_u16(at::WORK + 14, 7)
            } else {
                self.link_cancel_dash();
                self.game.set_u8(
                    at::LINK_DIRECTION_LAST,
                    self.game.get_u8(at::LINK_SOME_DIRECTION_BITS),
                );
                self.game.set_u8(at::LINK_IS_IN_DEEP_WATER, 0);
                if self.runtime.ancilla_add_splash(self.game, 0x15, 0) {
                    self.game.set_u8(at::LINK_IS_IN_DEEP_WATER, 1);
                    self.game.set_u16(at::WORK + 14, 7)
                } else {
                    self.game.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 1);
                    self.link_hop_in_or_out_of_water_y()
                }
            }
        }
        if hopped {
            self.game.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 1);
            self.link_hop_in_or_out_of_water_y()
        }
        if self.handle_stairs_and_pits_y() {
            return;
        }
        self.handle_spikes_and_push_y()
    }

    fn start_movement_collision_checks_x_handle_indoors(&mut self) {
        let mut r14 = self.game.get_u16(at::WORK + 14);
        if (self.game.get_u8(at::LINK_STATE_BITS) as i8) < 0
            || self.game.get_u8(at::LINK_INCAPACITATED_TIMER) != 0
        {
            r14 |= r14 >> 4;
            self.game.set_u16(at::WORK + 14, r14)
        } else {
            if self.game.get_u8(at::LINK_NUM_ORTHOGONAL_DIRECTIONS) == 0 {
                self.game.set_u8(at::LINK_SPEED_MODIFIER, 0)
            }
            if self.game.get_u8(at::IS_STANDING_IN_DOORWAY) == 1
                && self.game.get_u8(at::LINK_NUM_ORTHOGONAL_DIRECTIONS) == 0
            {
                if self.game.get_u8(at::DUNG_HDR_COLLISION) != 3
                    || self.game.get_u8(at::LINK_IS_ON_LOWER_LEVEL) == 0
                {
                    self.snap_on_x();
                    let speed = self.change_axis_of_perpendicular_door_movement_x();
                    self.runtime.handle_nudging_in_a_door(self.game, speed);
                    return;
                }
                self.finish_indoor_collision_x();
                return;
            }
            r14 = self.game.get_u16(at::WORK + 14);
            if r14 & 0x70 != 0 {
                if r14 >> 8 & 7 != 0 {
                    self.game.set_u16(
                        at::FORCE_MOVE_ANY_DIRECTION,
                        if (self.game.player().velocity_x() as i8) < 0 {
                            2
                        } else {
                            1
                        },
                    )
                }
                self.game.set_u8(at::IS_STANDING_IN_DOORWAY, 2);
                self.game.set_u8(at::LINK_ON_CONVEYOR_BELT, 0);
                if r14 & 0x70 != 0x70 && r14 & 7 != 0 {
                    self.game.set_u8(at::LINK_MOVING_AGAINST_DIAG_TILE, 0);
                    self.game.set_u8(at::IS_STANDING_IN_DOORWAY, 0);
                    self.snap_on_x();
                    self.calculate_snap_scratch_x();
                    return;
                }
                if self.game.get_u8(at::TILE_COLL_FLAG) & 2 == 0 {
                    self.game.set_u8(
                        at::LINK_CANT_CHANGE_DIRECTION,
                        self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) & !2,
                    )
                }
                return;
            }
        }
        if self.game.get_u8(at::TILE_COLL_FLAG) & 2 == 0 {
            self.game.set_u8(at::IS_STANDING_IN_DOORWAY, 0);
            self.clear_door_axis_state()
        }
        self.finish_indoor_collision_x()
    }

    fn finish_indoor_collision_x(&mut self) {
        if self.game.get_u16(at::WORK + 14) & 2 == 0 && self.game.get_u16(at::WORK + 12) & 5 != 0 {
            self.game.set_u8(at::LINK_ON_CONVEYOR_BELT, 0);
            self.flag_moving_into_slopes_x();
            if self.game.get_u8(at::LINK_MOVING_AGAINST_DIAG_TILE) & 0xf != 0 {
                return;
            }
        }
        self.game.set_u8(at::LINK_MOVING_AGAINST_DIAG_TILE, 0);
        self.handle_indoor_floor_markers();
        let mut hopped = false;
        if self.game.get_u8(at::DETECTION_OF_LEDGE_TILES_HORIZ_UPHORIZ) & 7 == 7
            && self.run_ledge_hop_timer()
        {
            self.link_cancel_dash();
            self.inc8(at::ABOUT_TO_JUMP_OFF_LEDGE);
            self.game.set_u8(at::LINK_AUXILIARY_STATE, 2);
            hopped = true;
        } else if self.game.get_u16(at::TILEDETECT_DEEPWATER) & 7 == 7
            && self.game.get_u8(at::LINK_IS_IN_DEEP_WATER) == 0
            && self.game.player().action_state() != PlayerState::RecoilOther as u8
        {
            self.game.set_player_y(u16::from_le_bytes([
                self.game.get_u8(at::LINK_Y_COORD_SAFE_RETURN_LO),
                self.game.get_u8(at::LINK_Y_COORD_SAFE_RETURN_HI),
            ]));
            self.game.set_player_x(u16::from_le_bytes([
                self.game.get_u8(at::LINK_X_COORD_SAFE_RETURN_LO),
                self.game.get_u8(at::LINK_X_COORD_SAFE_RETURN_HI),
            ]));
            self.link_cancel_dash();
            if self.game.get_u8(at::BLEND_LAYERS) == 0 {
                self.dungeon_handle_layer_change()
            } else {
                self.enter_deep_water()
            }
            hopped = true;
        } else if self.game.get_u16(at::TILEDETECT_NORMAL_TILES) & 7 == 7
            && self.game.get_u8(at::LINK_IS_IN_DEEP_WATER) != 0
        {
            if self.game.get_u8(at::LINK_AUXILIARY_STATE) != 0 {
                self.game.set_u16(at::WORK + 14, 7)
            } else {
                self.link_cancel_dash();
                self.game.set_u8(
                    at::LINK_DIRECTION_LAST,
                    self.game.get_u8(at::LINK_SOME_DIRECTION_BITS),
                );
                self.game.set_u8(at::LINK_IS_IN_DEEP_WATER, 0);
                self.runtime.ancilla_add_splash(self.game, 0x15, 0);
                self.game.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 1);
                self.link_hop_in_or_out_of_water_x()
            }
        }
        if hopped {
            self.game.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 1);
            self.link_hop_in_or_out_of_water_x();
            self.runtime.ancilla_sfx2_near(self.game, 0x20);
        }
        if self.handle_pit() {
            return;
        }
        self.game.set_u8(at::PLAYER_NEAR_PIT_STATE, 0);
        self.handle_spikes_and_push_x()
    }

    fn handle_indoor_floor_markers(&mut self) {
        let r14 = self.game.get_u16(at::WORK + 14);
        if self.game.get_u8(at::LINK_IS_ON_LOWER_LEVEL) == 0 {
            if self.game.get_u16(at::TILEDETECT_WATER_STAIRCASE) & 7 != 0 {
                self.game.set_u8(
                    at::MOVE_CHECK_FLAGS,
                    self.game.get_u8(at::MOVE_CHECK_FLAGS) | 1,
                )
            } else if self.game.get_u8(at::BITFIELD_SPIKE_CACTUS_TILES) & 7 == 0 && r14 & 2 == 0 {
                self.game.set_u8(
                    at::MOVE_CHECK_FLAGS,
                    self.game.get_u8(at::MOVE_CHECK_FLAGS) & !1,
                )
            }
        } else if self.game.get_u16(at::TILEDETECT_MOVING_FLOOR_TILES) & 7 != 0 {
            self.game.set_u8(
                at::MOVE_CHECK_FLAGS,
                self.game.get_u8(at::MOVE_CHECK_FLAGS) | 2,
            )
        } else {
            self.game.set_u8(
                at::MOVE_CHECK_FLAGS,
                self.game.get_u8(at::MOVE_CHECK_FLAGS) & !2,
            )
        }
        let misc = self.game.get_u16(at::TILEDETECT_MISC_TILES);
        if misc & 0x2200 != 0 {
            const DX: [u16; 4] = [8, 8, 0, 15];
            const DY: [u16; 4] = [8, 24, 16, 16];
            let direction = self.game.get_u8(at::LINK_LAST_DIRECTION_MOVED_TOWARDS) as usize;
            self.game.add_amount(Amount::Money, 5);
            let y = self
                .game
                .player()
                .y()
                .wrapping_add(DY[direction])
                .wrapping_sub(if misc & 0x2000 != 0 { 8 } else { 0 });
            let x = self.game.player().x().wrapping_add(DX[direction]);
            self.runtime.dungeon_delete_rupee_tile(self.game, x, y);
            self.runtime.ancilla_sfx3_near(self.game, 10)
        }
        let var4 = self.game.get_u16(at::TILEDETECT_VAR4);
        if var4 & 0x22 != 0 {
            self.game.set_u8(
                at::LINK_ON_CONVEYOR_BELT,
                if var4 & 0x20 != 0 { 2 } else { 1 },
            )
        } else if var4 & 0x2200 != 0 {
            self.game.set_u8(
                at::LINK_ON_CONVEYOR_BELT,
                if var4 & 0x2000 != 0 { 4 } else { 3 },
            )
        } else if self.game.get_u8(at::BITFIELD_SPIKE_CACTUS_TILES) & 7 == 0 && r14 & 2 == 0 {
            self.game.set_u8(at::LINK_ON_CONVEYOR_BELT, 0)
        }
    }

    fn enter_deep_water(&mut self) {
        self.game.set_u8(at::LINK_IS_IN_DEEP_WATER, 1);
        self.game.set_u8(
            at::LINK_SOME_DIRECTION_BITS,
            self.game.get_u8(at::LINK_DIRECTION_LAST),
        );
        self.game.set_u8(at::LINK_STATE_BITS, 0);
        self.game.set_u8(at::LINK_PICKING_THROW_STATE, 0);
        self.game.set_u8(at::LINK_GRABBING_WALL, 0);
        self.game.set_u8(at::LINK_SPEED_SETTING, 0);
        self.link_reset_swimming_state()
    }

    fn handle_stairs_and_pits_y(&mut self) -> bool {
        if self.game.get_u8(at::TILEDETECT_STAIR_TILE) & 7 == 7 {
            if self.game.get_u8(at::LINK_INCAPACITATED_TIMER) != 0 {
                self.game.set_u16(
                    at::WORK + 14,
                    (self.game.get_u16(at::WORK + 14) & !0xff)
                        | u16::from(self.game.get_u8(at::TILEDETECT_STAIR_TILE) & 7),
                );
                self.handle_pushing_bonking_snaps_y();
                return true;
            }
            let stairs = self.game.get_u16(at::TILEDETECT_INROOM_STAIRCASE);
            if stairs & 0x77 != 0 {
                self.game
                    .set_u8(at::SUBMODULE_INDEX, if stairs & 0x70 != 0 { 16 } else { 8 });
                self.game.set_u8(at::MAIN_MODULE_INDEX, 7);
                self.link_cancel_dash()
            } else if self.runtime.enhanced_features0() & 4 != 0 {
                self.link_cancel_dash()
            }
            if self.game.get_u8(at::LINK_LAST_DIRECTION_MOVED_TOWARDS) & 2 == 0 {
                self.game.set_u8(at::LINK_SPEED_SETTING, 2);
                self.game.set_u8(at::LINK_SPEED_MODIFIER, 1);
                return true;
            }
        }
        if self.game.get_u8(at::LINK_SPEED_SETTING) == 2 {
            self.game.set_u8(
                at::LINK_SPEED_SETTING,
                if self.game.get_u8(at::LINK_IS_RUNNING) != 0 {
                    16
                } else {
                    0
                },
            )
        }
        if self.game.get_u8(at::LINK_SPEED_MODIFIER) == 1 {
            self.game.set_u8(at::LINK_SPEED_MODIFIER, 2)
        }
        self.handle_pit()
    }

    fn handle_pit(&mut self) -> bool {
        if self.game.get_u8(at::TILEDETECT_PIT_TILE) & 5 != 0
            && self.game.get_u16(at::WORK + 14) & 2 == 0
        {
            if !matches!(self.game.player().action_state(), 5 | 2) {
                self.game.set_u8(at::FALL_FRAME_TIMER, 9);
                self.game.set_u8(at::LINK_THIS_CONTROLS_SPRITE_CEL, 0);
                self.game.set_u8(at::PLAYER_NEAR_PIT_STATE, 1);
                self.game
                    .set_player_action_state(PlayerState::FallingIntoHole as u8)
            }
            true
        } else {
            false
        }
    }

    fn start_movement_collision_checks_y_handle_outdoors(&mut self) {
        if self.game.get_u8(at::LINK_SPEED_SETTING) == 2 {
            self.game.set_u8(
                at::LINK_SPEED_SETTING,
                if self.game.get_u8(at::LINK_IS_RUNNING) != 0 {
                    16
                } else {
                    0
                },
            )
        }
        if self.handle_pit() {
            return;
        }
        self.game.set_u8(
            at::INTERACTING_WITH_LIFTABLE_TILE_X1,
            if self.game.get_u16(at::TILEDETECT_READ_SOMETHING) & 2 != 0 {
                self.game.get_u8(at::INTERACTING_WITH_LIFTABLE_TILE_X2) >> 1
            } else {
                0
            },
        );
        if self.game.get_u16(at::TILEDETECT_DEEPWATER) & 2 != 0
            && self.game.get_u8(at::LINK_IS_IN_DEEP_WATER) == 0
            && self.game.get_u8(at::LINK_AUXILIARY_STATE) == 0
        {
            self.link_reset_sword_and_item_usage();
            self.link_cancel_dash();
            self.enter_deep_water();
            if self.game.get_u8(at::DRAW_WATER_RIPPLES_OR_GRASS) == 1 {
                self.link_force_unequip_cape_quietly();
                if self.game.player().flippers() != 0 {
                    if self.game.get_u8(at::LINK_IS_BUNNY_MIRROR) == 0 {
                        self.game
                            .set_player_action_state(PlayerState::Swimming as u8)
                    }
                } else {
                    self.outdoor_water_recoil_y()
                }
            } else {
                self.outdoor_water_recoil_y()
            }
        }
        if self.game.get_u8(at::LINK_IS_IN_DEEP_WATER) != 0 {
            if self.game.get_u8(at::TILEDETECT_VERTICAL_LEDGE) & 7 != 0 {
                self.game.set_u16(
                    at::WORK + 14,
                    u16::from(self.game.get_u8(at::TILEDETECT_VERTICAL_LEDGE) & 7),
                );
                self.handle_pushing_bonking_snaps_y();
                return;
            }
            if self.game.get_u8(at::TILEDETECT_STAIR_TILE) & 7 == 7
                || self.game.get_u16(at::TILEDETECT_NORMAL_TILES) & 7 == 7
            {
                self.link_cancel_dash();
                self.game.set_u8(at::LINK_IS_IN_DEEP_WATER, 0);
                if self.game.get_u8(at::LINK_AUXILIARY_STATE) == 0 {
                    self.game.set_u8(
                        at::LINK_DIRECTION_LAST,
                        self.game.get_u8(at::LINK_SOME_DIRECTION_BITS),
                    );
                    self.game.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 1);
                    self.runtime.ancilla_add_splash(self.game, 0x15, 0);
                    self.link_hop_in_or_out_of_water_y();
                    return;
                }
            }
        }
        if self.game.get_u8(at::DETECTION_OF_LEDGE_TILES_HORIZ_UPHORIZ) & 2 != 0
            || self.game.get_u8(at::DETECTION_OF_UNKNOWN_TILE_TYPES) & 0x22 != 0
        {
            self.game.set_u16(at::WORK + 14, 7);
            self.handle_pushing_bonking_snaps_y();
            return;
        }
        if self.game.get_u8(at::TILEDETECT_VERTICAL_LEDGE) & 0x70 != 0 && self.run_ledge_hop_timer()
        {
            self.link_cancel_dash();
            self.game.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 1);
            self.game.set_u8(at::ALLOW_SCROLL_Z, 1);
            self.game.set_player_action_state(11);
            self.game.set_u8(at::LINK_INCAPACITATED_TIMER, 0);
            self.game.set_u16(at::LINK_Z_COORD_MIRROR, 0xffff);
            self.game.set_u8(at::BITMASK_OF_DRAGSTATE, 0);
            self.game.set_u8(at::LINK_SPEED_SETTING, 0);
            let z = if self.game.get_u8(at::LINK_IS_IN_DEEP_WATER) != 0 {
                14
            } else {
                20
            };
            self.game.set_u8(at::LINK_ACTUAL_VEL_Z_MIRROR, z);
            self.game.set_u8(at::LINK_ACTUAL_VEL_Z_COPY_MIRROR, z);
            self.game.set_u8(
                at::LINK_AUXILIARY_STATE,
                if self.game.get_u8(at::LINK_IS_IN_DEEP_WATER) != 0 {
                    4
                } else {
                    2
                },
            );
            return;
        }
        if self.game.get_u8(at::TILEDETECT_VERTICAL_LEDGE) & 7 != 0 && self.run_ledge_hop_timer() {
            self.runtime.ancilla_sfx2_near(self.game, 0x20);
            self.game.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 1);
            self.link_cancel_dash();
            self.game.set_u8(at::BITMASK_OF_DRAGSTATE, 0);
            self.game.set_u8(at::LINK_SPEED_SETTING, 0);
            self.link_find_valid_landing_tile_north();
            return;
        }
        if self.game.get_u8(at::LINK_IS_IN_DEEP_WATER) == 0 {
            let down_ledge = self.game.get_u8(at::TILEDETECT_LEDGES_DOWN_LEFTRIGHT);
            if down_ledge & 7 != 0 && self.game.get_u8(at::TILEDETECT_VERTICAL_LEDGE) & 0x77 == 0 {
                let mask = if self.game.get_u16(at::INDEX_OF_INTERACTING_TILE) == 0x2f {
                    4
                } else {
                    1
                };
                if down_ledge & mask != 0 && self.run_ledge_hop_timer() {
                    self.link_cancel_dash();
                    self.game
                        .set_player_actual_velocity_x(if down_ledge & 4 != 0 { 16 } else { 0xf0 });
                    self.game.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 1);
                    self.game.set_u8(at::BITMASK_OF_DRAGSTATE, 0);
                    self.game.set_u8(at::LINK_SPEED_SETTING, 0);
                    self.game.set_u8(at::ALLOW_SCROLL_Z, 1);
                    self.game.set_u8(at::LINK_AUXILIARY_STATE, 2);
                    self.game.set_u8(at::LINK_ACTUAL_VEL_Z_MIRROR, 20);
                    self.game.set_u8(at::LINK_ACTUAL_VEL_Z_COPY_MIRROR, 20);
                    self.game.set_u16(
                        at::LINK_Z_COORD_MIRROR,
                        self.game.get_u16(at::LINK_Z_COORD_MIRROR) | 0xff,
                    );
                    self.game.set_u8(at::LINK_INCAPACITATED_TIMER, 0);
                    self.game
                        .set_player_action_state(PlayerState::JumpOffLedgeDiag as u8);
                    return;
                }
            }
            if self.game.get_u8(at::DETECTION_OF_LEDGE_TILES_HORIZ_UPHORIZ) & 0x70 != 0
                && self.game.get_u8(at::TILEDETECT_VERTICAL_LEDGE) & 0x77 == 0
                && self.run_ledge_hop_timer()
            {
                self.link_cancel_dash();
                self.runtime.ancilla_sfx2_near(self.game, 0x20);
                self.game.set_u8(
                    at::LINK_LAST_DIRECTION_MOVED_TOWARDS,
                    if self.game.get_u8(at::DETECTION_OF_LEDGE_TILES_HORIZ_UPHORIZ) & 0x40 != 0 {
                        3
                    } else {
                        2
                    },
                );
                self.game.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 1);
                self.game.set_u8(at::BITMASK_OF_DRAGSTATE, 0);
                self.game.set_u8(at::LINK_SPEED_SETTING, 0);
                self.link_find_valid_landing_tile_diagonal_north();
                return;
            }
        }
        if self.game.get_u8(at::TILEDETECT_STAIR_TILE) & 7 == 7 {
            if self.game.get_u8(at::LINK_INCAPACITATED_TIMER) != 0 {
                self.game.set_u16(
                    at::WORK + 14,
                    u16::from(self.game.get_u8(at::TILEDETECT_STAIR_TILE) & 7),
                );
                self.handle_pushing_bonking_snaps_y();
                return;
            } else if self.game.get_u8(at::LINK_LAST_DIRECTION_MOVED_TOWARDS) & 2 == 0 {
                self.game.set_u8(at::LINK_SPEED_SETTING, 2);
                self.game.set_u8(at::LINK_SPEED_MODIFIER, 1);
                return;
            }
        }
        if self.game.get_u8(at::LINK_SPEED_SETTING) == 2 {
            self.game.set_u8(
                at::LINK_SPEED_SETTING,
                if self.game.get_u8(at::LINK_IS_RUNNING) != 0 {
                    16
                } else {
                    0
                },
            )
        }
        if self.game.get_u8(at::LINK_SPEED_MODIFIER) == 1 {
            self.game.set_u8(at::LINK_SPEED_MODIFIER, 2)
        }
        if self.game.get_u16(at::WORK + 14) & 7 == 0 && self.game.get_u16(at::WORK + 12) & 5 != 0 {
            self.flag_moving_into_slopes_y();
            if self.game.get_u8(at::LINK_MOVING_AGAINST_DIAG_TILE) & 0xf != 0 {
                return;
            }
        }
        self.game.set_u8(at::LINK_MOVING_AGAINST_DIAG_TILE, 0);
        if self.game.get_u8(at::TILEDETECT_KEY_LOCK_GRAVESTONES) & 2 != 0
            && self.game.get_u8(at::LINK_LAST_DIRECTION_MOVED_TOWARDS) == 0
        {
            let trigger = if self.game.get_u8(at::LINK_IS_RUNNING) != 0 {
                true
            } else {
                let timeout = self
                    .game
                    .get_u8(at::GRAVESTONE_PUSH_TIMEOUT)
                    .wrapping_sub(1);
                self.game.set_u8(at::GRAVESTONE_PUSH_TIMEOUT, timeout);
                (timeout as i8) < 0
            };
            if trigger {
                let bak = self.game.get_u16(at::WORK + 14);
                self.runtime.ancilla_add_gravestone(self.game);
                self.game.set_u16(at::WORK + 14, bak);
                self.game.set_u8(at::GRAVESTONE_PUSH_TIMEOUT, 52)
            }
        } else {
            self.game.set_u8(at::GRAVESTONE_PUSH_TIMEOUT, 52)
        }
        self.handle_spikes_and_push_y()
    }

    fn start_movement_collision_checks_x_handle_outdoors(&mut self) {
        if self.game.get_u8(at::LINK_NUM_ORTHOGONAL_DIRECTIONS) == 0 {
            self.game.set_u8(at::LINK_SPEED_MODIFIER, 0);
            if self.game.get_u8(at::LINK_SPEED_SETTING) == 2 {
                self.game.set_u8(at::LINK_SPEED_SETTING, 0)
            }
        }
        if self.handle_pit() {
            return;
        }
        self.game.set_u8(
            at::INTERACTING_WITH_LIFTABLE_TILE_X1B,
            if self.game.get_u16(at::TILEDETECT_READ_SOMETHING) & 2 != 0 {
                self.game.get_u8(at::INTERACTING_WITH_LIFTABLE_TILE_X2) >> 1
            } else {
                0
            },
        );
        if self.game.get_u16(at::TILEDETECT_DEEPWATER) & 4 != 0
            && self.game.get_u8(at::LINK_IS_IN_DEEP_WATER) == 0
            && self.game.get_u8(at::LINK_AUXILIARY_STATE) == 0
        {
            self.link_cancel_dash();
            self.link_reset_sword_and_item_usage();
            self.enter_deep_water();
            if self.game.get_u8(at::DRAW_WATER_RIPPLES_OR_GRASS) == 1 {
                self.link_force_unequip_cape_quietly();
                if self.game.player().flippers() != 0 {
                    if self.game.get_u8(at::LINK_IS_BUNNY_MIRROR) == 0 {
                        self.game
                            .set_player_action_state(PlayerState::Swimming as u8)
                    }
                } else {
                    self.outdoor_water_recoil_x()
                }
            } else {
                self.outdoor_water_recoil_x()
            }
        }
        let blocks = if self.game.get_u8(at::LINK_IS_IN_DEEP_WATER) != 0 {
            self.game.get_u8(at::DETECTION_OF_LEDGE_TILES_HORIZ_UPHORIZ) & 7 == 7
        } else {
            self.game.get_u8(at::TILEDETECT_VERTICAL_LEDGE) & 0x42 != 0
        };
        if blocks {
            self.game.set_u16(at::WORK + 14, 7);
            self.handle_pushing_bonking_snaps_x();
            return;
        }
        if self.game.get_u16(at::TILEDETECT_NORMAL_TILES) & 7 == 7
            && self.game.get_u8(at::LINK_IS_IN_DEEP_WATER) != 0
        {
            self.link_cancel_dash();
            if self.game.get_u8(at::LINK_AUXILIARY_STATE) == 0 {
                self.game.set_u8(
                    at::LINK_DIRECTION_LAST,
                    self.game.get_u8(at::LINK_SOME_DIRECTION_BITS),
                );
                self.game.set_u8(at::LINK_IS_IN_DEEP_WATER, 0);
                self.runtime.ancilla_add_splash(self.game, 0x15, 0);
                self.game.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 1);
                self.link_hop_in_or_out_of_water_x();
                return;
            }
        }
        if self.game.get_u8(at::DETECTION_OF_LEDGE_TILES_HORIZ_UPHORIZ) & 7 != 0
            && self.run_ledge_hop_timer()
        {
            self.runtime.ancilla_sfx2_near(self.game, 0x20);
            self.game.set_player_actual_velocity_x(
                if self.game.get_u8(at::LINK_LAST_DIRECTION_MOVED_TOWARDS) & 1 != 0 {
                    16
                } else {
                    0xf0
                },
            );
            self.link_cancel_dash();
            self.game.set_u8(at::LINK_AUXILIARY_STATE, 2);
            self.game.set_u8(at::LINK_ACTUAL_VEL_Z_MIRROR, 20);
            self.game.set_u8(at::LINK_ACTUAL_VEL_Z_COPY_MIRROR, 20);
            self.game.set_u16(
                at::LINK_Z_COORD_MIRROR,
                self.game.get_u16(at::LINK_Z_COORD_MIRROR) | 0xff,
            );
            self.game
                .set_player_action_state(PlayerState::FallOfLeftRightLedge as u8);
            self.game.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 1);
            self.game.set_u8(at::ALLOW_SCROLL_Z, 1);
            self.game.set_u8(at::BITMASK_OF_DRAGSTATE, 0);
            self.game.set_u8(at::LINK_SPEED_SETTING, 0);
            if self.game.get_u8(at::PLAYER_IS_INDOORS) == 0 {
                self.game.set_u8(at::LINK_IS_ON_LOWER_LEVEL, 2)
            }
            let saved_x = self.game.player().x();
            let offset =
                (self.game.get_u8(at::LINK_LAST_DIRECTION_MOVED_TOWARDS) & !2).wrapping_mul(2);
            let found = self.link_hopping_horizontally_find_tile_x(offset);
            self.game.set_u8(at::LINK_LAST_DIRECTION_MOVED_TOWARDS, 1);
            if found != 0xff {
                self.link_hopping_horizontally_find_tile_y()
            } else {
                self.link_hop_find_tile_to_land_on_south()
            }
            self.game.set_player_x(saved_x);
            return;
        }
        if self.game.get_u8(at::DETECTION_OF_UNKNOWN_TILE_TYPES) & 0x77 != 0
            && self.run_ledge_hop_timer()
        {
            let sound = self.runtime.ancilla_sfx2_near(self.game, 0x20);
            self.game
                .set_player_action_state(if sound & 7 == 0 { 16 } else { 15 });
            self.game.set_player_actual_velocity_x(
                if self.game.get_u8(at::LINK_LAST_DIRECTION_MOVED_TOWARDS) & 1 != 0 {
                    16
                } else {
                    0xf0
                },
            );
            self.link_cancel_dash();
            self.game.set_u8(at::LINK_AUXILIARY_STATE, 2);
            self.game.set_u8(at::LINK_ACTUAL_VEL_Z_MIRROR, 20);
            self.game.set_u8(at::LINK_ACTUAL_VEL_Z_COPY_MIRROR, 20);
            self.game.set_u16(
                at::LINK_Z_COORD_MIRROR,
                self.game.get_u16(at::LINK_Z_COORD_MIRROR) | 0xff,
            );
            self.game.set_u8(at::LINK_INCAPACITATED_TIMER, 0);
            self.game.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 1);
            self.game.set_u8(at::ALLOW_SCROLL_Z, 1);
            self.game.set_u8(at::BITMASK_OF_DRAGSTATE, 0);
            self.game.set_u8(at::LINK_SPEED_SETTING, 0);
            return;
        }
        if self.game.get_u8(at::DETECTION_OF_LEDGE_TILES_HORIZ_UPHORIZ) & 0x70 != 0
            && self.game.get_u8(at::DETECTION_OF_LEDGE_TILES_HORIZ_UPHORIZ) & 7 == 0
            && self.game.get_u8(at::DETECTION_OF_UNKNOWN_TILE_TYPES) & 0x77 == 0
            && self.game.player().action_state() != 13
            && self.run_ledge_hop_timer()
        {
            self.runtime.ancilla_sfx2_near(self.game, 0x20);
            self.link_cancel_dash();
            self.game.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 1);
            self.game.set_u8(at::BITMASK_OF_DRAGSTATE, 0);
            self.game.set_u8(at::LINK_SPEED_SETTING, 0);
            self.link_find_valid_landing_tile_diagonal_north();
            return;
        }
        if self.game.get_u8(at::TILEDETECT_LEDGES_DOWN_LEFTRIGHT) & 7 != 0
            && self.game.get_u8(at::DETECTION_OF_LEDGE_TILES_HORIZ_UPHORIZ) & 7 == 0
            && self.game.get_u8(at::DETECTION_OF_UNKNOWN_TILE_TYPES) & 0x77 == 0
            && self.run_ledge_hop_timer()
        {
            self.game.set_player_actual_velocity_x(
                if self.game.get_u8(at::LINK_LAST_DIRECTION_MOVED_TOWARDS) & 1 != 0 {
                    16
                } else {
                    0xf0
                },
            );
            self.link_cancel_dash();
            self.game.set_u8(at::LINK_AUXILIARY_STATE, 2);
            self.game.set_u8(at::LINK_ACTUAL_VEL_Z_MIRROR, 20);
            self.game.set_u8(at::LINK_ACTUAL_VEL_Z_COPY_MIRROR, 20);
            self.game.set_u16(
                at::LINK_Z_COORD_MIRROR,
                self.game.get_u16(at::LINK_Z_COORD_MIRROR) | 0xff,
            );
            self.game
                .set_player_action_state(PlayerState::JumpOffLedgeDiag as u8);
            self.game.set_u8(at::LINK_INCAPACITATED_TIMER, 0);
            self.game.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 1);
            self.game.set_u8(at::ALLOW_SCROLL_Z, 1);
            self.game.set_u8(at::BITMASK_OF_DRAGSTATE, 0);
            self.game.set_u8(at::LINK_SPEED_SETTING, 0);
            return;
        }
        if self.game.get_u16(at::WORK + 14) & 2 == 0 && self.game.get_u16(at::WORK + 12) & 5 != 0 {
            let skip =
                self.game.get_u8(at::LINK_IS_RUNNING) != 0 && self.game.player().facing() & 4 == 0;
            if !skip || self.runtime.enhanced_features0() & 4096 != 0 {
                self.flag_moving_into_slopes_x();
                if self.game.get_u8(at::LINK_MOVING_AGAINST_DIAG_TILE) & 0xf != 0 {
                    return;
                }
            }
        }
        self.game.set_u8(at::LINK_MOVING_AGAINST_DIAG_TILE, 0);
        self.handle_spikes_and_push_x()
    }

    fn handle_spikes_and_push_y(&mut self) {
        self.game.set_u8(at::LINK_THIS_CONTROLS_SPRITE_CEL, 0);
        if self.handle_spike_rebound(false) {
            return;
        }
        self.handle_moving_push_blocks(false);
        self.handle_pushing_bonking_snaps_y()
    }

    fn handle_spikes_and_push_x(&mut self) {
        if self.handle_spike_rebound(true) {
            return;
        }
        self.handle_moving_push_blocks(true);
        if self.game.get_u8(at::LINK_NUM_ORTHOGONAL_DIRECTIONS) == 0 {
            self.game.set_u8(at::LINK_SPEED_MODIFIER, 0);
            if self.game.get_u8(at::LINK_SPEED_SETTING) == 2 {
                self.game.set_u8(at::LINK_SPEED_SETTING, 0)
            }
        }
        self.handle_pushing_bonking_snaps_x()
    }

    fn handle_moving_push_blocks(&mut self, horizontal: bool) {
        if self.game.get_u8(at::PLAYER_IS_INDOORS) == 0
            || !matches!(self.game.get_u8(at::DUNG_HDR_COLLISION), 0 | 4)
                && self.game.get_u8(at::LINK_IS_ON_LOWER_LEVEL) != 0
        {
            return;
        }
        let bits = self.game.get_u16(at::TILEDETECT_VAR2);
        if bits != 0 && self.game.get_u8(at::LINK_NUM_ORTHOGONAL_DIRECTIONS) == 0 {
            self.game.set_u8(at::JUMP_LEDGE_BITS, bits as u8);
            let timer = self
                .game
                .get_u8(at::GRAVESTONE_PUSH_TIMEOUT)
                .wrapping_sub(1);
            self.game.set_u8(at::GRAVESTONE_PUSH_TIMEOUT, timer);
            if (timer as i8) >= 0 {
                return;
            }
            {
                let mut scan = bits;
                for object in (0..16).rev() {
                    if scan & 0x8000 != 0 {
                        let slot = self.find_free_moving_block_slot(object);
                        if slot != 0xff {
                            self.game.set_u16(at::WORK + 14, u16::from(slot));
                            if !self.initialize_push_block(slot, object * 2) {
                                self.sprite_dungeon_draw_single_push_block(slot * 2);
                                self.game.set_u16(at::WORK + 14, 4);
                                let direction = u16::from(
                                    self.game.get_u8(at::LINK_LAST_DIRECTION_MOVED_TOWARDS),
                                ) * 2;
                                self.game.set_u16(
                                    at::PUSHEDBLOCK_FACING + usize::from(slot) * 2,
                                    direction,
                                );
                                self.game.set_u8(at::PUSH_BLOCK_DIRECTION, direction as u8);
                                let coord_addr = if horizontal {
                                    at::PUSHEDBLOCKS_X_LO
                                } else {
                                    at::PUSHEDBLOCKS_Y_LO
                                };
                                let coord = self.game.get_u16(coord_addr + usize::from(slot) * 2);
                                let subtract = if horizontal {
                                    self.game.get_u8(at::LINK_LAST_DIRECTION_MOVED_TOWARDS) != 2
                                } else {
                                    self.game.get_u8(at::LINK_LAST_DIRECTION_MOVED_TOWARDS) == 1
                                };
                                self.game.set_u16(
                                    at::PUSHEDBLOCKS_TARGET + usize::from(slot) * 2,
                                    coord.wrapping_sub(subtract as u16) & 0xf,
                                )
                            }
                        }
                    }
                    scan <<= 1;
                }
            }
        }
        self.game.set_u8(at::GRAVESTONE_PUSH_TIMEOUT, 21)
    }

    fn find_free_moving_block_slot(&mut self, object: u8) -> u8 {
        if self.game.get_u8(at::INDEX_OF_CHANGABLE_DUNGEON_OBJS + 0x1) == 0 {
            self.game.set_u8(
                at::INDEX_OF_CHANGABLE_DUNGEON_OBJS + 0x1,
                object.wrapping_add(1),
            );
            1
        } else if self.game.get_u8(at::INDEX_OF_CHANGABLE_DUNGEON_OBJS) == 0 {
            self.game
                .set_u8(at::INDEX_OF_CHANGABLE_DUNGEON_OBJS, object.wrapping_add(1));
            0
        } else {
            0xff
        }
    }

    fn initialize_push_block(&mut self, slot: u8, object_index: u8) -> bool {
        let object = usize::from(object_index >> 1);
        let pos = self.game.get_u16(at::DUNG_OBJECT_TILEMAP_POS + object * 2);
        let x = ((pos & 0x007e) << 2)
            .wrapping_add(self.game.get_u16(at::DUNG_LOADE_BGOFFS_H_COPY) & 0xff00);
        let y = ((pos & 0x1f80) >> 4)
            .wrapping_add(self.game.get_u16(at::DUNG_LOADE_BGOFFS_V_COPY) & 0xff00);
        let offset = usize::from(slot) * 2;
        self.game
            .set_u16(at::PUSHEDBLOCKS_X_LO + offset, u16::from(x as u8));
        self.game
            .set_u16(at::PUSHEDBLOCKS_X_HI + offset, u16::from((x >> 8) as u8));
        self.game
            .set_u16(at::PUSHEDBLOCKS_Y_LO + offset, u16::from(y as u8));
        self.game
            .set_u16(at::PUSHEDBLOCKS_Y_HI + offset, u16::from((y >> 8) as u8));
        self.game.set_u16(at::PUSHEDBLOCKS_TARGET + offset, 0);
        self.game.set_u16(at::PUSHEDBLOCKS_SUBPIXEL + offset, 0);
        if self.game.get_u8(at::DUNG_HDR_TAG) != 38
            && self
                .game
                .get_u16(at::DUNG_REPLACEMENT_TILE_STATE + object * 2)
                == 0
            && !self.push_block_attempt_to_push_the_block(0, x, y)
        {
            self.runtime.ancilla_sfx2_near(self.game, 0x22);
            self.game
                .set_u16(at::DUNG_REPLACEMENT_TILE_STATE + object * 2, 1);
            return false;
        }
        self.game
            .set_u8(at::INDEX_OF_CHANGABLE_DUNGEON_OBJS + usize::from(slot), 0);
        true
    }

    pub fn push_block_attempt_to_push_the_block(&self, what: u8, x: u16, y: u16) -> bool {
        const Y0: [i8; 4] = [-4, 20, 4, 4];
        const Y1: [i8; 4] = [-4, 20, 12, 12];
        const X0: [i8; 4] = [4, 4, -4, 20];
        const X1: [i8; 4] = [12, 12, -4, 20];
        let index = usize::from(
            what.wrapping_mul(4)
                .wrapping_add(self.game.get_u8(at::LINK_LAST_DIRECTION_MOVED_TOWARDS)),
        );
        let mask = self.game.get_u16(at::TILEMAP_LOCATION_CALC_MASK);
        for (dx, dy) in [(X0[index], Y0[index]), (X1[index], Y1[index])] {
            let new_x = (add_i8(x, dx) & mask) >> 3;
            let new_y = add_i8(y, dy) & mask;
            let tile = self.push_block_get_target_tile_flag(new_x, new_y);
            if PUSH_BLOCK_TILE_SOLID[usize::from(tile)] != 0 && tile != 9 {
                return true;
            }
        }
        false
    }

    fn push_block_get_target_tile_flag(&self, x: u16, y: u16) -> u8 {
        let index = usize::from((y & !7).wrapping_mul(8).wrapping_add(x & 0x3f))
            + if self.game.get_u8(at::LINK_IS_ON_LOWER_LEVEL) != 0 {
                0x1000
            } else {
                0
            };
        self.game.get_u8(at::DUNG_BG2_ATTR_TABLE + index)
    }

    fn handle_spike_rebound(&mut self, horizontal: bool) -> bool {
        if self.game.get_u8(at::BITFIELD_SPIKE_CACTUS_TILES) & 7 == 0 {
            return false;
        }
        if self.game.get_u8(at::LINK_INCAPACITATED_TIMER)
            | self.game.get_u8(at::COUNTDOWN_FOR_BLINK)
            | self.game.get_u8(at::LINK_CAPE_MODE)
            == 0
        {
            let direction = self.game.get_u8(at::LINK_LAST_DIRECTION_MOVED_TOWARDS);
            let coord = self.game.get_u16(if horizontal {
                at::LINK_X_COORD
            } else {
                at::LINK_Y_COORD
            });
            let on_edge = if horizontal {
                if direction == 2 {
                    coord & 4 == 0
                } else {
                    coord & 4 != 0
                }
            } else if direction == 0 {
                coord & 4 == 0
            } else {
                coord & 4 != 0
            };
            if on_edge {
                self.game.set_u8(at::LINK_GIVE_DAMAGE, 8);
                self.link_cancel_dash();
                if !horizontal || self.game.get_u8(at::PLAYER_IS_INDOORS) != 0 {
                    self.link_force_unequip_cape_quietly();
                }
                self.link_apply_tile_rebound();
                return true;
            }
        } else {
            self.game.set_u16(
                at::WORK + 14,
                (self.game.get_u16(at::WORK + 14) & !0xff)
                    | u16::from(self.game.get_u8(at::BITFIELD_SPIKE_CACTUS_TILES) & 7),
            )
        }
        false
    }

    fn handle_pushing_bonking_snaps_y(&mut self) {
        let r14 = self.game.get_u16(at::WORK + 14);
        if r14 & 7 != 0 {
            let mut reached_nudge = false;
            if self.game.player().action_state() == PlayerState::Swimming as u8 {
                if self.game.get_u8(at::DUNG_FLOOR_Y_VEL) == 0 {
                    self.reset_all_acceleration()
                }
                if self.game.get_u8(at::LINK_NUM_ORTHOGONAL_DIRECTIONS) != 0 {
                    self.link_add_in_velocity_y_falling();
                    reached_nudge = true;
                }
            }
            if !reached_nudge {
                if r14 & 2 != 0 || r14 & 5 == 5 {
                    let bak = r14;
                    self.link_bonk_and_smash();
                    self.repel_dash();
                    self.game.set_u16(at::WORK + 14, bak)
                }
                self.game.set_u8(at::FALLHOLE_VAR1, 1);
                if r14 & 2 == 2 {
                    self.link_add_in_velocity_y_falling()
                } else {
                    if self.game.get_u8(at::LINK_NUM_ORTHOGONAL_DIRECTIONS) == 1 {
                        self.reset_push_timer_and_drag();
                        return;
                    }
                    self.link_add_in_velocity_y_falling();
                    if self.game.get_u8(at::LINK_NUM_ORTHOGONAL_DIRECTIONS) == 2 {
                        self.reset_push_timer_and_drag();
                        return;
                    }
                }
            }
            {
                if r14 & 5 == 5 {
                    self.link_bonk_and_smash();
                    self.repel_dash()
                } else {
                    let vel = self.game.player().velocity_y();
                    let tt = if r14 & 4 != 0 {
                        if (vel as i8) < 0 {
                            vel
                        } else {
                            0u8.wrapping_sub(vel)
                        }
                    } else if (vel as i8) < 0 {
                        0u8.wrapping_sub(vel)
                    } else {
                        vel
                    };
                    let nudge = if (tt as i8) < 0 { -1 } else { 1 };
                    if r14 & 2 == 0 {
                        if self.game.player().x() & 7 != 0 {
                            self.game
                                .set_player_x(add_i8(self.game.player().x(), nudge));
                            self.handle_nudging(nudge);
                            return;
                        }
                        self.link_bonk_and_smash();
                        self.repel_dash()
                    }
                }
                if self.update_drag_state() {
                    return;
                }
            }
        } else {
            if self.game.get_u8(at::LINK_IS_ON_LOWER_LEVEL) != 0 {
                return;
            }
            self.game.set_u8(
                at::BITMASK_OF_DRAGSTATE,
                self.game.get_u8(at::BITMASK_OF_DRAGSTATE) & !9,
            )
        }
        self.reset_push_timer_and_drag()
    }

    fn handle_pushing_bonking_snaps_x(&mut self) {
        let r14 = self.game.get_u16(at::WORK + 14);
        if r14 & 7 != 0 {
            if self.game.player().action_state() == PlayerState::Swimming as u8
                && self.game.get_u8(at::DUNG_FLOOR_X_VEL) == 0
            {
                self.reset_all_acceleration()
            }
            if r14 & 2 != 0 {
                let bak = r14;
                self.link_bonk_and_smash();
                self.repel_dash();
                self.game.set_u16(at::WORK + 14, bak)
            }
            self.game.set_u8(at::FALLHOLE_VAR1, 1);
            if r14 & 7 == 7 {
                self.snap_on_x()
            } else {
                if self.game.get_u8(at::LINK_NUM_ORTHOGONAL_DIRECTIONS) == 2 {
                    self.reset_push_timer_and_drag();
                    return;
                }
                self.snap_on_x();
                if self.game.get_u8(at::LINK_NUM_ORTHOGONAL_DIRECTIONS) == 1 {
                    self.reset_push_timer_and_drag();
                    return;
                }
            }
            {
                if r14 & 5 == 5 {
                    self.link_bonk_and_smash();
                    self.repel_dash()
                } else {
                    let vel = self.game.player().velocity_x();
                    let tt = if r14 & 4 != 0 {
                        if (vel as i8) < 0 {
                            vel
                        } else {
                            0u8.wrapping_sub(vel)
                        }
                    } else if (vel as i8) < 0 {
                        0u8.wrapping_sub(vel)
                    } else {
                        vel
                    };
                    let nudge = if (tt as i8) < 0 { -1 } else { 1 };
                    if r14 & 2 == 0 {
                        if self.game.player().y() & 7 != 0 {
                            self.game
                                .set_player_y(add_i8(self.game.player().y(), nudge));
                            self.handle_nudging(nudge);
                            return;
                        }
                        self.link_bonk_and_smash();
                        self.repel_dash()
                    }
                }
                if self.update_drag_state() {
                    return;
                }
            }
        } else {
            if self.game.get_u8(at::LINK_IS_ON_LOWER_LEVEL) != 0 {
                return;
            }
            self.game.set_u8(
                at::BITMASK_OF_DRAGSTATE,
                self.game.get_u8(at::BITMASK_OF_DRAGSTATE) & !9,
            )
        }
        self.reset_push_timer_and_drag()
    }

    fn reset_push_timer_and_drag(&mut self) {
        self.game.set_u8(at::LINK_TIMER_PUSH_GET_TIRED, 32);
        self.game.set_u8(
            at::BITMASK_OF_DRAGSTATE,
            self.game.get_u8(at::BITMASK_OF_DRAGSTATE) & !2,
        )
    }

    fn update_drag_state(&mut self) -> bool {
        if self
            .game
            .get_u8(at::LINK_LAST_DIRECTION_MOVED_TOWARDS)
            .wrapping_mul(2)
            == self.game.player().facing()
        {
            self.game.set_u8(
                at::BITMASK_OF_DRAGSTATE,
                self.game.get_u8(at::BITMASK_OF_DRAGSTATE)
                    | ((self.game.get_u8(at::TILE_COLL_FLAG) & 1) << 1),
            );
            if self.game.get_u8(at::BUTTON_B_FRAMES) == 0 {
                let timer = self
                    .game
                    .get_u8(at::LINK_TIMER_PUSH_GET_TIRED)
                    .wrapping_sub(1);
                self.game.set_u8(at::LINK_TIMER_PUSH_GET_TIRED, timer);
                if (timer as i8) >= 0 {
                    return true;
                }
            }
            let bits = if self.game.get_u16(at::TILEDETECT_MISC_TILES) & 0x20 != 0 {
                self.game.get_u8(at::TILE_COLL_FLAG) << 3
            } else {
                self.game.get_u8(at::TILE_COLL_FLAG)
            };
            self.game.set_u8(
                at::BITMASK_OF_DRAGSTATE,
                self.game.get_u8(at::BITMASK_OF_DRAGSTATE) | bits,
            )
        }
        false
    }

    fn reset_all_acceleration(&mut self) {
        self.game.reset_swim_acceleration();
    }

    fn link_bonk_and_smash(&mut self) {
        if self.game.get_u8(at::LINK_IS_RUNNING) != 0
            && self.game.get_u8(at::LINK_DASH_CTR) != 64
            && self.game.get_u8(at::BITMASK_FOR_DASHABLE_TILES) & 0x70 != 0
        {
            const LIFT_TILE: [u8; 9] = [0x54, 0x52, 0x50, 0xff, 0x51, 0x53, 0x55, 0x56, 0x57];
            for second in [false, true] {
                if let Some((tile, x, y)) =
                    self.runtime.overworld_smash_rock_pile(self.game, second)
                    && let Some(kind) = LIFT_TILE.iter().position(|&value| value == tile)
                {
                    if matches!(kind, 2 | 4) {
                        self.runtime.ancilla_sfx3_near(self.game, 0x32)
                    }
                    self.runtime
                        .sprite_spawn_immediately_smashed_terrain(self.game, kind as u8, x, y)
                }
            }
        }
    }

    fn handle_nudging(&mut self, amount: i8) {
        const Y0: [u16; 8] = [8, 8, 23, 23, 8, 23, 8, 23];
        const X0: [u16; 8] = [0, 15, 0, 15, 0, 0, 15, 15];
        const Y1: [u16; 8] = [23, 23, 8, 8, 8, 23, 8, 23];
        const X1: [u16; 8] = [0, 15, 0, 15, 15, 15, 0, 0];
        let direction = self.game.get_u8(at::LINK_LAST_DIRECTION_MOVED_TOWARDS);
        let p = if direction & 2 == 0 {
            if direction & 1 != 0 { 4 } else { 0 }
        } else if direction & 1 != 0 {
            12
        } else {
            8
        };
        let offset = if self.game.get_u16(at::WORK + 14) & 4 != 0 {
            0
        } else {
            2
        };
        let index = ((offset + p) >> 1) as usize;
        self.game.set_u8(at::TILEDETECT_PIT_TILE, 0);
        self.runtime.tile_detect_reset_state(self.game);
        let mask = self.game.get_u16(at::TILEMAP_LOCATION_CALC_MASK);
        let y0 = self.game.player().y().wrapping_add(Y0[index]) & mask;
        let x0 = (self.game.player().x().wrapping_add(X0[index]) & mask) >> 3;
        let y1 = self.game.player().y().wrapping_add(Y1[index]) & mask;
        let x1 = (self.game.player().x().wrapping_add(X1[index]) & mask) >> 3;
        self.runtime.tile_detection_execute(self.game, x0, y0, 1);
        self.runtime.tile_detection_execute(self.game, x1, y1, 2);
        if (self.game.get_u16(at::WORK + 14)
            | u16::from(self.game.get_u8(at::DETECTION_OF_LEDGE_TILES_HORIZ_UPHORIZ)))
            & 3
            != 0
            || (self.game.get_u8(at::TILEDETECT_VERTICAL_LEDGE)
                | self.game.get_u8(at::DETECTION_OF_UNKNOWN_TILE_TYPES))
                & 0x33
                != 0
        {
            if direction & 2 != 0 {
                self.game
                    .set_player_y(add_i8(self.game.player().y(), -amount))
            } else {
                self.game
                    .set_player_x(add_i8(self.game.player().x(), -amount))
            }
        }
    }

    fn run_ledge_hop_timer(&mut self) -> bool {
        let mut result = false;
        if self.game.get_u8(at::LINK_AUXILIARY_STATE) != 1 {
            if self.game.get_u8(at::LINK_IS_RUNNING) == 0 {
                let timer = self.game.get_u8(at::LINK_TIMER_JUMP_LEDGE).wrapping_sub(1);
                self.game.set_u8(at::LINK_TIMER_JUMP_LEDGE, timer);
                if (timer as i8) < 0 {
                    self.game.set_u8(at::LINK_TIMER_JUMP_LEDGE, 19);
                    return true;
                }
            } else {
                result = true
            }
        }
        self.game
            .set_player_y(self.game.get_u16(at::LINK_Y_COORD_PREV));
        self.game
            .set_player_x(self.game.get_u16(at::LINK_X_COORD_PREV));
        self.game.set_player_subpixel_y(0);
        self.game.set_player_subpixel_x(0);
        result
    }

    fn link_add_in_velocity_y_falling(&mut self) {
        // Integer promotion in the C expression preserves a negative offset.
        // Treating it as `u8` turns -6 into 250 and crosses a coordinate page.
        let delta = i16::from(self.game.get_u8(at::TILEDETECT_WHICH_Y_POS) & 7)
            - if (self.game.player().velocity_y() as i8) < 0 {
                8
            } else {
                0
            };
        self.game
            .set_player_y(self.game.player().y().wrapping_add_signed(-delta))
    }

    fn calculate_snap_scratch_y(&mut self) {
        let mut vel = self.game.player().velocity_y();
        if self.game.get_u16(at::WORK + 14) & 4 != 0 {
            if (vel as i8) >= 0 {
                vel = 0u8.wrapping_sub(vel)
            }
        } else if (vel as i8) < 0 {
            vel = 0u8.wrapping_sub(vel)
        }
        self.game.set_player_x(add_i8(
            self.game.player().x(),
            if (vel as i8) >= 0 { 1 } else { -1 },
        ))
    }

    fn link_add_in_velocity_y(&mut self) {
        self.game.set_player_y(
            self.game
                .player()
                .y()
                .wrapping_sub(self.game.player().velocity_y() as i8 as i16 as u16),
        )
    }

    fn change_axis_of_perpendicular_door_movement_y(&mut self) {
        self.game.set_u8(
            at::LINK_CANT_CHANGE_DIRECTION,
            self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) | 2,
        );
        let r14 = self.game.get_u16(at::WORK + 14);
        if (r14 | r14 >> 4) & 7 == 0 {
            self.game.set_u8(at::IS_STANDING_IN_DOORWAY, 0);
            return;
        }
        let high_half = self.game.player().x_low() >= 0x80;
        let delta = if high_half { -1 } else { 1 };
        if self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) & 1 == 0 {
            self.game.set_player_facing(if high_half { 4 } else { 6 })
        }
        self.game
            .set_player_x(add_i8(self.game.player().x(), delta))
    }

    fn snap_on_x(&mut self) {
        let x = self.game.player().x();
        let delta = (x & 7).wrapping_sub(if (self.game.player().velocity_x() as i8) < 0 {
            8
        } else {
            0
        });
        self.game.set_player_x(x.wrapping_sub(delta))
    }

    fn calculate_snap_scratch_x(&mut self) {
        let mut vel = self.game.player().velocity_x() as i8;
        if self.game.get_u16(at::WORK + 14) & 4 != 0 {
            if vel >= 0 {
                vel = vel.wrapping_neg()
            }
        } else if vel < 0 {
            vel = vel.wrapping_neg()
        }
        self.game
            .set_player_y(add_i8(self.game.player().y(), if vel < 0 { -1 } else { 1 }))
    }

    fn change_axis_of_perpendicular_door_movement_x(&mut self) -> i8 {
        self.game.set_u8(
            at::LINK_CANT_CHANGE_DIRECTION,
            self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) | 2,
        );
        let r14 = self.game.get_u16(at::WORK + 14);
        let low = ((r14 | r14 >> 4) & 0xf) as u8;
        if low & 7 == 0 {
            self.game.set_u8(at::IS_STANDING_IN_DOORWAY, 0);
            return low as i8;
        }
        let high_half = self.game.player().y_low() >= 0x80;
        let mut vel = self.game.player().velocity_x() as i8;
        if high_half {
            if vel >= 0 {
                vel = vel.wrapping_neg()
            }
        } else if vel < 0 {
            vel = vel.wrapping_neg()
        }
        if self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) & 1 == 0 {
            self.game.set_player_facing(if high_half { 0 } else { 2 })
        }
        self.game.set_player_y(add_i8(self.game.player().y(), vel));
        vel
    }

    fn link_hop_in_or_out_of_water_y(&mut self) {
        const VELOCITY: [i8; 3] = [24, 16, 16];
        const VELOCITY_Z: [u8; 3] = [36, 24, 24];
        let index = if self.game.get_u8(at::PLAYER_IS_INDOORS) == 0 {
            2
        } else if self.game.get_u8(at::ABOUT_TO_JUMP_OFF_LEDGE) != 0 {
            0
        } else {
            self.game.get_u8(at::BLEND_LAYERS) as usize
        };
        let mut velocity = VELOCITY[index];
        if self.game.get_u8(at::LINK_LAST_DIRECTION_MOVED_TOWARDS) == 0 {
            velocity = -velocity
        }
        self.game.set_player_actual_velocity_y(velocity as u8);
        self.game.set_player_actual_velocity_x(0);
        self.game.set_player_actual_velocity_z(VELOCITY_Z[index]);
        self.game
            .set_u8(at::LINK_ACTUAL_VEL_Z_COPY, VELOCITY_Z[index]);
        self.game.set_player_z(0);
        self.game.set_u8(at::LINK_INCAPACITATED_TIMER, 16);
        if self.game.get_u8(at::LINK_AUXILIARY_STATE) != 2 {
            self.game.set_u8(at::LINK_AUXILIARY_STATE, 1);
            self.game.set_u8(at::LINK_ELECTROCUTE_ON_TOUCH, 0)
        }
        self.game
            .set_player_action_state(PlayerState::RecoilOther as u8)
    }

    fn link_hop_in_or_out_of_water_x(&mut self) {
        const VELOCITY: [i8; 3] = [28, 24, 16];
        const VELOCITY_Z: [u8; 3] = [32, 24, 24];
        let index = if self.game.get_u8(at::PLAYER_IS_INDOORS) == 0 {
            2
        } else if self.game.get_u8(at::ABOUT_TO_JUMP_OFF_LEDGE) != 0 {
            0
        } else {
            self.game.get_u8(at::BLEND_LAYERS) as usize
        };
        let mut velocity = VELOCITY[index];
        if self.game.get_u8(at::LINK_LAST_DIRECTION_MOVED_TOWARDS) & 1 == 0 {
            velocity = -velocity
        }
        self.game.set_player_actual_velocity_x(velocity as u8);
        self.game.set_player_actual_velocity_y(0);
        self.game.set_player_actual_velocity_z(VELOCITY_Z[index]);
        self.game
            .set_u8(at::LINK_ACTUAL_VEL_Z_COPY, VELOCITY_Z[index]);
        self.game.set_u8(at::LINK_INCAPACITATED_TIMER, 16);
        if self.game.get_u8(at::LINK_AUXILIARY_STATE) != 2 {
            self.game.set_u8(at::LINK_AUXILIARY_STATE, 1);
            self.game.set_u8(at::LINK_ELECTROCUTE_ON_TOUCH, 0)
        }
        self.game
            .set_player_action_state(PlayerState::RecoilOther as u8)
    }

    fn repel_dash(&mut self) {
        if self.game.get_u8(at::LINK_IS_RUNNING) != 0 && self.game.get_u8(at::LINK_DASH_CTR) != 64 {
            self.link_reset_swimming_state();
            self.runtime.ancilla_add_dash_tremor(self.game);
            self.runtime.prepare_apply_rumble_to_sprites(self.game);
            if !matches!(self.game.get_u8(at::SOUND_EFFECT_2) & 0x3f, 27 | 50) {
                self.runtime.ancilla_sfx3_near(self.game, 3)
            }
            self.link_apply_tile_rebound()
        }
    }

    fn link_apply_tile_rebound(&mut self) {
        const Y: [i8; 4] = [24, -24, 0, 0];
        const X: [i8; 4] = [0, 0, 24, -24];
        const SW11_Y: [u16; 4] = [1, 0, 0, 0];
        const SW11_X: [u16; 4] = [0, 0, 1, 0];
        const SW7_Y: [u16; 8] = [384, 384, 0, 0, 256, 256, 0, 0];
        const SW7_X: [u16; 8] = [0, 0, 384, 384, 0, 0, 256, 256];
        const DIRECTION: [u8; 4] = [8, 4, 2, 1];
        let direction = self.game.get_u8(at::LINK_LAST_DIRECTION_MOVED_TOWARDS) as usize;
        self.game.set_player_actual_velocity_y(Y[direction] as u8);
        self.game.set_player_actual_velocity_x(X[direction] as u8);
        self.game.set_u8(at::LINK_INCAPACITATED_TIMER, 24);
        self.game.set_player_actual_velocity_z(36);
        self.game.set_u8(at::LINK_ACTUAL_VEL_Z_COPY, 36);
        let moving = self.game.get_u8(at::LINK_FLAG_MOVING);
        if moving != 0 {
            self.game
                .set_u8(at::LINK_SOME_DIRECTION_BITS, DIRECTION[direction]);
            self.game.set_u8(at::LINK_DIRECTION, DIRECTION[direction]);
            self.game
                .set_swim_direction_selector(SwimAxis::Vertical, SW11_Y[direction]);
            self.game
                .set_swim_direction_selector(SwimAxis::Horizontal, SW11_X[direction]);
            let index = (moving as usize - 1) * 4 + direction;
            self.game.set_swim_speed(SwimAxis::Vertical, SW7_Y[index]);
            self.game.set_swim_speed(SwimAxis::Horizontal, SW7_X[index])
        }
        self.game.set_u8(at::LINK_AUXILIARY_STATE, 1);
        self.game.set_u8(at::LINK_WANT_MAKE_NOISE_WHEN_DASHED, 1);
        self.game.set_u8(at::SCRATCH_C, 0);
        self.game.set_u8(at::LINK_ELECTROCUTE_ON_TOUCH, 0);
        self.game.set_u8(at::LINK_SPEED_SETTING, 0);
        self.game.set_u8(at::LINK_CANT_CHANGE_DIRECTION, 0);
        self.game.set_u8(at::LINK_MOVING_AGAINST_DIAG_TILE, 0);
        if direction & 2 != 0 {
            self.game.set_player_velocity_y(0)
        } else {
            self.game.set_player_velocity_x(0)
        }
    }

    fn link_reset_sword_and_item_usage(&mut self) {
        self.game.set_u8(at::LINK_SPEED_SETTING, 0);
        self.game.set_u8(
            at::BITMASK_OF_DRAGSTATE,
            self.game.get_u8(at::BITMASK_OF_DRAGSTATE) & !9,
        );
        self.game.set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, 0);
        self.game.set_u8(at::BUTTON_B_FRAMES, 0);
        self.game.set_u8(
            at::BUTTON_MASK_B_Y,
            self.game.get_u8(at::BUTTON_MASK_B_Y) & !0x81,
        );
        self.game.set_u8(
            at::LINK_CANT_CHANGE_DIRECTION,
            self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) & !1,
        )
    }

    fn link_force_unequip_cape_quietly(&mut self) {
        self.game.set_u8(at::LINK_BUNNY_TRANSFORM_TIMER, 32);
        self.game.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 0);
        self.game.set_u8(at::LINK_CAPE_MODE, 0);
        self.game.set_u8(at::LINK_ELECTROCUTE_ON_TOUCH, 0)
    }

    fn outdoor_water_recoil_y(&mut self) {
        self.runtime.ancilla_sfx2_near(self.game, 0x20);
        self.restore_safe_coordinates();
        self.game.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 1);
        self.link_hop_in_or_out_of_water_y()
    }

    fn link_hop_find_tile_to_land_on_south(&mut self) {
        const Y: [i8; 2] = [-8, 8];
        const Y2: [i8; 2] = [-16, 16];
        let original = self.game.player().y();
        self.game.set_u16(at::LINK_Y_COORD_ORIGINAL, original);
        self.game.set_player_velocity_y(
            original.wrapping_sub(u16::from(self.game.get_u8(at::LINK_Y_COORD_SAFE_RETURN_LO)))
                as u8,
        );
        loop {
            let direction = self.game.get_u8(at::LINK_LAST_DIRECTION_MOVED_TOWARDS) as usize;
            self.game
                .set_player_y(add_i8(self.game.player().y(), Y[direction]));
            self.runtime
                .tile_detect_movement_y(self.game, direction as u8);
            let tiles = self.game.get_u16(at::TILEDETECT_NORMAL_TILES)
                | u16::from(self.game.get_u8(at::TILEDETECT_PIT_TILE))
                | self.game.get_u16(at::TILEDETECT_DESTRUCTION_AFTERMATH)
                | self.game.get_u16(at::TILEDETECT_THICK_GRASS)
                | self.game.get_u16(at::TILEDETECT_DEEPWATER);
            if tiles & 7 == 7 {
                break;
            }
        }
        if self.game.get_u16(at::TILEDETECT_DEEPWATER) & 7 != 0 {
            self.game.set_u8(at::LINK_IS_IN_DEEP_WATER, 1);
            if self.game.get_u8(at::LINK_AUXILIARY_STATE) != 4 {
                self.game.set_u8(at::LINK_AUXILIARY_STATE, 2)
            }
            self.game.set_u8(
                at::LINK_SOME_DIRECTION_BITS,
                self.game.get_u8(at::LINK_DIRECTION_LAST),
            );
            self.link_reset_swimming_state();
            self.game.set_u8(at::LINK_GRABBING_WALL, 0);
            self.game.set_u8(at::LINK_SPEED_SETTING, 0)
        }
        if self.game.get_u8(at::TILEDETECT_PIT_TILE) & 7 != 0 {
            self.game.set_u8(at::FALL_FRAME_TIMER, 9);
            self.game.set_u8(at::LINK_THIS_CONTROLS_SPRITE_CEL, 0);
            self.game.set_u8(at::PLAYER_NEAR_PIT_STATE, 1)
        }
        let direction = self.game.get_u8(at::LINK_LAST_DIRECTION_MOVED_TOWARDS) as usize;
        self.game
            .set_player_y(add_i8(self.game.player().y(), Y2[direction]));
        let y = self.game.player().y();
        self.game.set_u8(at::LINK_Y_COORD_SAFE_RETURN_LO, y as u8);
        self.game
            .set_u8(at::LINK_Y_COORD_SAFE_RETURN_HI, (y >> 8) as u8);
        self.game.set_u8(at::LINK_INCAPACITATED_TIMER, 1);
        let z = if self.game.player().z_low() >= 0xf0 {
            0
        } else {
            self.game.player().z_low()
        };
        let z = y.wrapping_sub(original).wrapping_add(u16::from(z));
        self.game.set_player_z(z);
        self.game.set_u16(at::LINK_Z_COORD_MIRROR, z)
    }

    fn link_hopping_horizontally_find_tile_y(&mut self) {
        const Y: [i8; 2] = [-8, 8];
        const Y2: [i8; 2] = [-16, 16];
        const VEL_Z: [u8; 8] = [32, 32, 32, 40, 48, 56, 64, 72];
        const VEL_X: [u8; 8] = [16, 28, 28, 28, 28, 28, 28, 28];
        let original = self.game.player().y();
        self.game.set_u16(at::LINK_Y_COORD_ORIGINAL, original);
        self.game.set_player_velocity_y(
            original.wrapping_sub(u16::from(self.game.get_u8(at::LINK_Y_COORD_SAFE_RETURN_LO)))
                as u8,
        );
        let direction = self.game.get_u8(at::LINK_LAST_DIRECTION_MOVED_TOWARDS) as usize;
        self.game.set_player_y(add_i8(original, Y[direction]));
        self.runtime
            .tile_detect_movement_y(self.game, direction as u8);
        let tiles = self.game.get_u16(at::TILEDETECT_NORMAL_TILES)
            | self.game.get_u16(at::TILEDETECT_DESTRUCTION_AFTERMATH)
            | self.game.get_u16(at::TILEDETECT_THICK_GRASS)
            | self.game.get_u16(at::TILEDETECT_DEEPWATER);
        if tiles & 7 != 7 {
            self.game.set_player_y(original);
            self.game.set_u8(at::LINK_INCAPACITATED_TIMER, 1);
            let original_vel = self.game.player().actual_velocity_x() as i8;
            let index = (original_vel.unsigned_abs() >> 4) as usize;
            self.game.set_u8(at::LINK_ACTUAL_VEL_Z_MIRROR, VEL_Z[index]);
            self.game
                .set_u8(at::LINK_ACTUAL_VEL_Z_COPY_MIRROR, VEL_Z[index]);
            let vel = VEL_X[index];
            self.game.set_player_actual_velocity_x(if original_vel < 0 {
                0u8.wrapping_sub(vel)
            } else {
                vel
            })
        } else {
            self.game
                .set_player_y(add_i8(self.game.player().y(), Y2[direction]));
            let y = self.game.player().y();
            self.game.set_u8(at::LINK_Y_COORD_SAFE_RETURN_LO, y as u8);
            self.game
                .set_u8(at::LINK_Y_COORD_SAFE_RETURN_HI, (y >> 8) as u8);
            self.game.set_u8(at::LINK_INCAPACITATED_TIMER, 1);
            let z = if self.game.player().z_low() == 0xff {
                0
            } else {
                self.game.player().z_low()
            };
            let z = y.wrapping_sub(original).wrapping_add(u16::from(z));
            self.game.set_u16(at::LINK_Z_COORD_MIRROR, z);
            self.game.set_player_z(z)
        }
        if self.game.get_u16(at::TILEDETECT_DEEPWATER) & 7 != 0 {
            self.game.set_u8(at::LINK_AUXILIARY_STATE, 2);
            self.enter_deep_water()
        }
    }

    fn link_hopping_horizontally_find_tile_x(&mut self, offset: u8) -> u8 {
        const STEP: [i8; 2] = [-8, 8];
        const FALLBACK: [i8; 2] = [-32, 32];
        const EXTRA: [i8; 2] = [-16, 16];
        const VEL_X: [u8; 24] = [
            20, 20, 20, 24, 24, 24, 24, 28, 28, 36, 36, 36, 36, 36, 36, 38, 38, 38, 38, 38, 38, 38,
            40, 40,
        ];
        const VEL_Z: [u8; 24] = [
            20, 20, 20, 20, 20, 20, 20, 24, 24, 32, 32, 32, 36, 36, 36, 38, 38, 38, 38, 38, 38, 38,
            40, 40,
        ];
        let side = usize::from(offset >> 1);
        let original = self.game.player().x();
        self.game.set_u16(at::LINK_Y_COORD_ORIGINAL, original);
        let mut remaining = 7u8;
        loop {
            self.game
                .set_player_x(add_i8(self.game.player().x(), STEP[side]));
            let direction = self.game.get_u8(at::LINK_LAST_DIRECTION_MOVED_TOWARDS);
            self.runtime.tile_detect_movement_x(self.game, direction);
            let tiles = self.game.get_u16(at::TILEDETECT_NORMAL_TILES)
                | self.game.get_u16(at::TILEDETECT_DESTRUCTION_AFTERMATH)
                | self.game.get_u16(at::TILEDETECT_THICK_GRASS)
                | self.game.get_u16(at::TILEDETECT_DEEPWATER)
                | u16::from(self.game.get_u8(at::TILEDETECT_PIT_TILE));
            if tiles & 7 == 7 {
                if self.game.get_u16(at::TILEDETECT_DEEPWATER) & 7 == 7 {
                    self.game.set_u8(at::LINK_IS_IN_DEEP_WATER, 1);
                    self.game.set_u8(at::LINK_AUXILIARY_STATE, 2);
                    self.game.set_u8(
                        at::LINK_SOME_DIRECTION_BITS,
                        self.game.get_u8(at::LINK_DIRECTION_LAST),
                    );
                    self.game.set_u8(at::SWIMMING_COUNTDOWN, 0);
                    self.game.set_u8(at::LINK_SPEED_SETTING, 0);
                    self.game.set_u8(at::LINK_GRABBING_WALL, 0);
                    self.reset_all_acceleration()
                }
                break;
            }
            if remaining == 0 {
                self.game.set_player_x(add_i8(original, FALLBACK[side]));
                remaining = 0xff;
                break;
            }
            remaining = remaining.wrapping_sub(1);
        }
        self.game
            .set_player_x(add_i8(self.game.player().x(), EXTRA[side]));
        let distance = original.abs_diff(self.game.player().x()) >> 3;
        let mut velocity = VEL_X[distance as usize];
        if offset != 2 {
            velocity = 0u8.wrapping_sub(velocity)
        }
        self.game.set_player_actual_velocity_x(velocity);
        self.game
            .set_u8(at::LINK_ACTUAL_VEL_Z_MIRROR, VEL_Z[distance as usize]);
        self.game
            .set_u8(at::LINK_ACTUAL_VEL_Z_COPY_MIRROR, VEL_Z[distance as usize]);
        remaining
    }

    fn outdoor_water_recoil_x(&mut self) {
        self.restore_safe_coordinates();
        self.game.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 1);
        self.link_hop_in_or_out_of_water_x();
        self.runtime.ancilla_sfx2_near(self.game, 0x20);
    }

    fn restore_safe_coordinates(&mut self) {
        self.game.set_player_y(u16::from_le_bytes([
            self.game.get_u8(at::LINK_Y_COORD_SAFE_RETURN_LO),
            self.game.get_u8(at::LINK_Y_COORD_SAFE_RETURN_HI),
        ]));
        self.game.set_player_x(u16::from_le_bytes([
            self.game.get_u8(at::LINK_X_COORD_SAFE_RETURN_LO),
            self.game.get_u8(at::LINK_X_COORD_SAFE_RETURN_HI),
        ]))
    }

    fn link_find_valid_landing_tile_north(&mut self) {
        const DY: [u8; 32] = [
            16, 16, 20, 20, 24, 24, 28, 28, 32, 32, 36, 36, 40, 40, 44, 44, 48, 48, 48, 48, 48, 48,
            48, 48, 48, 48, 48, 48, 48, 48, 48, 48,
        ];
        const DZ: [u8; 32] = [
            24, 24, 24, 24, 28, 28, 28, 28, 32, 32, 32, 32, 36, 36, 36, 36, 40, 40, 40, 40, 44, 44,
            44, 44, 48, 48, 48, 48, 52, 52, 52, 52,
        ];
        const TIMER: [u8; 32] = [
            16, 16, 20, 20, 24, 24, 28, 28, 32, 32, 36, 36, 40, 40, 44, 44, 48, 48, 48, 48, 48, 48,
            48, 48, 48, 48, 48, 48, 48, 48, 48, 48,
        ];
        let original = self.game.player().y();
        self.game.set_u16(at::LINK_Y_COORD_ORIGINAL, original);
        loop {
            self.game
                .set_player_y(self.game.player().y().wrapping_sub(16));
            let direction = self.game.get_u8(at::LINK_LAST_DIRECTION_MOVED_TOWARDS);
            self.runtime.tile_detect_movement_y(self.game, direction);
            let tiles = self.game.get_u16(at::TILEDETECT_NORMAL_TILES)
                | self.game.get_u16(at::TILEDETECT_DESTRUCTION_AFTERMATH)
                | self.game.get_u16(at::TILEDETECT_THICK_GRASS)
                | self.game.get_u16(at::TILEDETECT_DEEPWATER);
            if tiles & 7 == 7 {
                break;
            }
        }
        if self.game.get_u16(at::TILEDETECT_DEEPWATER) & 7 != 0 {
            self.game.set_u8(at::LINK_AUXILIARY_STATE, 1);
            self.game.set_u8(at::LINK_ELECTROCUTE_ON_TOUCH, 0);
            self.game.set_u8(at::LINK_IS_IN_DEEP_WATER, 1);
            self.game.set_u8(
                at::LINK_SOME_DIRECTION_BITS,
                self.game.get_u8(at::LINK_DIRECTION_LAST),
            );
            self.link_reset_swimming_state();
            self.game.set_u8(at::LINK_GRABBING_WALL, 0);
            self.game.set_u8(at::LINK_SPEED_SETTING, 0)
        }
        self.game
            .set_player_y(self.game.player().y().wrapping_sub(16));
        let distance = original.wrapping_sub(self.game.player().y());
        self.game.set_u16(at::LINK_Y_COORD_ORIGINAL, distance);
        self.game.set_player_y(original);
        let index = (distance as u8 >> 3) as usize;
        let mut dy = DY[index] as i8;
        if self.game.get_u8(at::LINK_LAST_DIRECTION_MOVED_TOWARDS) == 0 {
            dy = -dy
        }
        self.game.set_player_actual_velocity_y(dy as u8);
        self.game.set_player_actual_velocity_x(0);
        self.game.set_player_actual_velocity_z(DZ[index]);
        self.game.set_u8(at::LINK_ACTUAL_VEL_Z_COPY, DZ[index]);
        self.game.set_player_z(0);
        self.game.set_u8(at::LINK_INCAPACITATED_TIMER, TIMER[index]);
        self.game.set_u8(at::LINK_AUXILIARY_STATE, 2);
        self.game.set_u8(at::LINK_ELECTROCUTE_ON_TOUCH, 0);
        self.game
            .set_player_action_state(PlayerState::RecoilOther as u8)
    }

    fn link_find_valid_landing_tile_diagonal_north(&mut self) {
        const DX: [u8; 32] = [
            8, 8, 8, 8, 16, 16, 16, 16, 24, 24, 24, 24, 16, 16, 16, 16, 8, 20, 20, 20, 24, 24, 24,
            24, 28, 28, 28, 28, 32, 32, 32, 32,
        ];
        const DY: [u8; 32] = [
            8, 8, 8, 8, 16, 16, 20, 20, 24, 24, 24, 24, 32, 32, 32, 32, 8, 20, 20, 20, 24, 24, 24,
            24, 28, 28, 28, 28, 32, 32, 32, 32,
        ];
        const DZ: [u8; 32] = [
            32, 32, 32, 32, 32, 32, 32, 32, 36, 36, 36, 36, 40, 40, 40, 40, 32, 40, 40, 40, 44, 44,
            44, 44, 48, 48, 48, 48, 52, 52, 52, 52,
        ];
        let saved_y_safe = self.game.get_u8(at::LINK_Y_COORD_SAFE_RETURN_LO);
        let saved_x = self.game.player().x();
        let direction = self.game.get_u8(at::LINK_LAST_DIRECTION_MOVED_TOWARDS);
        self.game
            .set_player_actual_velocity_x(if direction != 2 { 1 } else { 0xff });
        self.game.set_u8(at::LINK_LAST_DIRECTION_MOVED_TOWARDS, 0);
        self.link_hop_find_landing_spot_diagonally_down();
        self.game.set_player_x(saved_x);
        self.game
            .set_u8(at::LINK_Y_COORD_SAFE_RETURN_LO, saved_y_safe);
        let original_y = self.game.get_u16(at::LINK_Y_COORD_ORIGINAL);
        let distance = original_y.wrapping_sub(self.game.player().y());
        let index = (distance >> 3) as usize;
        self.game.set_player_y(original_y);
        self.game
            .set_player_actual_velocity_y(0u8.wrapping_sub(DY[index]));
        self.game.set_player_actual_velocity_x(if direction != 2 {
            DX[index]
        } else {
            0u8.wrapping_sub(DX[index])
        });
        self.game.set_player_actual_velocity_z(DZ[index]);
        self.game.set_u8(at::LINK_ACTUAL_VEL_Z_COPY, DZ[index]);
        self.game.set_player_z(0);
        self.game.set_u8(at::LINK_Z_COORD_MIRROR, 0);
        self.game.set_u8(at::LINK_AUXILIARY_STATE, 2);
        self.game.set_u8(at::LINK_ELECTROCUTE_ON_TOUCH, 0);
        self.game.set_player_action_state(13)
    }

    fn link_hop_find_landing_spot_diagonally_down(&mut self) {
        const DX: [i8; 2] = [-8, 8];
        const DY: [i8; 2] = [-9, 9];
        const BITS: [u8; 2] = [6, 3];
        const DY2: [i8; 2] = [-24, 24];
        let original = self.game.player().y();
        self.game.set_u16(at::LINK_Y_COORD_ORIGINAL, original);
        self.game.set_player_velocity_y(
            original.wrapping_sub(u16::from(self.game.get_u8(at::LINK_Y_COORD_SAFE_RETURN_LO)))
                as u8,
        );
        let bits = loop {
            let side = usize::from((self.game.player().actual_velocity_x() as i8) >= 0);
            self.game
                .set_player_x(add_i8(self.game.player().x(), DX[side]));
            let direction = self.game.get_u8(at::LINK_LAST_DIRECTION_MOVED_TOWARDS) as usize;
            self.game
                .set_player_y(add_i8(self.game.player().y(), DY[direction]));
            self.runtime
                .tile_detect_movement_y(self.game, direction as u8);
            let bits = BITS[side];
            let tiles = self.game.get_u16(at::TILEDETECT_NORMAL_TILES)
                | self.game.get_u16(at::TILEDETECT_DESTRUCTION_AFTERMATH)
                | self.game.get_u16(at::TILEDETECT_THICK_GRASS)
                | self.game.get_u16(at::TILEDETECT_DEEPWATER);
            if tiles as u8 & bits == bits {
                break bits;
            }
        };
        if self.game.get_u16(at::TILEDETECT_DEEPWATER) as u8 & bits != 0 {
            self.game.set_u8(at::LINK_IS_IN_DEEP_WATER, 1);
            self.game.set_u8(at::LINK_AUXILIARY_STATE, 2);
            self.game.set_u8(
                at::LINK_SOME_DIRECTION_BITS,
                self.game.get_u8(at::LINK_DIRECTION_LAST),
            );
            self.link_reset_swimming_state();
            self.game.set_u8(at::LINK_SPEED_SETTING, 0);
            self.game.set_u8(at::LINK_GRABBING_WALL, 0)
        }
        let direction = self.game.get_u8(at::LINK_LAST_DIRECTION_MOVED_TOWARDS) as usize;
        self.game
            .set_player_y(add_i8(self.game.player().y(), DY2[direction]));
        let y = self.game.player().y();
        self.game.set_u8(at::LINK_Y_COORD_SAFE_RETURN_LO, y as u8);
        self.game
            .set_u8(at::LINK_Y_COORD_SAFE_RETURN_HI, (y >> 8) as u8);
        self.game.set_u8(at::LINK_INCAPACITATED_TIMER, 1);
        let mirror = y
            .wrapping_sub(original)
            .wrapping_add(u16::from(self.game.player().z_low()));
        self.game.set_u16(at::LINK_Z_COORD_MIRROR, mirror);
        self.game.set_player_z(mirror)
    }

    pub fn link_handle_diagonal_kickback(&mut self) {
        let x_vel = self.game.player().velocity_x();
        let y_vel = self.game.player().velocity_y();
        let mut deadlocked = false;
        if x_vel != 0 && y_vel != 0 {
            let old_y = self.game.player().y();
            let old_x = self.game.player().x();
            self.game.set_u16(at::LINK_Y_COORD_COPY, old_y);
            self.game.set_u16(at::LINK_X_COORD_COPY, old_x);
            self.runtime
                .tile_detect_movement_x(self.game, if (x_vel as i8) < 0 { 2 } else { 3 });
            if self.game.get_u16(at::WORK + 12) & 5 != 0 {
                self.flag_moving_into_slopes_x();
                if self.game.get_u8(at::LINK_MOVING_AGAINST_DIAG_TILE) & 0xf != 0 {
                    let xd = self.game.player().x().wrapping_sub(old_x) as u8;
                    self.game.set_player_x(old_x);
                    self.game.set_player_velocity_x(xd);
                    self.runtime
                        .tile_detect_movement_y(self.game, if (y_vel as i8) < 0 { 0 } else { 1 });
                    if self.game.get_u16(at::WORK + 12) & 5 != 0 {
                        self.flag_moving_into_slopes_y();
                        if self.game.get_u8(at::LINK_MOVING_AGAINST_DIAG_TILE) & 0xf != 0 {
                            let moving = self.game.get_u8(at::LINK_MOVING_AGAINST_DIAG_TILE);
                            self.game.set_u8(at::MOVING_AGAINST_DIAG_DEADLOCKED, moving);
                            let yd = self.game.player().y().wrapping_sub(old_y) as u8;
                            self.game.set_player_velocity_y(yd);
                            const X0: [i8; 10] = [0, 1, 1, 1, 2, 2, 2, 3, 3, 3];
                            const X1: [i8; 10] = [0, -1, -1, -1, -2, -2, -2, -3, -3, -3];
                            const Y0: [i8; 10] = [0, 0, 0, 1, 1, 1, 2, 2, 2, 3];
                            const Y1: [i8; 16] =
                                [0, 1, 1, 2, 2, 2, 3, 3, 3, 3, -91, 48, -16, 4, -91, 49];
                            let dx = if (xd as i8) < 0 {
                                X1[(0u8.wrapping_sub(xd)) as usize]
                            } else {
                                X0[xd as usize]
                            };
                            let dy = if (yd as i8) < 0 {
                                Y1[(0u8.wrapping_sub(yd)) as usize]
                            } else {
                                Y0[yd as usize]
                            };
                            self.game.set_player_x(add_i8(self.game.player().x(), dx));
                            self.game.set_player_y(add_i8(self.game.player().y(), dy));
                            deadlocked = true;
                        }
                    }
                }
            }
        }
        if !deadlocked {
            self.game.set_u8(at::MOVING_AGAINST_DIAG_DEADLOCKED, 0)
        }
        self.game.set_u8(at::LINK_MOVING_AGAINST_DIAG_TILE, 0)
    }

    pub fn flag_moving_into_slopes_y(&mut self) {
        let state = self.game.get_u16(at::TILEDETECT_DIAG_STATE) as u8;
        let r12 = self.game.get_u16(at::WORK + 12);
        let x = self.game.player().x();
        let pos = self.game.get_u16(at::TILEDETECT_WHICH_Y_POS) as u8;
        let o = state
            .wrapping_mul(4)
            .wrapping_add(x.wrapping_sub(if r12 & 4 != 0 { 1 } else { 0 }) as u8 & 7)
            as usize;
        let mut y = (pos & 7) as i8;
        if self.game.get_u16(at::TILEDETECT_DIAGONAL_TILE) & 5 != 0 {
            let mut ym = (pos & 7) as i8;
            if self.runtime.enhanced_features0() & 4096 != 0 {
                if state & 2 != 0 {
                    ym = -ym
                } else {
                    ym = AVOID_JUDDER[o] - (8 - ym)
                }
            } else {
                if state & 2 == 0 {
                    ym = 8 - ym
                } else {
                    ym += 8
                }
                ym = AVOID_JUDDER[o] - ym
            }
            let vel = self.game.player().velocity_y();
            if vel == 0 {
                return;
            }
            if (vel as i8) < 0 {
                ym = -ym
            }
            y = ym
        } else {
            y = AVOID_JUDDER[o] - y
        }
        let vel = self.game.player().velocity_y();
        if (vel as i8) < 0 {
            if y <= 0 {
                return;
            }
            self.game.set_player_y(add_i8(self.game.player().y(), y));
            self.game.set_u8(at::LINK_MOVING_AGAINST_DIAG_TILE, 8)
        } else {
            if y >= 0 {
                return;
            }
            self.game.set_player_y(add_i8(self.game.player().y(), y));
            self.game.set_u8(at::LINK_MOVING_AGAINST_DIAG_TILE, 4)
        }
        self.game.set_u8(
            at::LINK_MOVING_AGAINST_DIAG_TILE,
            self.game.get_u8(at::LINK_MOVING_AGAINST_DIAG_TILE)
                | if r12 & 4 != 0 { 0x12 } else { 0x11 },
        )
    }

    pub fn flag_moving_into_slopes_x(&mut self) {
        let state = self.game.get_u16(at::TILEDETECT_DIAG_STATE) as u8;
        let r12 = self.game.get_u16(at::WORK + 12);
        let coord = self.game.player().x();
        let mut x = (coord.wrapping_sub((state == 6) as u16) & 7) as i8;
        let y_addr = if r12 & 4 != 0 {
            at::TILEDETECT_WHICH_Y_POS + 0x2
        } else {
            at::TILEDETECT_WHICH_Y_POS
        };
        let o = state
            .wrapping_mul(4)
            .wrapping_add(self.game.get_u16(y_addr) as u8 & 7) as usize;
        if self.game.get_u16(at::TILEDETECT_DIAGONAL_TILE) & 5 != 0 {
            let mut xm = (coord & 7) as i8;
            if state != 4 && state != 6 {
                xm = -xm
            } else {
                xm = AVOID_JUDDER[o] - (8 - xm)
            }
            let vel = self.game.player().velocity_x();
            if vel == 0 {
                return;
            }
            if (vel as i8) < 0 {
                xm = -xm
            }
            x = xm
        } else {
            x = AVOID_JUDDER[o] - x
        }
        let vel = self.game.player().velocity_x();
        if (vel as i8) < 0 {
            if x <= 0 {
                return;
            }
            self.game.set_player_x(add_i8(self.game.player().x(), x));
            self.game.set_u8(at::LINK_MOVING_AGAINST_DIAG_TILE, 2)
        } else {
            if x >= 0 {
                return;
            }
            self.game.set_player_x(add_i8(self.game.player().x(), x));
            self.game.set_u8(at::LINK_MOVING_AGAINST_DIAG_TILE, 1)
        }
        self.game.set_u8(
            at::LINK_MOVING_AGAINST_DIAG_TILE,
            self.game.get_u8(at::LINK_MOVING_AGAINST_DIAG_TILE)
                | if state & 2 != 0 { 0x28 } else { 0x24 },
        )
    }

    pub fn tile_detect_main_handler(&mut self, item: u8) {
        const X: [i8; 40] = [
            8, 8, 8, 8, 6, 8, -1, 22, 19, 19, 0, 19, 6, 8, -1, 22, 8, 8, 8, 8, 8, 8, 0, 15, 6, 8,
            -10, 29, 6, 8, -6, 22, 6, 8, -4, 22, -4, 22, -4, 22,
        ];
        const Y: [i8; 40] = [
            20, 20, 20, 20, 4, 28, 16, 16, 22, 22, 22, 22, 4, 24, 16, 16, 16, 16, 16, 16, 20, 20,
            23, 23, -4, 36, 16, 16, 4, 28, 16, 16, 4, 28, 16, 16, 4, 4, 28, 28,
        ];
        self.game.set_u8(at::TILEDETECT_PIT_TILE, 0);
        self.runtime.tile_detect_reset_state(self.game);
        let mut offset = if item == 8 {
            let a = self.game.get_u8(at::STATE_FOR_SPIN_ATTACK).wrapping_sub(2);
            if a >= 8 {
                return;
            }
            [10u8, 6, 14, 2, 12, 4, 8, 0][a as usize] + 0x40
        } else {
            item.wrapping_mul(8)
                .wrapping_add(self.game.player().facing())
        };
        offset >>= 1;
        let mask = self.game.get_u16(at::TILEMAP_LOCATION_CALC_MASK);
        let x = add_i8(self.game.player().x(), X[offset as usize]) & mask;
        let y = add_i8(self.game.player().y(), Y[offset as usize]) & mask;
        if matches!(item, 1 | 2 | 3 | 6 | 7 | 8) {
            self.tile_behavior_handle_item_and_execute(x >> 3, y);
            return;
        }
        self.runtime.tile_detection_execute(self.game, x >> 3, y, 1);
        if item == 5 {
            return;
        }
        self.tile_detect_main_handler_post_detection();
    }

    fn tile_detect_main_handler_post_detection(&mut self) {
        if self.game.get_u16(at::TILEDETECT_THICK_GRASS) & 0x10 != 0 {
            let tx = self.game.player().x() as u8 & 0xf;
            let ty = self.game.player().y().wrapping_add(8) as u8 & 0xf;
            if !(4..11).contains(&ty)
                && !(4..12).contains(&tx)
                && self.game.get_u8(at::COUNTDOWN_FOR_BLINK) == 0
                && self.game.get_u8(at::LINK_AUXILIARY_STATE) == 0
            {
                if self.game.get_u8(at::PLAYER_IS_INDOORS) != 0 {
                    self.runtime.dungeon_flag_room_data_quadrants(self.game);
                    self.runtime.ancilla_sfx2_near(self.game, 0x33);
                    self.game.set_u8(at::LINK_SPEED_SETTING, 0);
                    self.game.set_u8(at::SUBMODULE_INDEX, 21);
                    self.game.set_u8(
                        at::DUNGEON_ROOM_INDEX_PREV,
                        self.game.get_u8(at::DUNGEON_ROOM_INDEX),
                    );
                    self.game.set_u8(
                        at::DUNGEON_ROOM_INDEX,
                        self.game.get_u8(at::DUNG_HDR_TRAVEL_DESTINATIONS),
                    );
                    self.handle_layer_of_destination();
                } else if self.game.get_u8(at::LINK_TRIGGERED_BY_WHIRLPOOL_SPRITE) == 0 {
                    self.do_sword_interaction_with_tiles_mirror()
                }
            }
        } else {
            self.game.set_u8(at::LINK_TRIGGERED_BY_WHIRLPOOL_SPRITE, 0);
            if self.game.get_u16(at::TILEDETECT_THICK_GRASS) & 1 != 0 {
                self.game.set_u8(at::DRAW_WATER_RIPPLES_OR_GRASS, 2);
                if !self.link_permission_for_slosh_sounds()
                    && self.game.get_u8(at::LINK_AUXILIARY_STATE) == 0
                {
                    self.runtime.ancilla_sfx2_near(self.game, 26);
                }
                return;
            }
            if self.game.get_u16(at::TILEDETECT_SHALLOW_WATER) & 1 != 0 {
                self.game.set_u8(at::DRAW_WATER_RIPPLES_OR_GRASS, 1);
                if self.game.get_u8(at::PLAYER_IS_INDOORS) == 0
                    && self.game.get_u8(at::LINK_IS_IN_DEEP_WATER) != 0
                    && self.game.get_u8(at::LINK_IS_BUNNY_MIRROR) == 0
                {
                    if self.game.player().flippers() != 0 {
                        self.game.set_u8(at::LINK_IS_IN_DEEP_WATER, 0);
                        self.game.set_u8(
                            at::LINK_DIRECTION_LAST,
                            self.game.get_u8(at::LINK_SOME_DIRECTION_BITS),
                        );
                        self.game.set_player_action_state(0)
                    }
                } else if !self.link_permission_for_slosh_sounds() {
                    if self
                        .game
                        .quest()
                        .is_swamp(self.game.get_u8(at::OVERWORLD_SCREEN_INDEX))
                    {
                        self.runtime.ancilla_sfx2_near(self.game, 27);
                    } else if self.game.get_u8(at::LINK_AUXILIARY_STATE) == 0 {
                        self.runtime.ancilla_sfx2_near(self.game, 28);
                    }
                }
                return;
            }
            if self.game.get_u8(at::PLAYER_IS_INDOORS) == 0
                && self.game.get_u8(at::LINK_IS_IN_DEEP_WATER) == 0
                && self.game.get_u16(at::TILEDETECT_DEEPWATER) & 1 != 0
            {
                self.game.set_u8(at::DRAW_WATER_RIPPLES_OR_GRASS, 1);
                if !self.link_permission_for_slosh_sounds() {
                    if self
                        .game
                        .quest()
                        .is_swamp(self.game.get_u8(at::OVERWORLD_SCREEN_INDEX))
                    {
                        self.runtime.ancilla_sfx2_near(self.game, 27);
                    } else if self.game.get_u8(at::LINK_AUXILIARY_STATE) == 0 {
                        self.runtime.ancilla_sfx2_near(self.game, 28);
                    }
                }
                return;
            }
        }
        self.game.set_u8(at::DRAW_WATER_RIPPLES_OR_GRASS, 0);
        if self
            .game
            .get_u8(at::TILEDETECT_SPIKE_FLOOR_AND_TILE_TRIGGERS)
            & 1
            != 0
        {
            self.game.set_u8(at::ABOVE_CLIMBABLE, 1);
            return;
        }
        self.game.set_u8(at::ABOVE_CLIMBABLE, 0);
        if self
            .game
            .get_u8(at::TILEDETECT_SPIKE_FLOOR_AND_TILE_TRIGGERS)
            & 0x10
            != 0
        {
            self.game.set_u8(at::LINK_GIVE_DAMAGE, 0);
            if self.game.get_u8(at::LINK_CAPE_MODE) == 0
                && !self.search_for_byrna_spark()
                && self.game.get_u8(at::COUNTDOWN_FOR_BLINK) == 0
            {
                self.game.set_u8(at::LINK_NEED_FOR_POOF_FOR_TRANSFORM, 0);
                self.game.set_u16(at::LINK_TIMER_TEMPBUNNY, 0);
                if self.game.hero_keeps_shape() {
                    self.game.set_u8(at::LINK_IS_BUNNY, 0);
                    self.game.set_u8(at::LINK_IS_BUNNY_MIRROR, 0)
                }
                self.game.set_u8(at::LINK_GIVE_DAMAGE, 8);
                self.link_cancel_dash();
                return;
            }
        }
        if self.game.get_u16(at::TILEDETECT_ICY_FLOOR) & 0x11 != 0 {
            if self.game.get_u8(at::LINK_FLAG_MOVING) != 0 {
                if self.game.get_u8(at::LINK_NUM_ORTHOGONAL_DIRECTIONS) != 0 {
                    self.game.set_u8(
                        at::LINK_DIRECTION_LAST,
                        self.game.get_u8(at::LINK_SOME_DIRECTION_BITS),
                    )
                }
            } else {
                let direction = self.game.get_u8(at::LINK_DIRECTION);
                if direction & 0xc != 0 {
                    self.game.set_swim_speed(SwimAxis::Vertical, 0x180)
                }
                if direction & 3 != 0 {
                    self.game.set_swim_speed(SwimAxis::Vertical, 0x180)
                }
                self.game.set_u8(
                    at::LINK_FLAG_MOVING,
                    if self.game.get_u16(at::TILEDETECT_ICY_FLOOR) & 1 != 0 {
                        1
                    } else {
                        2
                    },
                );
                self.game.set_u8(
                    at::LINK_SOME_DIRECTION_BITS,
                    self.game.get_u8(at::LINK_DIRECTION_LAST),
                );
                self.link_reset_swimming_state()
            }
        } else {
            if self.game.player().action_state() != PlayerState::Swimming as u8 {
                if self.game.get_u8(at::LINK_FLAG_MOVING) != 0 {
                    self.game.set_u8(
                        at::LINK_DIRECTION_LAST,
                        self.game.get_u8(at::LINK_SOME_DIRECTION_BITS),
                    )
                }
                self.link_reset_swimming_state()
            }
            self.game.set_u8(at::LINK_FLAG_MOVING, 0)
        }
        if self.game.get_u8(at::BITFIELD_SPIKE_CACTUS_TILES) & 0x10 != 0
            && self.game.get_u8(at::COUNTDOWN_FOR_BLINK) == 0
        {
            self.game.set_u8(at::COUNTDOWN_FOR_BLINK, 58)
        }
    }

    pub fn link_permission_for_slosh_sounds(&self) -> bool {
        if self.game.get_u8(at::LINK_DIRECTION) & 0xf == 0 {
            true
        } else if self.game.player().action_state() != PlayerState::StartDash as u8 {
            self.game.get_u8(at::FRAME_COUNTER) & 0xf != 0
        } else {
            self.game.get_u8(at::FRAME_COUNTER) & 7 != 0
        }
    }

    fn tile_behavior_handle_item_and_execute(&mut self, x: u16, y: u16) {
        let tile = self
            .runtime
            .handle_item_tile_action_overworld(self.game, x, y);
        self.runtime
            .tile_detect_execute_inner(self.game, tile, 0, 1, false)
    }

    fn handle_layer_of_destination(&mut self) {
        let plane = self.game.get_u8(at::DUNG_HDR_HOLE_TELEPORTER_PLANE);
        self.game
            .set_u8(at::LINK_IS_ON_LOWER_LEVEL_MIRROR, (plane >= 1) as u8);
        self.game
            .set_u8(at::LINK_IS_ON_LOWER_LEVEL, (plane >= 2) as u8)
    }

    fn do_sword_interaction_with_tiles_mirror(&mut self) {
        if self.game.get_u8(at::PLAYER_IS_INDOORS) != 0 {
            if self.game.get_u8(at::FLAG_BLOCK_LINK_MENU) != 0 {
                return;
            }
            self.runtime.mirror_save_room_data(self.game);
            if self.game.get_u8(at::SOUND_EFFECT_1) != 60 {
                self.game.set_u8(at::INDEX_OF_CHANGABLE_DUNGEON_OBJS, 0);
                self.game
                    .set_u8(at::INDEX_OF_CHANGABLE_DUNGEON_OBJS + 0x1, 0)
            }
        } else if self.game.get_u8(at::MAIN_MODULE_INDEX) != 11 {
            let world = self.game.get_u8(at::OVERWORLD_SCREEN_INDEX) & 0x40;
            self.game.set_u8(at::LAST_LIGHT_VS_DARK_WORLD, world);
            if world != 0 {
                let y = self.game.player().y();
                let x = self.game.player().x();
                self.game.set_u8(at::BIRD_TRAVEL_Y_LO + 0xf, y as u8);
                self.game.set_u8(at::BIRD_TRAVEL_Y_HI + 0xf, (y >> 8) as u8);
                self.game.set_u8(at::BIRD_TRAVEL_X_LO + 0xf, x as u8);
                self.game.set_u8(at::BIRD_TRAVEL_X_HI + 0xf, (x >> 8) as u8)
            }
            self.game.set_u8(at::SUBMODULE_INDEX, 35);
            self.game.set_u8(at::LINK_NEED_FOR_PULLFORRUPEES_SPRITE, 0);
            self.game.set_u8(at::LINK_TRIGGERED_BY_WHIRLPOOL_SPRITE, 1);
            self.game.set_u8(at::SUBSUBMODULE_INDEX, 0);
            self.game.set_player_actual_velocity_x(0);
            self.game.set_player_actual_velocity_y(0);
            self.game.set_player_action_state(PlayerState::Mirror as u8)
        }
    }

    fn link_cancel_dash(&mut self) {
        if self.game.get_u8(at::LINK_IS_RUNNING) == 0 {
            return;
        }
        for i in 0..5 {
            if self.game.get_u8(at::ANCILLA_TYPE + i) == 0x1e {
                self.game.set_u8(at::ANCILLA_TYPE + i, 0)
            }
        }
        self.game.set_u8(at::LINK_COUNTDOWN_FOR_DASH, 0);
        self.game.set_u8(at::LINK_SPEED_SETTING, 0);
        self.game.set_u8(at::LINK_IS_RUNNING, 0);
        self.game.set_u8(at::LINK_CANT_CHANGE_DIRECTION, 0);
        self.game.set_swim_acceleration_mode(SwimAxis::Vertical, 0)
    }

    pub fn link_reset_swimming_state(&mut self) {
        self.game.set_u8(at::SWIMMING_COUNTDOWN, 0);
        self.game.set_u8(at::LINK_SWIM_HARD_STROKE, 0);
        self.game.set_u8(at::LINK_MAYBE_SWIM_FASTER, 0);
        self.game.reset_swim_acceleration();
    }
    pub fn link_control_handler(&mut self) {
        let damage = self.game.amount(Amount::HeroDamage);
        if damage != 0 {
            if self.game.get_u8(at::LINK_CAPE_MODE) != 0 {
                self.game.set_u8(at::LINK_GIVE_DAMAGE, 0);
                self.game.set_u8(at::LINK_AUXILIARY_STATE, 0);
                self.game.set_u8(at::LINK_INCAPACITATED_TIMER, 0);
            } else if self.game.get_u8(at::LINK_DISABLE_SPRITE_DAMAGE) == 0 {
                self.game.set_u8(at::LINK_GIVE_DAMAGE, 0);
                if self.game.get_u8(at::ANCILLA_TYPE) == 5
                    && self.game.get_u8(at::PLAYER_HANDLER_TIMER) == 0
                    && self.game.get_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK) != 0
                {
                    self.game.set_u8(at::ANCILLA_TYPE, 0);
                    self.game.set_u8(at::FLAG_FOR_BOOMERANG_IN_PLACE, 0);
                }
                if self.game.get_u8(at::COUNTDOWN_FOR_BLINK) == 0 {
                    self.game.set_u8(at::COUNTDOWN_FOR_BLINK, 58);
                }
                self.runtime.ancilla_sfx2_near(self.game, 38);
                self.game.set_u8(
                    at::NUMBER_OF_TIMES_HURT_BY_SPRITES,
                    self.game
                        .get_u8(at::NUMBER_OF_TIMES_HURT_BY_SPRITES)
                        .wrapping_add(1),
                );
                if self.game.lose_health(damage) == 0 {
                    self.game
                        .set_u8(at::MAPBAK_TM, self.game.get_u8(at::VISIBLE_LAYERS));
                    self.game
                        .set_u8(at::MAPBAK_TS, self.game.get_u8(at::BLEND_LAYERS));
                    self.game.set_u8(
                        at::SAVED_MODULE_FOR_MENU,
                        self.game.get_u8(at::MAIN_MODULE_INDEX),
                    );
                    self.game.set_u8(at::MAIN_MODULE_INDEX, 18);
                    self.game.set_u8(at::SUBMODULE_INDEX, 1);
                    self.game.set_u8(at::COUNTDOWN_FOR_BLINK, 0);
                    self.game.set_amount(Amount::HealthRefill, 0);
                }
            }
        }
        if self.game.player().action_state() != 0 {
            self.player_check_handle_cape_stuff();
        }
        match self.game.player().action_state() {
            0 => self.link_state_default(),
            1 => self.link_state_pits(),
            2 | 6 => self.link_state_recoil(),
            3 | 30 => self.link_state_spin_attack(),
            4 => self.player_handler_04_swimming(),
            5 => self.link_state_on_ice(),
            7 => self.link_state_zapped(),
            8 => self.link_state_using_ether(),
            9 => self.link_state_using_bombos(),
            10 => self.link_state_using_quake(),
            11 => self.link_hop_hopping_south_ow(),
            12 => self.link_state_hopping_horizontally_ow(),
            13 => self.link_state_hopping_diagonally_up_ow(),
            14 => self.link_state_hopping_diagonally_down_ow(),
            15 | 16 => self.link_state_0f(),
            17 => self.link_state_dashing(),
            18 => self.link_state_exiting_dash(),
            19 => self.link_state_hookshotting(),
            20 => self.link_state_crossing_worlds(),
            21 => self.player_handler_15_hold_item(),
            22 => self.link_state_sleeping(),
            23 => self.player_handler_17_bunny(),
            24 => self.link_state_holding_big_rock(),
            25 => self.link_state_receiving_ether(),
            26 => self.link_state_receiving_bombos(),
            27 => self.link_state_praying(),
            28 => self.link_state_temporary_bunny(),
            29 => self.link_state_tree_pull(),
            state => panic!("invalid player handler state {state}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game_state::GameState;

    #[test]
    fn bit_sum4_matches_the_c_nibble_popcount() {
        for value in 0..=u8::MAX {
            assert_eq!(bit_sum4(value), (value & 0x0f).count_ones() as u8);
        }
    }
    struct Rt;
    impl PlayerRuntime for Rt {}
    #[derive(Default)]
    struct RecordingRt {
        calls: Vec<&'static str>,
    }
    struct LandingRt;
    impl PlayerRuntime for LandingRt {
        fn tile_detect_movement_y(&mut self, game: &mut Game<'_>, _direction: u8) {
            game.set_u16(at::TILEDETECT_NORMAL_TILES, 7)
        }
    }
    #[derive(Default)]
    struct SpellRt {
        ether_position: Option<(u16, u16)>,
        bombos_position: Option<(u16, u16)>,
    }
    impl PlayerRuntime for SpellRt {
        fn ancilla_add_ether_spell(&mut self, game: &mut Game<'_>, _type_: u8, _arg: u8) {
            self.ether_position = Some((game.player().x(), game.player().y()))
        }
        fn ancilla_add_bombos_spell(&mut self, game: &mut Game<'_>, _type_: u8, _arg: u8) {
            self.bombos_position = Some((game.player().x(), game.player().y()))
        }
    }
    impl PlayerRuntime for RecordingRt {
        fn tile_detect_movement_x(&mut self, _game: &mut Game<'_>, _direction: u8) {
            self.calls.push("x")
        }
        fn tile_detect_movement_y(&mut self, _game: &mut Game<'_>, _direction: u8) {
            self.calls.push("y")
        }
        fn tile_detect_reset_state(&mut self, _game: &mut Game<'_>) {
            self.calls.push("reset")
        }
        fn tile_detection_execute(&mut self, _game: &mut Game<'_>, _x: u16, _y: u16, _bits: u8) {
            self.calls.push("execute")
        }
    }
    #[test]
    fn tables_match_header_contract() {
        assert_eq!(SWIMMING_TAB1, [2, 0, 1, 0]);
        assert_eq!(SWIMMING_TAB2, [32, 8]);
        assert_eq!(LINK_SPIN_GRAPHICS_BY_DIR.len(), 48)
    }
    #[test]
    fn push_block_tile_table_matches_c_payload() {
        let hash = PUSH_BLOCK_TILE_SOLID
            .iter()
            .fold(0x811c_9dc5u32, |hash, &byte| {
                (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193)
            });
        assert_eq!(PUSH_BLOCK_TILE_SOLID.len(), 256);
        assert_eq!(hash, 0x7be4_20db)
    }
    #[test]
    fn swim_gate_selects_indoor_submodule() {
        let mut b = GameState::default();
        let mut game = Game::new(&mut b);
        let mut rt = Rt;
        game.set_u8(at::PLAYER_IS_INDOORS, 1);
        let mut p = Player {
            game: &mut game,
            runtime: &mut rt,
            applied_movement_to_camera: false,
        };
        p.check_ability_to_swim();
        assert_eq!(p.game.get_u8(at::SUBMODULE_INDEX), 20);
        assert_eq!(p.game.get_u8(at::LINK_VISIBILITY_STATUS), 12)
    }
    #[test]
    fn double_layer_translation_round_trips_and_adds_velocity() {
        let mut b = GameState::default();
        let mut game = Game::new(&mut b);
        let mut rt = Rt;
        game.set_u8(at::DUNG_HDR_COLLISION, 2);
        game.set_player_y(0x100);
        game.set_player_x(0x200);
        game.set_u16(at::FRONT_SCROLL_Y, 0x30);
        game.set_u16(at::BACK_SCROLL_Y, 0x10);
        game.set_u16(at::FRONT_SCROLL_X, 0x50);
        game.set_u16(at::BACK_SCROLL_X, 0x20);
        game.set_u8(at::LINK_DIRECTION, 1);
        let mut p = Player {
            game: &mut game,
            runtime: &mut rt,
            applied_movement_to_camera: false,
        };
        assert!(p.check_if_room_needs_double_layer_check());
        assert_eq!(p.game.player().y(), 0x120);
        assert_eq!(p.game.player().x(), 0x230);
        p.game.set_player_x(0x232);
        p.game.set_player_y(0x123);
        p.create_velocity_from_moving_background();
        assert_eq!(p.game.player().y(), 0x103);
        assert_eq!(p.game.player().x(), 0x202);
        assert_eq!(p.game.player().velocity_y(), 3);
        assert_eq!(p.game.player().velocity_x(), 2);
        assert_eq!(p.game.get_u8(at::LINK_IS_ON_LOWER_LEVEL), 0)
    }
    #[test]
    fn direction_masks_preserve_facing_axis_priority() {
        let mut b = GameState::default();
        let mut game = Game::new(&mut b);
        let mut rt = Rt;
        game.set_u8(at::LINK_DIRECTION, 5);
        game.set_player_facing(4);
        let mut p = Player {
            game: &mut game,
            runtime: &mut rt,
            applied_movement_to_camera: false,
        };
        p.player_limit_directions_inner();
        assert_eq!(p.game.get_u8(at::LINK_DIRECTION), 5);
        assert_eq!(p.game.get_u8(at::LINK_NUM_ORTHOGONAL_DIRECTIONS), 2)
    }

    #[test]
    fn slope_runners_preserve_axis_order_and_skip_masked_axes() {
        let mut b = GameState::default();
        let mut game = Game::new(&mut b);
        let mut rt = RecordingRt::default();
        game.set_player_velocity_y(1);
        game.set_player_velocity_x(1);
        let mut p = Player {
            game: &mut game,
            runtime: &mut rt,
            applied_movement_to_camera: false,
        };
        p.run_slope_collision_checks_vertical_first();
        assert_eq!(p.runtime.calls, ["y", "x"]);
        p.runtime.calls.clear();
        p.game.set_u8(at::LINK_MOVING_AGAINST_DIAG_TILE, 0x20);
        p.run_slope_collision_checks_vertical_first();
        assert_eq!(p.runtime.calls, ["x"]);
        p.runtime.calls.clear();
        p.game.set_u8(at::LINK_MOVING_AGAINST_DIAG_TILE, 0);
        p.run_slope_collision_checks_horizontal_first();
        assert_eq!(p.runtime.calls, ["x", "y"])
    }

    #[test]
    fn tile_main_handler_uses_facing_probe_and_grass_early_return() {
        let mut b = GameState::default();
        let mut game = Game::new(&mut b);
        let mut rt = RecordingRt::default();
        game.set_u16(at::TILEMAP_LOCATION_CALC_MASK, 0xffff);
        game.set_player_x(0x100);
        game.set_player_y(0x200);
        game.set_u16(at::TILEDETECT_THICK_GRASS, 1);
        let mut p = Player {
            game: &mut game,
            runtime: &mut rt,
            applied_movement_to_camera: false,
        };
        p.tile_detect_main_handler(0);
        assert_eq!(p.runtime.calls, ["reset", "execute"]);
        assert_eq!(p.game.get_u8(at::DRAW_WATER_RIPPLES_OR_GRASS), 2)
    }

    #[test]
    fn cardinal_collision_reconstructs_velocity_and_direction_from_safe_position() {
        let mut b = GameState::default();
        let mut game = Game::new(&mut b);
        let mut rt = RecordingRt::default();
        game.set_u16(at::TILEMAP_LOCATION_CALC_MASK, 0xffff);
        game.set_player_y(0x101);
        game.set_player_x(0x0ff);
        game.set_u8(at::LINK_Y_COORD_SAFE_RETURN_LO, 0);
        game.set_u8(at::LINK_X_COORD_SAFE_RETURN_LO, 0);
        game.set_player_action_state(PlayerState::Hookshot as u8);
        let mut p = Player {
            game: &mut game,
            runtime: &mut rt,
            applied_movement_to_camera: false,
        };
        p.link_handle_cardinal_collision();
        assert_eq!(p.game.player().velocity_y(), 1);
        assert_eq!(p.game.player().velocity_x(), 0xff);
        assert_eq!(p.game.get_u8(at::LINK_DIRECTION), 6)
    }

    #[test]
    fn diagonal_kickback_clears_stale_deadlock_without_two_axes() {
        let mut b = GameState::default();
        let mut game = Game::new(&mut b);
        let mut rt = Rt;
        game.set_player_velocity_x(1);
        game.set_player_velocity_y(0);
        game.set_u8(at::MOVING_AGAINST_DIAG_DEADLOCKED, 0xff);
        game.set_u8(at::LINK_MOVING_AGAINST_DIAG_TILE, 0x3f);
        let mut p = Player {
            game: &mut game,
            runtime: &mut rt,
            applied_movement_to_camera: false,
        };
        p.link_handle_diagonal_kickback();
        assert_eq!(p.game.get_u8(at::MOVING_AGAINST_DIAG_DEADLOCKED), 0);
        assert_eq!(p.game.get_u8(at::LINK_MOVING_AGAINST_DIAG_TILE), 0)
    }

    #[test]
    fn ledge_timer_wraps_and_reports_hop_without_restoring_position() {
        let mut b = GameState::default();
        let mut game = Game::new(&mut b);
        let mut rt = Rt;
        game.set_u8(at::LINK_TIMER_JUMP_LEDGE, 0);
        game.set_player_y(0x1234);
        game.set_player_x(0x5678);
        game.set_u16(at::LINK_Y_COORD_PREV, 0xabcd);
        game.set_u16(at::LINK_X_COORD_PREV, 0xef01);
        let mut p = Player {
            game: &mut game,
            runtime: &mut rt,
            applied_movement_to_camera: false,
        };
        assert!(p.run_ledge_hop_timer());
        assert_eq!(p.game.get_u8(at::LINK_TIMER_JUMP_LEDGE), 19);
        assert_eq!(p.game.player().y(), 0x1234);
        assert_eq!(p.game.player().x(), 0x5678)
    }

    #[test]
    fn perpendicular_door_x_preserves_original_signed_velocity_quirk() {
        let mut b = GameState::default();
        let mut game = Game::new(&mut b);
        let mut rt = Rt;
        game.set_u16(at::WORK + 14, 1);
        game.set_player_y(0x80);
        game.set_player_velocity_x(2);
        let mut p = Player {
            game: &mut game,
            runtime: &mut rt,
            applied_movement_to_camera: false,
        };
        assert_eq!(p.change_axis_of_perpendicular_door_movement_x(), -2);
        assert_eq!(p.game.player().y(), 0x7e);
        assert_eq!(p.game.player().facing(), 0)
    }

    #[test]
    fn tile_rebound_sets_axis_velocity_and_clears_colliding_input_axis() {
        let mut b = GameState::default();
        let mut game = Game::new(&mut b);
        let mut rt = Rt;
        game.set_u8(at::LINK_LAST_DIRECTION_MOVED_TOWARDS, 2);
        game.set_player_velocity_y(9);
        game.set_player_velocity_x(7);
        let mut p = Player {
            game: &mut game,
            runtime: &mut rt,
            applied_movement_to_camera: false,
        };
        p.link_apply_tile_rebound();
        assert_eq!(p.game.player().actual_velocity_x(), 24);
        assert_eq!(p.game.player().actual_velocity_y(), 0);
        assert_eq!(p.game.player().velocity_y(), 0);
        assert_eq!(p.game.player().velocity_x(), 7);
        assert_eq!(p.game.get_u8(at::LINK_INCAPACITATED_TIMER), 24)
    }

    #[test]
    fn change_z_preserves_negative_landing_sentinels() {
        let mut b = GameState::default();
        let mut game = Game::new(&mut b);
        let mut rt = Rt;
        game.set_player_actual_velocity_z(0xfe);
        game.set_player_z(0x8081);
        let mut p = Player {
            game: &mut game,
            runtime: &mut rt,
            applied_movement_to_camera: false,
        };
        p.player_change_z(2);
        assert_eq!(p.game.player().z(), 0xffff);
        assert_eq!(p.game.player().actual_velocity_z(), 0xff);
        p.game.set_player_z(0x8001);
        p.game.set_player_actual_velocity_z(0xfe);
        p.player_change_z(2);
        assert_eq!(p.game.player().z(), 0x8001);
        assert_eq!(p.game.player().actual_velocity_z(), 0xfc);
        p.game.set_player_z(0);
        p.game.set_player_actual_velocity_z(0xfe);
        p.player_change_z(2);
        assert_eq!(p.game.player().actual_velocity_z(), 0xfe)
    }

    #[test]
    fn diagonal_north_landing_search_uses_original_distance_tables() {
        let mut b = GameState::default();
        let mut game = Game::new(&mut b);
        let mut rt = LandingRt;
        game.set_player_y(100);
        game.set_player_x(200);
        game.set_u8(at::LINK_Y_COORD_SAFE_RETURN_LO, 90);
        game.set_u8(at::LINK_LAST_DIRECTION_MOVED_TOWARDS, 2);
        let mut p = Player {
            game: &mut game,
            runtime: &mut rt,
            applied_movement_to_camera: false,
        };
        p.link_find_valid_landing_tile_diagonal_north();
        assert_eq!(p.game.player().y(), 100);
        assert_eq!(p.game.player().x(), 200);
        assert_eq!(p.game.player().actual_velocity_y(), 0xf0);
        assert_eq!(p.game.player().actual_velocity_x(), 0xf0);
        assert_eq!(p.game.player().actual_velocity_z(), 32);
        assert_eq!(p.game.player().action_state(), 13)
    }

    #[test]
    fn push_block_timeout_does_not_reset_before_signed_underflow() {
        let mut b = GameState::default();
        let mut game = Game::new(&mut b);
        let mut rt = Rt;
        game.set_u8(at::PLAYER_IS_INDOORS, 1);
        game.set_u16(at::TILEDETECT_VAR2, 1);
        game.set_u8(at::GRAVESTONE_PUSH_TIMEOUT, 3);
        let mut p = Player {
            game: &mut game,
            runtime: &mut rt,
            applied_movement_to_camera: false,
        };
        p.handle_moving_push_blocks(false);
        assert_eq!(p.game.get_u8(at::GRAVESTONE_PUSH_TIMEOUT), 2)
    }

    #[test]
    fn tablet_spells_use_scripted_coordinates_then_restore_link() {
        let mut b = GameState::default();
        let mut game = Game::new(&mut b);
        let mut rt = SpellRt::default();
        game.set_player_x(0x1234);
        game.set_player_y(0x5678);
        game.set_u16(at::BUTTON_B_FRAMES, 161);
        let mut p = Player {
            game: &mut game,
            runtime: &mut rt,
            applied_movement_to_camera: false,
        };
        p.link_state_receiving_ether();
        assert_eq!(p.runtime.ether_position, Some((0x6b0, 0x37)));
        assert_eq!(p.game.player().x(), 0x1234);
        assert_eq!(p.game.player().y(), 0x5678);
        p.game.set_u16(at::BUTTON_B_FRAMES, 161);
        p.link_state_receiving_bombos();
        assert_eq!(p.runtime.bombos_position, Some((0x378, 0xeb0)));
        assert_eq!(p.game.player().x(), 0x1234);
        assert_eq!(p.game.player().y(), 0x5678)
    }

    #[test]
    fn edge_transition_restores_previous_coordinates_and_stops_recoil() {
        let mut b = GameState::default();
        let mut game = Game::new(&mut b);
        let mut rt = Rt;
        game.set_player_action_state(PlayerState::RecoilOther as u8);
        game.set_u8(at::LINK_INCAPACITATED_TIMER, 1);
        game.set_player_actual_velocity_y(9);
        game.set_player_actual_velocity_x(7);
        game.set_u16(at::LINK_Y_COORD_PREV, 0x1111);
        game.set_u16(at::LINK_X_COORD_PREV, 0x2222);
        let mut p = Player {
            game: &mut game,
            runtime: &mut rt,
            applied_movement_to_camera: false,
        };
        assert!(p.link_check_for_edge_screen_transition());
        assert_eq!(p.game.player().y(), 0x1111);
        assert_eq!(p.game.player().x(), 0x2222);
        assert_eq!(
            p.game.player().actual_velocity_y() | p.game.player().actual_velocity_x(),
            0
        );
        assert_eq!(p.game.get_u8(at::LINK_RECOILMODE_TIMER), 3)
    }

    #[test]
    fn velocity_pipeline_uses_signed_fixed_point_and_saves_unmoved_coordinates() {
        let mut b = GameState::default();
        let mut game = Game::new(&mut b);
        let mut rt = Rt;
        game.set_player_x(0x1200);
        game.set_player_y(0x3400);
        game.set_u8(at::LINK_DIRECTION, 1);
        let mut p = Player {
            game: &mut game,
            runtime: &mut rt,
            applied_movement_to_camera: false,
        };
        p.link_handle_velocity();
        assert_eq!(p.game.player().actual_velocity_x(), 24);
        assert_eq!(p.game.player().x(), 0x1201);
        assert_eq!(p.game.player().subpixel_x(), 0x80);
        assert_eq!(p.game.get_u8(at::LINK_X_COORD_SAFE_RETURN_LO), 0);
        assert_eq!(p.game.get_u8(at::LINK_X_COORD_SAFE_RETURN_HI), 0x12);
        assert_eq!(p.game.player().velocity_x(), 1);
        assert_eq!(p.game.player().z(), 0xffff)
    }

    #[test]
    fn move_position_preserves_negative_subpixel_borrow() {
        let mut b = GameState::default();
        let mut game = Game::new(&mut b);
        let mut rt = Rt;
        game.set_player_actual_velocity_x(0xff);
        game.set_player_actual_velocity_y(1);
        let mut p = Player {
            game: &mut game,
            runtime: &mut rt,
            applied_movement_to_camera: false,
        };
        p.link_move_position();
        assert_eq!(p.game.player().x(), 0xffff);
        assert_eq!(p.game.player().subpixel_x(), 0xf0);
        assert_eq!(p.game.player().y(), 0);
        assert_eq!(p.game.player().subpixel_y(), 0x10);
        assert_eq!(p.game.player().velocity_x(), 0xff)
    }

    #[test]
    fn moving_floor_and_conveyor_keep_their_distinct_subpixel_rules() {
        let mut b = GameState::default();
        let mut game = Game::new(&mut b);
        let mut rt = Rt;
        game.set_u8(at::DUNG_HDR_COLLISION, 1);
        game.set_u8(at::MOVE_CHECK_FLAGS, 3);
        game.set_player_z(0xffff);
        game.set_u16(at::DUNG_FLOOR_Y_VEL, 0x00ff);
        game.set_u16(at::DUNG_FLOOR_X_VEL, 1);
        let mut p = Player {
            game: &mut game,
            runtime: &mut rt,
            applied_movement_to_camera: false,
        };
        p.link_handle_moving_floor();
        assert_eq!(p.game.get_u8(at::LINK_DIRECTION), 9);
        assert_eq!(p.game.player().y(), 0x00ff);
        assert_eq!(p.game.player().x(), 1);

        p.game.set_player_y(0x0100);
        p.game.set_player_x(0x0200);
        p.game.set_u8(at::LINK_ON_CONVEYOR_BELT, 1);
        p.game.set_u8(at::DUNG_SOME_SUBPIXEL, 0);
        p.game.set_u8(at::DUNG_SOME_SUBPIXEL + 0x1, 0x55);
        p.game.set_u8(at::LINK_DIRECTION, 0);
        p.link_apply_conveyor();
        assert_eq!(p.game.player().y(), 0x00ff);
        assert_eq!(p.game.get_u8(at::DUNG_SOME_SUBPIXEL), 0x80);
        assert_eq!(p.game.player().x(), 0x0200);
        assert_eq!(p.game.get_u8(at::DUNG_SOME_SUBPIXEL + 0x1), 0x55);
        assert_eq!(p.game.get_u8(at::LINK_DIRECTION), 8)
    }

    #[test]
    fn camera_delta_uses_split_safe_coordinate_high_bytes() {
        let mut b = GameState::default();
        let mut game = Game::new(&mut b);
        let mut rt = Rt;
        game.set_player_y(0x1200);
        game.set_player_x(0x34ff);
        game.set_u8(at::LINK_Y_COORD_SAFE_RETURN_HI, 0x13);
        game.set_u8(at::LINK_X_COORD_SAFE_RETURN_HI, 0x33);
        let mut p = Player {
            game: &mut game,
            runtime: &mut rt,
            applied_movement_to_camera: false,
        };
        p.apply_links_movement_to_camera();
        assert!(p.applied_movement_to_camera);
        assert_eq!(p.game.get_u8(at::LINK_Y_PAGE_MOVEMENT_DELTA), 0xff);
        assert_eq!(p.game.get_u8(at::LINK_X_PAGE_MOVEMENT_DELTA), 1)
    }

    #[test]
    fn reset_properties_c_clears_full_width_misc_tile_accumulator() {
        let mut b = GameState::default();
        let mut game = Game::new(&mut b);
        let mut rt = Rt;
        game.set_u16(at::TILEDETECT_MISC_TILES, 0xffff);
        game.set_u8(at::BUTTON_MASK_B_Y, 0xff);
        let mut p = Player {
            game: &mut game,
            runtime: &mut rt,
            applied_movement_to_camera: false,
        };
        p.link_reset_properties_c();
        assert_eq!(p.game.get_u16(at::TILEDETECT_MISC_TILES), 0);
        assert_eq!(p.game.get_u8(at::BUTTON_MASK_B_Y), 0)
    }

    #[test]
    fn sleeping_countdown_does_not_tick_while_a_submodule_is_active() {
        let mut b = GameState::default();
        let mut game = Game::new(&mut b);
        let mut rt = Rt;
        game.set_u8(at::PLAYER_SLEEP_IN_BED_STATE, 1);
        game.set_u8(at::LINK_COUNTDOWN_FOR_DASH, 3);
        game.set_u8(at::SUBMODULE_INDEX, 1);
        let mut p = Player {
            game: &mut game,
            runtime: &mut rt,
            applied_movement_to_camera: false,
        };
        p.link_state_sleeping();
        assert_eq!(p.game.get_u8(at::LINK_COUNTDOWN_FOR_DASH), 3)
    }

    #[test]
    fn swim_acceleration_rounds_up_to_the_original_step_table() {
        let mut b = GameState::default();
        let mut game = Game::new(&mut b);
        let mut rt = Rt;
        game.set_u8(at::BUTTONS_HELD, 8);
        game.set_u16(at::SWIMCOLL_VAR7, 225);
        game.set_u16(at::SWIMCOLL_VAR9, 384);
        let mut p = Player {
            game: &mut game,
            runtime: &mut rt,
            applied_movement_to_camera: false,
        };
        p.link_handle_swim_accels();
        assert_eq!(p.game.get_u16(at::SWIMCOLL_VAR9), 256)
    }

    #[test]
    fn cape_preserves_original_zero_magic_underflow_without_bugfix_feature() {
        let mut b = GameState::default();
        let mut game = Game::new(&mut b);
        let mut rt = Rt;
        game.set_u8(at::LINK_CAPE_MODE, 1);
        game.set_u8(at::CAPE_DECREMENT_COUNTER, 1);
        game.set_u8(at::LINK_BUNNY_TRANSFORM_TIMER, 1);
        game.set_player_magic(0);
        let mut p = Player {
            game: &mut game,
            runtime: &mut rt,
            applied_movement_to_camera: false,
        };
        p.link_item_cape();
        assert_eq!(p.game.player().magic(), 0xff);
        assert_eq!(p.game.get_u8(at::LINK_CAPE_MODE), 1)
    }

    #[test]
    fn gravestone_barrier_pushes_link_to_bottom_edge_and_accumulates_y_velocity() {
        let mut b = GameState::default();
        let mut game = Game::new(&mut b);
        let mut rt = Rt;
        game.set_u8(at::ANCILLA_X_LO, 0x00);
        game.set_u8(at::ANCILLA_X_HI, 0x01);
        game.set_u8(at::ANCILLA_Y_LO, 0x00);
        game.set_u8(at::ANCILLA_Y_HI, 0x02);
        game.set_player_x(0x100);
        game.set_player_y(0x208);
        game.set_player_velocity_y(3);
        game.set_player_facing(6);
        let mut p = Player {
            game: &mut game,
            runtime: &mut rt,
            applied_movement_to_camera: false,
        };
        p.gravestone_act_as_barrier(0);
        assert_eq!(p.game.player().y(), 0x210);
        assert_eq!(p.game.player().velocity_y(), 11);
        assert_eq!(p.game.get_u8(at::BITMASK_OF_DRAGSTATE) & 4, 4);
        assert_eq!(p.game.player().facing(), 2)
    }

    #[test]
    fn red_potion_consumption_enters_refill_module_and_replaces_bottle() {
        let mut b = GameState::default();
        let mut game = Game::new(&mut b);
        let mut rt = Rt;
        game.set_u8(at::BUTTONS_PRESSED, 0x40);
        game.set_u8(at::LINK_ITEM_BOTTLE_INDEX, 1);
        game.set_u8(at::LINK_BOTTLE_INFO, 3);
        game.set_player_max_health(0x50);
        game.set_player_health(0x30);
        game.set_u8(at::MAIN_MODULE_INDEX, 7);
        let mut p = Player {
            game: &mut game,
            runtime: &mut rt,
            applied_movement_to_camera: false,
        };
        p.link_item_bottle();
        assert_eq!(p.game.get_u8(at::LINK_BOTTLE_INFO), 2);
        assert_eq!(p.game.get_u8(at::SAVED_MODULE_FOR_MENU), 7);
        assert_eq!(p.game.get_u8(at::MAIN_MODULE_INDEX), 14);
        assert_eq!(p.game.get_u8(at::SUBMODULE_INDEX), 4);
        assert_eq!(p.game.get_u8(at::ANIMATE_HEART_REFILL_COUNTDOWN), 7)
    }

    #[test]
    fn recoil_jump_entry_runs_the_shared_landing_cleanup() {
        let mut b = GameState::default();
        let mut game = Game::new(&mut b);
        let mut rt = Rt;
        for address in [
            at::LINK_AUXILIARY_STATE,
            at::LINK_SPEED_SETTING,
            at::LINK_CANT_CHANGE_DIRECTION,
            at::LINK_ITEM_IN_HAND,
            at::LINK_POSITION_MODE,
            at::PLAYER_HANDLER_TIMER,
            at::LINK_DISABLE_SPRITE_DAMAGE,
            at::LINK_ELECTROCUTE_ON_TOUCH,
            at::LINK_ACTUAL_VEL_X,
            at::LINK_ACTUAL_VEL_Y,
        ] {
            game.set_u8(address, 0xff);
        }
        game.set_player_action_state(PlayerState::RecoilOther as u8);
        game.set_u8(at::LINK_IS_ON_LOWER_LEVEL, 2);
        let mut p = Player {
            game: &mut game,
            runtime: &mut rt,
            applied_movement_to_camera: false,
        };
        p.link_handle_recoil_and_timer(true);
        assert_eq!(p.game.player().z(), 0);
        for address in [
            at::LINK_AUXILIARY_STATE,
            at::LINK_SPEED_SETTING,
            at::LINK_CANT_CHANGE_DIRECTION,
            at::LINK_ITEM_IN_HAND,
            at::LINK_POSITION_MODE,
            at::PLAYER_HANDLER_TIMER,
            at::LINK_DISABLE_SPRITE_DAMAGE,
            at::LINK_ELECTROCUTE_ON_TOUCH,
            at::LINK_ACTUAL_VEL_X,
            at::LINK_ACTUAL_VEL_Y,
        ] {
            assert_eq!(p.game.get_u8(address), 0, "{address:?}");
        }
        assert_eq!(p.game.get_u8(at::LINK_IS_ON_LOWER_LEVEL), 0);
    }

    #[test]
    fn victory_spin_selects_direction_table_and_enters_first_delay() {
        let mut b = GameState::default();
        let mut game = Game::new(&mut b);
        let mut rt = Rt;
        game.set_player_facing(4);
        let mut p = Player {
            game: &mut game,
            runtime: &mut rt,
            applied_movement_to_camera: false,
        };
        p.link_animate_victory_spin();
        assert_eq!(
            p.game.player().action_state(),
            PlayerState::SpinAttacking as u8
        );
        assert_eq!(p.game.get_u8(at::LINK_SPIN_OFFSETS), 24);
        assert_eq!(
            p.game.get_u8(at::STATE_FOR_SPIN_ATTACK),
            LINK_SPIN_GRAPHICS_BY_DIR[24]
        );
        assert_eq!(p.game.get_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK), 2);
        assert_eq!(p.game.get_u8(at::BUTTON_MASK_B_Y), 0x80);
    }

    #[test]
    fn desert_prayer_sets_the_complete_module_and_animation_contract() {
        let mut b = GameState::default();
        let mut game = Game::new(&mut b);
        let mut rt = Rt;
        game.set_u8(at::MAIN_MODULE_INDEX, 7);
        game.set_u8(at::LINK_CANT_CHANGE_DIRECTION, 0x80);
        game.set_u8(at::LINK_DIRECTION, 0xff);
        let mut p = Player {
            game: &mut game,
            runtime: &mut rt,
            applied_movement_to_camera: false,
        };
        p.link_perform_prayer();
        assert_eq!(
            (
                p.game.get_u8(at::SAVED_MODULE_FOR_MENU),
                p.game.get_u8(at::MAIN_MODULE_INDEX),
                p.game.get_u8(at::SUBMODULE_INDEX)
            ),
            (7, 14, 5)
        );
        assert_eq!(
            (
                p.game.get_u8(at::SOME_ANIMATION_TIMER),
                p.game.get_u8(at::LINK_STATE_BITS)
            ),
            (22, 2)
        );
        assert_eq!(
            (
                p.game.get_u8(at::SOUND_EFFECT_AMBIENT),
                p.game.get_u8(at::MUSIC_CONTROL)
            ),
            (17, 242)
        );
        assert_eq!(p.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION), 0x81);
        assert_eq!(p.game.get_u8(at::LINK_DIRECTION), 0xf0);
    }

    #[test]
    fn exiting_dash_uses_the_dash_countdown_not_the_sword_delay() {
        let mut b = GameState::default();
        let mut game = Game::new(&mut b);
        let mut rt = Rt;
        game.set_u8(at::LINK_COUNTDOWN_FOR_DASH, 15);
        game.set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, 7);
        let mut p = Player {
            game: &mut game,
            runtime: &mut rt,
            applied_movement_to_camera: false,
        };
        p.link_state_exiting_dash();
        assert_eq!(p.game.get_u8(at::LINK_COUNTDOWN_FOR_DASH), 16);
        assert_eq!(p.game.get_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK), 7);
    }

    #[test]
    fn horizontal_hop_selects_direction_from_signed_x_velocity() {
        let mut b = GameState::default();
        let mut game = Game::new(&mut b);
        let mut rt = Rt;
        game.set_player_actual_velocity_x(0xff);
        game.set_u8(at::LINK_ACTUAL_VEL_Z_MIRROR, 4);
        game.set_u8(at::LINK_Z_COORD_MIRROR, 0x20);
        let mut p = Player {
            game: &mut game,
            runtime: &mut rt,
            applied_movement_to_camera: false,
        };
        p.link_state_hopping_horizontally_ow();
        assert_eq!(p.game.get_u8(at::LINK_DIRECTION), 6);
        assert_eq!(p.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION), 0);
        assert_eq!(p.game.get_u8(at::DRAW_WATER_RIPPLES_OR_GRASS), 0);
    }

    #[test]
    fn upward_collision_snap_preserves_signed_c_integer_promotion() {
        let mut b = GameState::default();
        let mut game = Game::new(&mut b);
        let mut rt = Rt;
        game.set_player_y(0x0dca);
        game.set_u8(at::TILEDETECT_WHICH_Y_POS, 2);
        game.set_player_velocity_y(0xfe);
        let mut p = Player {
            game: &mut game,
            runtime: &mut rt,
            applied_movement_to_camera: false,
        };
        p.link_add_in_velocity_y_falling();
        assert_eq!(p.game.player().y(), 0x0dd0);
    }

    #[test]
    fn pending_sprite_damage_is_applied_before_player_dispatch() {
        let mut b = GameState::default();
        let mut game = Game::new(&mut b);
        let mut rt = Rt;
        game.set_u8(at::LINK_GIVE_DAMAGE, 8);
        game.set_player_health(0x88);
        game.set_player_action_state(22);
        let mut p = Player {
            game: &mut game,
            runtime: &mut rt,
            applied_movement_to_camera: false,
        };
        p.link_control_handler();
        assert_eq!(p.game.get_u8(at::LINK_GIVE_DAMAGE), 0);
        assert_eq!(p.game.player().health(), 0x80);
        assert_eq!(p.game.get_u8(at::COUNTDOWN_FOR_BLINK), 58);
        assert_eq!(p.game.get_u8(at::NUMBER_OF_TIMES_HURT_BY_SPRITES), 1);
    }

    #[test]
    fn recoil_do_while_shifts_twice_only_for_counter_one() {
        assert_eq!(recoil_z_velocity(36, 1), 9);
        assert_eq!(recoil_z_velocity(36, 2), 18);
        assert_eq!(recoil_z_velocity(36, 3), 18);
    }
}
