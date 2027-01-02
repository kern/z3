//! Player control, movement, items, and collision logic ported from `player.c`.
//!
//! Byte and word arithmetic is explicitly wrapping, as in the original.

mod camera;
mod collision;
mod falling;
mod hands;
mod hopping;
mod medallions;
mod setup;
mod states;
mod swimming;
mod sword;
mod tiles;
mod tools;
mod velocity;
mod walking;

use crate::features::*;
use crate::fields as at;
use crate::game::Game;
use crate::hero::Hero;
use crate::hero::names::*;
use crate::hero::swim_state::SwimAxis;
use crate::menus::maps::Maps;
use crate::overworld::returns::Checkpoint;
use crate::quest::{Celebration, MirroredFollower, SystemMessage};
use crate::rooms::tile_map::Tiles;
use crate::state::numbers::Amount;
use crate::words::tag;
use crate::words::{
    HALF_ROOM, ON_GROUND, OTHER_WORLD, ROOM_DOTS, ROOM_TILES, RULER_GONE, TILE, act, ambient,
    bottle, busy, button, doing, edge, effect, faces, ground, near, noise, opens, outdoors, scene,
    song, tool, towards, way,
};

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
    (value & points::CORNERS as u8).count_ones() as u8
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
        NONE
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
        (game.work().first as u8) != 0
    }
    fn lift_and_replace_tile(&mut self, _game: &mut Game<'_>, _indoors: bool) -> (u8, u16, u16) {
        (NONE, 0, 0)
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
    pub fn dungeon_handle_layer_change(&mut self) {
        self.game.hero_mut().collision_layer = 1;
        if self.game.room().inner_stairs.to_le_bytes()[0] == 0 {
            // One floor down.
            at::put_low(
                self.game.room().number.to_le_bytes()[0].wrapping_add(FLOOR_BELOW),
                &mut self.game.room_mut().number,
            );
        }
        if self.game.room().inner_stairs.to_le_bytes()[0] != 2 {
            self.game.hero_mut().layer = 1
        }
        self.game.hero_mut().changes_layer = 0;
        self.runtime.set_and_save_visited_quadrant_flags(self.game)
    }
    pub fn cache_camera_properties(&mut self) {
        let (camera, room, hero) = (self.game.camera(), self.game.room(), self.game.hero());
        let (down, across) = (&camera.bounds_y, &camera.bounds_x);
        self.game.returns_mut().checkpoint = Checkpoint {
            view_x: camera.back_x,
            view_y: camera.back_y,
            y: hero.y,
            x: hero.x,
            bounds: [down[0], down[2], across[0], across[2]],
            targets: camera.targets,
            follow_y: camera.follow_y_low,
            follow_x: camera.follow_x_low,
            is_wide: room.is_wide,
            is_tall: room.is_tall,
            quadrant_x: room.quadrant_x,
            quadrant_y: room.quadrant_y,
            facing: hero.facing,
            layer: hero.layer,
            collision_layer: hero.collision_layer,
            in_doorway: hero.in_doorway,
            floor: room.floor,
        };
    }
    pub fn check_ability_to_swim(&mut self) {
        if self.game.hero().looks_like_bunny == 0 && self.game.pack().flippers != 0 {
            return;
        }
        if self.game.hero_keeps_shape() {
            self.game.hero_mut().looks_like_bunny = 0
        }
        self.game.hero_mut().hidden = HIDDEN;
        self.game.scene_mut().step = if self.game.scene().indoors != 0 {
            busy::CLIMBS_OUT
        } else {
            outdoors::CLIMBS_OUT_OF_WATER
        }
    }
    pub fn link_main(&mut self) {
        self.game.hero_mut().previous_x = self.game.hero().x;
        self.game.hero_mut().previous_y = self.game.hero().y;
        self.game.cast_mut().are_paused = 0;
        if self.game.hero().is_held == 0 {
            self.link_control_handler()
        }
        self.handle_somaria_and_graves()
    }
    pub fn link_control_handler(&mut self) {
        let damage = self.game.amount(Amount::HeroDamage);
        if damage != 0 {
            if self.game.hero().wears_cape != 0 {
                self.game.hero_mut().damage = 0;
                self.game.hero_mut().recoil = 0;
                self.game.hero_mut().knocked_back_for = 0;
            } else if self.game.hero().untouchable == 0 {
                self.game.hero_mut().damage = 0;
                if self.game.ancilla(0).kind() == effect::BOOMERANG
                    && self.game.hero().action_step == 0
                    && self.game.hero().swing_delay != 0
                {
                    self.game.set_ancilla_kind(0, 0);
                    self.game.hero_mut().boomerang_is_out = 0;
                }
                if self.game.hero().blinks_for == 0 {
                    self.game.hero_mut().blinks_for = SAFE_FOR;
                }
                self.runtime.ancilla_sfx2_near(self.game, act::HURT);
                self.game.cast_mut().hits_on_hero = self.game.cast().hits_on_hero.wrapping_add(1);
                if self.game.lose_health(damage) == 0 {
                    self.game.returns_mut().covered.visible_layers =
                        self.game.display().visible_layers;
                    self.game.returns_mut().covered.blend_layers = self.game.display().blend_layers;
                    self.game.scene_mut().interrupted = self.game.scene().module;
                    self.game.scene_mut().module = scene::HERO_FAINTS;
                    self.game.scene_mut().step = 1;
                    self.game.hero_mut().blinks_for = 0;
                    self.game.set_amount(Amount::HealthRefill, 0);
                }
            }
        }
        if self.game.hero().action != 0 {
            self.player_check_handle_cape_stuff();
        }
        match self.game.hero().action {
            doing::STANDS => self.link_state_default(),
            doing::FALLS => self.link_state_pits(),
            doing::RECOILS | doing::HOPS => self.link_state_recoil(),
            doing::SPINS | doing::SPINS_FOR_JOY => self.link_state_spin_attack(),
            doing::SWIMS => self.player_handler_04_swimming(),
            doing::SLIDES => self.link_state_on_ice(),
            doing::SHOCKED => self.link_state_zapped(),
            doing::CASTS_ETHER => self.link_state_using_ether(),
            doing::CASTS_BOMBOS => self.link_state_using_bombos(),
            doing::CASTS_QUAKE => self.link_state_using_quake(),
            doing::HOPS_DOWN => self.link_hop_hopping_south_ow(),
            doing::HOPS_ACROSS => self.link_state_hopping_horizontally_ow(),
            doing::HOPS_UP_ASKEW => self.link_state_hopping_diagonally_up_ow(),
            doing::HOPS_DOWN_ASKEW => self.link_state_hopping_diagonally_down_ow(),
            doing::HOPS_AT_CORNER | doing::HOPS_AT_CORNER_TOO => self.link_state_0f(),
            doing::RUNS => self.link_state_dashing(),
            doing::STOPS_RUNNING => self.link_state_exiting_dash(),
            doing::PULLED_BY_HOOKSHOT => self.link_state_hookshotting(),
            doing::CHANGES_WORLDS => self.link_state_crossing_worlds(),
            doing::HOLDS_UP_ITEM => self.player_handler_15_hold_item(),
            doing::SLEEPS => self.link_state_sleeping(),
            doing::IS_BUNNY => self.player_handler_17_bunny(),
            doing::LIFTS_ROCK => self.link_state_holding_big_rock(),
            doing::LEARNS_ETHER => self.link_state_receiving_ether(),
            doing::LEARNS_BOMBOS => self.link_state_receiving_bombos(),
            doing::PRAYS => self.link_state_praying(),
            doing::IS_BUNNY_FOR_NOW => self.link_state_temporary_bunny(),
            doing::PULLS => self.link_state_tree_pull(),
            state => panic!("invalid player handler state {state}"),
        }
    }
}

#[cfg(test)]
mod tests;
