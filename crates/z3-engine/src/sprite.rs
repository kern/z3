//! Sprite, garnish, collision, spawning, and sprite-loading logic.
//!
//! This module is a bounds-checked Rust port of `c/src/sprite.c`.

use crate::characters::{
    DeathStart, HeartPlace, Parry, ShieldContact, Shock, SwordContact, Victory, WaterRule, props,
};
use crate::fields::{self as at, Field};
use crate::game_state::GameState;
use crate::groups::FILLED_SLOTS;
use crate::numbers::Amount;
use crate::sound::{SoundPort, SoundRequest};
#[cfg(test)]
use crate::sprite_state::layout::*;
use crate::sprite_state::{SpriteField, SpriteSlot};
use crate::velocity::VelocityByte;
use crate::{cel, game::Game};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PrepCelCoordsRet {
    pub x: u16,
    pub y: u16,
    pub r4: u8,
    pub flags: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SpriteHitBox {
    pub r0_xlo: u8,
    pub r8_xhi: u8,
    pub r1_ylo: u8,
    pub r9_yhi: u8,
    pub r2: u8,
    pub r3: u8,
    pub r4_spr_xlo: u8,
    pub r10_spr_xhi: u8,
    pub r5_spr_ylo: u8,
    pub r11_spr_yhi: u8,
    pub r6_spr_xsize: u8,
    pub r7_spr_ysize: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SpriteSpawnInfo {
    pub r0_x: u16,
    pub r2_y: u16,
    pub r4_z: u8,
    pub r5_overlord_x: u16,
    pub r7_overlord_y: u16,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrawMultipleData {
    pub x: i8,
    pub y: i8,
    pub char_flags: u16,
    pub ext: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ProjectSpeedRet {
    pub x: u8,
    pub y: u8,
    pub xdiff: u8,
    pub ydiff: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PairU8 {
    pub a: u8,
    pub b: u8,
}

pub trait SpriteHooks {
    /// Runs a visual effect that belongs to one of the quest's own characters.
    fn run_scene_garnish(&mut self, _game: &mut Game<'_>, _slot: usize, _effect: u8) {}
    /// Loads the starting properties of the sprite in this slot.
    fn load_sprite_properties(&mut self, _game: &mut Game<'_>, _slot: usize) {}
    /// Runs once when a sprite of this kind appears.
    fn prepare_sprite(&mut self, _game: &mut Game<'_>, _slot: usize, _kind: u8) {}
    /// Runs every frame while a sprite of this kind is active.
    fn run_sprite(&mut self, _game: &mut Game<'_>, _slot: usize, _kind: u8) {}
    /// Runs once for something found under a pot, bush or stone. Returns
    /// whether it is ready; the engine makes the rest last a while.
    fn uncover_sprite(&mut self, _game: &mut Game<'_>, _slot: usize, _kind: u8) -> bool {
        false
    }
    /// Starts the death of a character that has its own.
    fn begin_sprite_death(&mut self, _game: &mut Game<'_>, _slot: usize, _kind: u8) -> DeathStart {
        DeathStart::Ordinary
    }
    /// Runs as a dead character is about to drop its prize. Returns whether it
    /// turned into something else instead.
    fn finish_sprite_death(&mut self, _game: &mut Game<'_>, _slot: usize, _kind: u8) -> bool {
        false
    }
    fn garnish_alloc_limit(&mut self, _game: &mut Game<'_>, _limit: usize) -> Option<usize> {
        None
    }
    fn random_u8(&mut self, _game: &mut Game<'_>) -> u8 {
        0
    }
    fn ancilla_spawn_falling_prize(&mut self, _game: &mut Game<'_>, _item: u8) -> i32 {
        -1
    }
    fn tile_attribute(&mut self, _game: &mut Game<'_>, _floor: u8, _x: &mut u16, _y: u16) -> u8 {
        0
    }
    fn handle_indoor_camera_and_doors(&mut self, _game: &mut Game<'_>) {}
    fn link_cancel_dash(&mut self, _game: &mut Game<'_>) {}
    fn enhanced_features0(&self) -> u32 {
        0
    }
    fn sprite_prep_small_key(&mut self, _game: &mut Game<'_>, _slot: usize) {}
    fn throwable_scenery_flags(&self, _kind: u8) -> u8 {
        0
    }
    fn link_calculate_sfx_pan(&self, _game: &Game<'_>) -> u8 {
        0
    }
    fn sprite_sfx2_with_pan(&mut self, _game: &mut Game<'_>, _slot: usize, _sfx: u8) {}
    fn sprite_sfx3_with_pan(&mut self, _game: &mut Game<'_>, _slot: usize, _sfx: u8) {}
    fn link_receive_item(&mut self, _game: &mut Game<'_>, _item: u8, _method: u8) {}
    fn palette_load_shield(&mut self, _game: &mut Game<'_>) {}
    fn sprite_transmute_to_bomb(&mut self, _game: &mut Game<'_>, _slot: usize) {}
    fn sprite_draw_water_ripple(&mut self, _game: &mut Game<'_>, _slot: usize) {}
    fn dungeon_update_tilemap_with_common_tile(
        &mut self,
        _game: &mut Game<'_>,
        _x: u16,
        _y: u16,
        _tile: u8,
    ) {
    }
    fn overworld_sprite_data(&self, _game: &Game<'_>, _area: u16) -> &[u8] {
        &[]
    }
    fn dungeon_sprite_data(&self, _room: u16) -> &[u8] {
        &[]
    }
    fn sprite_prep_big_key_load_graphics(&mut self, _game: &mut Game<'_>, _slot: usize) {}
    fn sprite_prep_key_set_item_drop(&mut self, _game: &mut Game<'_>, _slot: usize) {}
    fn throwable_scenery_scatter_into_debris(&mut self, _game: &mut Game<'_>, _slot: usize) {}
    fn flame_draw(&mut self, _game: &mut Game<'_>, _slot: usize) {}
    fn prepare_dungeon_exit_from_boss_fight(&mut self, _game: &mut Game<'_>) {}
    fn sprite_spawn_poof_garnish(&mut self, _game: &mut Game<'_>, _slot: usize) {}
    fn handle_screen_flash(&mut self, _game: &mut Game<'_>) {}
    fn follower_main(&mut self, _game: &mut Game<'_>) {}
    fn ancilla_main(&mut self, _game: &mut Game<'_>) {}
    fn overlord_main(&mut self, _game: &mut Game<'_>) {}
}

pub struct Sprite<'a, 'h, H: SpriteHooks> {
    pub game: Game<'a>,
    pub hooks: &'h mut H,
}

/// Whether a character outside the working slots keeps a room or the screen
/// from being clear.
pub(crate) fn blocks_other_groups(game: &Game<'_>, on_screen: bool) -> bool {
    use crate::sprite_state::layout::*;
    game.any_in_other_groups(|group, slot| {
        let near = |low: Field, high: Field, camera: Field| {
            let position = u16::from_le_bytes([group.read(low + slot), group.read(high + slot)]);
            position.wrapping_sub(game.get_u16(camera)) < 256
        };
        group.state(slot) != 0
            && group.read(SPRITE_FLAGS4 + slot) & 0x40 == 0
            && (!on_screen
                || near(SPRITE_X_LO, SPRITE_X_HI, at::BACK_SCROLL_X)
                    && near(SPRITE_Y_LO, SPRITE_Y_HI, at::BACK_SCROLL_Y))
    })
}

impl<'a, 'h, H: SpriteHooks> Sprite<'a, 'h, H> {
    pub fn new(memory: &'a mut GameState, hooks: &'h mut H) -> Self {
        Self {
            game: Game::new(memory),
            hooks,
        }
    }
    pub fn r8(&self, address: Field) -> u8 {
        self.game.get_u8(address)
    }
    fn w8(&mut self, address: Field, value: u8) {
        self.game.set_u8(address, value);
    }
    pub fn r16(&self, address: Field) -> u16 {
        self.game.get_u16(address)
    }
    fn arr(&self, base: Field, slot: usize) -> u8 {
        self.r8(base + slot)
    }
    fn set_arr(&mut self, base: Field, slot: usize, value: u8) {
        self.w8(base + slot, value);
    }
    fn run_sprite_active_main(&mut self, slot: usize) {
        let kind = self.game.sprite(slot).kind();
        self.hooks.run_sprite(&mut self.game, slot, kind);
    }

    fn run_sprite_module_initialize(&mut self, slot: usize) {
        self.hooks.load_sprite_properties(&mut self.game, slot);
        self.game
            .set_sprite_state(slot, self.game.sprite(slot).state().wrapping_add(1));
        let kind = self.game.sprite(slot).kind();
        self.hooks.prepare_sprite(&mut self.game, slot, kind);
    }
    pub fn current_cel_index(&self) -> usize {
        cel::CelPointers::current_cursor(&self.game).index()
    }
    pub fn set_cel_plain(&mut self, index: usize, x: u16, y: u16, charnum: u8, flags: u8, big: u8) {
        cel::set_plain(&mut self.game, index, x as u8, y as u8, charnum, flags, big);
    }

    #[must_use]
    pub fn sprite_get_x(&self, slot: usize) -> u16 {
        self.game.sprite(slot).x()
    }
    #[must_use]
    pub fn sprite_get_y(&self, slot: usize) -> u16 {
        self.game.sprite(slot).y()
    }
    pub fn sprite_set_x(&mut self, slot: usize, value: u16) {
        self.game.set_sprite_x(slot, value);
    }
    pub fn sprite_set_y(&mut self, slot: usize, value: u16) {
        self.game.set_sprite_y(slot, value);
    }
    pub fn sprite_approach_target_speed(&mut self, slot: usize, x: u8, y: u8) {
        self.game.sprite_mut(slot).approach_velocity(x, y);
    }
    pub fn sprite_add_xy(&mut self, slot: usize, x: i16, y: i16) {
        self.sprite_set_x(slot, self.sprite_get_x(slot).wrapping_add_signed(x));
        self.sprite_set_y(slot, self.sprite_get_y(slot).wrapping_add_signed(y));
    }
    pub fn sprite_invert_xy_speeds(&mut self, slot: usize) {
        self.game.set_sprite_velocity_x(
            slot,
            VelocityByte::from_bits(self.game.sprite(slot).velocity_x())
                .negated()
                .bits(),
        );
        self.game.set_sprite_velocity_y(
            slot,
            VelocityByte::from_bits(self.game.sprite(slot).velocity_y())
                .negated()
                .bits(),
        );
    }
    pub fn sprite_invert_speed_xy(&mut self, slot: usize) {
        self.sprite_invert_xy_speeds(slot);
    }
    pub fn sprite_move_x(&mut self, slot: usize) {
        self.game.move_sprite_x(slot);
    }
    pub fn sprite_move_y(&mut self, slot: usize) {
        self.game.move_sprite_y(slot);
    }
    pub fn sprite_move_z(&mut self, slot: usize) {
        self.game.move_sprite_z(slot);
    }
    pub fn sprite_move_xy(&mut self, slot: usize) {
        self.sprite_move_x(slot);
        self.sprite_move_y(slot);
    }
    pub fn sprite_move_xyz(&mut self, slot: usize) {
        self.sprite_move_z(slot);
        self.sprite_move_x(slot);
        self.sprite_move_y(slot);
    }
    pub fn sprite_zero_velocity_xy(&mut self, slot: usize) {
        self.game.set_sprite_velocity_x(slot, 0);
        self.game.set_sprite_velocity_y(slot, 0);
    }
    pub fn sprite_halve_speed_xy(&mut self, slot: usize) {
        self.game.set_sprite_velocity_x(
            slot,
            VelocityByte::from_bits(self.game.sprite(slot).velocity_x())
                .arithmetic_half()
                .bits(),
        );
        self.game.set_sprite_velocity_y(
            slot,
            VelocityByte::from_bits(self.game.sprite(slot).velocity_y())
                .arithmetic_half()
                .bits(),
        );
    }
    pub fn sprite_bounce_off_wall(&mut self, slot: usize) {
        let collision = self.game.sprite(slot).wall_collision();
        if collision & 3 != 0 {
            self.game.set_sprite_velocity_x(
                slot,
                VelocityByte::from_bits(self.game.sprite(slot).velocity_x())
                    .negated()
                    .bits(),
            );
        }
        if collision & 12 != 0 {
            self.game.set_sprite_velocity_y(
                slot,
                VelocityByte::from_bits(self.game.sprite(slot).velocity_y())
                    .negated()
                    .bits(),
            );
        }
    }
    fn project_speed(right: PairU8, below: PairU8, mut velocity: u8) -> ProjectSpeedRet {
        if velocity == 0 {
            return ProjectSpeedRet::default();
        }
        let mut minor = (below.b as i8).unsigned_abs();
        let mut major = (right.b as i8).unsigned_abs();
        let mut swapped = false;
        if major < minor {
            core::mem::swap(&mut minor, &mut major);
            swapped = true;
        }
        let mut xvel = velocity;
        let mut yvel = 0u8;
        let mut accumulator = 0u8;
        loop {
            accumulator = accumulator.wrapping_add(minor);
            if accumulator >= major {
                accumulator = accumulator.wrapping_sub(major);
                yvel = yvel.wrapping_add(1);
            }
            velocity = velocity.wrapping_sub(1);
            if velocity == 0 {
                break;
            }
        }
        if swapped {
            core::mem::swap(&mut xvel, &mut yvel);
        }
        ProjectSpeedRet {
            x: if right.a != 0 {
                VelocityByte::from_bits(xvel).negated().bits()
            } else {
                xvel
            },
            y: if below.a != 0 {
                VelocityByte::from_bits(yvel).negated().bits()
            } else {
                yvel
            },
            xdiff: right.b,
            ydiff: below.b,
        }
    }
    pub fn sprite_is_right_of_location(&self, slot: usize, x: u16) -> PairU8 {
        let delta = x.wrapping_sub(self.sprite_get_x(slot));
        PairU8 {
            a: u8::from((delta as i16) < 0),
            b: delta as u8,
        }
    }
    pub fn sprite_is_below_location(&self, slot: usize, y: u16) -> PairU8 {
        let delta = y.wrapping_sub(self.sprite_get_y(slot));
        PairU8 {
            a: u8::from((delta as i16) < 0),
            b: delta as u8,
        }
    }
    pub fn sprite_is_right_of_link(&self, slot: usize) -> PairU8 {
        self.sprite_is_right_of_location(slot, self.game.get_u16(at::LINK_X_COORD))
    }
    pub fn sprite_is_below_link(&self, slot: usize) -> PairU8 {
        let t = i32::from(self.game.get_u8(at::LINK_Y_COORD)) + 8;
        let u = (t & 0xff) + i32::from(self.game.sprite(slot).z());
        let v = (u & 0xff) - i32::from(self.game.sprite(slot).y_low());
        let w = i32::from(self.game.get_u8(at::LINK_Y_COORD + 0x1))
            - i32::from(self.game.sprite(slot).y_high())
            - i32::from(v < 0);
        let high = (w & 0xff) + (t >> 8) + (u >> 8);
        PairU8 {
            a: u8::from(((high as u8) as i8) < 0),
            b: v as u8,
        }
    }
    pub fn sprite_project_speed_towards_link(&self, slot: usize, velocity: u8) -> ProjectSpeedRet {
        Self::project_speed(
            self.sprite_is_right_of_link(slot),
            self.sprite_is_below_link(slot),
            velocity,
        )
    }
    pub fn sprite_project_speed_towards_location(
        &self,
        slot: usize,
        x: u16,
        y: u16,
        velocity: u8,
    ) -> ProjectSpeedRet {
        Self::project_speed(
            self.sprite_is_right_of_location(slot, x),
            self.sprite_is_below_location(slot, y),
            velocity,
        )
    }
    pub fn sprite_apply_speed_towards_link(&mut self, slot: usize, velocity: u8) {
        let speed = self.sprite_project_speed_towards_link(slot, velocity);
        self.game.set_sprite_velocity_x(slot, speed.x);
        self.game.set_sprite_velocity_y(slot, speed.y);
    }
    pub fn sprite_direction_to_face_location(&mut self, slot: usize, x: u16, y: u16) -> u8 {
        let below = self.sprite_is_below_location(slot, y);
        let right = self.sprite_is_right_of_location(slot, x);
        let ym = (below.b as i8).unsigned_abs();
        self.game.set_u8(at::TMP_COUNTER, ym);
        let xm = (right.b as i8).unsigned_abs();
        if xm >= ym { right.a } else { below.a + 2 }
    }
    pub fn sprite_direction_to_face_link(&mut self, slot: usize) -> (u8, PairU8) {
        let below = self.sprite_is_below_link(slot);
        let right = self.sprite_is_right_of_link(slot);
        let ym = (below.b as i8).unsigned_abs();
        self.game.set_u8(at::TMP_COUNTER, ym);
        let xm = (right.b as i8).unsigned_abs();
        (
            if xm >= ym { right.a } else { below.a + 2 },
            PairU8 {
                a: right.b,
                b: below.b,
            },
        )
    }
    pub fn sprite_return_if_inactive(&self, slot: usize) -> bool {
        self.game.sprite(slot).state() != 9
            || self.game.get_u8(at::FLAG_UNK1) != 0
            || self.game.get_u8(at::SUBMODULE_INDEX) != 0
            || self.game.sprite(slot).deflection_bits() & 0x80 == 0
                && self.game.sprite(slot).pause() != 0
    }
    pub fn sprite_return_if_paused(&self, slot: usize) -> bool {
        self.game.get_u8(at::FLAG_UNK1) != 0
            || self.game.get_u8(at::SUBMODULE_INDEX) != 0
            || self.game.sprite(slot).deflection_bits() & 0x80 == 0
                && self.game.sprite(slot).pause() != 0
    }
    pub fn sprite_set_spawned_coordinates(&mut self, slot: usize, info: SpriteSpawnInfo) {
        self.sprite_set_x(slot, info.r0_x);
        self.sprite_set_y(slot, info.r2_y);
        self.game.set_sprite_z(slot, info.r4_z);
    }
    pub fn sprite_check_if_overlords_clear(&self) -> bool {
        self.game.controllers().room_clear()
    }
    pub fn sprite_check_if_room_is_clear(&self) -> bool {
        (0..16)
            .all(|i| self.game.sprite(i).state() == 0 || self.game.sprite(i).flags4() & 0x40 != 0)
            && self.sprite_check_if_overlords_clear()
            && !blocks_other_groups(&self.game, false)
    }
    pub fn sprite_check_if_screen_is_clear(&self) -> bool {
        (0..16).all(|i| {
            self.game.sprite(i).state() == 0
                || self.game.sprite(i).flags4() & 0x40 != 0
                || self
                    .sprite_get_x(i)
                    .wrapping_sub(self.game.get_u16(at::BACK_SCROLL_X))
                    >= 256
                || self
                    .sprite_get_y(i)
                    .wrapping_sub(self.game.get_u16(at::BACK_SCROLL_Y))
                    >= 256
        }) && self.sprite_check_if_overlords_clear()
            && !blocks_other_groups(&self.game, true)
    }
    pub fn sprite_check_if_link_is_busy(&self) -> bool {
        if self.game.get_u8(at::LINK_AUXILIARY_STATE)
            | self.game.get_u8(at::LINK_POSE_FOR_ITEM)
            | (self.game.get_u8(at::LINK_STATE_BITS) & 0x80)
            != 0
        {
            return true;
        }
        (0..5)
            .rev()
            .any(|slot| self.arr(at::ANCILLA_TYPE, slot) == 0x27)
    }
    pub fn sprite_track_body_to_head(&mut self, slot: usize) -> bool {
        let head = self.game.sprite(slot).head_direction();
        if head != self.game.sprite(slot).scratch_d() {
            if self.game.get_u8(at::FRAME_COUNTER) & 0x1f != 0 {
                return false;
            }
            if (head ^ self.game.sprite(slot).scratch_d()) & 2 == 0 {
                let direction = ((((slot as u8 ^ self.game.get_u8(at::FRAME_COUNTER)) >> 5) | 2)
                    & 3)
                    ^ (head & 2);
                self.game.set_sprite_scratch_d(slot, direction);
                return false;
            }
        }
        self.game.set_sprite_scratch_d(slot, head);
        true
    }

    pub fn sprite_show_message_minimal(&mut self) {
        self.game.set_u8(at::MENU_BLINK, 0);
        self.game.set_u8(at::MESSAGING_MODULE, 0);
        self.game.set_u8(at::SUBMODULE_INDEX, 2);
        self.game.set_u8(
            at::SAVED_MODULE_FOR_MENU,
            self.game.get_u8(at::MAIN_MODULE_INDEX),
        );
        self.game.set_u8(at::MAIN_MODULE_INDEX, 14);
    }

    pub fn sprite_show_message_unconditional(&mut self, message: u16) {
        self.game.set_u16(at::DIALOGUE_MESSAGE_INDEX, message);
        self.sprite_show_message_minimal();
        self.sprite_nullify_hookshot_drag();
        self.game.set_u8(at::LINK_SPEED_SETTING, 0);
        SpriteHooks::link_cancel_dash(self.hooks, &mut self.game);
        self.game.set_u8(at::LINK_AUXILIARY_STATE, 0);
        self.game.set_u8(at::LINK_INCAPACITATED_TIMER, 0);
        if self.game.get_u8(at::LINK_PLAYER_HANDLER_STATE) == 2 {
            self.game.set_u8(at::LINK_PLAYER_HANDLER_STATE, 0);
        }
    }
    /// Whether the hero touches someone, faces them and asks them something,
    /// and is free to listen. If so, the direction from them to the hero.
    pub fn sprite_is_asked(&mut self, slot: usize) -> Option<u8> {
        const FACING: [u8; 4] = [4, 6, 0, 2];
        if !self.sprite_check_damage_to_link_same_layer(slot)
            || self.sprite_check_if_link_is_busy()
            || self.game.get_u8(at::BUTTONS_PRESSED_2) & 0x80 == 0
            || self.game.sprite(slot).aux4_delay() != 0
            || self.game.get_u8(at::LINK_AUXILIARY_STATE) == 2
        {
            return None;
        }
        let direction = self.sprite_direction_to_face_link(slot).0;
        let faces = self.game.get_u8(at::LINK_DIRECTION_FACING) == FACING[usize::from(direction)];
        faces.then_some(direction)
    }

    pub fn sprite_show_solicited_message(&mut self, slot: usize, message: u16) -> u16 {
        self.game.set_u16(at::DIALOGUE_MESSAGE_INDEX, message);
        let Some(direction) = self.sprite_is_asked(slot) else {
            return u16::from(self.game.sprite(slot).scratch_d());
        };
        self.sprite_show_message_unconditional(message);
        self.game.set_sprite_aux4_delay(slot, 64);
        u16::from(direction) ^ 0x103
    }

    pub fn sprite_show_message_on_contact(&mut self, slot: usize, message: u16) -> u16 {
        self.game.set_u16(at::DIALOGUE_MESSAGE_INDEX, message);
        if !self.sprite_check_damage_to_link_same_layer(slot)
            || self.game.get_u8(at::LINK_AUXILIARY_STATE) == 2
        {
            return u16::from(self.game.sprite(slot).scratch_d());
        }
        self.sprite_show_message_unconditional(message);
        u16::from(self.sprite_direction_to_face_link(slot).0) ^ 0x103
    }

    pub fn sprite_tutorial_guard_show_message_on_contact(
        &mut self,
        slot: usize,
        message: u16,
    ) -> bool {
        self.game.set_u16(at::DIALOGUE_MESSAGE_INDEX, message);
        let flags2 = self.game.sprite(slot).flags2();
        let flags4 = self.game.sprite(slot).flags4();
        self.game.set_sprite_flags2(slot, 0x80);
        self.game.set_sprite_flags4(slot, 7);
        let result = self.sprite_check_damage_to_link_same_layer(slot);
        self.game.set_sprite_flags2(slot, flags2);
        self.game.set_sprite_flags4(slot, flags4);
        if result {
            self.sprite_nullify_hookshot_drag();
            self.game.set_u8(at::LINK_IS_RUNNING, 0);
            self.game.set_u8(at::LINK_SPEED_SETTING, 0);
            if self.game.get_u8(at::LINK_AUXILIARY_STATE) == 0 {
                self.sprite_show_message_minimal();
            }
        }
        result
    }
    pub fn sprite_get_16_bit_coords(&mut self, slot: usize) {
        self.game.set_u16(at::CUR_SPRITE_X, self.sprite_get_x(slot));
        self.game.set_u16(at::CUR_SPRITE_Y, self.sprite_get_y(slot));
    }
    pub fn sprite_prep_cel_coord_or_double_ret(
        &mut self,
        slot: usize,
        result: &mut PrepCelCoordsRet,
    ) -> bool {
        self.game.set_sprite_pause(slot, 0);
        let x = self
            .game
            .get_u16(at::CUR_SPRITE_X)
            .wrapping_sub(self.game.get_u16(at::BACK_SCROLL_X));
        let y = self
            .game
            .get_u16(at::CUR_SPRITE_Y)
            .wrapping_sub(self.game.get_u16(at::BACK_SCROLL_Y));
        self.game.set_u16(at::WORK, x);
        self.game.set_u16(
            at::WORK + 2,
            y.wrapping_sub(u16::from(self.game.sprite(slot).z())),
        );
        result.flags =
            self.game.sprite(slot).cel_flags() ^ self.game.sprite(slot).object_priority();
        result.r4 = 0;
        let extension = self.game.side_reach(0x40);
        let (above, below) = (self.game.reach_above(), self.game.reach_below());
        let out_of_bounds = x.wrapping_add(0x40 + extension) >= 0x170 + extension * 2
            || y.wrapping_add(0x40 + above) >= 0x170 + above + below
                && self.game.sprite(slot).flags4() & 0x20 == 0;
        if out_of_bounds {
            self.game
                .set_sprite_pause(slot, self.game.sprite(slot).pause().wrapping_add(1));
            if self.game.sprite(slot).deflection_bits() & 0x80 == 0 {
                self.sprite_kill_self(slot);
            }
        }
        result.x = self.game.get_u16(at::WORK);
        result.y = self.game.get_u16(at::WORK + 2);
        self.game.set_u8(at::DUNGMAP_VAR7, result.x as u8);
        self.game.set_u8(at::DUNGMAP_VAR7 + 0x1, result.y as u8);
        out_of_bounds
    }

    pub fn sprite_prep_cel_coord(&mut self, slot: usize, result: &mut PrepCelCoordsRet) {
        self.sprite_prep_cel_coord_or_double_ret(slot, result);
    }
    pub fn sprite_inactive_sprite(&mut self, slot: usize) {
        if self.game.get_u8(at::PLAYER_IS_INDOORS) == 0 {
            self.game.set_sprite_scratch_n_word(slot, 0xffff);
        } else {
            self.game.set_sprite_scratch_n(slot, 0xff);
        }
    }
    pub fn sprite_func3(&mut self, slot: usize) {
        self.game.set_sprite_state(slot, 6);
        self.game.set_sprite_main_delay(slot, 31);
        self.game.set_sprite_flags2(slot, 3);
    }
    pub fn sprite_func18(&mut self, slot: usize, new_type: u8) {
        self.game.set_sprite_kind(slot, new_type);
        self.sprite_prep_load_properties(slot);
        self.hooks.sprite_spawn_poof_garnish(&mut self.game, slot);
        self.game.set_u8(at::SOUND_EFFECT_2, 0);
        self.hooks.sprite_sfx3_with_pan(&mut self.game, slot, 0x32);
        self.game.set_sprite_hit_timer(slot, 0);
        self.game.set_sprite_damage(slot, 0);
    }
    pub fn sprite_hit_timer31(&mut self, slot: usize) {
        if self.game.amount(Amount::CharacterHealth(slot as u8)) <= self.hit_strength(slot)
            && let Some(message) = self
                .game
                .quest()
                .last_words(self.game.memory(), self.game.sprite(slot).kind())
        {
            self.game.set_u16(at::DIALOGUE_MESSAGE_INDEX, message);
            self.sprite_show_message_minimal();
        }
    }
    pub fn sprite_timers_and_cel(&mut self, slot: usize) {
        self.sprite_get_16_bit_coords(slot);
        let bytes = (self.game.sprite(slot).flags2() & 0x1f).wrapping_add(1) * 4;
        if self.game.get_u8(at::SORT_SPRITES_SETTING) != 0 {
            if self.game.sprite(slot).floor() != 0 {
                self.cel_allocate_from_region_f(bytes);
            } else {
                self.cel_allocate_from_region_d(bytes);
            }
        } else {
            self.cel_allocate_from_region_a(bytes);
        }
        if self.game.get_u8(at::SUBMODULE_INDEX) | self.game.get_u8(at::FLAG_UNK1) == 0 {
            self.game.sprite_mut(slot).tick_action_delays();
            let timer = self.game.sprite(slot).hit_timer() & 0x7f;
            if timer != 0 {
                if self.game.sprite(slot).state() >= 9 && timer == 31 {
                    self.sprite_hit_timer31(slot);
                } else if self.game.sprite(slot).state() >= 9 && timer == 24 {
                    self.sprite_segment_recoil(slot);
                }
                if self.game.sprite(slot).damage() < 251 {
                    self.game.set_sprite_object_priority(
                        slot,
                        self.game.sprite(slot).hit_timer().wrapping_mul(2) & 0xe,
                    );
                }
                self.game
                    .set_sprite_hit_timer(slot, self.game.sprite(slot).hit_timer().wrapping_sub(1));
            } else {
                self.game.set_sprite_hit_timer(slot, 0);
                self.game.set_sprite_object_priority(slot, 0);
            }
            self.game.sprite_mut(slot).tick_last_delay();
        }
        const PRIORITIES: [u8; 4] = [0x20, 0x10, 0x30, 0x30];
        let mut floor = self.game.get_u8(at::LINK_IS_ON_LOWER_LEVEL);
        if floor != 3 {
            floor = self.game.sprite(slot).floor();
        }
        self.game.set_sprite_object_priority(
            slot,
            self.game.sprite(slot).object_priority() & 0xcf | PRIORITIES[usize::from(floor)],
        );
    }
    pub fn sprite_execute_single(&mut self, slot: usize) {
        self.draw_near_character(slot);
        let state = self.game.sprite(slot).state();
        if state != 0 {
            self.sprite_timers_and_cel(slot);
        }
        match SPRITE_EXECUTE_SINGLE[usize::from(state)] {
            0 => self.sprite_inactive_sprite(slot),
            1 => self.sprite_module_fall1(slot),
            2 => self.sprite_module_poof(slot),
            3 => self.sprite_module_drown(slot),
            4 => self.sprite_module_explode(slot),
            5 => self.sprite_module_fall2(slot),
            6 => self.sprite_module_die(slot),
            7 => self.sprite_module_burn(slot),
            8 => self.run_sprite_module_initialize(slot),
            9 => self.run_sprite_active_main(slot),
            10 => self.sprite_module_carried(slot),
            11 => self.sprite_module_stunned(slot),
            _ => unreachable!("invalid sprite state"),
        }
    }

    pub fn execute_cached_sprites(&mut self) {
        if self.game.get_u8(at::PLAYER_IS_INDOORS) == 0
            || self.game.get_u8(at::SUBMODULE_INDEX) == 0
            || self.game.get_u8(at::SUBMODULE_INDEX) == 14
            || self.game.get_u8(at::ALT_SPRITES_FLAG) == 0
        {
            self.game.set_u8(at::ALT_SPRITES_FLAG, 0);
            return;
        }
        for slot in SpriteSlot::all().rev() {
            let slot = slot.index();
            self.game.set_u8(at::CUR_OBJECT_INDEX, slot as u8);
            if self.game.cached_sprite_present(slot) {
                self.uncache_and_execute_sprite(slot);
            }
        }
    }

    pub fn sprite_main(&mut self) {
        if self.game.get_u8(at::PLAYER_IS_INDOORS) == 0 {
            self.game.bytes_at_mut(at::ANCILLA_FLOOR, 5).fill(0);
            self.sprite_proximity_activation();
        }
        self.game.set_u8(
            at::IS_IN_DARK_WORLD,
            u8::from(self.game.world_state().world != 0),
        );
        if self.game.get_u8(at::SUBMODULE_INDEX) == 0 {
            self.game.set_u16(at::DRAG_PLAYER_X, 0);
            self.game.set_u16(at::DRAG_PLAYER_Y, 0);
        }
        self.cel_reset_region_bases();
        self.garnish_execute_upper_slots();
        let hero = [at::LINK_X_COORD, at::LINK_Y_COORD].map(|place| self.game.get_u16(place));
        self.game.draw_near(hero[0], hero[1]);
        self.hooks.follower_main(&mut self.game);
        self.game.stop_drawing_near();
        self.game.set_u8(
            at::HIT_FLASH_KIND,
            self.game.get_u8(at::FLAG_IS_SPRITE_TO_PICK_UP),
        );
        self.game.set_u8(at::FLAG_IS_SPRITE_TO_PICK_UP, 0);
        self.game.set_u8(at::DUNGMAP_VAR8 + 0x1, 0x80);
        let damage_timer = self.game.get_u8(at::SET_WHEN_DAMAGING_ENEMIES);
        self.game.set_u8(
            at::SET_WHEN_DAMAGING_ENEMIES,
            if damage_timer & 0x7f != 0 {
                damage_timer.wrapping_sub(1)
            } else {
                0
            },
        );
        self.game.set_u8(at::LIFT_BLOCKED, 0);
        self.game.set_u8(at::SWORD_RAISED_POSE, 0);
        self.game.set_u8(at::LINK_PREVENT_FROM_MOVING, 0);
        if self.game.get_u8(at::SPRITE_ALERT_FLAG) != 0 {
            self.game.set_u8(
                at::SPRITE_ALERT_FLAG,
                self.game.get_u8(at::SPRITE_ALERT_FLAG).wrapping_sub(1),
            );
        }
        self.hooks.ancilla_main(&mut self.game);
        self.hooks.overlord_main(&mut self.game);
        self.game.set_u8(at::BORROWED_ARROWS_GONE, 0);
        for slot in SpriteSlot::all().rev() {
            let slot = slot.index();
            self.game.set_u8(at::CUR_OBJECT_INDEX, slot as u8);
            self.sprite_execute_single(slot);
        }
        self.game.stop_drawing_near();
        self.garnish_execute_lower_slots();
        self.game.set_u8(at::CAMERA_STEP, 0);
        self.game.set_u8(at::CAMERA_STEP + 0x1, 0);
        self.execute_cached_sprites();
        self.game.stop_drawing_near();
        self.run_other_groups();
        if self.game.get_u8(at::LOAD_CHR_HALFSLOT_EVEN_ODD) != 0 {
            self.game.set_u8(
                at::LOADED_PICTURE_THEME,
                self.game.get_u8(at::LOAD_CHR_HALFSLOT_EVEN_ODD),
            );
        }
    }

    /// Runs the characters the original had no room for, each group with its
    /// own pictures.
    fn run_other_groups(&mut self) {
        for number in 1..self.game.group_count() {
            let cursor = self.game.picture_cursor();
            let group = self.game.enter_group(number);
            self.game.exchange_pictures(group);
            self.cel_reset_region_bases();
            for slot in SpriteSlot::all().rev() {
                self.game.set_u8(at::CUR_OBJECT_INDEX, slot.index() as u8);
                self.sprite_execute_single(slot.index());
            }
            self.execute_cached_sprites();
            self.game.stop_drawing_near();
            self.game.exchange_pictures(group);
            self.game.leave_group(group);
            self.game.restore_picture_cursor(&cursor);
        }
    }

    /// Does the same for every group of characters. The number is 0 for the
    /// one that is in the working slots now.
    fn in_every_group(&mut self, mut run: impl FnMut(&mut Self, usize)) {
        for number in 0..self.game.group_count() {
            let group = self.game.enter_group(number);
            run(self, number);
            self.game.leave_group(group);
        }
    }

    pub fn uncache_and_execute_sprite(&mut self, slot: usize) {
        let backup = self.game.activate_cached_sprite(slot);
        self.sprite_execute_single(slot);
        if self.game.sprite(slot).pause() != 0 {
            self.game.clear_cached_sprite(slot);
        }
        self.game.restore_sprite_transient(slot, backup);
    }
    pub fn sprite_prep_reset_properties(&mut self, slot: usize) {
        self.game.sprite_mut(slot).reset_transient();
    }
    pub fn sprite_prep_load_properties(&mut self, slot: usize) {
        self.sprite_prep_reset_properties(slot);
        let stats = self
            .game
            .quest()
            .sprite_stats(self.game.sprite(slot).kind());
        self.game.sprite_mut(slot).apply_initial_properties(stats);
        let kind = self.game.sprite(slot).kind();
        if let Some(health) = self.game.quest().character_health(kind) {
            assert!(
                health <= 0xff || self.game.memory().limits().is_some(),
                "a quest with this much health needs limits"
            );
            let amount = Amount::CharacterHealth(slot as u8);
            self.game.set_amount(amount, health);
        }
        let room = if self.game.get_u8(at::PLAYER_IS_INDOORS) != 0 {
            self.game.get_u8(at::DUNGEON_ROOM_INDEX2)
        } else {
            self.game.get_u8(at::OVERWORLD_AREA_INDEX)
        };
        self.game.set_sprite_room(slot, room);
    }
    pub fn sprite_prep_load_palette(&mut self, slot: usize) {
        let flags = self
            .game
            .quest()
            .sprite_stats(self.game.sprite(slot).kind())
            .flags3;
        self.game.set_sprite_flags3(slot, flags);
        self.game.set_sprite_cel_flags(slot, flags & 15);
    }
    pub fn cel_get_buffer_position(&mut self, number: u8, region: u8) -> u8 {
        self.allocate_cel_bytes(number, cel::CelRegion::from_legacy_selector(region))
    }
    fn allocate_cel_bytes(&mut self, number: u8, region: cel::CelRegion) -> u8 {
        cel::CelAllocator::new(&mut self.game)
            .allocate_bytes(region, number)
            .legacy_low_byte()
    }
    pub fn cel_allocate_from_region_a(&mut self, n: u8) -> u8 {
        self.allocate_cel_bytes(n, cel::CelRegion::A)
    }
    pub fn cel_allocate_from_region_b(&mut self, n: u8) -> u8 {
        self.allocate_cel_bytes(n, cel::CelRegion::B)
    }
    pub fn cel_allocate_from_region_c(&mut self, n: u8) -> u8 {
        self.allocate_cel_bytes(n, cel::CelRegion::C)
    }
    pub fn cel_allocate_from_region_d(&mut self, n: u8) -> u8 {
        self.allocate_cel_bytes(n, cel::CelRegion::D)
    }
    pub fn cel_allocate_from_region_e(&mut self, n: u8) -> u8 {
        self.allocate_cel_bytes(n, cel::CelRegion::E)
    }
    pub fn cel_allocate_from_region_f(&mut self, n: u8) -> u8 {
        self.allocate_cel_bytes(n, cel::CelRegion::F)
    }
    pub fn cel_reset_region_bases(&mut self) {
        cel::CelAllocator::new(&mut self.game).reset_region_bases();
    }
    pub fn sprite_convert_velocity_to_angle(mut x: u8, mut y: u8) -> u8 {
        const A: [u8; 32] = [
            0, 0, 1, 1, 1, 2, 2, 2, 0, 0, 15, 15, 15, 14, 14, 14, 8, 8, 7, 7, 7, 6, 6, 6, 8, 8, 9,
            9, 9, 10, 10, 10,
        ];
        const B: [u8; 32] = [
            4, 4, 3, 3, 3, 2, 2, 2, 12, 12, 13, 13, 13, 14, 14, 14, 4, 4, 5, 5, 5, 6, 6, 6, 12, 12,
            11, 11, 11, 10, 10, 10,
        ];
        let sign = usize::from((y >> 7) + (x >> 7) * 2) * 8;
        if (x as i8) < 0 {
            x = VelocityByte::from_bits(x).negated().bits();
        }
        if (y as i8) < 0 {
            y = VelocityByte::from_bits(y).negated().bits();
        }
        if x >= y {
            A[usize::from(y >> 2) + sign]
        } else {
            B[usize::from(x >> 2) + sign]
        }
    }
    pub fn sprite_apply_conveyor(&mut self, slot: usize, tile: u8) {
        if self.game.get_u8(at::FRAME_COUNTER) & 1 == 0 {
            return;
        }
        let i = usize::from(tile - 0x68);
        self.sprite_add_xy(slot, [0, 0, -1, 1][i], [-1, 1, 0, 0][i]);
    }
    pub fn sprite_func8(&mut self, slot: usize) {
        self.game.set_sprite_state(slot, 1);
        self.game.set_sprite_main_delay(slot, 0x1f);
        self.game.set_u8(at::SOUND_EFFECT_1, 0);
        self.hooks.sprite_sfx2_with_pan(&mut self.game, slot, 0x20);
    }

    pub fn sprite_func22(&mut self, slot: usize) {
        let sound = SoundRequest::at_world_x(&self.game, 0x28, self.sprite_get_x(slot));
        SoundPort::EffectsA.overwrite(&mut self.game, sound);
        self.game.set_sprite_state(slot, 3);
        self.game.set_sprite_main_delay(slot, 15);
        self.game.set_sprite_ai_state(slot, 0);
        self.hooks.random_u8(&mut self.game);
        self.game.set_sprite_flags2(slot, 3);
    }
    pub fn sprite_spawn_dynamically_ex(
        &mut self,
        parent: usize,
        kind: u8,
        info: &mut SpriteSpawnInfo,
        mut candidate: i32,
    ) -> i32 {
        while candidate >= 0 {
            let slot = candidate as usize;
            if self.game.sprite(slot).state() == 0 {
                self.game.set_sprite_kind(slot, kind);
                self.game.set_sprite_state(slot, 9);
                info.r0_x = self.sprite_get_x(parent);
                info.r2_y = self.sprite_get_y(parent);
                info.r4_z = self.game.sprite(parent).z();
                info.r5_overlord_x = u16::from(self.game.controller_x_low(parent))
                    | u16::from(self.game.controller_x_high(parent)) << 8;
                info.r7_overlord_y = u16::from(self.game.controller_y_low(parent))
                    | u16::from(self.game.controller_y_high(parent)) << 8;
                self.sprite_prep_load_properties(slot);
                if self.game.get_u8(at::PLAYER_IS_INDOORS) == 0 {
                    self.game.set_sprite_scratch_n_word(slot, 0xffff);
                } else {
                    self.game.set_sprite_scratch_n(slot, 0xff);
                }
                self.game
                    .set_sprite_floor(slot, self.game.sprite(parent).floor());
                self.game
                    .set_sprite_scratch_d(slot, self.game.sprite(parent).scratch_d());
                self.game.set_sprite_death_action(slot, 0);
                self.game.set_sprite_subtype(slot, 0);
                return candidate;
            }
            candidate -= 1;
        }
        -1
    }
    pub fn sprite_spawn_dynamically(
        &mut self,
        parent: usize,
        kind: u8,
        info: &mut SpriteSpawnInfo,
    ) -> i32 {
        self.sprite_spawn_dynamically_ex(parent, kind, info, 15)
    }
    pub fn sprite_kill_self(&mut self, slot: usize) {
        if self.game.sprite(slot).deflection_bits() & 0x40 == 0
            && self.game.get_u8(at::PLAYER_IS_INDOORS) != 0
        {
            return;
        }
        self.game.set_sprite_state(slot, 0);
        let block = self.game.sprite(slot).scratch_n_word();
        self.game.set_u8(at::WORK, block as u8);
        self.game
            .set_u16(at::WORK + 1, (block >> 3).wrapping_add(0xef80));
        if block != 0xffff {
            // A stale number past the end of the list goes on through what
            // follows, and then in the tiles waiting to be shown.
            const TO_THE_END: usize = 0x1080;
            let place = usize::from(block >> 3);
            let address = match place.checked_sub(TO_THE_END) {
                None => at::OUTDOOR_CHARACTERS_LOADED.unbounded() + place,
                Some(beyond) => at::TILE_STAGING + beyond,
            };
            self.game
                .set_u8(address, self.game.get_u8(address) & !(0x80 >> (block & 7)));
        }
        if self.game.get_u8(at::PLAYER_IS_INDOORS) == 0 {
            self.game.set_sprite_scratch_n_word(slot, 0xffff);
        } else {
            self.game.set_sprite_scratch_n(slot, 0xff);
        }
    }
    pub fn sprite_initialize_slots(&mut self) {
        self.in_every_group(|sprites, _| {
            for slot in SpriteSlot::all().rev() {
                let slot = slot.index();
                let state = sprites.game.sprite(slot).state();
                let kind = sprites.game.sprite(slot).kind();
                if state == 10 && !matches!(kind, props::SCENERY | props::FISH) {
                    sprites.game.set_u8(at::LINK_PICKING_THROW_STATE, 0);
                    sprites.game.set_u8(at::LINK_STATE_BITS, 0);
                    sprites.game.set_sprite_state(slot, 0);
                // C's state10 branch never falls through to room filtering, even
                // for its preserved EC/D2 kinds. Explicit original-C parity fix.
                } else if state != 10
                    && state != 0
                    && kind != props::PORTAL
                    && sprites.game.sprite(slot).room()
                        != sprites.game.get_u8(at::OVERWORLD_AREA_INDEX)
                {
                    sprites.game.set_sprite_state(slot, 0);
                }
            }
        });
        for slot in (0..8).rev() {
            if self.game.controller_kind(slot) != 0
                && self.game.controller_spawned_area(slot)
                    != self.game.get_u8(at::OVERWORLD_AREA_INDEX)
            {
                self.game.set_controller_kind(slot, 0);
            }
        }
    }
    pub fn sprite_initialize_mirror_portal(&mut self) {
        for slot in SpriteSlot::all().rev() {
            let slot = slot.index();
            if self.game.sprite(slot).state() != 0 && self.game.sprite(slot).kind() == props::PORTAL
            {
                self.game.set_sprite_state(slot, 0);
            }
        }
        let mut info = SpriteSpawnInfo::default();
        let spawned = self.sprite_spawn_dynamically(0xff, props::PORTAL, &mut info);
        let slot = if spawned < 0 { 0 } else { spawned as usize };
        self.sprite_set_x(
            slot,
            u16::from(self.arr(at::BIRD_TRAVEL_X_LO, 15))
                | u16::from(self.arr(at::BIRD_TRAVEL_X_HI, 15)) << 8,
        );
        self.sprite_set_y(
            slot,
            (u16::from(self.arr(at::BIRD_TRAVEL_Y_LO, 15))
                | u16::from(self.arr(at::BIRD_TRAVEL_Y_HI, 15)) << 8)
                .wrapping_add(8),
        );
        self.game.set_sprite_floor(slot, 0);
        self.game.set_sprite_ignore_projectile(slot, 1);
    }
    pub fn sprite_disable_all(&mut self) {
        self.in_every_group(|sprites, _| {
            for slot in SpriteSlot::all().rev() {
                let slot = slot.index();
                if sprites.game.sprite(slot).state() != 0
                    && (sprites.game.get_u8(at::PLAYER_IS_INDOORS) != 0
                        || sprites.game.sprite(slot).kind() != props::PORTAL)
                {
                    sprites.game.set_sprite_state(slot, 0);
                }
            }
        });
        for slot in (0..10).rev() {
            self.set_arr(at::ANCILLA_TYPE, slot, 0);
        }
        for address in [
            at::FLAG_IS_ANCILLA_TO_PICK_UP,
            at::SPRITE_LIMIT_INSTANCE,
            at::ROOM_ITEM_NUMBER,
            at::HIT_STREAK,
            at::BORROWED_ARROWS_LEFT,
            crate::garnish_state::ACTIVE_MARKER,
            at::TRAP_TRIGGERED,
            at::ACTIVATE_BOMB_TRAP_OVERLORD,
            at::INTRO_TIMES_PAL_FLASH,
            crate::garnish_state::SHARED_OVERWRITE_CURSOR,
            at::CHARACTER_LOAD_MARK,
            at::FLAG_BLOCK_LINK_MENU,
            at::BOULDERS_FALLING,
            at::LOADED_PICTURE_THEME,
            at::IS_ARCHER_OR_SHOVEL_GAME,
        ] {
            self.game.set_u8(address, 0);
        }
        self.game.clear_controller_kinds_reverse();
        for slot in (0..30).rev() {
            self.game.set_garnish_kind(slot, 0);
        }
    }
    pub fn sprite_reset_all_no_disable(&mut self) {
        for address in [
            at::ANIMALS_LEAVING,
            at::SPRITE_ALERT_FLAG,
            at::BOULDERS_FALLING,
            at::SWITCH_ACTIVATION,
            at::LOADED_PICTURE_THEME,
            at::SPRITE_LIMIT_INSTANCE,
            at::SORT_SPRITES_SETTING,
        ] {
            self.game.set_u8(address, 0);
        }
        if !self
            .game
            .quest()
            .bomb_follower(self.game.get_u8(at::FOLLOWER_INDICATOR))
        {
            self.game.set_u8(at::SUPER_BOMB_INDICATOR_UNK2, 0xfe);
        }
        self.in_every_group(|sprites, _| {
            sprites
                .game
                .bytes_at_mut(at::SPRITE_WHERE_IN_ROOM, 0x1000)
                .fill(0)
        });
        self.game
            .bytes_at_mut(at::OVERWORLD_SPRITE_WAS_LOADED, 0x200)
            .fill(0);
        self.game
            .bytes_at_mut(at::DUNGEON_ROOM_HISTORY, 8)
            .fill(0xff);
    }
    pub fn sprite_reset_all(&mut self) {
        self.sprite_disable_all();
        self.sprite_reset_all_no_disable();
    }
    pub fn sprite_manually_set_death_flag_uw(&mut self, slot: usize) {
        if self.game.get_u8(at::PLAYER_IS_INDOORS) == 0
            || self.game.sprite(slot).deflection_bits() & 1 != 0
            || (self.game.sprite(slot).scratch_n() as i8) < 0
        {
            return;
        }
        let address =
            at::SPRITE_WHERE_IN_ROOM + usize::from(self.game.get_u16(at::DUNGEON_ROOM_INDEX2)) * 2;
        self.game.set_u16(
            address,
            self.game.get_u16(address) | 1u16 << self.game.sprite(slot).scratch_n(),
        );
    }
    pub fn dungeon_load_single_sprite(&mut self, slot: usize, source: &[u8]) -> usize {
        let y = source[0];
        let x = source[1];
        let kind = source[2];
        if kind == props::KEY && matches!(y, 0xfe | 0xfd) {
            let previous = slot.wrapping_sub(1);
            self.game
                .set_sprite_death_action(previous, if y == 0xfe { 1 } else { 2 });
            return previous;
        }
        if kind != props::KEY && x >= 0xe0 {
            self.dungeon_load_single_overlord(source);
            return slot.wrapping_sub(1);
        }
        let room = usize::from(self.game.get_u16(at::DUNGEON_ROOM_INDEX2));
        if self.game.quest().sprite_stats(kind).deflection_bits & 1 == 0
            && self.game.get_u16(at::SPRITE_WHERE_IN_ROOM + room * 2) & (1u16 << slot) != 0
        {
            return slot;
        }
        self.game.set_sprite_state(slot, 8);
        self.game.set_u8(at::TMP_COUNTER, y);
        self.game.set_sprite_floor(slot, y >> 7);
        self.sprite_set_y(
            slot,
            (u16::from(y) << 4 & 0x1ff)
                .wrapping_add(u16::from(self.game.get_u8(at::ROOM_ORIGIN_Y_HIGH)) << 8),
        );
        self.game.set_u8(at::CHARACTER_TEMP, x);
        self.sprite_set_x(
            slot,
            (u16::from(x) << 4 & 0x1ff)
                .wrapping_add(u16::from(self.game.get_u8(at::ROOM_ORIGIN_X_HIGH)) << 8),
        );
        self.game.set_sprite_kind(slot, kind);
        self.game.set_u8(
            at::TMP_COUNTER,
            (self.game.get_u8(at::TMP_COUNTER) & 0x60) >> 2,
        );
        self.game.set_sprite_subtype(
            slot,
            self.game.get_u8(at::TMP_COUNTER) | self.game.get_u8(at::CHARACTER_TEMP) >> 5,
        );
        self.game.set_sprite_scratch_n(slot, slot as u8);
        self.game.set_sprite_death_action(slot, 0);
        slot
    }

    pub fn dungeon_load_single_overlord(&mut self, source: &[u8]) {
        let Some(slot) = self.alloc_overlord() else {
            return;
        };
        let y = source[0];
        let x = source[1];
        let kind = source[2];
        self.game.set_controller_kind(slot, kind);
        self.game.set_controller_floor(slot, y >> 7);
        let ypos = (u16::from(y) << 4 & 0x1ff)
            .wrapping_add(u16::from(self.game.get_u8(at::ROOM_ORIGIN_Y_HIGH)) << 8);
        self.game.set_controller_y_low(slot, ypos as u8);
        self.game.set_controller_y_high(slot, (ypos >> 8) as u8);
        let xpos = (u16::from(x) << 4 & 0x1ff)
            .wrapping_add(u16::from(self.game.get_u8(at::ROOM_ORIGIN_X_HIGH)) << 8);
        self.game.set_controller_x_low(slot, xpos as u8);
        self.game.set_controller_x_high(slot, (xpos >> 8) as u8);
        self.game
            .set_controller_spawned_area(slot, self.game.get_u8(at::OVERWORLD_AREA_INDEX));
        self.game.set_controller_scratch_a(slot, 0);
        self.game.set_controller_scratch_c(slot, 0);
        let start = self.game.quest().overlord_start(kind);
        self.game.set_controller_timer(slot, start.timer);
        self.game.set_controller_x_low(
            slot,
            self.game
                .controller_x_low(slot)
                .wrapping_add_signed(start.indoor_x),
        );
    }

    pub fn dungeon_cache_trans_sprites(&mut self) {
        if self.game.get_u8(at::PLAYER_IS_INDOORS) == 0 {
            return;
        }
        self.game.set_u8(
            at::ALT_SPRITES_FLAG,
            self.game.get_u8(at::PLAYER_IS_INDOORS),
        );
        self.in_every_group(|sprites, _| {
            for slot in SpriteSlot::all().rev() {
                sprites.game.cache_sprite_for_transition(slot.index());
            }
        });
    }

    pub fn dungeon_load_sprites(&mut self) {
        let room = self.game.get_u16(at::DUNGEON_ROOM_INDEX2);
        self.game
            .set_u8(at::ROOM_ORIGIN_Y_HIGH, ((room >> 3) as u8) & 0xfe);
        self.game
            .set_u8(at::ROOM_ORIGIN_X_HIGH, ((room as u8) & 0x0f) << 1);
        let source = self.hooks.dungeon_sprite_data(room).to_vec();
        if source.is_empty() {
            return;
        }
        self.game.set_u8(at::SORT_SPRITES_SETTING, source[0]);
        let mut slot = 0usize;
        let last = self.game.group_count() - 1;
        let mut group = self.game.enter_group(0);
        let mut number = 0;
        for entry in source[1..].as_chunks::<3>().0.iter() {
            if entry[0] == 0xff {
                break;
            }
            // Marks what the character before it carries.
            let is_note = entry[2] == 0xe4 && matches!(entry[0], 0xfe | 0xfd);
            let room = if number < last { FILLED_SLOTS } else { 16 };
            if last > 0 && slot == room && !is_note {
                if number == last {
                    break;
                }
                self.game.leave_group(group);
                number += 1;
                group = self.game.enter_group(number);
                slot = 0;
            }
            slot = self.dungeon_load_single_sprite(slot, entry).wrapping_add(1);
        }
        self.game.leave_group(group);
    }

    pub fn dungeon_reset_sprites(&mut self) {
        self.dungeon_cache_trans_sprites();
        self.game.set_u8(at::LINK_PICKING_THROW_STATE, 0);
        self.game.set_u8(at::LINK_STATE_BITS, 0);
        self.sprite_disable_all();
        self.game.set_u16(at::SPRCOLL_X_SIZE, 0xffff);
        self.game.set_u16(at::SPRCOLL_Y_SIZE, 0xffff);
        let room = self.game.get_u16(at::DUNGEON_ROOM_INDEX2);
        let found =
            (0..4).any(|index| self.game.get_u16(at::DUNGEON_ROOM_HISTORY + index * 2) == room);
        if !found {
            let evicted = self.game.get_u16(at::DUNGEON_ROOM_HISTORY + 0x6);
            self.game.set_u16(
                at::DUNGEON_ROOM_HISTORY + 0x6,
                self.game.get_u16(at::DUNGEON_ROOM_HISTORY + 0x4),
            );
            self.game.set_u16(
                at::DUNGEON_ROOM_HISTORY + 0x4,
                self.game.get_u16(at::DUNGEON_ROOM_HISTORY + 0x2),
            );
            self.game.set_u16(
                at::DUNGEON_ROOM_HISTORY + 0x2,
                self.game.get_u16(at::DUNGEON_ROOM_HISTORY),
            );
            self.game.set_u16(at::DUNGEON_ROOM_HISTORY, room);
            if evicted != 0xffff {
                self.in_every_group(|sprites, _| {
                    sprites
                        .game
                        .set_u16(at::SPRITE_WHERE_IN_ROOM + usize::from(evicted) * 2, 0);
                });
            }
        }
        self.dungeon_load_sprites();
    }

    pub fn sprite_spawn_secret(&mut self, slot: usize) {
        if self.game.get_u8(at::PLAYER_IS_INDOORS) == 0
            && self.game.memory().current_land().is_none()
            && self.hooks.random_u8(&mut self.game) & 8 != 0
        {
            return;
        }
        let mut secret = self.game.get_u8(at::DUNG_SECRETS_UNK1);
        if secret == 0 {
            return;
        }
        if secret == 4 {
            secret = 19 + (self.hooks.random_u8(&mut self.game) & 3);
        }
        let find = self.game.quest().hidden_find(secret);
        let kind = find.kind;
        if kind == 0 {
            return;
        }
        let mut info = SpriteSpawnInfo::default();
        let spawned = self.sprite_spawn_dynamically(slot, kind, &mut info);
        if spawned < 0 {
            return;
        }
        let spawned = spawned as usize;
        self.game.set_sprite_ai_state(spawned, find.ai_state);
        self.game
            .set_sprite_ignore_projectile(spawned, find.ignores_projectiles);
        self.game.set_sprite_velocity_z(spawned, find.rise);
        self.sprite_set_x(spawned, info.r0_x.wrapping_add(u16::from(find.x_offset)));
        self.sprite_set_y(spawned, info.r2_y);
        self.game.set_sprite_z(spawned, info.r4_z);
        self.game.set_sprite_graphics(spawned, 0);
        self.game.set_sprite_aux4_delay(spawned, 32);
        self.game.set_sprite_aux2_delay(spawned, 48);
        if kind == props::KEY {
            self.hooks.sprite_prep_small_key(&mut self.game, spawned);
        }
        if !self.hooks.uncover_sprite(&mut self.game, spawned, kind) {
            self.game.set_sprite_stunned(spawned, 0xff);
        }
    }

    pub fn sprite_spawn_throwable_terrain_silently(&mut self, what: u8, x: u16, y: u16) -> i32 {
        let Some(slot) = self
            .game
            .sprites()
            .find_inactive_rev()
            .map(SpriteSlot::index)
        else {
            return -1;
        };
        self.game.set_sprite_state(slot, 10);
        self.game.set_sprite_kind(slot, props::SCENERY);
        self.sprite_set_x(slot, x);
        self.sprite_set_y(slot, y);
        self.sprite_prep_load_properties(slot);
        self.game
            .set_sprite_floor(slot, self.game.get_u8(at::LINK_IS_ON_LOWER_LEVEL));
        self.game.set_sprite_scratch_c(slot, what);
        if what >= 6 {
            self.game.set_sprite_flags2(slot, 0xa6);
        }
        let mut flags = self.hooks.throwable_scenery_flags(what);
        if what == 2 && self.game.get_u8(at::PLAYER_IS_INDOORS) != 0 {
            self.game.set_sprite_cel_flags(slot, 0x80);
            flags = 0x50;
        }
        self.game.set_sprite_cel_flags(slot, flags);
        self.game.set_sprite_unknown4(slot, 9);
        self.game.set_u8(at::FLAG_IS_SPRITE_TO_PICK_UP, 2);
        self.game.set_u8(at::HIT_FLASH_KIND, 2);
        self.game.set_sprite_main_delay(slot, 16);
        self.game
            .set_sprite_floor(slot, self.game.get_u8(at::LINK_IS_ON_LOWER_LEVEL));
        self.game.set_sprite_graphics(slot, 0);
        if self.game.get_u8(at::DUNG_SECRETS_UNK1) != 0xff {
            if self.game.get_u8(at::DUNG_SECRETS_UNK1) | self.game.get_u8(at::PLAYER_IS_INDOORS)
                == 0
                && self.game.sprite(slot).scratch_c().wrapping_sub(2) < 2
            {
                self.overworld_substitute_alternate_secret();
            }
            if self.game.get_u16(at::DUNG_SECRETS_UNK1) & 0x80 != 0 {
                self.game
                    .set_sprite_graphics(slot, self.game.get_u8(at::DUNG_SECRETS_UNK1) & 0x7f);
                self.game.set_u8(at::DUNG_SECRETS_UNK1, 0);
            }
            self.sprite_spawn_secret(slot);
        }
        slot as i32
    }

    pub fn sprite_spawn_throwable_terrain(&mut self, what: u8, x: u16, y: u16) {
        let sound = self.hooks.link_calculate_sfx_pan(&self.game) | 29;
        self.game.set_u8(at::SOUND_EFFECT_1, sound);
        self.sprite_spawn_throwable_terrain_silently(what, x, y);
    }

    pub fn sprite_spawn_immediately_smashed_terrain(&mut self, what: u8, x: u16, y: u16) {
        let pickup = self.game.get_u8(at::FLAG_IS_SPRITE_TO_PICK_UP);
        let cached_pickup = self.game.get_u8(at::HIT_FLASH_KIND);
        let slot = self.sprite_spawn_throwable_terrain_silently(what, x, y);
        if slot >= 0 {
            self.throwable_scenery_transmute_to_debris(slot as usize);
        }
        self.game.set_u8(at::HIT_FLASH_KIND, cached_pickup);
        self.game.set_u8(at::FLAG_IS_SPRITE_TO_PICK_UP, pickup);
    }

    pub fn sprite_schedule_for_breakage(&mut self, slot: usize) {
        self.game.set_sprite_main_delay(slot, 31);
        self.game.set_sprite_state(slot, 6);
        self.game
            .set_sprite_flags2(slot, self.game.sprite(slot).flags2().wrapping_add(4));
    }

    pub fn throwable_scenery_transmute_to_debris(&mut self, slot: usize) {
        let graphics = self.game.sprite(slot).graphics();
        if graphics != 0 {
            self.game.set_u8(at::DUNG_SECRETS_UNK1, graphics);
            self.sprite_spawn_secret(slot);
            self.game.set_u8(at::DUNG_SECRETS_UNK1, 0);
        }
        let kind = if self.game.get_u8(at::PLAYER_IS_INDOORS) != 0 {
            0
        } else {
            self.game.sprite(slot).scratch_c()
        };
        self.game.set_u8(at::SOUND_EFFECT_1, 0);
        self.hooks
            .sprite_sfx2_with_pan(&mut self.game, slot, SPRITE_FUNC21_SFX[usize::from(kind)]);
        self.sprite_schedule_for_breakage(slot);
    }

    pub fn throwable_scenery_transmute_if_valid(&mut self, slot: usize) {
        if self.game.sprite(slot).kind() == props::SCENERY {
            self.game.set_u8(at::REPULSESPARK_TIMER, 0);
            self.throwable_scenery_transmute_to_debris(slot);
        }
    }

    pub fn sprite_apply_ricochet(&mut self, slot: usize) {
        self.sprite_invert_xy_speeds(slot);
        self.sprite_halve_speed_xy(slot);
        self.throwable_scenery_transmute_if_valid(slot);
    }

    pub fn sprite_spawn_leaping_fish(&mut self, slot: usize) {
        let mut info = SpriteSpawnInfo::default();
        let spawned = self.sprite_spawn_dynamically(slot, props::FISH, &mut info);
        if spawned < 0 {
            return;
        }
        let spawned = spawned as usize;
        self.sprite_set_spawned_coordinates(spawned, info);
        self.game.set_sprite_ai_state(spawned, 2);
        self.game.set_sprite_main_delay(spawned, 48);
        if self.game.sprite(slot).kind() == props::FISH {
            self.game.set_sprite_scratch_a(spawned, props::FISH);
        }
    }

    pub fn sprite_garnish_spawn_sparkle_limited(&mut self, slot: usize, x: u16, y: u16) {
        self.sprite_spawn_simple_sparkle_garnish_ex(slot, x, y, 14);
    }

    pub fn sprite_garnish_spawn_sparkle(&mut self, slot: usize, x: u16, y: u16) -> i32 {
        self.sprite_spawn_simple_sparkle_garnish_ex(slot, x, y, 29)
    }

    pub fn sprite_stunned_main_func1(&mut self, slot: usize) {
        self.run_sprite_active_main(slot);
        if self.game.sprite(slot).unknown5() != 0 {
            if self.game.sprite(slot).main_delay() < 32 {
                self.game
                    .set_sprite_cel_flags(slot, self.game.sprite(slot).cel_flags() & 0xf1 | 4);
            }
            let timer = self.game.sprite(slot).main_delay();
            let t = (((slot as u8) << 4) ^ self.game.get_u8(at::FRAME_COUNTER))
                | self.game.get_u8(at::SUBMODULE_INDEX);
            if t & SPRITE_STUNNED_MAIN_FUNC1_MASKS[usize::from(timer >> 4)] != 0 {
                return;
            }
            let x = SPARKLE_GARNISH_XY[usize::from(self.hooks.random_u8(&mut self.game) & 3)] as i16
                as u16;
            let y = SPARKLE_GARNISH_XY[usize::from(self.hooks.random_u8(&mut self.game) & 3)] as i16
                as u16;
            self.sprite_garnish_spawn_sparkle(slot, x, y);
        } else {
            if self.game.get_u8(at::FRAME_COUNTER) & 1 != 0
                || self.game.get_u8(at::SUBMODULE_INDEX) != 0
                || self.game.get_u8(at::FLAG_UNK1) != 0
            {
                return;
            }
            let timer = self.game.sprite(slot).stunned();
            if timer != 0 {
                self.game.set_sprite_stunned(slot, timer.wrapping_sub(1));
                if timer < 0x38 {
                    self.game
                        .set_sprite_velocity_x(slot, if timer & 1 != 0 { 0xf8 } else { 8 });
                    self.sprite_move_x(slot);
                }
                return;
            }
            self.game.set_sprite_state(slot, 9);
            self.game.set_sprite_recoil_x(slot, 0);
            self.game.set_sprite_recoil_y(slot, 0);
        }
    }

    pub fn sprite_module_carried(&mut self, slot: usize) {
        self.game
            .set_sprite_room(slot, self.game.get_u16(at::OVERWORLD_AREA_INDEX) as u8);
        if self.game.sprite(slot).unknown3() != 3 {
            if self.game.sprite(slot).main_delay() == 0 {
                self.game.set_sprite_main_delay(
                    slot,
                    if self.game.sprite(slot).scratch_c() == 6 {
                        8
                    } else {
                        4
                    },
                );
                self.game
                    .set_sprite_unknown3(slot, self.game.sprite(slot).unknown3().wrapping_add(1));
            }
        } else {
            self.game
                .set_sprite_flags3(slot, self.game.sprite(slot).flags3() & !0x10);
        }
        let timer = self.game.sprite(slot).aux4_delay().wrapping_sub(1);
        let shake = u8::from(timer < 63 && timer & 2 != 0);
        let index = usize::from(self.game.get_u8(at::LINK_DIRECTION_FACING)) * 2
            + usize::from(self.game.sprite(slot).unknown3());
        let offset = SPRITE_HELD_X[index] as u8;
        let t0 = u16::from(self.game.get_u16(at::LINK_X_COORD) as u8) + u16::from(offset);
        let t1 = u16::from(t0 as u8) + ((t0 >> 8) & 1) + u16::from(shake);
        let t2 = u16::from((self.game.get_u16(at::LINK_X_COORD) >> 8) as u8)
            + ((t1 >> 8) & 1)
            + ((t0 >> 8) & 1)
            + u16::from((i16::from(SPRITE_HELD_X[index]) >> 8) as u8);
        self.game.set_sprite_x_low(slot, t1 as u8);
        self.game.set_sprite_x_high(slot, t2 as u8);
        self.game.set_sprite_z(slot, SPRITE_HELD_Z[index]);
        let animation = usize::from(if self.game.get_u8(at::LINK_ANIMATION_STEPS) < 6 {
            self.game.get_u8(at::LINK_ANIMATION_STEPS)
        } else {
            0
        });
        let z = self
            .game
            .get_u16(at::LINK_Z_COORD)
            .wrapping_add(1)
            .wrapping_add(u16::from(SPRITE_HELD_Z_FOR_FRAME[animation]));
        self.sprite_set_y(
            slot,
            self.game
                .get_u16(at::LINK_Y_COORD)
                .wrapping_add(8)
                .wrapping_sub(z),
        );
        self.game
            .set_sprite_floor(slot, self.game.get_u8(at::LINK_IS_ON_LOWER_LEVEL) & 1);
        self.carried_sprite_check_for_throw(slot);
        self.sprite_get_16_bit_coords(slot);
        if self.game.sprite(slot).unknown4() != 11 {
            self.run_sprite_active_main(slot);
            if self.game.sprite(slot).aux4_delay() == 1 {
                self.game.set_sprite_state(slot, 9);
                self.game.set_sprite_scratch_b(slot, 0);
                self.game.set_sprite_aux4_delay(slot, 96);
                self.game.set_sprite_velocity_z(slot, 32);
                self.game
                    .set_sprite_flags3(slot, self.game.sprite(slot).flags3() | 0x10);
                self.game.set_u8(at::LINK_PICKING_THROW_STATE, 2);
            }
        } else {
            self.sprite_stunned_main_func1(slot);
        }
    }

    pub fn carried_sprite_check_for_throw(&mut self, slot: usize) {
        if self.game.get_u8(at::MAIN_MODULE_INDEX) == 14 {
            return;
        }
        if self.game.get_u8(at::PLAYER_NEAR_PIT_STATE) != 2 {
            let busy = (self.game.get_u8(at::LINK_AUXILIARY_STATE) & 1)
                | self.game.get_u8(at::LINK_IS_IN_DEEP_WATER)
                | self.game.get_u8(at::LINK_IS_BUNNY_MIRROR)
                | self.game.get_u8(at::LINK_POSE_FOR_ITEM)
                | if self.game.get_u8(at::LINK_DISABLE_SPRITE_DAMAGE) != 0 {
                    0
                } else {
                    self.game.get_u8(at::LINK_INCAPACITATED_TIMER)
                };
            if busy == 0 {
                if self.game.sprite(slot).unknown3() != 3
                    || (self.game.get_u8(at::BUTTONS_PRESSED)
                        | self.game.get_u8(at::BUTTONS_PRESSED_2))
                        & 0x80
                        == 0
                {
                    return;
                }
                self.game.set_u8(
                    at::BUTTONS_PRESSED_2,
                    self.game.get_u8(at::BUTTONS_PRESSED_2) & 0x7f,
                );
            }
        }
        self.hooks.sprite_sfx3_with_pan(&mut self.game, slot, 0x13);
        self.game.set_u8(at::LINK_PICKING_THROW_STATE, 2);
        self.game
            .set_sprite_state(slot, self.game.sprite(slot).unknown4());
        self.game.set_sprite_velocity_z(slot, 0);
        self.game.set_sprite_unknown3(slot, 0);
        let stats = self
            .game
            .quest()
            .sprite_stats(self.game.sprite(slot).kind());
        self.game.set_sprite_flags3(
            slot,
            (self.game.sprite(slot).flags3() & !0x10) | (stats.flags3 & 0x10),
        );
        let direction = usize::from(self.game.get_u8(at::LINK_DIRECTION_FACING) >> 1);
        self.game
            .set_sprite_velocity_x(slot, SPRITE_HELD_THROW_X_VEL[direction] as u8);
        self.game
            .set_sprite_velocity_y(slot, SPRITE_HELD_THROW_Y_VEL[direction] as u8);
        self.game
            .set_sprite_velocity_z(slot, SPRITE_HELD_THROW_Z_VEL[direction]);
        self.game.set_sprite_aux4_delay(slot, 0);
    }

    pub fn sprite_module_stunned(&mut self, slot: usize) {
        self.sprite_stunned_main_ex(slot, false);
    }

    pub fn thrown_sprite_tile_and_sprite_interaction(&mut self, slot: usize) {
        self.sprite_stunned_main_ex(slot, true);
    }

    pub fn throwable_scenery_interact_with_sprites_and_tiles(&mut self, slot: usize) {
        self.sprite_move_xy(slot);
        if self.game.sprite(slot).scratch_e() == 0 {
            self.sprite_check_tile_collision(slot);
        }
        self.thrown_sprite_tile_and_sprite_interaction(slot);
    }

    pub fn thrown_sprite_check_damage_to_sprites(&mut self, slot: usize) {
        if self.game.sprite(slot).aux4_delay() != 0
            || self.game.sprite(slot).velocity_x() | self.game.sprite(slot).velocity_y() == 0
        {
            return;
        }
        for other in (0..16).rev() {
            if other != self.game.get_u8(at::CUR_OBJECT_INDEX) as usize
                && self.game.sprite(slot).kind() != props::FISH
                && self.game.sprite(other).state() >= 9
                && (((other as u8 ^ self.game.get_u8(at::FRAME_COUNTER)) & 3)
                    | self.game.sprite(other).ignore_projectile()
                    | self.game.sprite(other).hit_timer())
                    == 0
                && self.game.sprite(slot).floor() == self.game.sprite(other).floor()
            {
                self.thrown_sprite_check_damage_to_single_sprite(slot, other);
            }
        }
    }

    /// Lets something thrown hit characters of the other groups. It takes the
    /// place of one of theirs for a moment, then of another so that the first
    /// can be hit as well.
    pub(crate) fn thrown_sprite_check_other_groups(&mut self, slot: usize) {
        let current = self.game.get_u8(at::CUR_OBJECT_INDEX);
        for number in 1..self.game.group_count() {
            for place in [slot, (slot + 1) % 16] {
                let group = self.game.enter_group(number);
                self.game.exchange_with_group(place, number, slot);
                self.game.set_u8(at::CUR_OBJECT_INDEX, place as u8);
                self.thrown_sprite_check_damage_to_sprites(place);
                self.game.exchange_with_group(place, number, slot);
                self.game.leave_group(group);
            }
        }
        self.game.set_u8(at::CUR_OBJECT_INDEX, current);
    }

    pub fn thrown_sprite_check_damage_to_single_sprite(&mut self, slot: usize, other: usize) {
        let mut hitbox = SpriteHitBox {
            r0_xlo: self.game.sprite(slot).x_low(),
            r8_xhi: self.game.sprite(slot).x_high(),
            r2: 15,
            ..SpriteHitBox::default()
        };
        let y = i16::from(self.game.sprite(slot).y_low()) - i16::from(self.game.sprite(slot).z());
        let adjusted = u16::from(y as u8) + 8;
        hitbox.r1_ylo = adjusted as u8;
        hitbox.r9_yhi = self
            .game
            .sprite(slot)
            .y_high()
            .wrapping_add((adjusted >> 8) as u8)
            .wrapping_sub(u8::from(y < 0));
        hitbox.r3 = 8;
        self.sprite_setup_hit_box(other, &mut hitbox);
        if !Self::check_if_hit_boxes_overlap(&hitbox) {
            return;
        }
        if self.game.character_rules(other).deflects_throws {
            self.sprite_place_weapon_tink(slot);
        } else {
            let damage = if self.game.sprite(slot).kind() == props::SCENERY
                && self.game.sprite(slot).scratch_c() == 2
                && self.game.get_u8(at::PLAYER_IS_INDOORS) == 0
            {
                1
            } else {
                3
            };
            self.ancilla_check_damage_to_sprite_preset(other, damage);
            self.game
                .set_sprite_recoil_x(other, self.game.sprite(slot).velocity_x().wrapping_mul(2));
            self.game
                .set_sprite_recoil_y(other, self.game.sprite(slot).velocity_y().wrapping_mul(2));
            self.game.set_sprite_aux4_delay(slot, 16);
        }
        self.sprite_apply_ricochet(slot);
    }

    pub fn sprite_check_tile_collision(&mut self, slot: usize) -> u8 {
        self.sprite_check_tile_collision2(slot);
        self.game.sprite(slot).wall_collision()
    }

    pub fn sprite_stunned_main_ex(&mut self, slot: usize, second_entry: bool) {
        let mut bounces = second_entry;
        if !second_entry {
            self.sprite_draw_ripple_if_in_water(slot);
            self.sprite_stunned_main_func1(slot);
            if self.sprite_return_if_paused(slot) {
                return;
            }
            if self.game.sprite(slot).scratch_f() != 0 {
                if (self.game.sprite(slot).scratch_f() as i8) < 0 {
                    self.game.set_sprite_scratch_f(slot, 0);
                }
                self.sprite_zero_velocity_xy(slot);
            }
            if self.game.sprite(slot).main_delay() < 0x20 {
                self.sprite_check_damage_from_link(slot);
            }
            if self.sprite_return_if_recoiling(slot) {
                return;
            }
            self.sprite_move_xy(slot);
            if self.game.sprite(slot).scratch_e() == 0 {
                self.sprite_check_tile_collision(slot);
                if self.game.sprite(slot).state() == 0 {
                    return;
                }
                bounces = true;
            }
        }
        if bounces && self.game.sprite(slot).wall_collision() & 0x0f != 0 {
            self.sprite_apply_ricochet(slot);
            if self.game.sprite(slot).state() == 11 {
                self.hooks.sprite_sfx2_with_pan(&mut self.game, slot, 5);
            }
        }
        self.sprite_check_tile_property(slot, 0x68);
        let stats = self
            .game
            .quest()
            .sprite_stats(self.game.sprite(slot).kind());
        if stats.flags3 & 0x10 != 0 {
            self.game
                .set_sprite_flags3(slot, self.game.sprite(slot).flags3() | 0x10);
            if self.game.get_u8(at::SPRITE_TILETYPE) == 32 {
                self.game
                    .set_sprite_flags3(slot, self.game.sprite(slot).flags3() & !0x10);
            }
        }
        self.sprite_move_z(slot);
        self.game
            .set_sprite_velocity_z(slot, self.game.sprite(slot).velocity_z().wrapping_sub(2));
        let z_test = self.game.sprite(slot).z().wrapping_sub(1);
        if z_test >= 0xf0 {
            self.game.set_sprite_z(slot, 0);
            if self.game.character_rules(slot).breaks_when_dropped
                && (self.game.sprite(slot).velocity_z().wrapping_sub(0xe8) as i8) < 0
            {
                self.game.set_sprite_state(slot, 6);
                self.game.set_sprite_main_delay(slot, 8);
                self.game.set_sprite_flags2(slot, 3);
                return;
            }
            self.throwable_scenery_transmute_if_valid(slot);
            let mut tile = self.game.get_u8(at::SPRITE_TILETYPE);
            if tile == 32 {
                tile = self.game.sprite(slot).flags() >> 1;
                if self.game.sprite(slot).flags() & 1 == 0 {
                    self.sprite_func8(slot);
                    return;
                }
            }
            if tile == 9 {
                let velocity = self.game.sprite(slot).velocity_z();
                self.game.set_sprite_velocity_z(slot, 0);
                if (velocity.wrapping_sub(0xf0) as i8) < 0 {
                    let mut info = SpriteSpawnInfo::default();
                    let spawned = self.sprite_spawn_dynamically(slot, props::SCENERY, &mut info);
                    if spawned >= 0 {
                        let spawned = spawned as usize;
                        self.sprite_set_spawned_coordinates(spawned, info);
                        self.sprite_func22(spawned);
                    }
                }
            } else if tile == 8 {
                if self.game.sprite(slot).kind() == props::FISH
                    || self.hooks.random_u8(&mut self.game) & 1 != 0
                {
                    self.sprite_spawn_leaping_fish(slot);
                }
                self.sprite_func22(slot);
                return;
            }
            let velocity = self.game.sprite(slot).velocity_z();
            if (velocity as i8) < 0 {
                let bounce = (0u8).wrapping_sub(velocity) >> 1;
                self.game
                    .set_sprite_velocity_z(slot, if bounce < 9 { 0 } else { bounce });
            }
            for field in [SpriteField::VelocityX, SpriteField::VelocityY] {
                let velocity = VelocityByte::from_bits(self.game.sprite(slot).field(field))
                    .arithmetic_half()
                    .bits();
                self.game.set_sprite_field(
                    slot,
                    field,
                    if velocity == 0xff { 0 } else { velocity },
                );
            }
        }
        if (self.game.sprite(slot).state() != 11 || self.game.sprite(slot).unknown5() != 0)
            && !self.sprite_return_if_lifted(slot)
            && self.game.sprite(slot).kind() != props::BOMB
        {
            self.thrown_sprite_check_damage_to_sprites(slot);
            self.thrown_sprite_check_other_groups(slot);
        }
    }

    pub fn sprite_handle_dragging_by_ancilla(&mut self, slot: usize) -> bool {
        let encoded = self.game.sprite(slot).scratch_b();
        if encoded == 0 {
            return false;
        }
        let ancilla = usize::from(encoded - 1);
        if self.arr(at::ANCILLA_TYPE, ancilla) == 0 {
            self.sprite_handle_absorption_by_player(slot);
        } else {
            self.game
                .set_sprite_x_low(slot, self.arr(at::ANCILLA_X_LO, ancilla));
            self.game
                .set_sprite_x_high(slot, self.arr(at::ANCILLA_X_HI, ancilla));
            self.game
                .set_sprite_y_low(slot, self.arr(at::ANCILLA_Y_LO, ancilla));
            self.game
                .set_sprite_y_high(slot, self.arr(at::ANCILLA_Y_HI, ancilla));
            self.game.set_sprite_z(slot, 0);
        }
        true
    }

    pub fn sprite_return_if_phasing_out(&mut self, slot: usize) -> bool {
        if self.game.sprite(slot).stunned() == 0
            || self.game.get_u8(at::SUBMODULE_INDEX) | self.game.get_u8(at::FLAG_UNK1) != 0
        {
            return false;
        }
        if self.game.get_u8(at::FRAME_COUNTER) & 1 == 0 {
            self.game
                .set_sprite_stunned(slot, self.game.sprite(slot).stunned().wrapping_sub(1));
        }
        let timer = self.game.sprite(slot).stunned();
        if timer == 0 {
            self.game.set_sprite_state(slot, 0);
        } else if timer >= 0x28 || timer & 1 != 0 {
            return false;
        }
        let mut info = PrepCelCoordsRet::default();
        self.sprite_prep_cel_coord_or_double_ret(slot, &mut info);
        true
    }

    pub fn sprite_handle_absorption_by_player(&mut self, slot: usize) {
        self.game.set_sprite_state(slot, 0);
        let item = self
            .game
            .sprite(slot)
            .kind()
            .wrapping_sub(props::FIRST_PICKUP);
        self.hooks
            .sprite_sfx3_with_pan(&mut self.game, slot, ABSORPTION_SFX[usize::from(item)]);
        match item {
            0 => self.game.add_amount(Amount::HealthRefill, 8),
            1..=3 => self.game.add_amount(
                Amount::Money,
                i64::from(RUPEES_ABSORPTION[usize::from(item - 1)]),
            ),
            4..=6 => self.game.add_amount(
                Amount::BombRefill,
                i64::from(BOMBS_ABSORPTION[usize::from(item - 4)]),
            ),
            7 => self.game.add_amount(Amount::MagicRefill, 0x10),
            8 => self.game.set_amount(Amount::MagicRefill, 0x80),
            9 => self.game.add_amount(
                Amount::ArrowRefill,
                i64::from(if self.game.sprite(slot).head_direction() == 0 {
                    5
                } else {
                    self.game.sprite(slot).head_direction()
                }),
            ),
            10 => self.game.add_amount(Amount::ArrowRefill, 10),
            11 => {
                self.hooks.sprite_sfx2_with_pan(&mut self.game, slot, 0x31);
                self.game.add_amount(Amount::HealthRefill, 56);
            }
            12 | 13 => {
                if item == 12 {
                    self.game.add_amount(Amount::Keys, 1);
                } else {
                    self.game.set_u8(at::ITEM_RECEIPT_METHOD, 0);
                    SpriteHooks::link_receive_item(self.hooks, &mut self.game, 0x32, 0);
                }
                self.game
                    .set_sprite_scratch_n(slot, self.game.sprite(slot).subtype());
                let flag =
                    u16::from(ABSORB_BIG_KEY[usize::from(self.game.sprite(slot).death_action())])
                        << 8;
                self.game.set_u16(
                    at::DUNG_SAVEGAME_STATE_BITS,
                    self.game.get_u16(at::DUNG_SAVEGAME_STATE_BITS) | flag,
                );
                self.sprite_manually_set_death_flag_uw(slot);
            }
            14 => {
                self.game
                    .set_u8(at::LINK_SHIELD_TYPE, self.game.sprite(slot).subtype());
                if self.hooks.enhanced_features0() & 4096 != 0 {
                    self.hooks.palette_load_shield(&mut self.game);
                }
            }
            _ => unreachable!("invalid absorbable sprite type"),
        }
    }

    pub fn sprite_check_absorption_by_player(&mut self, slot: usize) {
        if self.game.sprite(slot).aux4_delay() == 0 && self.sprite_check_damage_to_player_1(slot) {
            self.sprite_handle_absorption_by_player(slot);
        }
    }

    pub fn sprite_draw_absorbable_transient(&mut self, slot: usize, transient: bool) -> bool {
        if transient && self.sprite_return_if_phasing_out(slot) {
            return false;
        }
        if self.game.get_u8(at::SORT_SPRITES_SETTING) == 0
            && self.game.get_u8(at::PLAYER_IS_INDOORS) != 0
        {
            self.game.set_sprite_object_priority(slot, 0x30);
        }
        if self.game.get_u8(at::LOADED_PICTURE_THEME) >= 3 {
            return false;
        }
        if self.game.sprite(slot).aux2_delay() != 0 {
            self.cel_allocate_from_region_c(12);
        }
        if self.game.sprite(slot).scratch_e() != 0 {
            if self.hooks.enhanced_features0() & 4096 != 0 {
                self.game.set_sprite_scratch_b(slot, 0);
            }
            return true;
        }
        let kind = self.game.sprite(slot).kind();
        assert!((props::FIRST_PICKUP..props::FIRST_PICKUP + 19).contains(&kind));
        let numbered = ABSORBABLE_TAB2[usize::from(kind - props::FIRST_PICKUP)];
        if numbered != 0 {
            self.sprite_draw_numbered_absorbable(slot, numbered);
            return false;
        }
        match ABSORBABLE_TAB1[usize::from(kind - props::FIRST_PICKUP)] {
            0 => self.sprite_draw_single_small(slot),
            2 if kind == props::SHIELD && self.game.sprite(slot).subtype() == 1 => {
                self.sprite_draw_thin_and_tall(slot)
            }
            2 => {
                if kind == props::SHIELD {
                    self.game.set_sprite_graphics(slot, 1);
                }
                self.sprite_draw_single_large(slot);
            }
            _ => self.sprite_draw_thin_and_tall(slot),
        }
        false
    }

    pub fn sprite_draw_numbered_absorbable(&mut self, slot: usize, number: u8) {
        let base = usize::from(number - 1) * 3;
        let mut info = PrepCelCoordsRet::default();
        if self.sprite_prep_cel_coord_or_double_ret(slot, &mut info) {
            return;
        }
        let count = if self.game.sprite(slot).head_direction() < 1 {
            3
        } else {
            2
        };
        let cel = self.current_cel_index();
        for output in 0..count {
            let i = count - 1 - output;
            let j = base + i;
            cel::set_helper0(
                &mut self.game,
                cel + output,
                info.x.wrapping_add_signed(NUMBERED_ABSORBABLE_X[j]),
                info.y.wrapping_add_signed(NUMBERED_ABSORBABLE_Y[j]),
                NUMBERED_ABSORBABLE_CHAR[j],
                info.flags,
                NUMBERED_ABSORBABLE_EXT[j],
            );
        }
        self.sprite_draw_shadow(slot, &mut info);
    }

    pub fn prepare_apply_rumble_to_sprites(&mut self) {
        const X: [i8; 4] = [-32, -32, -32, 16];
        const Y: [i8; 4] = [-32, 32, -24, -24];
        const WH: [u8; 6] = [0x50, 0x50, 0x20, 0x20, 0x50, 0x50];
        let direction = usize::from(self.game.get_u8(at::LINK_DIRECTION_FACING) >> 1);
        let x = self
            .game
            .get_u16(at::LINK_X_COORD)
            .wrapping_add(X[direction] as i16 as u16);
        let y = self
            .game
            .get_u16(at::LINK_Y_COORD)
            .wrapping_add(Y[direction] as i16 as u16);
        let mut hitbox = SpriteHitBox {
            r0_xlo: x as u8,
            r8_xhi: (x >> 8) as u8,
            r1_ylo: y as u8,
            r9_yhi: (y >> 8) as u8,
            r2: WH[direction],
            r3: WH[direction + 2],
            ..SpriteHitBox::default()
        };
        self.entity_apply_rumble_to_sprites(&mut hitbox);
    }

    pub fn entity_apply_rumble_to_sprites(&mut self, hitbox: &mut SpriteHitBox) {
        self.in_every_group(|sprites, _| {
            for slot in SpriteSlot::all().rev() {
                let slot = slot.index();
                if sprites.game.sprite(slot).deflection_bits() & 2 == 0
                    || sprites.game.sprite(slot).scratch_e() == 0
                {
                    continue;
                }
                if sprites.game.get_u8(at::LOADED_PICTURE_THEME) != 0x0e {
                    sprites.sprite_setup_hit_box(slot, hitbox);
                    if !Self::check_if_hit_boxes_overlap(hitbox) {
                        continue;
                    }
                }
                sprites.game.set_sprite_scratch_e(slot, 0);
                sprites.game.set_u8(at::SOUND_EFFECT_2, 0x30);
                sprites.game.set_sprite_velocity_z(slot, 0x30);
                sprites.game.set_sprite_velocity_x(slot, 0x10);
                sprites.game.set_sprite_aux3_delay(slot, 0x30);
                sprites.game.set_sprite_stunned(slot, 0xff);
                if sprites.game.sprite(slot).kind() == props::HEART {
                    sprites
                        .hooks
                        .sprite_transmute_to_bomb(&mut sprites.game, slot);
                }
            }
        });
    }

    pub fn sprite_explode_spawn_ea(&mut self, slot: usize) {
        let kind = self.game.sprite(slot).kind();
        self.game.set_u8(at::TMP_COUNTER, kind);
        let mut info = SpriteSpawnInfo::default();
        let spawned = self.sprite_spawn_dynamically_ex(slot, props::HEART_CONTAINER, &mut info, 14);
        if spawned < 0 {
            return;
        }
        let spawned = spawned as usize;
        self.sprite_set_spawned_coordinates(spawned, info);
        self.game.set_sprite_velocity_z(spawned, 32);
        self.game
            .set_sprite_floor(spawned, self.game.get_u8(at::LINK_IS_ON_LOWER_LEVEL));
        self.game
            .set_sprite_scratch_a(spawned, if spawned == 9 { 2 } else { 6 });
        // The original adds 3 first and 16 instead for one boss; only the last
        // position counts.
        let place = self.game.quest().character_rules(kind).heart;
        let below = match place {
            HeartPlace::Below(pixels) => pixels,
            HeartPlace::RoomCenter => 3,
        };
        self.sprite_set_y(spawned, info.r2_y.wrapping_add(below));
        if place == HeartPlace::RoomCenter {
            self.game.set_sprite_x_low(spawned, 0x78);
            self.game.set_sprite_y_low(spawned, 0x78);
            self.game
                .set_sprite_x_high(spawned, (self.game.get_u16(at::LINK_X_COORD) >> 8) as u8);
            self.game
                .set_sprite_y_high(spawned, (self.game.get_u16(at::LINK_Y_COORD) >> 8) as u8);
        }
    }

    pub fn sprite_kill_friends(&mut self) {
        let current = usize::from(self.game.get_u8(at::CUR_OBJECT_INDEX));
        self.in_every_group(|sprites, number| {
            for slot in SpriteSlot::all().rev() {
                let slot = slot.index();
                if (slot != current || number > 0)
                    && sprites.game.sprite(slot).state() != 0
                    && sprites.game.sprite(slot).deflection_bits() & 2 == 0
                    && !sprites.game.character_rules(slot).outlives_leader
                {
                    sprites.game.set_sprite_state(slot, 6);
                    sprites.game.set_sprite_main_delay(slot, 15);
                    sprites.game.set_sprite_flags3(slot, 0);
                    sprites.game.set_sprite_flags5(slot, 0);
                    sprites.game.set_sprite_flags2(slot, 3);
                }
            }
        });
    }

    pub fn release_fairy(&mut self) -> i32 {
        let mut info = SpriteSpawnInfo::default();
        let spawned = self.sprite_spawn_dynamically(0, props::FAIRY, &mut info);
        if spawned >= 0 {
            let slot = spawned as usize;
            self.game
                .set_sprite_floor(slot, self.game.get_u8(at::LINK_IS_ON_LOWER_LEVEL));
            self.sprite_set_x(slot, self.game.get_u16(at::LINK_X_COORD).wrapping_add(8));
            self.sprite_set_y(slot, self.game.get_u16(at::LINK_Y_COORD).wrapping_add(16));
            self.game.set_sprite_scratch_d(slot, 0);
            self.game.set_sprite_aux4_delay(slot, 96);
        }
        spawned
    }

    pub fn sprite_draw_ripple_if_in_water(&mut self, slot: usize) {
        if !matches!(self.game.sprite(slot).scratch_i(), 8 | 9) {
            return;
        }
        if self.game.sprite(slot).flags3() & 0x20 != 0 {
            self.game.set_u16(
                at::CUR_SPRITE_X,
                self.game.get_u16(at::CUR_SPRITE_X).wrapping_sub(4),
            );
            if self.game.sprite(slot).kind() == props::SMALL_MAGIC {
                self.game.set_u16(
                    at::CUR_SPRITE_Y,
                    self.game.get_u16(at::CUR_SPRITE_Y).wrapping_sub(7),
                );
            }
        }
        self.hooks.sprite_draw_water_ripple(&mut self.game, slot);
        self.sprite_get_16_bit_coords(slot);
        self.cel_allocate_from_region_a(
            (self.game.sprite(slot).flags2() & 0x1f).wrapping_add(1) * 4,
        );
    }

    pub fn sprite_fall_draw(&mut self, slot: usize, info: &PrepCelCoordsRet) {
        const CHAR: [u8; 8] = [0x83, 0x83, 0x83, 0x80, 0x80, 0x80, 0xb7, 0xb7];
        let index = self.current_cel_index();
        let charnum = CHAR[usize::from(self.game.sprite(slot).main_delay() >> 2)];
        cel::write(
            &mut self.game,
            index,
            z3_core::c_types::CelEnt {
                x: info.x.wrapping_add(4) as u8,
                y: info.y.wrapping_add(4) as u8,
                charnum,
                flags: info.flags & 0x30 | 4,
            },
        );
        self.sprite_correct_cel_entries(slot, 0, 0);
    }

    pub fn sprite_module_fall1(&mut self, slot: usize) {
        if self.game.sprite(slot).main_delay() == 0 {
            self.game.set_sprite_state(slot, 0);
            self.sprite_manually_set_death_flag_uw(slot);
            return;
        }
        let mut info = PrepCelCoordsRet::default();
        if !self.sprite_prep_cel_coord_or_double_ret(slot, &mut info) {
            self.sprite_fall_draw(slot, &info);
        }
    }

    pub fn sprite_module_fall2(&mut self, slot: usize) {
        let mut delay = self.game.sprite(slot).main_delay();
        if delay == 0 {
            self.game.set_sprite_state(slot, 0);
            self.sprite_manually_set_death_flag_uw(slot);
            return;
        }
        if delay >= 0x40 {
            if self.game.sprite(slot).cel_flags() != 5 {
                if delay & 7
                    | self.game.get_u8(at::SUBMODULE_INDEX)
                    | self.game.get_u8(at::FLAG_UNK1)
                    == 0
                {
                    self.hooks.sprite_sfx3_with_pan(&mut self.game, slot, 0x31);
                }
                self.run_sprite_active_main(slot);
                let mut info = PrepCelCoordsRet::default();
                if self.sprite_prep_cel_coord_or_double_ret(slot, &mut info) {
                    return;
                }
                self.sprite_draw_distress_custom(
                    info.x,
                    info.y.wrapping_sub(8),
                    delay.wrapping_add(20),
                );
                return;
            }
            delay = 63;
            self.game.set_sprite_main_delay(slot, delay);
        }
        if delay == 61 {
            self.hooks.sprite_sfx2_with_pan(&mut self.game, slot, 0x20);
        }
        let frame = usize::from(delay >> 1);
        if self.game.character_rules(slot).fall_pictures.is_some() {
            self.game.set_sprite_graphics(slot, SPRITE_FALL_TAB2[frame]);
            self.sprite_draw_falling_helma_beetle(slot);
        } else {
            let mut graphics = SPRITE_FALL_TAB1[frame];
            if graphics < 12 {
                graphics = graphics.wrapping_add(
                    SPRITE_FALL_TAB4[usize::from(self.game.sprite(slot).scratch_d())] as u8,
                );
            }
            self.game.set_sprite_graphics(slot, graphics);
            self.sprite_draw_falling_humanoid(slot);
        }
        if self.game.get_u8(at::FRAME_COUNTER)
            & SPRITE_FALL_TAB3[usize::from(self.game.sprite(slot).main_delay() >> 3)]
            | self.game.get_u8(at::SUBMODULE_INDEX)
            != 0
        {
            return;
        }
        self.sprite_check_tile_property(slot, 0x68);
        if self.game.get_u8(at::SPRITE_TILETYPE) != 0x20 {
            self.game.set_sprite_recoil_y(slot, 0);
            self.game.set_sprite_recoil_x(slot, 0);
        }
        self.game
            .set_sprite_velocity_y(slot, ((self.game.sprite(slot).recoil_y() as i8) >> 2) as u8);
        self.game
            .set_sprite_velocity_x(slot, ((self.game.sprite(slot).recoil_x() as i8) >> 2) as u8);
        self.sprite_move_xy(slot);
    }

    fn draw_near_character(&mut self, slot: usize) {
        let place = [
            at::SPRITE_X_LO,
            at::SPRITE_X_HI,
            at::SPRITE_Y_LO,
            at::SPRITE_Y_HI,
        ];
        self.game.draw_near_slot(place.map(|table| table + slot));
    }

    /// The health that a character's present hit takes.
    fn hit_strength(&self, slot: usize) -> i64 {
        let damage = self.game.sprite(slot).damage();
        let quest = self.game.quest();
        quest.hit_strength(self.game.memory(), slot, damage)
    }

    pub fn sprite_segment_recoil(&mut self, slot: usize) {
        if self.game.sprite(slot).state() < 9 {
            return;
        }
        let previous_state = self.game.sprite(slot).state();
        self.game.set_u8(at::TMP_COUNTER, previous_state);
        let damage = self.game.sprite(slot).damage();
        if damage == 253 {
            self.game.set_sprite_damage(slot, 0);
            self.hooks.sprite_sfx3_with_pan(&mut self.game, slot, 9);
            self.game.set_sprite_state(slot, 7);
            self.game.set_sprite_main_delay(slot, 0x70);
            self.game
                .set_sprite_flags2(slot, self.game.sprite(slot).flags2().wrapping_add(2));
            self.game.set_sprite_damage(slot, 0);
            return;
        }
        if damage >= 251 {
            self.game.set_sprite_damage(slot, 0);
            if previous_state == 11 {
                return;
            }
            let frozen = u8::from(damage == 254);
            self.game.set_sprite_unknown5(slot, frozen);
            if frozen != 0 {
                self.game
                    .set_sprite_deflection_bits(slot, self.game.sprite(slot).deflection_bits() | 8);
                self.game
                    .set_sprite_flags5(slot, self.game.sprite(slot).flags5() & !0x80);
                self.hooks.sprite_sfx2_with_pan(&mut self.game, slot, 15);
                self.game.set_sprite_velocity_z(slot, 24);
                self.game
                    .set_sprite_bump_damage(slot, self.game.sprite(slot).bump_damage() & !0x80);
                self.sprite_zero_velocity_xy(slot);
            }
            self.game.set_sprite_state(slot, 11);
            self.game.set_sprite_main_delay(slot, 64);
            const STUN: [u8; 5] = [0x20, 0x80, 0, 0, 0xff];
            self.game
                .set_sprite_stunned(slot, STUN[usize::from(damage.wrapping_add(5))]);
            if let Some(form) = self.game.character_rules(slot).stunned_form {
                self.game.set_sprite_kind(slot, form);
            }
            return;
        }
        let left = Amount::CharacterHealth(slot as u8);
        let health = self.game.amount(left) - self.hit_strength(slot);
        self.game.set_amount(left, health);
        self.game.set_sprite_damage(slot, 0);
        if health > 0 {
            return;
        }
        if self.game.sprite(slot).death_action() == 0 {
            if previous_state == 11 {
                self.game.set_sprite_death_action(slot, 3);
            }
            if self.game.sprite(slot).unknown1() != 0 {
                self.game.set_sprite_unknown1(slot, 0);
                self.game.set_sprite_flags5(slot, 0);
            }
        }
        let kind = self.game.sprite(slot).kind();
        if kind != props::STUCK_ARROW {
            self.hooks.sprite_sfx3_with_pan(&mut self.game, slot, 9);
        }
        if self.game.character_rules(slot).blocks_the_way {
            let address =
                at::SAVE_OW_EVENT_INFO + usize::from(self.game.get_u8(at::OVERWORLD_SCREEN_INDEX));
            self.game.set_u8(address, self.game.get_u8(address) | 0x40);
        } else if kind == props::SCENERY {
            if self.game.sprite(slot).scratch_c() == 2 {
                self.throwable_scenery_transmute_to_debris(slot);
            }
            return;
        }
        if previous_state == 10 {
            self.game.set_u8(at::LINK_STATE_BITS, 0);
            self.game.set_u8(at::LINK_PICKING_THROW_STATE, 0);
        }
        self.game.set_sprite_state(slot, 6);
        let mut common = false;
        let mut clear_sound = false;
        match self.hooks.begin_sprite_death(&mut self.game, slot, kind) {
            DeathStart::Handled => {}
            DeathStart::Silences => clear_sound = true,
            DeathStart::EndsBossFight => common = true,
            DeathStart::Ordinary if self.game.sprite(slot).flags() & 2 == 0 => {
                self.game.set_sprite_main_delay(
                    slot,
                    if self.game.sprite(slot).hit_timer() & 0x80 != 0 {
                        31
                    } else {
                        15
                    },
                );
                self.game
                    .set_sprite_flags2(slot, self.game.sprite(slot).flags2().wrapping_add(4));
                if previous_state == 11 {
                    self.game.set_sprite_flags5(slot, 1);
                }
            }
            DeathStart::Ordinary => {
                if !self.game.character_rules(slot).shares_boss_fight {
                    self.sprite_kill_friends();
                }
                self.game.set_sprite_state(slot, 4);
                self.game.set_sprite_scratch_a(slot, 0);
                self.game.set_sprite_main_delay(slot, 0xff);
                self.game.set_sprite_hit_timer(slot, 0xff);
                common = true;
            }
        }
        if common {
            self.game.set_u8(
                at::FLAG_BLOCK_LINK_MENU,
                self.game.get_u8(at::FLAG_BLOCK_LINK_MENU).wrapping_add(1),
            );
            clear_sound = true;
        }
        if clear_sound {
            self.game.set_u8(at::SOUND_EFFECT_2, 0);
            self.hooks.sprite_sfx3_with_pan(&mut self.game, slot, 0x22);
        }
    }

    pub fn force_prize_drop(&mut self, slot: usize, prize: u8, sequence: usize) {
        let index = prize.wrapping_mul(8) | self.arr(at::PRIZES_ARR1, sequence);
        self.set_arr(
            at::PRIZES_ARR1,
            sequence,
            self.arr(at::PRIZES_ARR1, sequence).wrapping_add(1) & 7,
        );
        self.prepare_enemy_drop(slot, PRIZE_ITEMS[usize::from(index)]);
    }

    pub fn prepare_enemy_drop(&mut self, slot: usize, item: u8) {
        self.game.set_sprite_kind(slot, item);
        if item == props::BIG_KEY {
            self.hooks
                .sprite_prep_big_key_load_graphics(&mut self.game, slot);
        } else if item == props::KEY {
            self.hooks
                .sprite_prep_key_set_item_drop(&mut self.game, slot);
        }
        self.game.set_sprite_state(slot, 9);
        let saved_z = self.game.sprite(slot).z();
        self.sprite_prep_load_properties(slot);
        self.game.set_sprite_ignore_projectile(
            slot,
            self.game.sprite(slot).ignore_projectile().wrapping_add(1),
        );
        let prize_index = usize::from(
            self.game
                .sprite(slot)
                .kind()
                .wrapping_sub(props::FIRST_PICKUP),
        );
        let z = if prize_index < PRIZE_Z.len() {
            PRIZE_Z[prize_index]
        } else if prize_index < PRIZE_Z.len() + PERISH_OVERLAY_X.len() {
            PERISH_OVERLAY_X[prize_index - PRIZE_Z.len()] as u8
        } else {
            // Preserve the C port's intentional out-of-bounds table read used
            // by the pulverized Buzz Blob path. These arrays are adjacent.
            PERISH_OVERLAY_Y[prize_index - PRIZE_Z.len() - PERISH_OVERLAY_X.len()] as u8
        };
        self.game.set_sprite_velocity_z(slot, z & 0xf0);
        self.sprite_set_x(
            slot,
            self.sprite_get_x(slot).wrapping_add(u16::from(z & 0x0f)),
        );
        self.game.set_sprite_z(slot, saved_z);
        self.game.set_sprite_aux4_delay(slot, 21);
        self.game.set_sprite_stunned(slot, 0xff);
        self.sprite_death_func4(slot);
    }

    pub fn sprite_death_func4(&mut self, slot: usize) {
        if self.game.character_rules(slot).shares_boss_fight
            && self.sprite_check_if_screen_is_clear()
        {
            self.hooks.ancilla_spawn_falling_prize(&mut self.game, 4);
        }
        self.sprite_manually_set_death_flag_uw(slot);
        self.game.set_u8(
            at::NUM_SPRITES_KILLED,
            self.game.get_u8(at::NUM_SPRITES_KILLED).wrapping_add(1),
        );
        if self.game.character_rules(slot).blocks_the_way {
            self.game.set_sprite_state(slot, 9);
            self.game.set_sprite_graphics(slot, 4);
            // The second-entry death animation is invoked by SpriteDeath_MainEx.
            self.sprite_death_main_ex(slot, true);
        }
    }

    pub fn sprite_do_the_death(&mut self, slot: usize) {
        let kind = self.game.sprite(slot).kind();
        if self.hooks.finish_sprite_death(&mut self.game, slot, kind) {
            return;
        }
        if let Some(song) = self.game.quest().song_after_death_of(
            self.game.memory(),
            kind,
            self.game.get_u8(at::OVERWORLD_AREA_INDEX),
        ) {
            self.game.set_u8(at::MUSIC_CONTROL, song);
        }
        let drop = self.game.sprite(slot).death_action();
        if drop != 0 {
            self.game
                .set_sprite_subtype(slot, self.game.sprite(slot).scratch_n());
            self.game.set_sprite_scratch_n(slot, 0xff);
            self.prepare_enemy_drop(
                slot,
                if drop == 1 {
                    props::KEY
                } else if drop == 3 {
                    props::GREEN_RUPEE
                } else {
                    props::BIG_KEY
                },
            );
            return;
        }
        let raw_prize = self.game.sprite(slot).flags5() & 0x0f;
        if raw_prize != 0 {
            let prize = raw_prize.wrapping_sub(1);
            let luck = self.game.get_u8(at::ITEM_DROP_LUCK);
            if luck != 0 {
                let counter = self.game.get_u8(at::LUCK_KILL_COUNTER).wrapping_add(1);
                self.game.set_u8(at::LUCK_KILL_COUNTER, counter);
                if counter >= 10 {
                    self.game.set_u8(at::ITEM_DROP_LUCK, 0);
                }
                if luck == 1 {
                    self.force_prize_drop(slot, prize, 1);
                    return;
                }
            } else if self.hooks.random_u8(&mut self.game) & PRIZE_MASKS[usize::from(prize)] == 0 {
                self.force_prize_drop(slot, prize, usize::from(prize));
                return;
            }
        }
        self.game.set_sprite_state(slot, 0);
        self.sprite_death_func4(slot);
    }

    pub fn sprite_death_draw_poof(&mut self, slot: usize) {
        if self.game.get_u8(at::DUNG_HDR_COLLISION) == 4 {
            self.game.set_sprite_object_priority(slot, 0x30);
        }
        let mut info = PrepCelCoordsRet::default();
        if self.sprite_prep_cel_coord_or_double_ret(slot, &mut info) {
            return;
        }
        let offset = (self.game.sprite(slot).flags3() & 0x20) >> 3;
        let mut frame = usize::from((self.game.sprite(slot).main_delay() & 0x1c) ^ 0x1c) + 3;
        let first = self.current_cel_index();
        for output in 0..4 {
            if PERISH_OVERLAY_CHAR[frame] != 0 {
                self.set_cel_plain(
                    first + output,
                    u16::from(
                        self.game
                            .get_u8(at::DUNGMAP_VAR7)
                            .wrapping_sub(offset)
                            .wrapping_add(PERISH_OVERLAY_X[frame] as u8),
                    ),
                    u16::from(
                        self.game
                            .get_u8(at::DUNGMAP_VAR7 + 0x1)
                            .wrapping_sub(offset)
                            .wrapping_add(PERISH_OVERLAY_Y[frame] as u8),
                    ),
                    PERISH_OVERLAY_CHAR[frame],
                    info.flags & 0x30 | PERISH_OVERLAY_FLAGS[frame],
                    self.r8(at::BYTEWISE_EXTENDED_CEL + first + output),
                );
            }
            // Not used again when it was the first.
            frame = frame.wrapping_sub(1);
        }
        self.sprite_correct_cel_entries(slot, 3, 0);
    }

    pub fn sprite_death_main_ex(&mut self, slot: usize, second_entry: bool) {
        if !second_entry {
            let kind = self.game.sprite(slot).kind();
            if kind == props::SCENERY {
                self.hooks
                    .throwable_scenery_scatter_into_debris(&mut self.game, slot);
                return;
            }
            if self.game.character_rules(slot).animates_death
                || kind == props::BOMB && self.game.sprite(slot).scratch_c() >= 2
            {
                self.run_sprite_active_main(slot);
                return;
            }
            if self.game.sprite(slot).main_delay() == 0 {
                self.sprite_do_the_death(slot);
                return;
            }
        }
        if (self.game.sprite(slot).flags3() as i8) < 0 {
            self.run_sprite_active_main(slot);
            return;
        }
        if (self.game.get_u8(at::FRAME_COUNTER) & 3)
            | self.game.get_u8(at::SUBMODULE_INDEX)
            | self.game.get_u8(at::FLAG_UNK1)
            == 0
        {
            self.game
                .set_sprite_main_delay(slot, self.game.sprite(slot).main_delay().wrapping_add(1));
        }
        self.sprite_death_draw_poof(slot);
        if !self.game.character_rules(slot).blocks_the_way
            && self.game.sprite(slot).main_delay() < 10
        {
            return;
        }
        cel::CelPointers::advance_entries(&mut self.game, 4);
        let flags = self.game.sprite(slot).flags2();
        self.game.set_sprite_flags2(slot, flags.wrapping_sub(4));
        self.run_sprite_active_main(slot);
        self.game.set_sprite_flags2(slot, flags);
    }

    pub fn sprite_module_die(&mut self, slot: usize) {
        self.sprite_death_main_ex(slot, false);
    }

    pub fn sprite_module_burn(&mut self, slot: usize) {
        const FLAME_GRAPHICS: [u8; 32] = [
            5, 4, 3, 1, 2, 0, 3, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1,
            2, 3, 0,
        ];
        self.game.set_sprite_hit_timer(slot, 0);
        let frame = self.game.sprite(slot).main_delay().wrapping_sub(1);
        if frame == 0 {
            self.sprite_do_the_death(slot);
            return;
        }
        let graphics = self.game.sprite(slot).graphics();
        let cel_flags = self.game.sprite(slot).cel_flags();
        self.game
            .set_sprite_graphics(slot, FLAME_GRAPHICS[usize::from(frame >> 3)]);
        self.game.set_sprite_cel_flags(slot, 3);
        self.hooks.flame_draw(&mut self.game, slot);
        self.game.set_sprite_cel_flags(slot, cel_flags);
        self.game.set_sprite_graphics(slot, graphics);
        cel::CelPointers::advance_entries(&mut self.game, 2);
        if self.game.sprite(slot).main_delay() >= 0x10 {
            let flags = self.game.sprite(slot).flags2();
            self.game.set_sprite_flags2(slot, flags.wrapping_sub(2));
            self.run_sprite_active_main(slot);
            self.game.set_sprite_flags2(slot, flags);
        }
    }

    pub fn sprite_draw_multiple(
        &mut self,
        slot: usize,
        source: &[DrawMultipleData],
        result: Option<&mut PrepCelCoordsRet>,
    ) {
        let mut local = PrepCelCoordsRet::default();
        let info = result.unwrap_or(&mut local);
        if self.sprite_prep_cel_coord_or_double_ret(slot, info) {
            return;
        }
        self.game.set_u16(at::RECOLOR_MARK, 0);
        let mut state = self.game.sprite(slot).state();
        if state == 10 {
            state = self.game.sprite(slot).unknown4();
        }
        if state == 11 {
            self.game
                .set_u8(at::RECOLOR_MARK, self.game.sprite(slot).unknown5());
        }
        let first = self.current_cel_index();
        for (offset, entry) in source.iter().enumerate() {
            let mut data = entry.char_flags ^ (u16::from(info.flags) << 8 | u16::from(info.r4));
            if self.game.get_u16(at::RECOLOR_MARK) >= 1 {
                data = data & !0x0e00 | 0x0400;
            }
            cel::set_helper0(
                &mut self.game,
                first + offset,
                info.x.wrapping_add(entry.x as i16 as u16),
                info.y.wrapping_add(entry.y as i16 as u16),
                data as u8,
                (data >> 8) as u8,
                entry.ext,
            );
        }
    }

    pub fn sprite_draw_multiple_player_deferred(
        &mut self,
        slot: usize,
        source: &[DrawMultipleData],
        result: Option<&mut PrepCelCoordsRet>,
    ) {
        self.cel_allocate_defer_to_player(slot);
        self.sprite_draw_multiple(slot, source, result);
    }

    pub fn sprite_prep_and_draw_single_large_no_prep(
        &mut self,
        slot: usize,
        info: &PrepCelCoordsRet,
    ) {
        let index = self.current_cel_index();
        let mut entry = cel::read(&self.game, index);
        entry.x = info.x as u8;
        if info.y.wrapping_add(0x10) < 0x100 {
            entry.y = info.y as u8;
            let table_index = usize::from(
                SPRITE_PREP_AND_DRAW_SINGLE_LARGE_TAB1
                    .get(usize::from(self.game.sprite(slot).kind()))
                    .copied()
                    .unwrap_or_else(|| {
                        SPRITE_PREP_AND_DRAW_SINGLE_LARGE_TAB2[usize::from(
                            self.game.sprite(slot).kind(),
                        )
                            - SPRITE_PREP_AND_DRAW_SINGLE_LARGE_TAB1.len()]
                    })
                    .wrapping_add(self.game.sprite(slot).graphics()),
            );
            entry.charnum = SPRITE_PREP_AND_DRAW_SINGLE_LARGE_TAB2[table_index];
            entry.flags = info.flags;
        }
        cel::write(&mut self.game, index, entry);
        self.w8(
            at::BYTEWISE_EXTENDED_CEL + index,
            2 | u8::from(info.x >= 256),
        );
        if self.game.sprite(slot).flags3() & 0x10 != 0 {
            let mut shadow_info = *info;
            self.sprite_draw_shadow(slot, &mut shadow_info);
        }
    }

    pub fn sprite_draw_single_large(&mut self, slot: usize) {
        let mut info = PrepCelCoordsRet::default();
        if !self.sprite_prep_cel_coord_or_double_ret(slot, &mut info) {
            self.sprite_prep_and_draw_single_large_no_prep(slot, &info);
        }
    }

    pub fn sprite_draw_shadow_custom(
        &mut self,
        slot: usize,
        info: &mut PrepCelCoordsRet,
        amount: u8,
    ) {
        let world_y = self.sprite_get_y(slot).wrapping_add(u16::from(amount));
        info.y = world_y;
        if self.game.sprite(slot).pause() != 0
            || self.game.sprite(slot).state() == 10 && self.game.sprite(slot).unknown3() == 3
        {
            return;
        }
        let y = world_y.wrapping_sub(self.game.get_u16(at::BACK_SCROLL_Y));
        info.y = y;
        if y.wrapping_add(0x10) >= 0x100 {
            return;
        }
        let index = self.current_cel_index() + usize::from(self.game.sprite(slot).flags2() & 0x1f);
        if self.game.sprite(slot).flags3() & 0x20 != 0 {
            cel::set_helper1(
                &mut self.game,
                index,
                info.x,
                y.wrapping_add(1) as u8,
                0x38,
                info.flags & 0x30 | 8,
                0,
            );
        } else {
            cel::set_helper1(
                &mut self.game,
                index,
                info.x,
                y as u8,
                0x6c,
                info.flags & 0x30 | 8,
                2,
            );
        }
    }

    pub fn sprite_draw_shadow(&mut self, slot: usize, info: &mut PrepCelCoordsRet) {
        self.sprite_draw_shadow_custom(slot, info, 10);
    }

    pub fn sprite_draw_single_small(&mut self, slot: usize) {
        let mut info = PrepCelCoordsRet::default();
        if self.sprite_prep_cel_coord_or_double_ret(slot, &mut info) {
            return;
        }
        let index = self.current_cel_index();
        let mut entry = cel::read(&self.game, index);
        entry.x = info.x as u8;
        if info.y.wrapping_add(0x10) < 0x100 {
            entry.y = info.y as u8;
            let table_index = usize::from(
                SPRITE_PREP_AND_DRAW_SINGLE_LARGE_TAB1
                    .get(usize::from(self.game.sprite(slot).kind()))
                    .copied()
                    .unwrap_or_else(|| {
                        SPRITE_PREP_AND_DRAW_SINGLE_LARGE_TAB2[usize::from(
                            self.game.sprite(slot).kind(),
                        )
                            - SPRITE_PREP_AND_DRAW_SINGLE_LARGE_TAB1.len()]
                    })
                    .wrapping_add(self.game.sprite(slot).graphics()),
            );
            entry.charnum = SPRITE_PREP_AND_DRAW_SINGLE_LARGE_TAB2[table_index];
            entry.flags = info.flags;
        }
        cel::write(&mut self.game, index, entry);
        self.w8(at::BYTEWISE_EXTENDED_CEL + index, u8::from(info.x >= 256));
        if self.game.sprite(slot).flags3() & 0x10 != 0 {
            self.sprite_draw_shadow_custom(slot, &mut info, 2);
        }
    }

    pub fn sprite_draw_thin_and_tall(&mut self, slot: usize) {
        let mut info = PrepCelCoordsRet::default();
        if self.sprite_prep_cel_coord_or_double_ret(slot, &mut info) {
            return;
        }
        let table_index = usize::from(
            SPRITE_PREP_AND_DRAW_SINGLE_LARGE_TAB1
                .get(usize::from(self.game.sprite(slot).kind()))
                .copied()
                .unwrap_or_else(|| {
                    SPRITE_PREP_AND_DRAW_SINGLE_LARGE_TAB2[usize::from(
                        self.game.sprite(slot).kind(),
                    )
                        - SPRITE_PREP_AND_DRAW_SINGLE_LARGE_TAB1.len()]
                })
                .wrapping_add(self.game.sprite(slot).graphics()),
        );
        let charnum = SPRITE_PREP_AND_DRAW_SINGLE_LARGE_TAB2[table_index];
        let index = self.current_cel_index();
        cel::set_helper0(
            &mut self.game,
            index,
            info.x,
            info.y,
            charnum,
            info.flags,
            0,
        );
        cel::set_helper0(
            &mut self.game,
            index + 1,
            info.x,
            info.y.wrapping_add(8),
            charnum.wrapping_add(0x10),
            info.flags,
            0,
        );
        if self.game.sprite(slot).flags3() & 0x10 != 0 {
            self.sprite_draw_shadow(slot, &mut info);
        }
    }

    pub fn sprite_module_explode(&mut self, slot: usize) {
        const DRAW: [DrawMultipleData; 32] = [
            DrawMultipleData {
                x: 0,
                y: 0,
                char_flags: 0x0060,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 0,
                char_flags: 0x0060,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 0,
                char_flags: 0x0060,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 0,
                char_flags: 0x0060,
                ext: 2,
            },
            DrawMultipleData {
                x: -5,
                y: -5,
                char_flags: 0x0062,
                ext: 2,
            },
            DrawMultipleData {
                x: 5,
                y: -5,
                char_flags: 0x4062,
                ext: 2,
            },
            DrawMultipleData {
                x: -5,
                y: 5,
                char_flags: 0x8062,
                ext: 2,
            },
            DrawMultipleData {
                x: 5,
                y: 5,
                char_flags: 0xc062,
                ext: 2,
            },
            DrawMultipleData {
                x: -8,
                y: -8,
                char_flags: 0x0062,
                ext: 2,
            },
            DrawMultipleData {
                x: 8,
                y: -8,
                char_flags: 0x4062,
                ext: 2,
            },
            DrawMultipleData {
                x: -8,
                y: 8,
                char_flags: 0x8062,
                ext: 2,
            },
            DrawMultipleData {
                x: 8,
                y: 8,
                char_flags: 0xc062,
                ext: 2,
            },
            DrawMultipleData {
                x: -8,
                y: -8,
                char_flags: 0x0064,
                ext: 2,
            },
            DrawMultipleData {
                x: 8,
                y: -8,
                char_flags: 0x4064,
                ext: 2,
            },
            DrawMultipleData {
                x: -8,
                y: 8,
                char_flags: 0x8064,
                ext: 2,
            },
            DrawMultipleData {
                x: 8,
                y: 8,
                char_flags: 0xc064,
                ext: 2,
            },
            DrawMultipleData {
                x: -8,
                y: -8,
                char_flags: 0x0066,
                ext: 2,
            },
            DrawMultipleData {
                x: 8,
                y: -8,
                char_flags: 0x4066,
                ext: 2,
            },
            DrawMultipleData {
                x: -8,
                y: 8,
                char_flags: 0x8066,
                ext: 2,
            },
            DrawMultipleData {
                x: 8,
                y: 8,
                char_flags: 0xc066,
                ext: 2,
            },
            DrawMultipleData {
                x: -8,
                y: -8,
                char_flags: 0x0068,
                ext: 2,
            },
            DrawMultipleData {
                x: 8,
                y: -8,
                char_flags: 0x0068,
                ext: 2,
            },
            DrawMultipleData {
                x: -8,
                y: 8,
                char_flags: 0x0068,
                ext: 2,
            },
            DrawMultipleData {
                x: 8,
                y: 8,
                char_flags: 0x0068,
                ext: 2,
            },
            DrawMultipleData {
                x: -8,
                y: -8,
                char_flags: 0x006a,
                ext: 2,
            },
            DrawMultipleData {
                x: 8,
                y: -8,
                char_flags: 0x406a,
                ext: 2,
            },
            DrawMultipleData {
                x: -8,
                y: 8,
                char_flags: 0x806a,
                ext: 2,
            },
            DrawMultipleData {
                x: 8,
                y: 8,
                char_flags: 0xc06a,
                ext: 2,
            },
            DrawMultipleData {
                x: -8,
                y: -8,
                char_flags: 0x004e,
                ext: 2,
            },
            DrawMultipleData {
                x: 8,
                y: -8,
                char_flags: 0x404e,
                ext: 2,
            },
            DrawMultipleData {
                x: -8,
                y: 8,
                char_flags: 0x804e,
                ext: 2,
            },
            DrawMultipleData {
                x: 8,
                y: 8,
                char_flags: 0xc04e,
                ext: 2,
            },
        ];
        if self.game.sprite(slot).scratch_a() != 0 {
            if self.game.sprite(slot).main_delay() == 0 {
                self.game.set_sprite_state(slot, 0);
                if (0..16)
                    .rev()
                    .any(|other| self.game.sprite(other).state() == 4)
                    || self
                        .game
                        .any_in_other_groups(|group, other| group.state(other) == 4)
                {
                    return;
                }
                self.game.set_u8(at::LOAD_CHR_HALFSLOT_EVEN_ODD, 1);
                if !self.sprite_check_if_screen_is_clear() {
                    self.game.set_u8(at::FLAG_BLOCK_LINK_MENU, 0);
                }
            } else {
                let frame = usize::from((self.game.sprite(slot).main_delay() >> 2) ^ 7) * 4;
                self.sprite_draw_multiple(slot, &DRAW[frame..frame + 4], None);
            }
            return;
        }
        self.game.set_sprite_floor(slot, 2);
        let delay = self.game.sprite(slot).main_delay();
        if delay == 32 {
            self.game.set_sprite_state(slot, 0);
            self.game.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, 0);
            if self.game.get_u8(at::PLAYER_NEAR_PIT_STATE) != 2
                && self.sprite_check_if_screen_is_clear()
            {
                match self.game.character_rules(slot).victory {
                    Victory::Song(song) => self.game.set_u8(at::MUSIC_CONTROL, song),
                    Victory::LeaveDungeon => self
                        .hooks
                        .prepare_dungeon_exit_from_boss_fight(&mut self.game),
                    Victory::HeartContainer => {
                        self.sprite_explode_spawn_ea(slot);
                        return;
                    }
                }
            }
        }
        if delay >= 64 && (delay >= 0x70 || delay & 1 == 0) {
            self.run_sprite_active_main(slot);
        }
        let huge = self.game.character_rules(slot).huge;
        if delay >= 0xc0 {
            return;
        }
        if delay & 3 == 0 {
            self.hooks.sprite_sfx2_with_pan(&mut self.game, slot, 0x0c);
        }
        if delay & if huge { 3 } else { 7 } != 0 {
            return;
        }
        let mut info = SpriteSpawnInfo::default();
        let spawned = self.sprite_spawn_dynamically(slot, props::EXPLOSION, &mut info);
        if spawned < 0 {
            return;
        }
        let spawned = spawned as usize;
        self.game.set_u8(at::LOAD_CHR_HALFSLOT_EVEN_ODD, 11);
        self.game.set_sprite_state(spawned, 4);
        self.game.set_sprite_flags2(spawned, 3);
        self.game.set_sprite_cel_flags(spawned, 0x0c);
        const RANDOM_XY: [i8; 16] = [0, 4, 8, 12, -4, -8, -12, 0, 0, 8, 16, 24, -24, -16, -8, 0];
        let bank = if huge { 8 } else { 0 };
        let x = RANDOM_XY[usize::from(self.hooks.random_u8(&mut self.game) & 7) | bank];
        let y = RANDOM_XY[usize::from(self.hooks.random_u8(&mut self.game) & 7) | bank];
        self.sprite_set_x(spawned, info.r0_x.wrapping_add(x as i16 as u16));
        self.sprite_set_y(
            spawned,
            info.r2_y
                .wrapping_add(y as i16 as u16)
                .wrapping_sub(u16::from(info.r4_z)),
        );
        self.game.set_sprite_main_delay(spawned, 31);
        self.game.set_sprite_scratch_a(spawned, 31);
    }

    pub fn sprite_module_drown(&mut self, slot: usize) {
        const DRAW: [DrawMultipleData; 8] = [
            DrawMultipleData {
                x: -7,
                y: -7,
                char_flags: 0x0480,
                ext: 0,
            },
            DrawMultipleData {
                x: 14,
                y: -6,
                char_flags: 0x0483,
                ext: 0,
            },
            DrawMultipleData {
                x: -6,
                y: -6,
                char_flags: 0x04cf,
                ext: 0,
            },
            DrawMultipleData {
                x: 13,
                y: -5,
                char_flags: 0x04df,
                ext: 0,
            },
            DrawMultipleData {
                x: -4,
                y: -4,
                char_flags: 0x04ae,
                ext: 0,
            },
            DrawMultipleData {
                x: 12,
                y: -4,
                char_flags: 0x44af,
                ext: 0,
            },
            DrawMultipleData {
                x: 0,
                y: 0,
                char_flags: 0x04e7,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 0,
                char_flags: 0x04e7,
                ext: 2,
            },
        ];
        const FLAGS: [u8; 4] = [0, 0x40, 0xc0, 0x80];
        const CHAR: [u8; 11] = [
            0xc0, 0xc0, 0xc0, 0xc0, 0xcd, 0xcd, 0xcd, 0xcb, 0xcb, 0xcb, 0xcb,
        ];
        if self.game.sprite(slot).ai_state() != 0 {
            if self.game.sprite(slot).scratch_a() == 6 {
                self.cel_allocate_from_region_c(8);
            }
            self.game
                .set_sprite_flags3(slot, self.game.sprite(slot).flags3() ^ 16);
            self.sprite_draw_single_large(slot);
            let index = self.current_cel_index();
            let delay = self.game.sprite(slot).main_delay();
            if delay == 1 {
                self.game.set_sprite_state(slot, 0);
            }
            let mut entry = cel::read(&self.game, index);
            if delay != 0 {
                entry.charnum = CHAR[usize::from(delay >> 1)];
                entry.flags = 0x24;
                cel::write(&mut self.game, index, entry);
                return;
            }
            entry.charnum = 0x8a;
            entry.flags = FLAGS[usize::from((self.game.sprite(slot).subtype2() >> 2) & 3)] | 0x24;
            cel::write(&mut self.game, index, entry);
            if self.sprite_return_if_paused(slot) {
                return;
            }
            self.game
                .set_sprite_subtype2(slot, self.game.sprite(slot).subtype2().wrapping_add(1));
            self.sprite_move_xy(slot);
            self.sprite_move_z(slot);
            self.game
                .set_sprite_velocity_z(slot, self.game.sprite(slot).velocity_z().wrapping_sub(2));
            if (self.game.sprite(slot).z() as i8) < 0 {
                self.game.set_sprite_z(slot, 0);
                self.game.set_sprite_main_delay(slot, 18);
                self.game
                    .set_sprite_flags3(slot, self.game.sprite(slot).flags3() & !0x10);
            }
        } else {
            if self.sprite_return_if_paused(slot) {
                return;
            }
            if self.game.get_u8(at::FRAME_COUNTER) & 1 == 0 {
                self.game.set_sprite_main_delay(
                    slot,
                    self.game.sprite(slot).main_delay().wrapping_add(1),
                );
            }
            self.game.set_sprite_cel_flags(slot, 0);
            self.game.set_sprite_hit_timer(slot, 0);
            if self.game.sprite(slot).main_delay() == 0 {
                self.game.set_sprite_state(slot, 0);
            }
            let frame = usize::from((self.game.sprite(slot).main_delay() << 1 & 0xf8) >> 2);
            self.sprite_draw_multiple(slot, &DRAW[frame..frame + 2], None);
        }
    }

    pub fn sprite_module_poof(&mut self, slot: usize) {
        const X: [i8; 16] = [-6, 10, 1, 13, -6, 10, 1, 13, -7, 4, -5, 6, -1, 1, -2, 0];
        const Y: [i8; 16] = [-6, -4, 10, 9, -6, -4, 10, 9, -8, -10, 4, 3, -1, -2, 0, 1];
        const CHAR: [u8; 16] = [
            0x9b, 0x9b, 0x9b, 0x9b, 0xb3, 0xb3, 0xb3, 0xb3, 0x8a, 0x8a, 0x8a, 0x8a, 0x8a, 0x8a,
            0x8a, 0x8a,
        ];
        const FLAGS: [u8; 16] = [
            0x24, 0xa4, 0x24, 0xa4, 0xe4, 0x64, 0xa4, 0x24, 0x24, 0xe4, 0xe4, 0xe4, 0x24, 0xe4,
            0xe4, 0xe4,
        ];
        const EXT: [u8; 16] = [0, 0, 0, 0, 0, 0, 0, 0, 2, 2, 2, 2, 2, 2, 2, 2];
        if self.game.sprite(slot).main_delay() == 0 {
            if self.game.character_rules(slot).returns_from_dust
                && self.game.sprite(slot).head_direction() != 0
            {
                let kind = self.game.sprite(slot).kind();
                let x = self.sprite_get_x(slot);
                self.prepare_enemy_drop(slot, kind);
                self.sprite_set_x(slot, x);
                self.game.set_sprite_velocity_z(slot, 0);
                self.game.set_sprite_ignore_projectile(slot, 0);
            } else if self.game.sprite(slot).death_action() == 0 {
                self.force_prize_drop(slot, 2, 2);
            } else {
                self.sprite_do_the_death(slot);
            }
            return;
        }
        let mut info = PrepCelCoordsRet::default();
        if self.sprite_prep_cel_coord_or_double_ret(slot, &mut info) {
            return;
        }
        let mut frame = usize::from((self.game.sprite(slot).main_delay() >> 1) & !3) + 3;
        let first = self.current_cel_index();
        for output in 0..4 {
            self.set_cel_plain(
                first + output,
                u16::from(self.game.get_u8(at::DUNGMAP_VAR7)).wrapping_add(X[frame] as i16 as u16),
                u16::from(self.game.get_u8(at::DUNGMAP_VAR7 + 0x1))
                    .wrapping_add(Y[frame] as i16 as u16),
                CHAR[frame],
                FLAGS[frame],
                EXT[frame],
            );
            frame -= 1;
        }
        self.sprite_correct_cel_entries(slot, 3, 0xff);
    }

    pub fn sprite_draw_distress_custom(&mut self, x: u16, y: u16, time: u8) {
        self.cel_allocate_from_region_a(0x10);
        if time & 0x18 == 0 {
            return;
        }
        let first = self.current_cel_index();
        for output in 0..4 {
            let frame = 3 - output;
            cel::set_helper0(
                &mut self.game,
                first + output,
                x.wrapping_add(SPRITE_DISTRESS_X[frame] as i16 as u16),
                y.wrapping_add(SPRITE_DISTRESS_Y[frame] as i16 as u16),
                0x83,
                0x22,
                0,
            );
        }
    }

    pub fn sprite_draw_falling_helma_beetle(&mut self, slot: usize) {
        const DATA: [DrawMultipleData; 12] = [
            DrawMultipleData {
                x: 0,
                y: 0,
                char_flags: 0x0146,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 0,
                char_flags: 0x0148,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 0,
                char_flags: 0x014a,
                ext: 2,
            },
            DrawMultipleData {
                x: 4,
                y: 4,
                char_flags: 0x014c,
                ext: 0,
            },
            DrawMultipleData {
                x: 4,
                y: 4,
                char_flags: 0x00b7,
                ext: 0,
            },
            DrawMultipleData {
                x: 4,
                y: 4,
                char_flags: 0x0080,
                ext: 0,
            },
            DrawMultipleData {
                x: 0,
                y: 0,
                char_flags: 0x016c,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 0,
                char_flags: 0x016e,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 0,
                char_flags: 0x014e,
                ext: 2,
            },
            DrawMultipleData {
                x: 4,
                y: 4,
                char_flags: 0x015c,
                ext: 0,
            },
            DrawMultipleData {
                x: 4,
                y: 4,
                char_flags: 0x00b7,
                ext: 0,
            },
            DrawMultipleData {
                x: 4,
                y: 4,
                char_flags: 0x0080,
                ext: 0,
            },
        ];
        let mut index = usize::from(self.game.sprite(slot).graphics());
        index += self.game.character_rules(slot).fall_pictures.unwrap_or(0);
        let mut info = PrepCelCoordsRet::default();
        self.sprite_draw_multiple(slot, &DATA[index..index + 1], Some(&mut info));
    }

    pub fn sprite_draw_falling_humanoid(&mut self, slot: usize) {
        let mut info = PrepCelCoordsRet::default();
        if self.sprite_prep_cel_coord_or_double_ret(slot, &mut info) {
            return;
        }
        let graphics = usize::from(self.game.sprite(slot).graphics());
        let count = if graphics < 12 && graphics & 3 == 0 {
            4
        } else {
            1
        };
        let first = self.current_cel_index();
        for output in 0..count {
            let part = count - 1 - output;
            let frame = graphics * 4 + part;
            self.set_cel_plain(
                first + output,
                info.x
                    .wrapping_add(SPRITE_DRAW_FALL1_X[frame] as i16 as u16),
                info.y
                    .wrapping_add(SPRITE_DRAW_FALL1_Y[frame] as i16 as u16),
                SPRITE_DRAW_FALL1_CHAR[frame],
                info.flags ^ SPRITE_DRAW_FALL1_FLAGS[frame],
                SPRITE_DRAW_FALL1_EXT[frame],
            );
        }
        self.sprite_correct_cel_entries(slot, count - 1, 0xff);
    }

    pub fn sprite_correct_cel_entries(&mut self, slot: usize, count: usize, is_large: u8) {
        let first = self.current_cel_index();
        let first_ext = cel::current_size(&self.game);
        let sprite_x = self.sprite_get_x(slot);
        let sprite_y = self.sprite_get_y(slot);
        let scroll_x = sprite_x.wrapping_sub(self.game.get_u16(at::BACK_SCROLL_X)) as u8;
        let scroll_y = sprite_y.wrapping_sub(self.game.get_u16(at::BACK_SCROLL_Y)) as u8;
        for offset in 0..=count {
            let index = first + offset;
            let mut entry = cel::read(&self.game, index);
            let x = sprite_x.wrapping_add((entry.x.wrapping_sub(scroll_x) as i8) as i16 as u16);
            let y = sprite_y.wrapping_add((entry.y.wrapping_sub(scroll_y) as i8) as i16 as u16);
            let ext_address = first_ext + offset;
            let ext = if (is_large as i8) < 0 {
                self.r8(ext_address) & 2
            } else {
                is_large
            };
            self.w8(
                ext_address,
                ext.wrapping_add(u8::from(
                    x.wrapping_sub(self.game.get_u16(at::BACK_SCROLL_X)) >= 0x100,
                )),
            );
            if y.wrapping_add(0x10)
                .wrapping_sub(self.game.get_u16(at::BACK_SCROLL_Y))
                >= 0x100
            {
                entry.y = 0xf0;
                cel::write(&mut self.game, index, entry);
            }
        }
    }

    pub fn overworld_substitute_alternate_secret(&mut self) {
        const SECRET_VALUES: [u8; 16] = [1, 1, 1, 1, 15, 1, 1, 18, 16, 1, 1, 1, 17, 1, 1, 3];
        const SLOT_MASKS: [u8; 16] = [0, 0, 0, 0, 2, 0, 0, 8, 16, 0, 0, 0, 1, 0, 0, 0];
        if self.hooks.random_u8(&mut self.game) & 1 != 0 {
            return;
        }
        let active = (0..16)
            .filter(|&slot| {
                self.game.sprite(slot).state() != 0
                    && self.game.sprite(slot).kind() != props::PORTAL
            })
            .count();
        if active >= 4 || self.game.quest().is_raining(self.game.memory()) {
            return;
        }
        let counter = self.game.get_u8(at::OVERWORLD_SECRET_SUBST_CTR);
        self.game
            .set_u8(at::OVERWORLD_SECRET_SUBST_CTR, counter.wrapping_add(1));
        let index = usize::from(
            (counter & 7)
                + if self.game.get_u8(at::IS_IN_DARK_WORLD) != 0 {
                    8
                } else {
                    0
                },
        );
        if self
            .game
            .quest()
            .ordinary_secrets(self.game.get_u8(at::OVERWORLD_AREA_INDEX) & 0x3f)
            & SLOT_MASKS[index]
            == 0
        {
            self.game
                .set_u8(at::DUNG_SECRETS_UNK1, SECRET_VALUES[index]);
        }
    }
    pub fn garnish_return_if_prep_fails(&mut self, slot: usize) -> Option<(u16, u16)> {
        let x = self
            .garnish_get_x(slot)
            .wrapping_sub(self.game.get_u16(at::BACK_SCROLL_X));
        let y = self
            .garnish_get_y(slot)
            .wrapping_sub(self.game.get_u16(at::BACK_SCROLL_Y));
        if x >= 256 || y >= 256 {
            self.game.set_garnish_kind(slot, 0);
            None
        } else {
            Some((x, y.wrapping_sub(16)))
        }
    }

    pub fn garnish_check_player_collision(&mut self, slot: usize, x: u8, y: u8) {
        if ((slot as u8 ^ self.game.get_u8(at::FRAME_COUNTER)) & 7) != 0
            || self.game.get_u8(at::COUNTDOWN_FOR_BLINK) != 0
            || self.game.get_u8(at::LINK_DISABLE_SPRITE_DAMAGE) != 0
        {
            return;
        }
        let link_x = self
            .game
            .get_u16(at::LINK_X_COORD)
            .wrapping_sub(self.game.get_u16(at::BACK_SCROLL_X)) as u8;
        let link_y = self
            .game
            .get_u16(at::LINK_Y_COORD)
            .wrapping_sub(self.game.get_u16(at::BACK_SCROLL_Y)) as u8;
        if link_x.wrapping_sub(x).wrapping_add(12) < 24
            && link_y.wrapping_sub(y).wrapping_add(22) < 28
        {
            self.game.set_u8(at::LINK_AUXILIARY_STATE, 1);
            self.game.set_u8(at::LINK_INCAPACITATED_TIMER, 16);
            self.game.set_u8(at::LINK_GIVE_DAMAGE, 16);
            self.game.set_u8(
                at::LINK_ACTUAL_VEL_X,
                self.game.get_u8(at::LINK_ACTUAL_VEL_X) ^ 0xff,
            );
            self.game.set_u8(
                at::LINK_ACTUAL_VEL_Y,
                self.game.get_u8(at::LINK_ACTUAL_VEL_Y) ^ 0xff,
            );
        }
    }

    pub fn sprite_bounce_from_tile_collision(&mut self, slot: usize) -> u8 {
        let collision = self.sprite_check_tile_collision(slot);
        if collision & 3 != 0 {
            self.game.set_sprite_velocity_x(
                slot,
                (0u8).wrapping_sub(self.game.sprite(slot).velocity_x()),
            );
            self.game
                .set_sprite_scratch_g(slot, self.game.sprite(slot).scratch_g().wrapping_add(1));
        }
        if collision & 12 != 0 {
            self.game.set_sprite_velocity_y(
                slot,
                (0u8).wrapping_sub(self.game.sprite(slot).velocity_y()),
            );
            self.game
                .set_sprite_scratch_g(slot, self.game.sprite(slot).scratch_g().wrapping_add(1));
            return self.game.sprite(slot).scratch_g();
        }
        0
    }

    pub fn get_tile_attribute(&mut self, floor: u8, x: &mut u16, y: u16) -> u8 {
        let tile = if self.game.get_u8(at::PLAYER_IS_INDOORS) != 0 {
            let mut index = if floor >= 1 { 0x1000 } else { 0 };
            index += usize::from((*x & 0x1f8) >> 3);
            index += usize::from((y & 0x1f8) << 3);
            self.game.get_u8(at::DUNG_BG2_ATTR_TABLE + index)
        } else {
            *x >>= 3;
            self.hooks.tile_attribute(&mut self.game, floor, x, y)
        };
        self.game.set_u8(at::SPRITE_TILETYPE, tile);
        tile
    }

    pub fn sprite_get_tile_attribute(&mut self, slot: usize, x: &mut u16, y: u16) -> u8 {
        self.get_tile_attribute(self.game.sprite(slot).floor(), x, y)
    }

    pub fn sprite_check_tile_collision2(&mut self, slot: usize) {
        self.game.set_sprite_wall_collision(slot, 0);
        if (self.game.sprite(slot).flags4() as i8) < 0
            || self.game.get_u8(at::DUNG_HDR_COLLISION) == 0
        {
            self.sprite_check_tile_collision_single_layer(slot);
            return;
        }
        self.game
            .set_u8(at::CHARACTER_TEMP, self.game.sprite(slot).floor());
        self.game.set_sprite_floor(slot, 1);
        self.sprite_check_tile_collision_single_layer(slot);
        if self.game.get_u8(at::DUNG_HDR_COLLISION) == 4 {
            self.game
                .set_sprite_floor(slot, self.game.get_u8(at::CHARACTER_TEMP));
            return;
        }
        self.game.set_sprite_floor(slot, 0);
        self.sprite_check_tile_collision_single_layer(slot);
        self.set_arr(
            at::LOADING_KIND,
            slot,
            self.game.get_u8(at::SPRITE_TILETYPE),
        );
    }

    pub fn sprite_check_tile_collision_single_layer(&mut self, slot: usize) {
        if self.game.sprite(slot).flags2() & 0x20 != 0 {
            if self.sprite_check_tile_property(slot, 0x6a) {
                self.game.set_sprite_wall_collision(
                    slot,
                    self.game.sprite(slot).wall_collision().wrapping_add(1),
                );
            }
            return;
        }
        if (self.game.sprite(slot).flags4() as i8) < 0
            || self.game.get_u8(at::DUNG_HDR_COLLISION) == 0
        {
            let y_velocity = self.game.sprite(slot).velocity_y();
            if y_velocity != 0 {
                self.sprite_check_for_tile_in_direction_vertical(
                    slot,
                    usize::from(y_velocity as i8 >= 0),
                );
            }
            let x_velocity = self.game.sprite(slot).velocity_x();
            if x_velocity != 0 {
                self.sprite_check_for_tile_in_direction_horizontal(
                    slot,
                    if (x_velocity as i8) < 0 { 2 } else { 3 },
                );
            }
        } else {
            for direction in [1, 0] {
                self.sprite_check_for_tile_in_direction_vertical(slot, direction);
            }
            for direction in [3, 2] {
                self.sprite_check_for_tile_in_direction_horizontal(slot, direction);
            }
        }
        if (self.game.sprite(slot).flags5() as i8) < 0 || self.game.sprite(slot).z() != 0 {
            return;
        }
        self.sprite_check_tile_property(slot, 0x68);
        let tile = self.game.get_u8(at::SPRITE_TILETYPE);
        self.game.set_sprite_scratch_i(slot, tile);
        match tile {
            0x1c if self.game.get_u8(at::SORT_SPRITES_SETTING) != 0
                && self.game.sprite(slot).state() == 11 =>
            {
                self.game.set_sprite_floor(slot, 1);
            }
            0x20 if self.game.sprite(slot).flags() & 1 != 0 => {
                if self.game.get_u8(at::PLAYER_IS_INDOORS) == 0 {
                    self.sprite_func8(slot);
                } else {
                    self.game.set_sprite_state(slot, 5);
                    if self.game.character_rules(slot).fall_pictures.is_some() {
                        self.game
                            .set_sprite_cel_flags(slot, self.game.sprite(slot).cel_flags() & !1);
                        self.game.set_sprite_main_delay(slot, 63);
                    } else {
                        self.game.set_sprite_main_delay(slot, 95);
                    }
                }
            }
            0x0c if self.arr(at::LOADING_KIND, slot) == 0x1c => {
                self.sprite_fall_adjust_position(slot);
                self.game.set_sprite_wall_collision(
                    slot,
                    self.game.sprite(slot).wall_collision() | 0x20,
                );
            }
            0x68..=0x6b => self.sprite_apply_conveyor(slot, tile),
            8 if self.game.get_u8(at::DUNG_HDR_COLLISION) == 4 => {
                self.sprite_apply_conveyor(slot, 0x6a)
            }
            _ => {}
        }
    }

    pub fn sprite_check_for_tile_in_direction_horizontal(&mut self, slot: usize, direction: usize) {
        if !self.sprite_check_tile_in_direction(slot, direction) {
            return;
        }
        self.game.set_sprite_wall_collision(
            slot,
            self.game.sprite(slot).wall_collision() | SPRITE_FUNC7_TAB[direction],
        );
        if self.game.sprite(slot).subtype() & 7 < 5 {
            let displacement = if self.game.sprite(slot).scratch_f() != 0 {
                3
            } else {
                1
            };
            self.sprite_add_xy(
                slot,
                if direction & 1 != 0 {
                    -displacement
                } else {
                    displacement
                },
                0,
            );
        }
    }

    pub fn sprite_check_for_tile_in_direction_vertical(&mut self, slot: usize, direction: usize) {
        if !self.sprite_check_tile_in_direction(slot, direction) {
            return;
        }
        self.game.set_sprite_wall_collision(
            slot,
            self.game.sprite(slot).wall_collision() | SPRITE_FUNC7_TAB[direction],
        );
        if self.game.sprite(slot).subtype() & 7 < 5 {
            let displacement = if self.game.sprite(slot).scratch_f() != 0 {
                3
            } else {
                1
            };
            self.sprite_add_xy(
                slot,
                0,
                if direction & 1 != 0 {
                    -displacement
                } else {
                    displacement
                },
            );
        }
    }

    pub fn sprite_check_tile_in_direction(&mut self, slot: usize, direction: usize) -> bool {
        let flags = self.game.sprite(slot).flags() & 0xf0;
        self.sprite_check_tile_property(slot, 2 * (usize::from(flags >> 2) + direction))
    }

    pub fn sprite_check_tile_property(&mut self, slot: usize, index: usize) -> bool {
        let index = index >> 1;
        let (mut x, y, in_bounds) = if self.game.get_u8(at::PLAYER_IS_INDOORS) != 0 {
            let x = (self.game.get_u16(at::CUR_SPRITE_X).wrapping_add(8) & 0x1ff)
                .wrapping_add_signed(i16::from(SPRITE_FUNC5_X[index]))
                .wrapping_sub(8);
            let y = (self.game.get_u16(at::CUR_SPRITE_Y).wrapping_add(8) & 0x1ff)
                .wrapping_add_signed(i16::from(SPRITE_FUNC5_Y[index]))
                .wrapping_sub(8);
            (x, y, x < 0x200 && y < 0x200)
        } else {
            let x = self
                .game
                .get_u16(at::CUR_SPRITE_X)
                .wrapping_add_signed(i16::from(SPRITE_FUNC5_X[index]));
            let y = self
                .game
                .get_u16(at::CUR_SPRITE_Y)
                .wrapping_add_signed(i16::from(SPRITE_FUNC5_Y[index]));
            let valid = x.wrapping_sub(self.game.get_u16(at::SPRCOLL_X_BASE))
                < self.game.get_u16(at::SPRCOLL_X_SIZE)
                && y.wrapping_sub(self.game.get_u16(at::SPRCOLL_Y_BASE))
                    < self.game.get_u16(at::SPRCOLL_Y_SIZE);
            (x, y, valid)
        };
        if !in_bounds {
            if self.game.sprite(slot).flags2() & 0x40 != 0 {
                self.game.set_sprite_state(slot, 0);
                return false;
            }
            return true;
        }
        let tile = self.sprite_get_tile_attribute(slot, &mut x, y);
        if self.game.sprite(slot).deflection_bits() & 8 != 0 {
            let simplified = SPRITE_SIMPLIFIED_TILE_ATTR[usize::from(tile)];
            if simplified == 4 {
                if self.game.get_u8(at::PLAYER_IS_INDOORS) == 0 {
                    self.game.set_sprite_scratch_e(slot, 4);
                }
            } else if simplified >= 1 {
                return if (0x10..0x14).contains(&self.game.get_u8(at::SPRITE_TILETYPE)) {
                    self.entity_check_sloped_tile_collision(x, y)
                } else {
                    true
                };
            }
            return false;
        }
        if self.game.sprite(slot).flags5() & 0x40 != 0 {
            match self.game.character_rules(slot).water {
                WaterRule::CrossesShallows if tile == 9 => return false,
                WaterRule::StaysIn => return !matches!(tile, 8 | 9),
                WaterRule::StaysInUntilRoused if self.game.sprite(slot).scratch_e() == 0 => {
                    return !matches!(tile, 8 | 9);
                }
                _ => {}
            }
        }
        if SPRITE_FUNC5_TAB3[usize::from(tile)] == 0 {
            return false;
        }
        if (0x10..0x14).contains(&self.game.get_u8(at::SPRITE_TILETYPE)) {
            return self.entity_check_sloped_tile_collision(x, y);
        }
        if self.game.get_u8(at::SPRITE_TILETYPE) == 0x44 {
            if self.game.sprite(slot).scratch_f() != 0 && self.game.sprite(slot).damage() as i8 >= 0
            {
                let damage = if self.game.character_rules(slot).fears_spikes
                    && self.hooks.enhanced_features0() & 4096 != 0
                {
                    if self.game.sprite(slot).hit_timer() != 0 {
                        return true;
                    }
                    6
                } else {
                    4
                };
                self.ancilla_check_damage_to_sprite_preset(slot, damage);
                if self.game.sprite(slot).hit_timer() != 0 {
                    self.game.set_sprite_hit_timer(slot, 153);
                    self.game.set_sprite_scratch_f(slot, 0);
                }
            }
        } else if self.game.get_u8(at::SPRITE_TILETYPE) == 0x20 {
            return self.game.sprite(slot).flags() & 1 == 0
                || self.game.sprite(slot).scratch_f() == 0;
        }
        true
    }

    pub fn entity_check_sloped_tile_collision(&self, x: u16, y: u16) -> bool {
        let a = (y & 7) as u8;
        let slope = self.game.get_u8(at::SPRITE_TILETYPE).wrapping_sub(0x10);
        let b = SLOPED_TILE[usize::from(slope) * 8 + usize::from(x & 7)] as u8;
        if slope < 2 { b >= a } else { a >= b }
    }

    pub fn sprite_fall_adjust_position(&mut self, slot: usize) {
        self.sprite_add_xy(
            slot,
            self.game.get_u16(at::DUNG_FLOOR_X_VEL) as i16,
            self.game.get_u16(at::DUNG_FLOOR_Y_VEL) as i16,
        );
    }

    pub fn cel_allocate_defer_to_player(&mut self, slot: usize) {
        if self.game.sprite(slot).floor() != self.game.get_u8(at::LINK_IS_ON_LOWER_LEVEL) {
            return;
        }
        let right = self.sprite_is_right_of_link(slot);
        if right.b.wrapping_add(0x10) >= 0x20 {
            return;
        }
        let below = self.sprite_is_below_link(slot);
        if below.b.wrapping_add(0x20) >= 0x48 {
            return;
        }
        let bytes = (self.game.sprite(slot).flags2() & 0x1f).wrapping_add(1) << 2;
        if below.a != 0 {
            self.cel_allocate_from_region_c(bytes);
        } else {
            self.cel_allocate_from_region_b(bytes);
        }
    }

    pub fn sprite_return_if_recoiling(&mut self, slot: usize) -> bool {
        let mut timer = self.game.sprite(slot).scratch_f();
        if timer == 0 {
            return false;
        }
        if timer & 0x7f == 0 {
            self.game.set_sprite_scratch_f(slot, 0);
            return false;
        }
        let old_y = self.game.sprite(slot).velocity_y();
        let old_x = self.game.sprite(slot).velocity_x();
        timer = timer.wrapping_sub(1);
        self.game.set_sprite_scratch_f(slot, timer);
        if timer == 0
            && (self.game.sprite(slot).recoil_x().wrapping_add(0x20) >= 0x40
                || self.game.sprite(slot).recoil_y().wrapping_add(0x20) >= 0x40)
        {
            timer = 144;
            self.game.set_sprite_scratch_f(slot, timer);
        }
        if (timer as i8) >= 0
            && self.game.get_u8(at::FRAME_COUNTER)
                & SPRITE2_RETURN_IF_RECOILING_MASKS[usize::from(timer >> 2)]
                == 0
        {
            self.game
                .set_sprite_velocity_y(slot, self.game.sprite(slot).recoil_y());
            self.game
                .set_sprite_velocity_x(slot, self.game.sprite(slot).recoil_x());
            let collision = if (self.game.sprite(slot).bump_damage() as i8) >= 0 {
                self.sprite_check_tile_collision(slot) & 0xf
            } else {
                0
            };
            if collision != 0 {
                if collision < 4 {
                    self.game.set_sprite_recoil_x(slot, 0);
                    self.game.set_sprite_velocity_x(slot, 0);
                } else {
                    self.game.set_sprite_recoil_y(slot, 0);
                    self.game.set_sprite_velocity_y(slot, 0);
                }
            } else {
                self.sprite_move_xy(slot);
            }
        }
        self.game.set_sprite_velocity_y(slot, old_y);
        self.game.set_sprite_velocity_x(slot, old_x);
        !self.game.character_rules(slot).acts_while_recoiling
    }

    pub fn sprite_nullify_hookshot_drag(&mut self) {
        for slot in (0..5).rev() {
            if self.arr(at::ANCILLA_TYPE, slot) & 0x1f == 0
                && self.game.get_u8(at::RELATED_TO_HOOKSHOT) != 0
            {
                self.game.set_u8(at::RELATED_TO_HOOKSHOT, 0);
                break;
            }
        }
        self.game.set_u8(
            at::LINK_X_COORD_SAFE_RETURN_HI,
            (self.game.get_u16(at::LINK_X_COORD) >> 8) as u8,
        );
        self.game.set_u8(
            at::LINK_Y_COORD_SAFE_RETURN_HI,
            (self.game.get_u16(at::LINK_Y_COORD) >> 8) as u8,
        );
        self.game
            .set_u16(at::LINK_X_COORD, self.game.get_u16(at::LINK_X_COORD_PREV));
        self.game
            .set_u16(at::LINK_Y_COORD, self.game.get_u16(at::LINK_Y_COORD_PREV));
        SpriteHooks::handle_indoor_camera_and_doors(self.hooks, &mut self.game);
    }

    pub fn sprite_halt_all_movement(&mut self) {
        self.sprite_nullify_hookshot_drag();
        self.game.set_u8(at::LINK_SPEED_SETTING, 0);
        SpriteHooks::link_cancel_dash(self.hooks, &mut self.game);
    }

    pub fn sprite_behave_as_barrier(&mut self, slot: usize) {
        let flags = self.game.sprite(slot).flags4();
        self.game.set_sprite_flags4(slot, 0);
        if self.sprite_check_damage_to_link_same_layer(slot) {
            self.sprite_halt_all_movement();
        }
        self.game.set_sprite_flags4(slot, flags);
    }

    pub fn sprite_overworld_proximity_motivated_load(&mut self, x: u16, y: u16) {
        let x_relative = x.wrapping_sub(self.game.get_u16(at::SPRCOLL_X_BASE));
        let y_relative = y.wrapping_sub(self.game.get_u16(at::SPRCOLL_Y_BASE));
        if x_relative >= self.game.get_u16(at::SPRCOLL_X_SIZE)
            || y_relative >= self.game.get_u16(at::SPRCOLL_Y_SIZE)
        {
            return;
        }
        let page = (((y_relative >> 8) as u8) * 4) | (x_relative >> 8) as u8;
        let cell = (y as u8 & 0xf0) | ((x >> 4) as u8 & 0x0f);
        self.overworld_load_proxima_sprite_if_alive(u16::from(page) << 8 | u16::from(cell));
    }

    pub fn overworld_load_proxima_sprite_if_alive(&mut self, block: u16) {
        let sprite_to_spawn = self
            .game
            .get_u8(at::SPRITE_WHERE_IN_ROOM + usize::from(block));
        if sprite_to_spawn == 0 {
            return;
        }
        let mask = 0x80 >> (block & 7);
        let loaded_address = at::OVERWORLD_SPRITE_WAS_LOADED + usize::from(block >> 3);
        if self.r8(loaded_address) & mask != 0 {
            return;
        }
        if sprite_to_spawn >= 0xf4 {
            let Some(slot) = self.alloc_overlord() else {
                return;
            };
            self.w8(loaded_address, self.r8(loaded_address) | mask);
            self.game.set_controller_source_position(slot, block);
            let kind = sprite_to_spawn.wrapping_sub(0xf3);
            self.game.set_controller_kind(slot, kind);
            let outdoor_x = self.game.quest().overlord_start(kind).outdoor_x;
            self.game
                .set_controller_x_low(slot, ((block << 4) as u8).wrapping_add_signed(outdoor_x));
            self.game.set_controller_y_low(slot, block as u8 & 0xf0);
            self.game.set_controller_x_high(
                slot,
                ((block >> 8) as u8 & 3)
                    .wrapping_add((self.game.get_u16(at::SPRCOLL_X_BASE) >> 8) as u8),
            );
            self.game.set_controller_y_high(
                slot,
                ((block >> 10) as u8)
                    .wrapping_add((self.game.get_u16(at::SPRCOLL_Y_BASE) >> 8) as u8),
            );
            self.game.set_controller_floor(slot, 0);
            self.game
                .set_controller_spawned_area(slot, self.game.get_u8(at::OVERWORLD_AREA_INDEX));
            self.game.set_controller_scratch_a(slot, 0);
            self.game.set_controller_timer(slot, 0);
            self.game.set_controller_scratch_c(slot, 0);
        } else {
            for number in 0..self.game.group_count() {
                let group = self.game.enter_group(number);
                let free = self.overworld_alloc_sprite(sprite_to_spawn.wrapping_sub(1));
                if let Some(slot) = free {
                    self.place_outdoor_sprite(slot, block, sprite_to_spawn);
                }
                self.game.leave_group(group);
                if free.is_some() {
                    break;
                }
            }
        }
    }

    fn place_outdoor_sprite(&mut self, slot: usize, block: u16, sprite_to_spawn: u8) {
        let mask = 0x80 >> (block & 7);
        let loaded_address = at::OVERWORLD_SPRITE_WAS_LOADED + usize::from(block >> 3);
        self.w8(loaded_address, self.r8(loaded_address) | mask);
        self.game.set_sprite_scratch_n_word(slot, block);
        self.game
            .set_sprite_kind(slot, sprite_to_spawn.wrapping_sub(1));
        self.game.set_sprite_state(slot, 8);
        self.game.set_sprite_x_low(slot, (block << 4) as u8 & 0xf0);
        self.game.set_sprite_y_low(slot, block as u8 & 0xf0);
        self.game.set_sprite_x_high(
            slot,
            ((block >> 8) as u8 & 3)
                .wrapping_add((self.game.get_u16(at::SPRCOLL_X_BASE) >> 8) as u8),
        );
        self.game.set_sprite_y_high(
            slot,
            ((block >> 10) as u8).wrapping_add((self.game.get_u16(at::SPRCOLL_Y_BASE) >> 8) as u8),
        );
        self.game.set_sprite_floor(slot, 0);
        self.game.set_sprite_subtype(slot, 0);
        self.game.set_sprite_death_action(slot, 0);
    }

    pub fn sprite_activate_when_proximal(&mut self) {
        let direction = self.game.get_u8(at::CAMERA_STEP + 0x1);
        if direction == 0 {
            return;
        }
        let extension = self.game.side_reach(0x40);
        let x = self
            .game
            .get_u16(at::BACK_SCROLL_X)
            .wrapping_add(if (direction as i8) < 0 {
                0u16.wrapping_sub(0x10 + extension)
            } else {
                0x110 + extension
            });
        let (above, below) = (self.game.reach_above(), self.game.reach_below());
        let top = self.game.get_u16(at::BACK_SCROLL_Y);
        let mut y = top.wrapping_sub(0x30 + above);
        for _ in 0..22 + (above + below).div_ceil(16) {
            self.sprite_overworld_proximity_motivated_load(x, y);
            y = y.wrapping_add(16);
        }
    }

    pub fn sprite_activate_when_proximal_big(&mut self) {
        let direction = self.game.get_u8(at::CAMERA_STEP);
        if direction == 0 {
            return;
        }
        let extension = self.game.side_reach(0x40);
        let mut x = self
            .game
            .get_u16(at::BACK_SCROLL_X)
            .wrapping_sub(0x30 + extension);
        let y = self
            .game
            .get_u16(at::BACK_SCROLL_Y)
            .wrapping_add(if (direction as i8) < 0 {
                0xfff0 - self.game.reach_above()
            } else {
                0x110 + self.game.reach_below()
            });
        for _ in 0..=(21 + (extension >> 3)) {
            self.sprite_overworld_proximity_motivated_load(x, y);
            x = x.wrapping_add(16);
        }
    }

    pub fn sprite_proximity_activation(&mut self) {
        if self.game.get_u8(at::SUBMODULE_INDEX) != 0 {
            self.sprite_activate_when_proximal();
            self.sprite_activate_when_proximal_big();
        } else {
            if self.game.get_u8(at::SPR_RANGED_BASED_TOGGLER) & 1 == 0 {
                self.sprite_activate_when_proximal();
            } else {
                self.sprite_activate_when_proximal_big();
            }
            self.game.set_u8(
                at::SPR_RANGED_BASED_TOGGLER,
                self.game
                    .get_u8(at::SPR_RANGED_BASED_TOGGLER)
                    .wrapping_add(1),
            );
        }
    }

    pub fn sprite_activate_all_proxima(&mut self) {
        let saved_scroll = self.game.get_u16(at::BACK_SCROLL_X);
        let saved_direction = self.game.get_u8(at::CAMERA_STEP + 0x1);
        self.game.set_u8(at::CAMERA_STEP + 0x1, 0xff);
        let extension = self.game.side_reach(0x40);
        self.game
            .set_u16(at::BACK_SCROLL_X, saved_scroll.wrapping_sub(extension));
        for _ in 0..=(21 + (extension >> 3)) {
            self.sprite_activate_when_proximal();
            self.game.set_u16(
                at::BACK_SCROLL_X,
                self.game.get_u16(at::BACK_SCROLL_X).wrapping_add(16),
            );
        }
        self.game.set_u8(at::CAMERA_STEP + 0x1, saved_direction);
        self.game.set_u16(at::BACK_SCROLL_X, saved_scroll);
    }

    pub fn overworld_load_sprites(&mut self) {
        let area = self.game.get_u16(at::OVERWORLD_AREA_INDEX);
        self.game.set_u16(at::SPRCOLL_X_BASE, (area & 7) << 9);
        self.game
            .set_u16(at::SPRCOLL_Y_BASE, ((area & 0x3f) >> 2 & 0x0e) << 8);
        let size =
            u16::from(self.game.quest().world_layout().sprite_sizes[usize::from(area as u8)]) << 8;
        self.game.set_u16(at::SPRCOLL_X_SIZE, size);
        self.game.set_u16(at::SPRCOLL_Y_SIZE, size);
        let source = self.hooks.overworld_sprite_data(&self.game, area).to_vec();
        for entry in source.as_chunks::<3>().0.iter() {
            if entry[0] == 0xff {
                break;
            }
            if entry[2] == 0xf4 {
                self.game.set_u8(
                    at::BOULDERS_FALLING,
                    self.game.get_u8(at::BOULDERS_FALLING).wrapping_add(1),
                );
                continue;
            }
            let page_y = (entry[0] >> 4) << 2;
            let page = (entry[1] >> 4).wrapping_add(page_y);
            let cell = (entry[1] & 0x0f) | entry[0] << 4;
            self.game.set_u8(
                at::SPRITE_WHERE_IN_ROOM + usize::from(cell) + (usize::from(page) << 8),
                entry[2].wrapping_add(1),
            );
        }
    }

    pub fn sprite_overworld_reload_all_just_load(&mut self) {
        self.sprite_reset_all_no_disable();
        self.overworld_load_sprites();
        self.sprite_activate_all_proxima();
    }

    pub fn sprite_reload_all_overworld(&mut self) {
        self.sprite_disable_all();
        self.sprite_overworld_reload_all_just_load();
    }
    pub fn link_setup_hit_box(&self, hitbox: &mut SpriteHitBox) {
        hitbox.r2 = 8;
        hitbox.r3 = 8;
        let x = self.game.get_u16(at::LINK_X_COORD).wrapping_add(4);
        hitbox.r0_xlo = x as u8;
        hitbox.r8_xhi = (x >> 8) as u8;
        let y = self.game.get_u16(at::LINK_Y_COORD).wrapping_add(8);
        hitbox.r1_ylo = y as u8;
        hitbox.r9_yhi = (y >> 8) as u8;
    }
    pub fn link_setup_hit_box_conditional(&self, hitbox: &mut SpriteHitBox) {
        if self.game.get_u8(at::LINK_DISABLE_SPRITE_DAMAGE) != 0 {
            hitbox.r9_yhi = 0x80;
        } else {
            self.link_setup_hit_box(hitbox);
        }
    }
    pub fn sprite_setup_hit_box(&self, slot: usize, hitbox: &mut SpriteHitBox) {
        if (self.game.sprite(slot).z() as i8) < 0 {
            hitbox.r10_spr_xhi = 0x80;
            return;
        }
        let index = usize::from(self.game.sprite(slot).flags4() & 0x1f);
        let xlow = u16::from(self.game.sprite(slot).x_low())
            .wrapping_add(u16::from(SPRITE_HITBOX_X_LO[index] as u8));
        hitbox.r4_spr_xlo = xlow as u8;
        hitbox.r10_spr_xhi = self
            .game
            .sprite(slot)
            .x_high()
            .wrapping_add(SPRITE_HITBOX_X_HI[index] as u8)
            .wrapping_add((xlow >> 8) as u8);
        let ylow = u16::from(self.game.sprite(slot).y_low())
            .wrapping_add(u16::from(SPRITE_HITBOX_Y_LO[index] as u8));
        let borrow_source = (ylow as u8).wrapping_sub(self.game.sprite(slot).z());
        hitbox.r5_spr_ylo = borrow_source;
        hitbox.r11_spr_yhi = self
            .game
            .sprite(slot)
            .y_high()
            .wrapping_sub(u8::from((ylow as u8) < self.game.sprite(slot).z()))
            .wrapping_add((ylow >> 8) as u8)
            .wrapping_add(SPRITE_HITBOX_Y_HI[index] as u8);
        hitbox.r6_spr_xsize = SPRITE_HITBOX_X_SIZE[index];
        hitbox.r7_spr_ysize = SPRITE_HITBOX_Y_SIZE[index];
    }
    pub fn sprite_setup_hit_box00(&self, slot: usize) -> bool {
        self.game
            .get_u16(at::LINK_X_COORD)
            .wrapping_sub(self.game.get_u16(at::CUR_SPRITE_X))
            .wrapping_add(11)
            < 23
            && self
                .game
                .get_u16(at::LINK_Y_COORD)
                .wrapping_sub(self.game.get_u16(at::CUR_SPRITE_Y))
                .wrapping_add(u16::from(self.game.sprite(slot).z()))
                .wrapping_add(16)
                < 24
    }

    pub fn player_setup_action_hit_box(&self, hitbox: &mut SpriteHitBox) {
        if self.game.get_u8(at::LINK_IS_RUNNING) != 0 {
            let direction = usize::from(self.game.get_u8(at::LINK_DIRECTION_FACING) >> 1);
            let x_offset = u16::from(PLAYER_ACTION_BOX_RUN_X_LO[direction])
                | u16::from(PLAYER_ACTION_BOX_RUN_X_HI[direction]) << 8;
            let y_offset = u16::from(PLAYER_ACTION_BOX_RUN_Y_LO[direction])
                | u16::from(PLAYER_ACTION_BOX_RUN_Y_HI[direction]) << 8;
            let x = self.game.get_u16(at::LINK_X_COORD).wrapping_add(x_offset);
            let y = self.game.get_u16(at::LINK_Y_COORD).wrapping_add(y_offset);
            hitbox.r0_xlo = x as u8;
            hitbox.r8_xhi = (x >> 8) as u8;
            hitbox.r1_ylo = y as u8;
            hitbox.r9_yhi = (y >> 8) as u8;
            hitbox.r2 = 16;
            hitbox.r3 = 16;
            return;
        }
        let mut frame = 0usize;
        if self.game.get_u8(at::LINK_ITEM_IN_HAND) & 10 == 0
            && self.game.get_u8(at::LINK_POSITION_MODE) & 0x10 == 0
        {
            let sword_frame = self.game.get_u8(at::BUTTON_B_FRAMES);
            if (sword_frame as i8) < 0 {
                let x = self.game.get_u16(at::LINK_X_COORD).wrapping_sub(14);
                let y = self.game.get_u16(at::LINK_Y_COORD).wrapping_sub(10);
                hitbox.r0_xlo = x as u8;
                hitbox.r8_xhi = (x >> 8) as u8;
                hitbox.r1_ylo = y as u8;
                hitbox.r9_yhi = (y >> 8) as u8;
                hitbox.r2 = 44;
                hitbox.r3 = 45;
                return;
            }
            if PLAYER_SETUP_ACTION_HIT_BOX_TAB4[usize::from(sword_frame)] != 0 {
                hitbox.r8_xhi = 0x80;
                return;
            }
            frame = usize::from(self.game.get_u8(at::LINK_DIRECTION_FACING)) * 8
                + usize::from(sword_frame)
                + 1;
        }
        let x_offset = PLAYER_SETUP_ACTION_HIT_BOX_X[frame]
            .wrapping_add(self.game.get_u8(at::PLAYER_CEL_X_OFFSET) as i8)
            as i16 as u16;
        let y_offset = PLAYER_SETUP_ACTION_HIT_BOX_Y[frame]
            .wrapping_add(self.game.get_u8(at::PLAYER_CEL_Y_OFFSET) as i8)
            as i16 as u16;
        let x = self.game.get_u16(at::LINK_X_COORD).wrapping_add(x_offset);
        let y = self.game.get_u16(at::LINK_Y_COORD).wrapping_add(y_offset);
        hitbox.r0_xlo = x as u8;
        hitbox.r8_xhi = (x >> 8) as u8;
        hitbox.r1_ylo = y as u8;
        hitbox.r9_yhi = (y >> 8) as u8;
        hitbox.r2 = PLAYER_SETUP_ACTION_HIT_BOX_W[frame] as u8;
        hitbox.r3 = PLAYER_SETUP_ACTION_HIT_BOX_H[frame] as u8;
    }

    pub fn link_update_hit_box_with_sword(&self, hitbox: &mut SpriteHitBox) {
        let sword_frame = self.game.get_u8(at::BUTTON_B_FRAMES);
        if self.game.get_u8(at::LINK_SPIN_ATTACK_STEP_COUNTER) != 0
            || (sword_frame as i8) < 0
            || PLAYER_SETUP_ACTION_HIT_BOX_TAB4[usize::from(sword_frame)] != 0
        {
            return;
        }
        let frame = usize::from(self.game.get_u8(at::LINK_DIRECTION_FACING)) * 8
            + usize::from(sword_frame)
            + 1;
        let mut x = self.game.get_u16(at::LINK_X_COORD).wrapping_add(
            PLAYER_SETUP_ACTION_HIT_BOX_X[frame]
                .wrapping_add(self.game.get_u8(at::PLAYER_CEL_X_OFFSET) as i8) as i16
                as u16,
        );
        let mut y = self.game.get_u16(at::LINK_Y_COORD).wrapping_add(
            PLAYER_SETUP_ACTION_HIT_BOX_Y[frame]
                .wrapping_add(self.game.get_u8(at::PLAYER_CEL_Y_OFFSET) as i8) as i16
                as u16,
        );
        hitbox.r2 = PLAYER_SETUP_ACTION_HIT_BOX_W[frame] as u8;
        let shrink_x = 6.min(hitbox.r2.saturating_sub(2));
        hitbox.r2 = hitbox.r2.wrapping_sub(shrink_x);
        x = x.wrapping_add(u16::from(shrink_x >> 1));
        hitbox.r3 = PLAYER_SETUP_ACTION_HIT_BOX_H[frame] as u8;
        let shrink_y = 6.min(hitbox.r3.saturating_sub(2));
        hitbox.r3 = hitbox.r3.wrapping_sub(shrink_y);
        y = y.wrapping_add(u16::from(shrink_y >> 1));
        hitbox.r0_xlo = x as u8;
        hitbox.r8_xhi = (x >> 8) as u8;
        hitbox.r1_ylo = y as u8;
        hitbox.r9_yhi = (y >> 8) as u8;
    }

    pub fn sprite_do_hit_boxes_fast(&self, slot: usize, hitbox: &mut SpriteHitBox) {
        if self.game.get_u8(at::DUNGMAP_VAR8 + 0x1) == 0x80 {
            hitbox.r10_spr_xhi = 0x80;
            return;
        }
        let x = self
            .sprite_get_x(slot)
            .wrapping_add((self.game.get_u8(at::DUNGMAP_VAR8 + 0x1) as i8) as i16 as u16);
        let y = self
            .sprite_get_y(slot)
            .wrapping_add((self.game.get_u8(at::DUNGMAP_VAR8) as i8) as i16 as u16);
        hitbox.r4_spr_xlo = x as u8;
        hitbox.r10_spr_xhi = (x >> 8) as u8;
        hitbox.r5_spr_ylo = y as u8;
        hitbox.r11_spr_yhi = (y >> 8) as u8;
        let size = if self.game.character_rules(slot).swings_wide {
            16
        } else {
            3
        };
        hitbox.r6_spr_xsize = size;
        hitbox.r7_spr_ysize = size;
    }

    pub fn sprite_apply_recoil_to_link(&mut self, slot: usize, velocity: u8) {
        let projected = self.sprite_project_speed_towards_link(slot, velocity);
        self.game.set_u8(at::LINK_ACTUAL_VEL_X, projected.x);
        self.game.set_u8(at::LINK_ACTUAL_VEL_Y, projected.y);
        self.game.set_u8(at::LINK_ACTUAL_VEL_Z, velocity >> 1);
        self.game
            .set_u8(at::DUNG_LINE_PTRS_ROW0 + 0x8, velocity >> 1);
        self.game.set_u16(at::LINK_Z_COORD, 0);
    }

    pub fn sprite_attempt_damage_to_link_plus_recoil(&mut self, slot: usize) {
        if self.game.get_u8(at::COUNTDOWN_FOR_BLINK)
            | self.game.get_u8(at::LINK_DISABLE_SPRITE_DAMAGE)
            != 0
        {
            return;
        }
        self.game.set_u8(at::LINK_INCAPACITATED_TIMER, 19);
        self.sprite_apply_recoil_to_link(slot, 24);
        self.game.set_u8(at::LINK_AUXILIARY_STATE, 1);
        let damage_class = self.game.sprite(slot).bump_damage() & 0x0f;
        let armor = self.game.get_u8(at::LINK_ARMOR);
        let damage = PLAYER_DAMAGES[usize::from(damage_class) * 3 + usize::from(armor)];
        self.game.set_u8(at::LINK_GIVE_DAMAGE, damage as u8);
        if self.game.character_rules(slot).pushes_when_charged
            && self.game.sprite(slot).scratch_c() != 0
        {
            self.game.set_u8(
                at::LINK_ACTUAL_VEL_X,
                self.game.sprite(slot).velocity_x().wrapping_mul(2),
            );
            self.game.set_u8(
                at::LINK_ACTUAL_VEL_Y,
                self.game.sprite(slot).velocity_y().wrapping_mul(2),
            );
        }
    }

    pub fn sprite_attempt_damage_to_link_with_collision_check(&mut self, slot: usize) {
        if (slot as u8 ^ self.game.get_u8(at::FRAME_COUNTER)) & 1 != 0 {
            return;
        }
        let mut hitbox = SpriteHitBox::default();
        self.sprite_do_hit_boxes_fast(slot, &mut hitbox);
        self.link_setup_hit_box_conditional(&mut hitbox);
        if Self::check_if_hit_boxes_overlap(&hitbox) {
            self.sprite_attempt_damage_to_link_plus_recoil(slot);
        }
    }
    pub fn sprite_check_damage_to_link(&mut self, slot: usize) -> bool {
        self.game.get_u8(at::LINK_DISABLE_SPRITE_DAMAGE) == 0
            && self.sprite_check_damage_to_player_1(slot)
    }

    pub fn sprite_check_damage_to_player_1(&mut self, slot: usize) -> bool {
        if ((slot as u8 ^ self.game.get_u8(at::FRAME_COUNTER)) & 3)
            | self.game.sprite(slot).hit_timer()
            != 0
        {
            false
        } else {
            self.sprite_check_damage_to_link_same_layer(slot)
        }
    }

    pub fn sprite_check_damage_to_link_same_layer(&mut self, slot: usize) -> bool {
        self.game.sprite(slot).floor() == self.game.get_u8(at::LINK_IS_ON_LOWER_LEVEL)
            && self.sprite_check_damage_to_link_ignore_layer(slot)
    }

    pub fn sprite_check_damage_to_link_ignore_layer(&mut self, slot: usize) -> bool {
        let collision = if self.game.sprite(slot).flags4() != 0 {
            let mut hitbox = SpriteHitBox::default();
            self.link_setup_hit_box(&mut hitbox);
            let kind = self.game.sprite(slot).kind();
            if (props::FIRST_PICKUP..=props::LAST_PICKUP).contains(&kind)
                && self.hooks.enhanced_features0() & 16 != 0
            {
                self.link_update_hit_box_with_sword(&mut hitbox);
            }
            self.sprite_setup_hit_box(slot, &mut hitbox);
            Self::check_if_hit_boxes_overlap(&hitbox)
        } else {
            self.sprite_setup_hit_box00(slot)
        };
        if (self.game.sprite(slot).flags2() as i8) < 0 {
            return collision;
        }
        if !collision || self.game.get_u8(at::LINK_AUXILIARY_STATE) != 0 {
            return false;
        }
        let shield_failure = self.game.get_u8(at::LINK_IS_BUNNY_MIRROR) != 0
            || (self.game.get_u8(at::LINK_STATE_BITS) as i8) < 0
            || self.game.sprite(slot).flags5() & 0x20 == 0
            || self.game.get_u8(at::LINK_SHIELD_TYPE) == 0;
        if !shield_failure {
            self.game.set_sprite_state(slot, 0);
            let direction = if self.game.get_u8(at::BUTTON_B_FRAMES) != 0 {
                SPRITE_DAMAGE_TAB2[usize::from(self.game.get_u8(at::LINK_DIRECTION_FACING) >> 1)]
            } else {
                self.game.get_u8(at::LINK_DIRECTION_FACING)
            };
            if direction == SPRITE_DAMAGE_TAB3[usize::from(self.game.sprite(slot).scratch_d())] {
                self.hooks.sprite_sfx2_with_pan(&mut self.game, slot, 6);
                self.sprite_place_rupulse_spark_2(slot);
                if self.game.sprite(slot).kind() == props::STUCK_ARROW {
                    self.sprite_schedule_for_breakage(slot);
                    return false;
                }
                let rules = self.game.character_rules(slot);
                if rules.bursts_on_contact {
                    self.sprite_func3(slot);
                    return true;
                }
                match rules.shield {
                    ShieldContact::VanishesLoudly => {
                        self.hooks.sprite_sfx3_with_pan(&mut self.game, slot, 0x26);
                        return false;
                    }
                    ShieldContact::BouncesBack => {
                        self.sprite_invert_xy_speeds(slot);
                        self.game
                            .set_sprite_scratch_d(slot, self.game.sprite(slot).scratch_d() ^ 1);
                        self.game.set_sprite_ai_state(
                            slot,
                            self.game.sprite(slot).ai_state().wrapping_add(1),
                        );
                        self.game.set_sprite_state(slot, 9);
                        return false;
                    }
                    ShieldContact::Vanishes => return false,
                }
            }
        }
        self.sprite_attempt_damage_to_link_plus_recoil(slot);
        if self.game.character_rules(slot).bursts_on_contact {
            self.sprite_func3(slot);
        }
        true
    }

    pub fn sprite_check_damage_from_link(&mut self, slot: usize) -> u8 {
        if self.game.sprite(slot).hit_timer() & 0x80 != 0
            || self.game.sprite(slot).floor() != self.game.get_u8(at::LINK_IS_ON_LOWER_LEVEL)
            || self.game.get_u8(at::PLAYER_CEL_Y_OFFSET) == 0x80
        {
            return 0;
        }
        let mut hitbox = SpriteHitBox::default();
        self.player_setup_action_hit_box(&mut hitbox);
        self.sprite_setup_hit_box(slot, &mut hitbox);
        if !Self::check_if_hit_boxes_overlap(&hitbox) {
            return 0;
        }
        self.game.set_u8(at::SET_WHEN_DAMAGING_ENEMIES, 0);
        if self.game.get_u8(at::LINK_POSITION_MODE) & 0x10 != 0 {
            return 3;
        }
        if self.game.get_u8(at::LINK_ITEM_IN_HAND) & 10 != 0 {
            if self.game.character_rules(slot).ignores_hammer {
                return 0;
            }
            if self.game.sprite(slot).state() == 11 && self.game.sprite(slot).unknown5() != 0 {
                self.game.set_sprite_state(slot, 2);
                self.game.set_sprite_main_delay(slot, 32);
                self.game
                    .set_sprite_flags2(slot, (self.game.sprite(slot).flags2() & 0xe0) | 3);
                self.hooks.sprite_sfx2_with_pan(&mut self.game, slot, 0x1f);
                return 3;
            }
        }
        let sword = self.game.character_rules(slot).sword;
        if sword == SwordContact::SwingsOnly {
            if self.game.get_u8(at::BUTTON_B_FRAMES).wrapping_sub(9) as i8 >= 0 {
                return 0;
            }
        } else if sword == SwordContact::TailOnly {
            if self.game.sprite(slot).scratch_a() == 0 {
                self.sprite_apply_recoil_to_link(slot, 48);
                self.game.set_u8(at::SET_WHEN_DAMAGING_ENEMIES, 144);
                self.game.set_u8(at::LINK_INCAPACITATED_TIMER, 16);
                self.hooks.sprite_sfx2_with_pan(&mut self.game, slot, 0x21);
                self.game.set_sprite_aux1_delay(slot, 48);
                let effect = if self.hooks.enhanced_features0() & 4096 != 0 {
                    0x32
                } else {
                    0
                };
                let sound = SoundRequest::at_world_x(&self.game, effect, self.sprite_get_x(slot));
                SoundPort::EffectsB.overwrite(&mut self.game, sound);
                self.link_place_weapon_tink();
                return 1;
            }
        } else if sword == SwordContact::Armored {
            if self.game.is_armored(slot) {
                if self.game.get_u8(at::SET_WHEN_DAMAGING_ENEMIES) == 0 {
                    self.sprite_apply_recoil_to_link(slot, 4);
                    self.game.set_u8(at::LINK_INCAPACITATED_TIMER, 16);
                    self.game.set_u8(at::SET_WHEN_DAMAGING_ENEMIES, 16);
                }
                self.link_place_weapon_tink();
                return 1;
            }
            self.sprite_apply_recoil_to_link(slot, 32);
            self.game.set_u8(at::SET_WHEN_DAMAGING_ENEMIES, 144);
            self.game.set_u8(at::LINK_INCAPACITATED_TIMER, 16);
        } else if let SwordContact::Bumps(parry) = sword {
            let parry = match parry {
                Parry::Never => false,
                Parry::Always => true,
                Parry::WhenFacing => {
                    SPRITE_DAMAGE_TAB3[usize::from(self.game.sprite(slot).scratch_d())]
                        == self.game.get_u8(at::LINK_DIRECTION_FACING)
                }
            };
            self.sprite_attempt_zap_damage(slot);
            self.sprite_apply_recoil_to_link(slot, 32);
            self.game.set_u8(at::SET_WHEN_DAMAGING_ENEMIES, 16);
            self.game.set_u8(at::LINK_INCAPACITATED_TIMER, 16);
            if parry {
                self.game.set_sprite_hit_timer(slot, 0);
                self.link_place_weapon_tink();
            }
            return 0;
        } else if sword == SwordContact::Repels {
            self.sprite_apply_recoil_to_link(slot, 32);
            self.game.set_u8(at::SET_WHEN_DAMAGING_ENEMIES, 144);
            self.game.set_u8(at::LINK_INCAPACITATED_TIMER, 16);
        }
        if self.game.sprite(slot).deflection_bits() & 4 == 0 {
            self.sprite_attempt_zap_damage(slot);
            return 1;
        }
        if self.game.get_u8(at::SET_WHEN_DAMAGING_ENEMIES) == 0 {
            self.sprite_apply_recoil_to_link(slot, 4);
            self.game.set_u8(at::LINK_INCAPACITATED_TIMER, 16);
            self.game.set_u8(at::SET_WHEN_DAMAGING_ENEMIES, 16);
        }
        self.link_place_weapon_tink();
        1
    }

    pub fn guard_parry_sword_attacks(&mut self, slot: usize) {
        if self.game.sprite(slot).floor() != self.game.get_u8(at::LINK_IS_ON_LOWER_LEVEL)
            || self.game.get_u8(at::LINK_INCAPACITATED_TIMER)
                | self.game.get_u8(at::LINK_AUXILIARY_STATE)
                != 0
            || (self.game.sprite(slot).hit_timer() as i8) < 0
        {
            return;
        }
        let mut hitbox = SpriteHitBox::default();
        self.sprite_do_hit_boxes_fast(slot, &mut hitbox);
        if self.game.get_u8(at::LINK_POSITION_MODE) & 0x10 != 0
            || self.game.get_u8(at::PLAYER_CEL_Y_OFFSET) == 0x80
        {
            self.sprite_attempt_damage_to_link_with_collision_check(slot);
            return;
        }
        self.player_setup_action_hit_box(&mut hitbox);
        if (self.game.get_u8(at::BUTTON_B_FRAMES) as i8) < 0
            || !Self::check_if_hit_boxes_overlap(&hitbox)
        {
            self.sprite_setup_hit_box(slot, &mut hitbox);
            if !Self::check_if_hit_boxes_overlap(&hitbox) {
                self.sprite_attempt_damage_to_link_with_collision_check(slot);
            } else {
                self.sprite_attempt_zap_damage(slot);
            }
            return;
        }
        if !self.game.character_rules(slot).swings_wide {
            let random = usize::from(self.hooks.random_u8(&mut self.game) & 7);
            self.game
                .set_sprite_scratch_f(slot, SPRITE_FUNC1_TAB[random]);
        }
        let random = usize::from(self.hooks.random_u8(&mut self.game) & 7);
        self.game
            .set_u8(at::LINK_INCAPACITATED_TIMER, SPRITE_FUNC1_TAB2[random]);
        let velocity = if (self.game.get_u8(at::BUTTON_B_FRAMES).wrapping_sub(9) as i8) < 0 {
            32
        } else {
            24
        };
        let projected = self.sprite_project_speed_towards_link(slot, velocity);
        self.game
            .set_sprite_recoil_x(slot, VelocityByte::from_bits(projected.x).negated().bits());
        self.game
            .set_sprite_recoil_y(slot, VelocityByte::from_bits(projected.y).negated().bits());
        self.sprite_apply_recoil_to_link(
            slot,
            if (self.game.get_u8(at::BUTTON_B_FRAMES).wrapping_sub(9) as i8) < 0 {
                8
            } else {
                16
            },
        );
        self.link_place_weapon_tink();
        self.game.set_u8(at::SET_WHEN_DAMAGING_ENEMIES, 0x90);
    }

    pub fn sprite_attempt_zap_damage(&mut self, slot: usize) {
        let zaps = match self.game.character_rules(slot).shock {
            Shock::Never => false,
            Shock::Always => true,
            Shock::WeakSwords => self.game.get_u8(at::LINK_SWORD_TYPE) < 4,
            Shock::WhileCharged => self.game.sprite(slot).main_delay() != 0,
        };
        if zaps && self.game.sprite(slot).state() == 9 {
            if self.game.get_u8(at::COUNTDOWN_FOR_BLINK) == 0 {
                self.game.set_sprite_aux1_delay(slot, 64);
                self.game.set_u8(at::LINK_ELECTROCUTE_ON_TOUCH, 64);
                self.sprite_attempt_damage_to_link_plus_recoil(slot);
            }
        } else {
            let speed = if (self.game.get_u8(at::BUTTON_B_FRAMES).wrapping_sub(9) as i8) < 0 {
                0x50
            } else {
                0x40
            };
            let velocity = self.sprite_project_speed_towards_link(slot, speed);
            self.game
                .set_sprite_recoil_x(slot, VelocityByte::from_bits(velocity.x).negated().bits());
            self.game
                .set_sprite_recoil_y(slot, VelocityByte::from_bits(velocity.y).negated().bits());
            self.sprite_calculate_sword_damage(slot);
        }
    }

    pub fn sprite_calculate_sword_damage(&mut self, slot: usize) {
        if self.game.sprite(slot).flags3() & 0x40 != 0 {
            return;
        }
        self.game
            .set_sprite_unknown1(slot, self.game.get_u8(at::LINK_IS_RUNNING));
        let mut index = self.game.get_u8(at::LINK_SWORD_TYPE).wrapping_sub(1);
        if self.game.get_u8(at::LINK_IS_RUNNING) == 0 {
            index |= if (self.game.get_u8(at::BUTTON_B_FRAMES) as i8) < 0 {
                4
            } else if (self.game.get_u8(at::BUTTON_B_FRAMES).wrapping_sub(9) as i8) < 0 {
                0
            } else {
                8
            };
        }
        self.game.set_u8(
            at::DAMAGE_TYPE_DETERMINER,
            SPRITE_FUNC14_DAMAGE[usize::from(index)],
        );
        if self.game.get_u8(at::LINK_ITEM_IN_HAND) & 10 != 0 {
            self.game.set_u8(at::DAMAGE_TYPE_DETERMINER, 3);
        }
        self.game.set_u8(at::LINK_SWORD_DELAY_TIMER, 4);
        self.game.set_u8(at::SET_WHEN_DAMAGING_ENEMIES, 16);
        self.sprite_apply_calculated_damage(slot, 0x9d);
    }

    pub fn ancilla_check_damage_to_sprite_preset(&mut self, slot: usize, damage_type: u8) {
        if damage_type == 15 && self.game.sprite(slot).z() != 0 {
            return;
        }
        self.sprite_func15(slot, damage_type);
        if damage_type != 0 && damage_type != 7
            || self.game.sprite(slot).damage() != 0
            || self.game.get_u8(at::REPULSESPARK_TIMER) != 0
        {
            return;
        }
        self.game.set_u8(at::REPULSESPARK_TIMER, 5);
        let ancilla = usize::from(self.game.get_u8(at::CHARACTER_TEMP));
        self.game.set_u8(
            at::REPULSESPARK_X_LO,
            self.game.get_u8(at::ANCILLA_X_LO + ancilla).wrapping_add(4),
        );
        self.game.set_u8(
            at::REPULSESPARK_Y_LO,
            self.game.get_u8(at::ANCILLA_Y_LO + ancilla),
        );
        self.game.set_u8(
            at::REPULSESPARK_FLOOR_STATUS,
            self.game.get_u8(at::LINK_IS_ON_LOWER_LEVEL),
        );
        self.game.set_u8(at::SOUND_EFFECT_1, 0);
        self.hooks.sprite_sfx2_with_pan(&mut self.game, slot, 5);
    }

    pub fn sprite_func15(&mut self, slot: usize, damage_type: u8) {
        self.game.set_u8(at::DAMAGE_TYPE_DETERMINER, damage_type);
        self.sprite_apply_calculated_damage(slot, if damage_type == 8 { 0x35 } else { 0x20 });
    }

    pub fn sprite_apply_calculated_damage(&mut self, slot: usize, hit_timer: u8) {
        if self.game.sprite(slot).flags3() & 0x40 != 0
            || self.game.sprite(slot).kind() >= props::FIRST_PICKUP
        {
            return;
        }
        let damage_type = self.game.get_u8(at::DAMAGE_TYPE_DETERMINER);
        let enemy_class = self.game.get_u8(
            at::ENEMY_DAMAGE_DATA
                + usize::from(self.game.sprite(slot).kind()) * 16
                + usize::from(damage_type),
        );
        let damage = ENEMY_DAMAGES[(usize::from(damage_type) * 8) | usize::from(enemy_class)];
        self.sprite_give_damage(slot, damage, hit_timer);
    }

    pub fn sprite_give_damage(&mut self, slot: usize, damage: u8, hit_timer: u8) {
        if damage == 249 {
            self.sprite_func18(slot, props::FAIRY);
            return;
        }
        if damage == 250 {
            let form = self.game.quest().harmless_form();
            self.sprite_func18(slot, form);
            self.game.set_sprite_ai_state(slot, 2);
            self.game.set_sprite_velocity_z(slot, 32);
            self.game.set_sprite_cel_flags(slot, 8);
            self.game.set_sprite_scratch_f(slot, 0);
            self.game.set_sprite_hit_timer(slot, 0);
            self.game.set_sprite_health(slot, 0);
            self.game.set_sprite_bump_damage(slot, 1);
            self.game.set_sprite_flags5(slot, 1);
            return;
        }
        if damage >= self.game.sprite(slot).damage() {
            self.game.set_sprite_damage(slot, damage);
        }
        if damage == 0 {
            if self.game.get_u8(at::DAMAGE_TYPE_DETERMINER) != 10 {
                if self.game.sprite(slot).flags() & 4 != 0 {
                    self.finish_sprite_damage(slot);
                    return;
                }
                self.game.set_u8(at::LINK_SWORD_DELAY_TIMER, 0);
            }
            self.game.set_sprite_hit_timer(slot, 0);
            self.game.set_sprite_damage(slot, 0);
            return;
        }
        if damage >= 254 && self.game.sprite(slot).state() == 11 {
            self.game.set_sprite_hit_timer(slot, 0);
            self.game.set_sprite_damage(slot, 0);
            return;
        }
        if self.game.character_rules(slot).breaks_when_hit && self.game.sprite(slot).damage() < 0xf0
        {
            self.game.set_sprite_state(slot, 9);
            self.game.set_sprite_ai_state(slot, 4);
            self.game.set_sprite_main_delay(slot, 15);
            self.hooks.sprite_sfx2_with_pan(&mut self.game, slot, 0x28);
            return;
        }
        if self.game.sprite(slot).kind() == props::STUCK_ARROW {
            self.hooks.sprite_sfx2_with_pan(&mut self.game, slot, 5);
            self.sprite_schedule_for_breakage(slot);
            self.sprite_place_weapon_tink(slot);
            return;
        }
        self.game.set_sprite_hit_timer(slot, hit_timer);
        if !self.game.is_armored(slot) {
            let effect = if self.game.sprite(slot).flags() & 2 != 0 {
                0x21
            } else if self.game.sprite(slot).flags5() & 0x10 != 0 {
                0x1c
            } else {
                8
            };
            let sound = SoundRequest::at_world_x(&self.game, effect, self.sprite_get_x(slot));
            SoundPort::EffectsB.overwrite(&mut self.game, sound);
        }
        self.finish_sprite_damage(slot);
    }

    fn finish_sprite_damage(&mut self, slot: usize) {
        let value = if self.game.get_u8(at::DAMAGE_TYPE_DETERMINER) >= 13 {
            0
        } else {
            self.game.character_rules(slot).knockback
        };
        self.game.set_sprite_scratch_f(slot, value);
    }

    pub fn sprite_check_damage_to_and_from_link(&mut self, slot: usize) -> bool {
        self.sprite_check_damage_from_link(slot);
        self.sprite_check_damage_to_link(slot)
    }

    pub fn link_place_weapon_tink(&mut self) {
        if self.game.get_u8(at::REPULSESPARK_TIMER) != 0 {
            return;
        }
        self.game.set_u8(at::REPULSESPARK_TIMER, 5);
        let x = u16::from(self.game.get_u16(at::LINK_X_COORD) as u8)
            + u16::from(self.game.get_u8(at::PLAYER_CEL_X_OFFSET));
        self.game.set_u8(at::REPULSESPARK_X_LO, x as u8);
        let y = u16::from(self.game.get_u16(at::LINK_Y_COORD) as u8)
            + u16::from(self.game.get_u8(at::PLAYER_CEL_Y_OFFSET))
            + (x >> 8);
        self.game.set_u8(at::REPULSESPARK_Y_LO, y as u8);
        self.game.set_u8(
            at::REPULSESPARK_FLOOR_STATUS,
            self.game.get_u8(at::LINK_IS_ON_LOWER_LEVEL),
        );
        let sound = self.hooks.link_calculate_sfx_pan(&self.game) | 5;
        self.game.set_u8(at::SOUND_EFFECT_1, sound);
    }

    pub fn sprite_place_rupulse_spark_2(&mut self, slot: usize) {
        let x = self
            .sprite_get_x(slot)
            .wrapping_sub(self.game.get_u16(at::BACK_SCROLL_X));
        let y = self
            .sprite_get_y(slot)
            .wrapping_sub(self.game.get_u16(at::BACK_SCROLL_Y));
        if x & !0xff != 0 || y & !0xff != 0 {
            return;
        }
        self.game
            .set_u8(at::REPULSESPARK_X_LO, self.game.sprite(slot).x_low());
        self.game
            .set_u8(at::REPULSESPARK_Y_LO, self.game.sprite(slot).y_low());
        self.game.set_u8(at::REPULSESPARK_TIMER, 5);
        self.game.set_u8(
            at::REPULSESPARK_FLOOR_STATUS,
            self.game.sprite(slot).floor(),
        );
    }

    pub fn sprite_place_weapon_tink(&mut self, slot: usize) {
        if self.game.get_u8(at::REPULSESPARK_TIMER) == 0 {
            self.hooks.sprite_sfx2_with_pan(&mut self.game, slot, 5);
            self.sprite_place_rupulse_spark_2(slot);
        }
    }

    pub fn sprite_return_if_lifted_permissive(&mut self, slot: usize) -> bool {
        if self.game.get_u8(at::LINK_IS_RUNNING) != 0 {
            return false;
        }
        if self
            .game
            .get_u8(at::FLAG_IS_SPRITE_TO_PICK_UP_CACHED)
            .wrapping_sub(1)
            != self.game.get_u8(at::CUR_OBJECT_INDEX)
        {
            let mut hitbox = SpriteHitBox::default();
            self.link_setup_hit_box_conditional(&mut hitbox);
            self.sprite_setup_hit_box(slot, &mut hitbox);
            if Self::check_if_hit_boxes_overlap(&hitbox) {
                let value = (slot as u8).wrapping_add(1);
                self.game.set_u8(at::HIT_FLASH_KIND, value);
                self.game.set_u8(at::FLAG_IS_SPRITE_TO_PICK_UP, value);
            }
            false
        } else {
            self.game.set_u8(at::BUTTONS_PRESSED_2, 0);
            self.game.set_sprite_scratch_e(slot, 0);
            self.hooks.sprite_sfx2_with_pan(&mut self.game, slot, 0x1d);
            self.game
                .set_sprite_unknown4(slot, self.game.sprite(slot).state());
            self.game.set_sprite_state(slot, 10);
            self.game.set_sprite_main_delay(slot, 16);
            self.game.set_sprite_unknown3(slot, 0);
            self.game.set_sprite_scratch_i(slot, 0);
            let direction = usize::from(self.sprite_direction_to_face_link(slot).0);
            self.game.set_u8(
                at::LINK_DIRECTION_FACING,
                SPRITE_RETURN_IF_LIFTED_DIRS[direction],
            );
            true
        }
    }

    pub fn sprite_return_if_lifted(&mut self, slot: usize) -> bool {
        if self.game.get_u8(at::SUBMODULE_INDEX)
            | self.game.get_u8(at::BUTTON_B_FRAMES)
            | self.game.get_u8(at::FLAG_UNK1)
            != 0
            || self.game.sprite(slot).floor() != self.game.get_u8(at::LINK_IS_ON_LOWER_LEVEL)
        {
            return false;
        }
        if (0..16)
            .rev()
            .any(|other| self.game.sprite(other).state() == 10)
            || self
                .game
                .any_in_other_groups(|group, other| group.state(other) == 10)
        {
            return false;
        }
        if self.game.sprite(slot).kind() != props::BOMB
            && !self.game.character_rules(slot).lifted_while_moving
            && self.game.sprite(slot).velocity_x() | self.game.sprite(slot).velocity_y() != 0
        {
            return false;
        }
        if self.game.get_u8(at::LINK_IS_RUNNING) != 0 {
            return false;
        }
        self.sprite_return_if_lifted_permissive(slot)
    }

    pub fn sprite_check_if_lifted_permissive(&mut self, slot: usize) {
        self.sprite_return_if_lifted_permissive(slot);
    }
    pub fn check_if_hit_boxes_overlap(hitbox: &SpriteHitBox) -> bool {
        if hitbox.r8_xhi == 0x80 || hitbox.r10_spr_xhi == 0x80 {
            return false;
        }
        fn axis(a_low: u8, a_high: u8, a_size: u8, b_low: u8, b_high: u8, b_size: u8) -> bool {
            let mut t = i32::from(b_low) - i32::from(a_low);
            let r15 = (t + i32::from(b_size)) as u8;
            let r12 = b_high.wrapping_sub(a_high).wrapping_sub(u8::from(t < 0));
            t = i32::from(r12) + (((t & 0xff) + 0x80) >> 8);
            if t & 0xff != 0 {
                return t >= 0x100;
            }
            a_size.wrapping_add(b_size) >= r15
        }
        axis(
            hitbox.r1_ylo,
            hitbox.r9_yhi,
            hitbox.r3,
            hitbox.r5_spr_ylo,
            hitbox.r11_spr_yhi,
            hitbox.r7_spr_ysize,
        ) && axis(
            hitbox.r0_xlo,
            hitbox.r8_xhi,
            hitbox.r2,
            hitbox.r4_spr_xlo,
            hitbox.r10_spr_xhi,
            hitbox.r6_spr_xsize,
        )
    }
    pub fn garnish_get_x(&self, slot: usize) -> u16 {
        self.game.garnish(slot).x()
    }
    pub fn garnish_get_y(&self, slot: usize) -> u16 {
        self.game.garnish(slot).y()
    }
    fn garnish_set_x(&mut self, slot: usize, value: u16) {
        self.game.garnish_mut(slot).set_x(value);
    }
    pub fn garnish_set_y(&mut self, slot: usize, value: u16) {
        self.game.garnish_mut(slot).set_y(value);
    }
    pub fn garnish_sparkle_common(&mut self, slot: usize, shift: u8) {
        const CHAR: [u8; 4] = [0x83, 0xc7, 0x80, 0xb7];
        let frame = self.game.garnish_countdown(slot) >> shift;
        let Some((x, y)) = self.garnish_return_if_prep_fails(slot) else {
            return;
        };
        let sprite = usize::from(self.game.garnish_source_sprite(slot));
        let flags = (self.game.sprite(sprite).cel_flags()
            | self.game.sprite(sprite).object_priority())
            & 0xf0
            | 4;
        self.set_cel_plain(
            self.current_cel_index(),
            x,
            y,
            CHAR[usize::from(frame)],
            flags,
            0,
        );
    }

    pub fn garnish_dust_common(&mut self, slot: usize, shift: u8) {
        const CHAR: [u8; 3] = [0xdf, 0xcf, 0xa9];
        let frame = self.game.garnish_countdown(slot) >> shift;
        self.game.set_u8(at::TMP_COUNTER, frame);
        let Some((x, y)) = self.garnish_return_if_prep_fails(slot) else {
            return;
        };
        self.set_cel_plain(
            self.current_cel_index(),
            x,
            y,
            CHAR[usize::from(frame)],
            0x24,
            0,
        );
    }

    pub fn garnish12_sparkle(&mut self, slot: usize) {
        self.garnish_sparkle_common(slot, 2);
    }

    pub fn garnish_simple_sparkle(&mut self, slot: usize) {
        self.garnish_sparkle_common(slot, 3);
    }

    pub fn garnish14_dash_dust(&mut self, slot: usize) {
        self.garnish_dust_common(slot, 2);
    }

    pub fn garnish_water_trail(&mut self, slot: usize) {
        self.garnish_dust_common(slot, 3);
    }

    pub fn garnish01_fire_snake_tail(&mut self, slot: usize) {
        let Some((x, y)) = self.garnish_return_if_prep_fails(slot) else {
            return;
        };
        let sprite = usize::from(self.game.garnish_source_sprite(slot));
        self.set_cel_plain(
            self.current_cel_index(),
            x,
            y,
            0x28,
            self.game.sprite(sprite).cel_flags() | self.game.sprite(sprite).object_priority(),
            2,
        );
    }

    pub fn garnish04_laser_trail(&mut self, slot: usize) {
        const CHAR: [u8; 2] = [0xd2, 0xf3];
        let Some((x, y)) = self.garnish_return_if_prep_fails(slot) else {
            return;
        };
        self.set_cel_plain(
            self.current_cel_index(),
            x,
            y,
            CHAR[usize::from(self.game.garnish_cel_flags(slot))],
            0x25,
            0,
        );
    }

    pub fn garnish06_crawler_trail(&mut self, slot: usize) {
        let Some((x, y)) = self.garnish_return_if_prep_fails(slot) else {
            return;
        };
        let sprite = usize::from(self.game.garnish_source_sprite(slot));
        self.set_cel_plain(
            self.current_cel_index(),
            x,
            y,
            0x75,
            self.game.sprite(sprite).cel_flags() | self.game.sprite(sprite).object_priority(),
            0,
        );
    }

    pub fn garnish07_wall_flash(&mut self, slot: usize) {
        const CHAR: [u8; 4] = [0xa8, 0x8a, 0x86, 0x86];
        const FLAGS: [u8; 4] = [0x2d, 0x2c, 0x2c, 0x2c];
        let Some((x, y)) = self.garnish_return_if_prep_fails(slot) else {
            return;
        };
        let frame = usize::from(self.game.garnish_countdown(slot) >> 3);
        self.set_cel_plain(self.current_cel_index(), x, y, CHAR[frame], FLAGS[frame], 2);
    }

    pub fn garnish09_lightning_trail(&mut self, slot: usize) {
        const CHAR: [u8; 8] = [0xcc, 0xec, 0xce, 0xee, 0xcc, 0xec, 0xce, 0xee];
        const FLAGS: [u8; 8] = [0x31, 0x31, 0x31, 0x31, 0x71, 0x71, 0x71, 0x71];
        let Some((x, y)) = self.garnish_return_if_prep_fails(slot) else {
            return;
        };
        let frame = usize::from(self.game.garnish_source_sprite(slot));
        self.set_cel_plain(
            self.current_cel_index(),
            x,
            y,
            CHAR[frame].wrapping_sub(
                if self
                    .game
                    .quest()
                    .lightning_tiles_are_low(self.game.get_u8(at::DUNGEON_ROOM_INDEX2))
                {
                    0x80
                } else {
                    0
                },
            ),
            self.game.get_u8(at::FRAME_COUNTER).wrapping_shl(1) & 0xe | FLAGS[frame],
            2,
        );
        self.garnish_check_player_collision(slot, x as u8, y as u8);
    }

    pub fn garnish0a_cannon_smoke(&mut self, slot: usize) {
        const CHAR: [u8; 2] = [0x8a, 0x86];
        const FLAGS: [u8; 4] = [0x20, 0x10, 0x30, 0x30];
        let Some((x, y)) = self.garnish_return_if_prep_fails(slot) else {
            return;
        };
        let sprite = usize::from(self.game.garnish_source_sprite(slot));
        self.set_cel_plain(
            self.current_cel_index(),
            x,
            y,
            CHAR[usize::from(self.game.garnish_countdown(slot) >> 3)],
            FLAGS[sprite] | 4,
            2,
        );
    }

    pub fn garnish03_falling_tile(&mut self, slot: usize) {
        const XY: [u8; 5] = [4, 0, 0, 0, 0];
        const CHAR: [u8; 5] = [0x80, 0xcc, 0xcc, 0xea, 0xca];
        const FLAGS: [u8; 5] = [0x30, 0x31, 0x31, 0x31, 0x31];
        const EXT: [u8; 5] = [0, 2, 2, 2, 2];
        let countdown = self.game.garnish_countdown(slot);
        let mut value = countdown;
        if countdown == 0x1e {
            value = self.game.get_u8(at::SUBMODULE_INDEX) | self.game.get_u8(at::FLAG_UNK1);
            if value == 0 {
                let x = self.garnish_get_x(slot);
                let y = self.garnish_get_y(slot).wrapping_sub(16);
                self.hooks
                    .dungeon_update_tilemap_with_common_tile(&mut self.game, x, y, 4);
            }
        }
        let frame = usize::from(value >> 3);
        let x = self
            .garnish_get_x(slot)
            .wrapping_add(u16::from(XY[frame]))
            .wrapping_sub(self.game.get_u16(at::BACK_SCROLL_X));
        let y = self
            .garnish_get_y(slot)
            .wrapping_add(u16::from(XY[frame]))
            .wrapping_sub(self.game.get_u16(at::BACK_SCROLL_Y));
        if x < 256 && y < 256 {
            self.set_cel_plain(
                self.current_cel_index(),
                x,
                y.wrapping_sub(16),
                CHAR[frame],
                FLAGS[frame],
                EXT[frame],
            );
        }
    }

    pub fn garnish_execute_upper_slots(&mut self) {
        self.hooks.handle_screen_flash(&mut self.game);
        if self.game.garnish_active_marker() != 0 {
            for slot in (15..30).rev() {
                self.garnish_execute_single(slot);
            }
            self.game.stop_drawing_near();
        }
    }

    pub fn garnish_execute_lower_slots(&mut self) {
        if self.game.garnish_active_marker() != 0 {
            for slot in (0..15).rev() {
                self.garnish_execute_single(slot);
            }
            self.game.stop_drawing_near();
        }
    }

    pub fn garnish_execute_single(&mut self, slot: usize) {
        self.game.set_u8(at::CUR_OBJECT_INDEX, slot as u8);
        let kind = self.game.garnish_kind(slot);
        if kind == 0 {
            return;
        }
        if (kind == 5
            || self.game.get_u8(at::SUBMODULE_INDEX) | self.game.get_u8(at::FLAG_UNK1) == 0)
            && self.game.garnish_mut(slot).tick_lifetime()
        {
            return;
        }
        let bytes = GARNISH_CEL_MEM_SIZE[usize::from(self.game.garnish_kind(slot))];
        if self.game.get_u8(at::SORT_SPRITES_SETTING) != 0 {
            if self.game.garnish_floor(slot) != 0 {
                self.cel_allocate_from_region_f(bytes);
            } else {
                self.cel_allocate_from_region_d(bytes);
            }
        } else {
            self.cel_allocate_from_region_a(bytes);
        }
        let x = [
            self.game.garnish_x_low(slot),
            self.game.garnish_x_high(slot),
        ];
        let y = [
            self.game.garnish_y_low(slot),
            self.game.garnish_y_high(slot),
        ];
        self.game
            .draw_near(u16::from_le_bytes(x), u16::from_le_bytes(y));
        match GARNISH_FUNCS[usize::from(self.game.garnish_kind(slot) - 1)] {
            1 => self.garnish01_fire_snake_tail(slot),
            3 => self.garnish03_falling_tile(slot),
            4 => self.garnish04_laser_trail(slot),
            5 => self.garnish_simple_sparkle(slot),
            6 => self.garnish06_crawler_trail(slot),
            7 => self.garnish07_wall_flash(slot),
            9 => self.garnish09_lightning_trail(slot),
            10 => self.garnish0a_cannon_smoke(slot),
            11 => self.garnish_water_trail(slot),
            0 => {}
            18 => self.garnish12_sparkle(slot),
            effect @ (2 | 8 | 12 | 14..=17 | 19 | 21) => {
                self.hooks.run_scene_garnish(&mut self.game, slot, effect);
            }
            20 => self.garnish14_dash_dust(slot),
            22 => self.garnish16_thrown_item_debris(slot),
            _ => unreachable!(),
        }
    }

    pub fn garnish16_thrown_item_debris(&mut self, slot: usize) {
        let Some((x, y)) = self.garnish_return_if_prep_fails(slot) else {
            return;
        };
        let cel_flags = self.game.garnish_cel_flags(slot);
        if self.game.get_u8(at::LOADED_PICTURE_THEME) >= 3 {
            return;
        }
        let debris = self.game.garnish_source_sprite(slot);
        if debris == 3 {
            self.scatter_debris_draw(slot, x, y);
            return;
        }
        // The C renderer reuses this memory scratch byte for the debris kind.
        self.game.set_u8(at::TMP_COUNTER, debris);
        let mut base = usize::from(((self.game.garnish_countdown(slot) >> 2) ^ 7) << 2);
        if debris == 4 || debris == 2 && self.game.get_u8(at::PLAYER_IS_INDOORS) == 0 {
            base += 0x20;
        }
        let cel = self.current_cel_index();
        for i in (0..=3).rev() {
            let j = base + i;
            let character = if debris == 0 {
                0x4e
            } else if debris >= 0x80 {
                0xf2
            } else {
                SCATTER_DEBRIS_DRAW_CHAR[j]
            };
            cel::set_helper1(
                &mut self.game,
                cel + (3 - i),
                x.wrapping_add_signed(SCATTER_DEBRIS_DRAW_X[j]),
                y.wrapping_add_signed(i16::from(SCATTER_DEBRIS_DRAW_Y[j])) as u8,
                character,
                SCATTER_DEBRIS_DRAW_FLAGS[j] | cel_flags,
                0,
            );
        }
    }

    pub fn scatter_debris_draw(&mut self, slot: usize, x: u16, y: u16) {
        if self.game.garnish_countdown(slot) == 16 {
            self.game.set_garnish_kind(slot, 0);
        }
        let base = usize::from((self.game.garnish_countdown(slot) & 0x0f) >> 2) * 3;
        let cel = self.current_cel_index();
        for i in (0..=2).rev() {
            let j = base + i;
            cel::set_helper1(
                &mut self.game,
                cel + (2 - i),
                x.wrapping_add_signed(i16::from(SCATTER_DEBRIS_DRAW_X2[j])),
                y.wrapping_add_signed(i16::from(SCATTER_DEBRIS_DRAW_Y2[j])) as u8,
                SCATTER_DEBRIS_DRAW_CHAR2[j],
                SCATTER_DEBRIS_DRAW_FLAGS2[j] | 0x22,
                0,
            );
        }
    }
    pub fn sprite_spawn_simple_sparkle_garnish_ex(
        &mut self,
        slot: usize,
        x: u16,
        y: u16,
        limit: usize,
    ) -> i32 {
        let Some(garnish) = self.hooks.garnish_alloc_limit(&mut self.game, limit) else {
            self.game.set_u8(at::WORK + 15, 0xff);
            return -1;
        };
        self.game.set_garnish_kind(garnish, 5);
        self.game.set_garnish_active_marker(5);
        self.garnish_set_x(garnish, self.sprite_get_x(slot).wrapping_add(x));
        self.garnish_set_y(
            garnish,
            self.sprite_get_y(slot)
                .wrapping_add(y)
                .wrapping_sub(u16::from(self.game.sprite(slot).z()))
                .wrapping_add(16),
        );
        self.game.set_garnish_countdown(garnish, 31);
        self.game.set_garnish_source_sprite(garnish, slot as u8);
        self.game
            .set_garnish_floor(garnish, self.game.sprite(slot).floor());
        self.game.set_u8(at::WORK + 15, garnish as u8);
        garnish as i32
    }
    fn alloc_overlord(&self) -> Option<usize> {
        self.game.controllers().find_free()
    }
    fn overworld_alloc_sprite(&self, kind: u8) -> Option<usize> {
        let top = self.game.quest().character_rules(kind).last_outdoor_slot;
        (0..=top).rev().find(|&i| {
            self.game.sprite(i).state() == 0
                || self.game.character_rules(i).yields_slot && self.game.sprite(i).scratch_c() != 0
        })
    }
}

pub const ABSORB_BIG_KEY: [u8; 2] = [0x40, 0x20];
pub const ABSORPTION_SFX: [u8; 15] = [
    0xb, 0xa, 0xa, 0xa, 0xb, 0xb, 0xb, 0xb, 0xb, 0xb, 0xb, 0xb, 0x2f, 0x2f, 0xb,
];

pub use crate::cel::{
    REGION_FALLBACKS as CEL_GET_BUFFER_POS_TAB1, REGION_LIMITS as CEL_GET_BUFFER_POS_TAB0,
};
pub const SPRITE2_RETURN_IF_RECOILING_MASKS: [u8; 6] = [3, 1, 0, 0, 0xc, 3];
pub const SPRITE_HITBOX_X_LO: [i8; 32] = [
    2, 3, 0, -3, -6, 0, 2, -8, 0, -4, -8, 0, -8, -16, 2, 2, 2, 2, 2, -8, 2, 2, -16, -8, -12, 4, -4,
    -12, 5, -32, -2, 4,
];
pub const SPRITE_HITBOX_X_HI: [i8; 32] = [
    0, 0, 0, -1, -1, 0, 0, -1, 0, -1, -1, 0, -1, -1, 0, 0, 0, 0, 0, -1, 0, 0, -1, -1, -1, 0, -1,
    -1, 0, -1, -1, 0,
];
pub const SPRITE_HITBOX_X_SIZE: [u8; 32] = [
    12, 1, 16, 20, 20, 8, 4, 32, 48, 24, 32, 32, 32, 48, 12, 12, 60, 124, 12, 32, 4, 12, 48, 32,
    40, 8, 24, 24, 5, 80, 4, 8,
];
pub const SPRITE_HITBOX_Y_LO: [i8; 32] = [
    0, 3, 4, -4, -8, 2, 0, -16, 12, -4, -8, 0, -10, -16, 2, 2, 2, 2, -3, -12, 2, 10, 0, -12, 16, 4,
    -4, -12, 3, -16, -8, 10,
];
pub const SPRITE_HITBOX_Y_HI: [i8; 32] = [
    0, 0, 0, -1, -1, 0, 0, -1, 0, -1, -1, 0, -1, -1, 0, 0, 0, 0, -1, -1, 0, 0, 0, -1, 0, 0, -1, -1,
    0, -1, -1, 0,
];
pub const SPRITE_HITBOX_Y_SIZE: [u8; 32] = [
    14, 1, 16, 21, 24, 4, 8, 40, 20, 24, 40, 29, 36, 48, 60, 124, 12, 12, 17, 28, 4, 2, 28, 20, 10,
    4, 24, 16, 5, 48, 8, 12,
];
pub const SPRITE_DAMAGE_TAB2: [u8; 4] = [6, 4, 0, 0];
pub const SPRITE_DAMAGE_TAB3: [u8; 4] = [4, 6, 0, 2];
pub const SPRITE_FUNC21_SFX: [u8; 9] = [0x1f, 0x1f, 0x1e, 0x1e, 0x1e, 0x1f, 0x1f, 0x1f, 0x1f];
pub const SPARKLE_GARNISH_XY: [i8; 4] = [-4, 12, 3, 8];
pub const SPRITE_HELD_Z_FOR_FRAME: [u8; 6] = [3, 2, 1, 3, 2, 1];
pub const SPRITE_HELD_X: [i8; 16] = [0, 0, 0, 0, 0, 0, 0, 0, -13, -10, -5, 0, 13, 10, 5, 0];
pub const SPRITE_HELD_Z: [u8; 16] = [13, 14, 15, 16, 0, 10, 22, 16, 8, 11, 14, 16, 8, 11, 14, 16];
pub const SPRITE_HELD_THROW_X_VEL: [i8; 4] = [0, 0, -62, 63];
pub const SPRITE_HELD_THROW_Y_VEL: [i8; 4] = [-62, 63, 0, 0];
pub const SPRITE_HELD_THROW_Z_VEL: [u8; 4] = [4, 4, 4, 4];
pub const SPRITE_STUNNED_MAIN_FUNC1_MASKS: [u8; 7] = [0x7f, 0xf, 3, 1, 0, 0, 0];
pub const SPRITE_FUNC7_TAB: [u8; 4] = [8, 4, 2, 1];
pub const SPRITE_FUNC5_X: [i8; 54] = [
    8, 8, 2, 14, 8, 8, -2, 10, 8, 8, 1, 14, 4, 4, 4, 4, 4, 4, -2, 10, 8, 8, -25, 40, 8, 8, 2, 14,
    8, 8, -8, 23, 8, 8, -20, 36, 8, 8, -1, 16, 8, 8, -1, 16, 8, 8, -8, 24, 8, 8, -8, 24, 8, 3,
];
pub const SPRITE_FUNC5_Y: [i8; 54] = [
    6, 20, 13, 13, 0, 8, 4, 4, 1, 14, 8, 8, 4, 4, 4, 4, -2, 10, 4, 4, -25, 40, 8, 8, 3, 16, 10, 10,
    -8, 25, 8, 8, -20, 36, 8, 8, -1, 16, 8, 8, 14, 3, 8, 8, -8, 24, 8, 8, -8, 32, 8, 8, 12, 4,
];
pub const SPRITE_SIMPLIFIED_TILE_ATTR: [u8; 256] = [
    0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 1, 1, 1, 1, 0, 0, 0, 0, 1, 1, 1, 1, 0, 3, 3, 3,
    0, 0, 0, 0, 0, 0, 1, 1, 4, 4, 4, 4, 4, 4, 4, 4, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 1, 1, 1, 1,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 4, 4, 4, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
];
pub const SPRITE_FUNC5_TAB3: [i8; 256] = [
    0, 1, 2, 3, 2, 0, 0, 0, 0, 1, 0, 1, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 1, 1, 1,
    1, 1, 1, 0, 0, 0, 1, 2, -1, -1, -1, -1, -1, -1, -1, -1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 1,
    1, 1, 1, 0, 1, 1, 1, 1, 1, 0, 1, 0, 1, 0, 0, -1, -1, -1, -1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 1, 0, 2, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 1, 1, 1,
];
pub const SLOPED_TILE: [i8; 32] = [
    7, 6, 5, 4, 3, 2, 1, 0, 0, 1, 2, 3, 4, 5, 6, 7, 0, 1, 2, 3, 4, 5, 6, 7, 7, 6, 5, 4, 3, 2, 1, 0,
];
pub const SPRITE_FUNC1_TAB: [u8; 8] = [15, 15, 24, 15, 15, 19, 15, 15];
pub const SPRITE_FUNC1_TAB2: [u8; 8] = [6, 6, 6, 12, 6, 6, 6, 15];
pub const SCATTER_DEBRIS_DRAW_X: [i16; 64] = [
    0, 8, 0, 8, -2, 9, -1, 9, -4, 9, -1, 10, -6, 9, -1, 12, -7, 9, -2, 13, -9, 9, -3, 14, -4, -4,
    9, 15, -3, -3, -3, 9, -4, 4, 6, 10, -1, 4, 6, 7, 0, 2, 4, 7, 1, 1, 5, 7, 0, -2, 8, 9, -1, -6,
    9, 10, -2, -7, 12, 11, -3, -9, 4, 6,
];
pub const SCATTER_DEBRIS_DRAW_Y: [i8; 64] = [
    0, 0, 8, 8, 0, -1, 10, 10, 0, -3, 11, 7, 1, -4, 12, 8, 1, -4, 13, 9, 2, -4, 16, 10, 14, 14, -4,
    11, 16, 16, 16, -1, 2, -5, 5, 1, 3, -7, 8, 2, 4, -8, 4, 10, -9, 4, 4, 12, -10, 4, 8, 14, -12,
    4, 8, 15, -15, 3, 8, 17, -17, 1, 18, 15,
];
pub const SCATTER_DEBRIS_DRAW_CHAR: [u8; 64] = [
    0x58, 0x58, 0x58, 0x58, 0x58, 0x58, 0x58, 0x58, 0x58, 0x58, 0x58, 0x58, 0x58, 0x58, 0x58, 0x58,
    0x48, 0x58, 0x58, 0x58, 0x48, 0x58, 0x58, 0x48, 0x48, 0x48, 0x58, 0x48, 0x48, 0x48, 0x48, 0x48,
    0x59, 0x59, 0x59, 0x59, 0x59, 0x59, 0x59, 0x59, 0x59, 0x59, 0x59, 0x59, 0x59, 0x59, 0x59, 0x59,
    0x59, 0x59, 0x59, 0x59, 0x59, 0x59, 0x59, 0x59, 0x59, 0x59, 0x59, 0x59, 0x59, 0x59, 0x59, 0x59,
];
pub const SCATTER_DEBRIS_DRAW_FLAGS: [u8; 64] = [
    0x80, 0, 0x80, 0x40, 0x80, 0x40, 0x80, 0, 0, 0xc0, 0, 0x80, 0x80, 0x40, 0x80, 0, 0x80, 0xc0, 0,
    0x80, 0, 0, 0x80, 0, 0x80, 0x80, 0x80, 0x80, 0, 0, 0, 0, 0x40, 0x40, 0x40, 0, 0x40, 0x40, 0x40,
    0, 0x40, 0x40, 0, 0, 0x80, 0, 0x40, 0x40, 0x40, 0, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40,
    0x40, 0, 0, 0x40, 0, 0, 0,
];
pub const SCATTER_DEBRIS_DRAW_X2: [i8; 12] = [-8, 8, 16, -5, 8, 15, -1, 7, 11, 1, 3, 8];
pub const SCATTER_DEBRIS_DRAW_Y2: [i8; 12] = [7, 2, 12, 9, 2, 10, 11, 2, 11, 7, 3, 8];
pub const SCATTER_DEBRIS_DRAW_CHAR2: [u8; 12] = [
    0xe2, 0xe2, 0xe2, 0xe2, 0xf2, 0xf2, 0xf2, 0xe2, 0xe2, 0xf2, 0xe2, 0xe2,
];
pub const SCATTER_DEBRIS_DRAW_FLAGS2: [u8; 12] = [0, 0, 0, 0, 0x80, 0x40, 0, 0x80, 0x40, 0, 0, 0];
pub const SPRITE_FUNC14_DAMAGE: [u8; 12] = [1, 2, 3, 4, 2, 3, 4, 5, 1, 1, 2, 3];
pub const ENEMY_DAMAGES: [u8; 128] = [
    0, 1, 32, 255, 252, 251, 0, 0, 0, 2, 64, 4, 0, 0, 0, 0, 0, 4, 64, 2, 3, 0, 0, 0, 0, 8, 64, 4,
    0, 0, 0, 0, 0, 16, 64, 8, 0, 0, 0, 0, 0, 16, 64, 8, 0, 0, 0, 0, 0, 4, 64, 16, 0, 0, 0, 0, 0,
    255, 64, 255, 252, 251, 0, 0, 0, 4, 64, 255, 252, 251, 32, 0, 0, 100, 24, 100, 0, 0, 0, 0, 0,
    249, 250, 255, 100, 0, 0, 0, 0, 8, 64, 253, 4, 16, 0, 0, 0, 8, 64, 254, 4, 0, 0, 0, 0, 16, 64,
    253, 0, 0, 0, 0, 0, 254, 64, 16, 0, 0, 0, 0, 0, 32, 64, 255, 0, 0, 0, 250,
];
pub const PLAYER_DAMAGES: [i8; 30] = [
    2, 1, 1, 4, 4, 4, 0, 0, 0, 8, 4, 2, 8, 8, 8, 16, 8, 4, 32, 16, 8, 32, 24, 16, 24, 16, 8, 64,
    48, 24,
];
pub const PLAYER_ACTION_BOX_RUN_Y_HI: [u8; 4] = [0xff, 0, 0, 0];
pub const PLAYER_ACTION_BOX_RUN_Y_LO: [u8; 4] = [0xf8, 16, 8, 8];
pub const PLAYER_ACTION_BOX_RUN_X_HI: [u8; 4] = [0, 0, 0xff, 0];
pub const PLAYER_ACTION_BOX_RUN_X_LO: [u8; 4] = [0, 0, 0xf8, 8];
pub const PLAYER_SETUP_ACTION_HIT_BOX_X: [i8; 65] = [
    0, 2, 0, 0, -8, 0, 2, 0, 2, 2, 1, 1, 0, 0, 0, 0, 0, 2, 4, 4, 0, 0, -4, -4, -6, 2, 1, 1, 0, 0,
    0, 0, 0, 0, 0, 0, 2, 2, 4, 4, 2, 2, 2, 2, 0, 0, 0, 0, 0, 0, 0, 0, -4, -4, -10, 0, 2, 2, 0, 0,
    0, 0, 0, 0, 0,
];
pub const PLAYER_SETUP_ACTION_HIT_BOX_W: [i8; 65] = [
    15, 4, 8, 8, 8, 8, 12, 8, 4, 4, 6, 6, 0, 0, 0, 0, 0, 4, 16, 12, 8, 8, 12, 11, 12, 4, 6, 6, 0,
    0, 0, 0, 0, 8, 8, 8, 10, 14, 15, 4, 4, 4, 6, 6, 0, 0, 0, 0, 0, 8, 8, 8, 10, 14, 15, 4, 4, 4, 6,
    6, 0, 0, 0, 0, 0,
];
pub const PLAYER_SETUP_ACTION_HIT_BOX_Y: [i8; 65] = [
    0, 2, 0, 2, 4, 4, 4, 7, 2, 2, 1, 1, 0, 0, 0, 0, 0, 2, 0, 2, -4, -3, -8, 0, 0, 2, 1, 1, 0, 0, 0,
    0, 0, 0, 0, 0, -2, 0, -4, 1, 2, 2, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, -2, 0, -4, 1, 2, 2, 1, 1, 0,
    0, 0, 0, 0,
];
pub const PLAYER_SETUP_ACTION_HIT_BOX_H: [i8; 65] = [
    15, 4, 8, 2, 12, 8, 12, 8, 4, 4, 6, 6, 0, 0, 0, 0, 0, 4, 8, 4, 12, 12, 12, 4, 8, 4, 6, 4, 0, 0,
    0, 0, 0, 8, 8, 8, 8, 8, 12, 4, 4, 4, 6, 6, 0, 0, 0, 0, 0, 8, 8, 8, 8, 8, 12, 4, 4, 4, 6, 6, 0,
    0, 0, 0, 0,
];
pub const PLAYER_SETUP_ACTION_HIT_BOX_TAB4: [i8; 13] = [1, 1, 1, 0, 0, 0, 0, 1, 1, 0, 0, 1, 1];
pub const SPRITE_PREP_AND_DRAW_SINGLE_LARGE_TAB1: [u8; 236] = [
    200, 0, 107, 0, 0, 0, 0, 0, 0, 203, 0, 8, 10, 11, 0, 0, 13, 0, 0, 86, 0, 0, 15, 17, 0, 19, 0,
    0, 0, 0, 20, 0, 21, 27, 0, 42, 42, 248, 0, 182, 0, 0, 0, 170, 0, 0, 28, 0, 0, 0, 0, 0, 0, 0, 0,
    243, 243, 0, 187, 39, 0, 0, 66, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 15, 63, 0, 0, 0, 64, 64, 68, 0,
    0, 0, 0, 71, 70, 0, 0, 72, 74, 101, 101, 0, 0, 0, 0, 0, 143, 0, 0, 76, 78, 78, 78, 78, 0, 48,
    36, 50, 56, 60, 129, 0, 82, 0, 0, 0, 0, 0, 0, 92, 0, 98, 94, 0, 0, 0, 101, 102, 0, 0, 0, 0,
    110, 14, 0, 59, 66, 0, 0, 117, 120, 123, 0, 0, 207, 0, 132, 141, 141, 141, 141, 0, 148, 117,
    160, 0, 0, 162, 166, 0, 0, 0, 177, 0, 181, 0, 189, 0, 0, 0, 105, 0, 0, 0, 0, 0, 92, 0, 214,
    230, 0, 0, 0, 219, 218, 233, 0, 0, 190, 192, 106, 0, 249, 215, 0, 0, 0, 216, 0, 0, 222, 227, 0,
    0, 0, 235, 0, 0, 0, 0, 0, 0, 244, 244, 29, 31, 31, 31, 32, 32, 32, 33, 34, 35, 35, 37, 40, 106,
    246, 41, 0, 0, 205, 206,
];
pub const SPRITE_PREP_AND_DRAW_SINGLE_LARGE_TAB2: [u8; 251] = [
    0xa0, 0xa2, 0xa0, 0xa2, 0x80, 0x82, 0x80, 0x82, 0xea, 0xec, 0x84, 0x4e, 0x61, 0xbd, 0x8c, 0x20,
    0x22, 0xc0, 0xc2, 0xe6, 0xe4, 0x82, 0xaa, 0x84, 0xac, 0x80, 0xa0, 0xca, 0xaf, 0x29, 0x39, 0xb,
    0x6e, 0x60, 0x62, 0x63, 0x4c, 0xea, 0xec, 0x24, 0x6b, 0x24, 0x22, 0x24, 0x26, 0x20, 0x30, 0x21,
    0x2a, 0x24, 0x86, 0x88, 0x8a, 0x8c, 0x8e, 0xa2, 0xa4, 0xa6, 0xa8, 0xaa, 0x84, 0x80, 0x82, 0x6e,
    0x40, 0x42, 0xe6, 0xe8, 0x80, 0x82, 0xc8, 0x8d, 0xe3, 0xe5, 0xc5, 0xe1, 4, 0x24, 0xe, 0x2e,
    0xc, 0xa, 0x9c, 0xc7, 0xb6, 0xb7, 0x60, 0x62, 0x64, 0x66, 0x68, 0x6a, 0xe4, 0xf4, 2, 2, 0, 4,
    0xc6, 0xcc, 0xce, 0x28, 0x84, 0x82, 0x80, 0xe5, 0x24, 0, 2, 4, 0xa0, 0xaa, 0xa4, 0xa6, 0xac,
    0xa2, 0xa8, 0xa6, 0x88, 0x86, 0x8e, 0xae, 0x8a, 0x42, 0x44, 0x42, 0x44, 0x64, 0x66, 0xcc, 0xcc,
    0xca, 0x87, 0x97, 0x8e, 0xae, 0xac, 0x8c, 0x8e, 0xaa, 0xac, 0xd2, 0xf3, 0x84, 0xa2, 0x84, 0xa4,
    0xe7, 0x8a, 0xa8, 0x8a, 0xa8, 0x88, 0xa0, 0xa4, 0xa2, 0xa6, 0xa6, 0xa6, 0xa6, 0x7e, 0x7f, 0x8a,
    0x88, 0x8c, 0xa6, 0x86, 0x8e, 0xac, 0x86, 0xbb, 0xac, 0xa9, 0xb9, 0xaa, 0xba, 0xbc, 0x8a, 0x8e,
    0x8a, 0x86, 0xa, 0xc2, 0xc4, 0xe2, 0xe4, 0xc6, 0xea, 0xec, 0xff, 0xe6, 0xc6, 0xcc, 0xec, 0xce,
    0xee, 0x4c, 0x6c, 0x4e, 0x6e, 0xc8, 0xc4, 0xc6, 0x88, 0x8c, 0x24, 0xe0, 0xae, 0xc0, 0xc8, 0xc4,
    0xc6, 0xe2, 0xe0, 0xee, 0xae, 0xa0, 0x80, 0xee, 0xc0, 0xc2, 0xbf, 0x8c, 0xaa, 0x86, 0xa8, 0xa6,
    0x2c, 0x28, 6, 0xdf, 0xcf, 0xa9, 0x46, 0x46, 0xea, 0xc0, 0xc2, 0xe0, 0xe8, 0xe2, 0xe6, 0xe4,
    0xb, 0x8e, 0xa0, 0xec, 0xea, 0xe9, 0x48, 0x58,
];
pub use crate::cel::REGION_INITIAL_BASES as CEL_RESET_REGION_BASES;
pub const GARNISH_CEL_MEM_SIZE: [u8; 23] = [
    0, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 8, 4, 4, 4, 8, 16,
];
pub const GARNISH_FUNCS: [u8; 22] = [
    1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 0, 14, 15, 16, 17, 18, 19, 20, 21, 22,
];
pub const SPRITE_EXECUTE_SINGLE: [u8; 12] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
pub const SPRITE_FALL_TAB1: [u8; 32] = [
    13, 13, 13, 13, 13, 13, 13, 12, 12, 12, 12, 12, 3, 3, 3, 3, 3, 2, 2, 2, 2, 1, 1, 1, 1, 0, 0, 0,
    0, 0, 0, 0,
];
pub const SPRITE_FALL_TAB2: [u8; 32] = [
    5, 5, 5, 5, 5, 5, 5, 4, 4, 4, 4, 4, 3, 3, 3, 3, 3, 2, 2, 2, 2, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0,
];
pub const SPRITE_FALL_TAB3: [u8; 16] = [
    0xff, 0x3f, 0x1f, 0xf, 0xf, 7, 3, 1, 0xff, 0x3f, 0x1f, 0xf, 7, 3, 1, 0,
];
pub const SPRITE_FALL_TAB4: [i8; 4] = [0, 4, 8, 0];
pub const SPRITE_DRAW_FALL1_X: [i8; 56] = [
    -4, 4, -4, 12, 0, 0, 0, 0, 0, 0, 0, 0, 4, 0, 0, 0, -4, 12, -4, 4, 0, 0, 0, 0, 0, 0, 0, 0, 4, 0,
    0, 0, -4, 12, -4, 4, 0, 0, 0, 0, 0, 0, 0, 0, 4, 0, 0, 0, 4, 0, 0, 0, 4, 0, 0, 0,
];
pub const SPRITE_DRAW_FALL1_Y: [i8; 56] = [
    -4, -4, 4, 12, 0, 0, 0, 0, 0, 0, 0, 0, 4, 0, 0, 0, -4, -4, 12, 4, 0, 0, 0, 0, 0, 0, 0, 0, 4, 0,
    0, 0, -4, -4, 12, 4, 0, 0, 0, 0, 0, 0, 0, 0, 4, 0, 0, 0, 4, 0, 0, 0, 4, 0, 0, 0,
];
pub const SPRITE_DRAW_FALL1_CHAR: [u8; 56] = [
    0xae, 0xa8, 0xa6, 0xaf, 0xaa, 0, 0, 0, 0xac, 0, 0, 0, 0xbe, 0, 0, 0, 0xa8, 0xae, 0xaf, 0xa6,
    0xaa, 0, 0, 0, 0xac, 0, 0, 0, 0xbe, 0, 0, 0, 0xa6, 0xaf, 0xae, 0xa8, 0xaa, 0, 0, 0, 0xac, 0, 0,
    0, 0xbe, 0, 0, 0, 0xb6, 0, 0, 0, 0x80, 0, 0, 0,
];
pub const SPRITE_DRAW_FALL1_FLAGS: [u8; 56] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x40, 0x40, 0x40, 0x40, 0x40, 0, 0, 0, 0x40, 0,
    0, 0, 0x40, 0, 0, 0, 0x80, 0x80, 0x80, 0x80, 0x80, 0, 0, 0, 0x80, 0, 0, 0, 0x80, 0, 0, 0, 1, 0,
    0, 0, 1, 0, 0, 0,
];
pub const SPRITE_DRAW_FALL1_EXT: [u8; 56] = [
    0, 2, 2, 0, 2, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 2, 2, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0,
    2, 0, 0, 2, 2, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];
pub const SPRITE_DISTRESS_X: [i8; 4] = [-3, 2, 7, 11];
pub const SPRITE_DISTRESS_Y: [i8; 4] = [-5, -7, -7, -5];
pub const PRIZE_MASKS: [u8; 7] = [1, 1, 1, 0, 1, 1, 1];
pub const PRIZE_ITEMS: [u8; 56] = [
    0xd8, 0xd8, 0xd8, 0xd8, 0xd9, 0xd8, 0xd8, 0xd9, 0xda, 0xd9, 0xda, 0xdb, 0xda, 0xd9, 0xda, 0xda,
    0xe0, 0xdf, 0xdf, 0xda, 0xe0, 0xdf, 0xd8, 0xdf, 0xdc, 0xdc, 0xdc, 0xdd, 0xdc, 0xdc, 0xde, 0xdc,
    0xe1, 0xd8, 0xe1, 0xe2, 0xe1, 0xd8, 0xe1, 0xe2, 0xdf, 0xd9, 0xd8, 0xe1, 0xdf, 0xdc, 0xd9, 0xd8,
    0xd8, 0xe3, 0xe0, 0xdb, 0xde, 0xd8, 0xdb, 0xe2,
];
pub const PRIZE_Z: [u8; 15] = [
    0, 0x24, 0x24, 0x24, 0x20, 0x20, 0x20, 0x24, 0x24, 0x24, 0x24, 0, 0x24, 0x20, 0x20,
];
pub const PERISH_OVERLAY_X: [i8; 32] = [
    0, 0, 0, 8, 0, 8, 0, 8, 8, 8, 0, 8, 0, 8, 0, 8, 0, 8, 0, 8, 0, 8, 0, 8, -3, 11, -3, 11, -6, 14,
    -6, 14,
];
pub const PERISH_OVERLAY_Y: [i8; 32] = [
    0, 0, 8, 8, 0, 0, 8, 8, 0, 0, 8, 8, 0, 0, 8, 8, 0, 0, 8, 8, 0, 0, 8, 8, -3, -3, 11, 11, -6, -6,
    14, 14,
];
pub const PERISH_OVERLAY_CHAR: [u8; 32] = [
    0, 0xb9, 0, 0, 0xb4, 0xb5, 0xb5, 0xb4, 0xb9, 0, 0, 0, 0xb5, 0xb4, 0xb4, 0xb5, 0xa8, 0xa8, 0xb8,
    0xb8, 0xa8, 0xa8, 0xb8, 0xb8, 0xa9, 0xa9, 0xa9, 0xa9, 0x9b, 0x9b, 0x9b, 0x9b,
];
pub const PERISH_OVERLAY_FLAGS: [u8; 32] = [
    4, 4, 4, 4, 4, 4, 0xc4, 0xc4, 0x44, 4, 4, 4, 0x44, 0x44, 0x84, 0x84, 4, 0x44, 4, 0x44, 4, 0x44,
    4, 0x44, 0x44, 4, 0xc4, 0x84, 4, 0x44, 0x84, 0xc4,
];
pub const SPRITE_RETURN_IF_LIFTED_DIRS: [u8; 4] = [4, 6, 0, 2];
pub const ABSORBABLE_TAB1: [u8; 15] = [0, 1, 1, 1, 2, 2, 2, 0, 1, 1, 2, 2, 1, 2, 2];
pub const ABSORBABLE_TAB2: [u8; 19] = [0, 0, 0, 0, 1, 2, 3, 0, 0, 4, 5, 0, 0, 0, 0, 2, 4, 6, 2];
pub const NUMBERED_ABSORBABLE_X: [i16; 18] = [0, 0, 8, 0, 0, 8, 0, 0, 8, 0, 0, 2, 0, 0, 2, 0, 0, 0];
pub const NUMBERED_ABSORBABLE_Y: [i16; 18] = [0, 0, 8, 0, 0, 8, 0, 0, 8, 0, 8, 8, 0, 8, 8, 0, 8, 8];
pub const NUMBERED_ABSORBABLE_CHAR: [u8; 18] = [
    0x6e, 0x6e, 0x68, 0x6e, 0x6e, 0x78, 0x6e, 0x6e, 0x79, 0x63, 0x73, 0x69, 0x63, 0x73, 0x6a, 0x63,
    0x73, 0x73,
];
pub const NUMBERED_ABSORBABLE_EXT: [u8; 18] =
    [2, 2, 0, 2, 2, 0, 2, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
pub const RUPEES_ABSORPTION: [u8; 3] = [1, 5, 20];
pub const BOMBS_ABSORPTION: [u8; 3] = [1, 4, 8];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::z3_mapping::{OriginalImage, OriginalPlace};

    struct Hooks;
    impl SpriteHooks for Hooks {}

    #[derive(Default)]
    struct GarnishHooks {
        flash_gate: Option<u8>,
        flashes: usize,
        tile_slots: Vec<u8>,
    }
    impl SpriteHooks for GarnishHooks {
        fn handle_screen_flash(&mut self, game: &mut Game<'_>) {
            self.flashes += 1;
            if let Some(marker) = self.flash_gate {
                game.set_garnish_active_marker(marker);
                game.set_garnish_kind(29, 5);
                game.set_garnish_countdown(29, 1);
            }
        }

        fn dungeon_update_tilemap_with_common_tile(
            &mut self,
            game: &mut Game<'_>,
            _x: u16,
            _y: u16,
            _tile: u8,
        ) {
            self.tile_slots.push(game.get_u8(at::CUR_OBJECT_INDEX));
            game.set_garnish_active_marker(0);
            // Slot14 was already visited; slot4 has not yet been visited.
            for slot in [4, 14] {
                game.set_garnish_kind(slot, 13);
                game.set_garnish_countdown(slot, 2);
            }
            // FallingTile must read coordinates live after this callback.
            game.garnish_mut(10).set_x(12);
            game.garnish_mut(10).set_y(44);
        }
    }

    #[test]
    fn garnish_screen_flash_precedes_gate_and_expiry_keeps_full_memory() {
        for marker in [0, 31] {
            let mut bytes = GameState::default();
            bytes.legacy_write(0xfa0, 0xa5);
            let mut expected = bytes.clone();
            expected.legacy_write(crate::garnish_state::ACTIVE_MARKER.address(), marker);
            expected.legacy_write(0x1f800 + 29, if marker == 0 { 5 } else { 0 });
            expected.legacy_write(0x1f90e + 29, if marker == 0 { 1 } else { 0 });
            if marker != 0 {
                expected.legacy_write(0xfa0, 15);
            }
            let mut hooks = GarnishHooks {
                flash_gate: Some(marker),
                ..GarnishHooks::default()
            };
            Sprite::new(&mut bytes, &mut hooks).garnish_execute_upper_slots();
            assert_eq!(hooks.flashes, 1);
            assert_eq!(bytes, expected);
        }
    }

    #[test]
    fn initializer_c_state_ten_branch_keeps_special_kinds_before_room_filter() {
        // Original-C RED found state10/EC or D2 was incorrectly filtered by
        // room. Cover exact prefix writes and other states around that fix.
        for slot in [0, 7, 15] {
            for kind in [0, 0x6c, 0xd2, 0xec, 255] {
                for state in [0, 1, 9, 10] {
                    for room_differs in [false, true] {
                        let mut bytes = GameState::default();
                        let mut game = Game::new(&mut bytes);
                        game.set_sprite_kind(slot, kind);
                        game.set_sprite_state(slot, state);
                        game.set_sprite_room(slot, if room_differs { 0x35 } else { 0x34 });
                        game.set_u8(at::OVERWORLD_AREA_INDEX, 0x34);
                        game.set_u8(at::LINK_STATE_BITS, 0xa5);
                        game.set_u8(at::LINK_PICKING_THROW_STATE, 0x5a);
                        let mut expected = game.memory().clone();
                        if state == 10 {
                            if !matches!(kind, 0xec | 0xd2) {
                                expected.legacy_write(0x308, 0);
                                expected.legacy_write(0x309, 0);
                                expected.legacy_write(0xdd0 + slot, 0);
                            }
                        } else if state != 0 && kind != 0x6c && room_differs {
                            expected.legacy_write(0xdd0 + slot, 0);
                        }
                        let mut hooks = Hooks;
                        Sprite::new(game.bytes_mut(), &mut hooks).sprite_initialize_slots();
                        assert_eq!(game.bytes_mut(), &expected);
                    }
                }
            }
        }
    }

    #[test]
    fn garnish_lower_pass_keeps_live_hook_state_and_reverse_slot_order() {
        let mut bytes = GameState::default();
        let mut hooks = GarnishHooks::default();
        let mut sprite = Sprite::new(&mut bytes, &mut hooks);
        sprite.cel_reset_region_bases();
        sprite.game.set_garnish_active_marker(1);
        sprite.game.set_garnish_kind(10, 3);
        sprite.game.set_garnish_countdown(10, 31);
        sprite.garnish_execute_lower_slots();
        assert_eq!(sprite.game.garnish_active_marker(), 0);
        assert_eq!(sprite.game.garnish_countdown(4), 1);
        assert_eq!(sprite.game.garnish_countdown(14), 2);
        assert_eq!(sprite.game.get_u8(at::CUR_OBJECT_INDEX), 0);
        assert_eq!(
            sprite.game.bytes_at(at::CEL_BUF + 0x30, 4),
            &[16, 32, 0x80, 0x30]
        );
        assert_eq!(hooks.tile_slots, [10]);
        assert_eq!(hooks.flashes, 0);
    }

    #[derive(Default)]
    struct ExecutionHooks {
        random_calls: usize,
    }
    impl SpriteHooks for ExecutionHooks {
        fn random_u8(&mut self, _: &mut Game<'_>) -> u8 {
            self.random_calls += 1;
            3
        }
    }

    struct TerrainHooks;
    impl SpriteHooks for TerrainHooks {
        fn throwable_scenery_flags(&self, kind: u8) -> u8 {
            [0x0c, 0x0c, 0x0c, 0, 0, 0, 0xb0, 0x08, 0xb4][usize::from(kind)]
        }
    }

    struct LoaderHooks;
    impl SpriteHooks for LoaderHooks {
        fn dungeon_sprite_data(&self, _room: u16) -> &[u8] {
            &[1, 0x12, 0x34, 0x21, 0xff, 0, 0]
        }
        fn overworld_sprite_data(&self, _game: &Game<'_>, _area: u16) -> &[u8] {
            &[0x23, 0x45, 0x21, 0xff, 0, 0]
        }
    }

    #[test]
    fn movement_preserves_signed_4_4_velocity_and_subpixels() {
        let mut bytes = GameState::default();
        let mut hooks = Hooks;
        let mut sprites = Sprite::new(&mut bytes, &mut hooks);
        sprites.sprite_set_x(0, 0x1234);
        sprites.game.set_sprite_subpixel_x(0, 0xf8);
        sprites.game.set_sprite_velocity_x(0, (-2i8) as u8);
        sprites.sprite_move_x(0);
        assert_eq!(sprites.sprite_get_x(0), 0x1234);
        assert_eq!(sprites.game.sprite(0).subpixel_x(), 0xd8);
        sprites.game.set_sprite_velocity_x(0, 8);
        sprites.sprite_move_x(0);
        assert_eq!(sprites.sprite_get_x(0), 0x1235);
        assert_eq!(sprites.game.sprite(0).subpixel_x(), 0x58);
    }

    #[test]
    fn coordinate_setters_preserve_fractional_and_neighboring_bytes() {
        let mut bytes = GameState::filled(0xa5);
        let mut expected = bytes.to_image();
        let mut hooks = Hooks;
        let mut sprites = Sprite::new(&mut bytes, &mut hooks);
        sprites.sprite_set_x(15, 0xabcd);
        sprites.sprite_set_y(15, 0x1234);
        expected[(SPRITE_X_LO + 15).address()] = 0xcd;
        expected[(SPRITE_X_HI + 15).address()] = 0xab;
        expected[(SPRITE_Y_LO + 15).address()] = 0x34;
        expected[(SPRITE_Y_HI + 15).address()] = 0x12;
        assert_eq!(sprites.sprite_get_x(15), 0xabcd);
        assert_eq!(sprites.sprite_get_y(15), 0x1234);
        assert_eq!(sprites.game.memory().to_image(), expected);
    }

    #[test]
    fn movement_preserves_all_bytes_outside_the_selected_coordinate() {
        let mut bytes = GameState::filled(0xa5);
        let mut hooks = Hooks;
        let mut sprites = Sprite::new(&mut bytes, &mut hooks);
        for axis in 0..3 {
            let (fraction, low, high, velocity) = match axis {
                0 => (
                    SPRITE_X_SUBPIXEL,
                    SPRITE_X_LO,
                    Some(SPRITE_X_HI),
                    SPRITE_X_VEL,
                ),
                1 => (
                    SPRITE_Y_SUBPIXEL,
                    SPRITE_Y_LO,
                    Some(SPRITE_Y_HI),
                    SPRITE_Y_VEL,
                ),
                _ => (SPRITE_Z_SUBPOS, SPRITE_Z, None, SPRITE_Z_VEL),
            };
            for slot in [0, 15] {
                for pixels in [0u16, 0xff, 0xffff] {
                    for subpixel in [0u8, 0xf8] {
                        for speed in [-128i8, -1, 0, 1, 127] {
                            *sprites.game.bytes_mut() = GameState::filled(0xa5);
                            sprites.set_arr(fraction, slot, subpixel);
                            sprites.set_arr(low, slot, pixels as u8);
                            if let Some(high) = high {
                                sprites.set_arr(high, slot, (pixels >> 8) as u8);
                            }
                            sprites.set_arr(velocity, slot, speed as u8);
                            let mut expected = sprites.game.memory().to_image();
                            let integer = if high.is_some() {
                                pixels
                            } else {
                                pixels & 0xff
                            };
                            let sum = ((u32::from(integer) << 8) | u32::from(subpixel))
                                .wrapping_add((i32::from(speed) << 4) as u32);
                            expected[(fraction + slot).address()] = sum as u8;
                            expected[(low + slot).address()] = (sum >> 8) as u8;
                            if let Some(high) = high {
                                expected[(high + slot).address()] = (sum >> 16) as u8;
                            }
                            match axis {
                                0 => sprites.sprite_move_x(slot),
                                1 => sprites.sprite_move_y(slot),
                                _ => sprites.sprite_move_z(slot),
                            }
                            assert_eq!(sprites.game.memory().to_image(), expected);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn speed_projection_preserves_c_octant_and_signed_bytes() {
        let right = PairU8 { a: 0, b: 40 };
        let below = PairU8 {
            a: 1,
            b: (-20i8) as u8,
        };
        assert_eq!(
            Sprite::<Hooks>::project_speed(right, below, 16),
            ProjectSpeedRet {
                x: 16,
                y: (-8i8) as u8,
                xdiff: 40,
                ydiff: (-20i8) as u8
            }
        );
        assert_eq!(
            Sprite::<Hooks>::project_speed(right, below, 0),
            ProjectSpeedRet::default()
        );
    }

    #[test]
    fn cached_execution_restores_all_twenty_four_live_fields() {
        let mut bytes = GameState::default();
        let mut hooks = ExecutionHooks::default();
        let mut sprites = Sprite::new(&mut bytes, &mut hooks);
        let live = [
            SPRITE_STATE,
            SPRITE_TYPE,
            SPRITE_X_LO,
            SPRITE_X_HI,
            SPRITE_Y_LO,
            SPRITE_Y_HI,
            SPRITE_GRAPHICS,
            SPRITE_A,
            SPRITE_HEAD_DIR,
            SPRITE_CEL_FLAGS,
            SPRITE_OBJ_PRIO,
            SPRITE_D,
            SPRITE_FLAGS2,
            SPRITE_FLOOR,
            SPRITE_AI_STATE,
            SPRITE_FLAGS3,
            SPRITE_B,
            SPRITE_C,
            SPRITE_E,
            SPRITE_SUBTYPE2,
            SPRITE_Z,
            SPRITE_DELAY_MAIN,
            SPRITE_I,
            SPRITE_IGNORE_PROJECTILE,
        ];
        for (i, base) in live.into_iter().enumerate() {
            sprites.set_arr(base, 0, i as u8 + 0x40);
        }
        sprites.set_arr(at::Field::original(0x1d00), 0, 9);
        sprites.set_arr(at::Field::original(0x1d10), 0, 1);
        sprites.uncache_and_execute_sprite(0);
        for (i, base) in live.into_iter().enumerate() {
            assert_eq!(sprites.arr(base, 0), i as u8 + 0x40);
        }
    }

    #[test]
    fn guard_parry_negative_hit_timer_short_circuits_before_randomness() {
        let mut bytes = GameState::default();
        let mut hooks = ExecutionHooks::default();
        let mut sprites = Sprite::new(&mut bytes, &mut hooks);
        sprites.game.set_sprite_floor(0, 0);
        sprites.game.set_sprite_hit_timer(0, 0x80);
        sprites.guard_parry_sword_attacks(0);
        assert_eq!(sprites.hooks.random_calls, 0);
        assert_eq!(sprites.game.sprite(0).scratch_f(), 0);
    }

    #[test]
    fn dispatch_table_inventory_matches_c_function_pointer_tables() {
        assert_eq!(
            SPRITE_EXECUTE_SINGLE,
            [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]
        );
        assert_eq!(GARNISH_FUNCS[12], 0);
        assert_eq!(GARNISH_FUNCS.len(), 22);
        assert_eq!(GARNISH_CEL_MEM_SIZE.len(), 23);
    }

    #[test]
    fn cel_region_allocation_wraps_through_original_eight_positions() {
        let mut bytes = GameState::default();
        let mut hooks = Hooks;
        let mut sprites = Sprite::new(&mut bytes, &mut hooks);
        sprites.game.set_u16(at::CEL_ALLOC_ARR1, 0x1234);
        sprites.cel_reset_region_bases();
        assert_eq!(sprites.game.get_u16(at::CEL_ALLOC_ARR1), 0x1234);
        sprites.game.set_u16(at::CEL_ALLOC_ARR1, 0);
        assert_eq!(sprites.cel_allocate_from_region_a(4), 0x30);
        sprites
            .game
            .set_u16(at::CEL_REGION_BASE, CEL_GET_BUFFER_POS_TAB0[0] - 1);
        assert_eq!(
            sprites.cel_allocate_from_region_a(4),
            CEL_GET_BUFFER_POS_TAB1[0] as u8
        );
        assert_eq!(
            sprites.game.get_u16(at::CEL_EXT_CUR_PTR),
            0xa20 + (CEL_GET_BUFFER_POS_TAB1[0] >> 2)
        );
    }

    #[test]
    fn hitbox_overlap_matches_c_boundary_and_page_rules() {
        let mut box_ = SpriteHitBox {
            r0_xlo: 0xf8,
            r1_ylo: 0x20,
            r2: 8,
            r3: 8,
            r4_spr_xlo: 0x00,
            r5_spr_ylo: 0x27,
            r6_spr_xsize: 8,
            r7_spr_ysize: 8,
            r8_xhi: 0,
            r9_yhi: 1,
            r10_spr_xhi: 1,
            r11_spr_yhi: 1,
        };
        assert!(Sprite::<Hooks>::check_if_hit_boxes_overlap(&box_));
        box_.r5_spr_ylo = 0x28;
        assert!(Sprite::<Hooks>::check_if_hit_boxes_overlap(&box_));
        box_.r5_spr_ylo = 0x29;
        assert!(!Sprite::<Hooks>::check_if_hit_boxes_overlap(&box_));
        box_.r10_spr_xhi = 0x80;
        assert!(!Sprite::<Hooks>::check_if_hit_boxes_overlap(&box_));
    }

    #[test]
    fn reset_all_uses_canonical_memory_regions_and_sentinel() {
        let mut bytes = GameState::filled(0x55);
        let mut hooks = Hooks;
        let mut sprites = Sprite::new(&mut bytes, &mut hooks);
        sprites.game.set_u8(at::FOLLOWER_INDICATOR, 0);
        sprites.sprite_reset_all_no_disable();
        assert_eq!(sprites.game.get_u8(at::SUPER_BOMB_INDICATOR_UNK2), 0xfe);
        assert!(
            sprites
                .game
                .bytes_at(at::SPRITE_WHERE_IN_ROOM, 0x1000)
                .iter()
                .all(|&x| x == 0)
        );
        assert!(
            sprites
                .game
                .bytes_at(at::OVERWORLD_SPRITE_WAS_LOADED, 0x200)
                .iter()
                .all(|&x| x == 0)
        );
        assert!(
            sprites
                .game
                .bytes_at(at::DUNGEON_ROOM_HISTORY, 8)
                .iter()
                .all(|&x| x == 0xff)
        );
    }

    #[test]
    fn overworld_proxima_load_marks_block_and_preserves_packed_coordinates() {
        let mut bytes = GameState::default();
        let mut hooks = Hooks;
        let mut sprites = Sprite::new(&mut bytes, &mut hooks);
        sprites.game.set_u16(at::SPRCOLL_X_BASE, 0x0200);
        sprites.game.set_u16(at::SPRCOLL_Y_BASE, 0x0400);
        let block = 0x0132u16;
        sprites
            .game
            .set_u8(at::SPRITE_WHERE_IN_ROOM + usize::from(block), 0x22);
        sprites.overworld_load_proxima_sprite_if_alive(block);
        assert_eq!(sprites.game.sprite(13).state(), 8);
        assert_eq!(sprites.game.sprite(13).kind(), 0x21);
        assert_eq!(sprites.game.get_u16(at::SPRITE_N + 13 * 2), block);
        assert_eq!(sprites.game.sprite(13).x_low(), 0x20);
        assert_eq!(sprites.game.sprite(13).y_low(), 0x30);
        assert_eq!(sprites.game.sprite(13).x_high(), 3);
        assert_eq!(sprites.game.sprite(13).y_high(), 4);
        assert_ne!(
            sprites
                .game
                .get_u8(at::OVERWORLD_SPRITE_WAS_LOADED + usize::from(block >> 3))
                & (0x80 >> (block & 7)),
            0
        );
    }

    #[test]
    fn dungeon_death_flags_are_sixteen_bit_per_room() {
        let mut bytes = GameState::default();
        let mut hooks = Hooks;
        let mut sprites = Sprite::new(&mut bytes, &mut hooks);
        sprites.game.set_u8(at::PLAYER_IS_INDOORS, 1);
        sprites.game.set_u16(at::DUNGEON_ROOM_INDEX2, 3);
        sprites.game.set_sprite_scratch_n(12, 12);
        sprites.sprite_manually_set_death_flag_uw(12);
        assert_eq!(sprites.game.get_u16(at::SPRITE_WHERE_IN_ROOM + 6), 0x1000);
    }

    #[test]
    fn throwable_terrain_initialization_preserves_external_flag_table_quirks() {
        let mut bytes = GameState::default();
        let mut hooks = TerrainHooks;
        let mut sprites = Sprite::new(&mut bytes, &mut hooks);
        sprites.game.set_u8(at::PLAYER_IS_INDOORS, 1);
        sprites.game.set_u8(at::LINK_IS_ON_LOWER_LEVEL, 1);
        assert_eq!(
            sprites.sprite_spawn_throwable_terrain_silently(2, 0x1234, 0x5678),
            15
        );
        assert_eq!(sprites.game.sprite(15).state(), 10);
        assert_eq!(sprites.game.sprite(15).kind(), 0xec);
        assert_eq!(sprites.sprite_get_x(15), 0x1234);
        assert_eq!(sprites.sprite_get_y(15), 0x5678);
        assert_eq!(sprites.game.sprite(15).cel_flags(), 0x50);
        assert_eq!(sprites.game.sprite(15).unknown4(), 9);
        assert_eq!(sprites.game.get_u8(at::FLAG_IS_SPRITE_TO_PICK_UP), 2);
        assert_eq!(sprites.game.get_u8(at::HIT_FLASH_KIND), 2);
    }

    #[test]
    fn absorbable_rupee_updates_goal_with_wrapping_arithmetic() {
        let mut bytes = GameState::default();
        let mut hooks = Hooks;
        let mut sprites = Sprite::new(&mut bytes, &mut hooks);
        sprites.game.set_sprite_kind(0, 0xda);
        sprites.game.set_sprite_state(0, 9);
        sprites.game.set_u16(at::LINK_RUPEES_GOAL, 0xffff);
        sprites.sprite_handle_absorption_by_player(0);
        assert_eq!(sprites.game.sprite(0).state(), 0);
        assert_eq!(sprites.game.get_u16(at::LINK_RUPEES_GOAL), 4);
    }

    #[test]
    fn moldorm_recoil_damage_253_enters_burn_state_exactly() {
        let mut bytes = GameState::default();
        let mut hooks = Hooks;
        let mut sprites = Sprite::new(&mut bytes, &mut hooks);
        sprites.game.set_sprite_state(3, 9);
        sprites.game.set_sprite_damage(3, 253);
        sprites.game.set_sprite_flags2(3, 0x22);
        sprites.sprite_segment_recoil(3);
        assert_eq!(sprites.game.sprite(3).state(), 7);
        assert_eq!(sprites.game.sprite(3).main_delay(), 0x70);
        assert_eq!(sprites.game.sprite(3).flags2(), 0x24);
        assert_eq!(sprites.game.sprite(3).damage(), 0);
    }

    #[test]
    fn fall_draw_uses_current_cel_pointer_and_corrects_extended_entry() {
        let mut bytes = GameState::default();
        let mut hooks = Hooks;
        let mut sprites = Sprite::new(&mut bytes, &mut hooks);
        sprites.cel_reset_region_bases();
        sprites.cel_allocate_from_region_a(4);
        sprites.sprite_set_x(0, 0x0120);
        sprites.sprite_set_y(0, 0x0040);
        sprites.game.set_u16(at::BACK_SCROLL_X, 0x0100);
        sprites.game.set_u16(at::BACK_SCROLL_Y, 0);
        sprites.game.set_sprite_main_delay(0, 12);
        sprites.sprite_fall_draw(
            0,
            &PrepCelCoordsRet {
                x: 0x20,
                y: 0x40,
                flags: 0x35,
                r4: 0,
            },
        );
        let entry = cel::read(&sprites.game, sprites.current_cel_index());
        assert_eq!(entry.charnum, 0x80);
        assert_eq!(entry.flags, 0x34);
        assert_eq!(
            sprites.r8(at::Field::original(usize::from(
                sprites.game.get_u16(at::CEL_EXT_CUR_PTR)
            ))),
            0
        );
    }

    #[test]
    fn bulk_loaders_decode_packed_dungeon_and_overworld_records() {
        let mut bytes = GameState::default();
        let mut hooks = LoaderHooks;
        let mut sprites = Sprite::new(&mut bytes, &mut hooks);
        sprites.game.set_u16(at::DUNGEON_ROOM_INDEX2, 0x0020);
        sprites.dungeon_load_sprites();
        assert_eq!(sprites.game.get_u8(at::SORT_SPRITES_SETTING), 1);
        assert_eq!(sprites.game.sprite(0).state(), 8);
        assert_eq!(sprites.game.sprite(0).kind(), 0x21);
        // The C loader masks the packed local coordinate to nine bits.
        assert_eq!(sprites.sprite_get_x(0), 0x0140);
        assert_eq!(sprites.sprite_get_y(0), 0x0520);

        sprites.game.set_u16(at::OVERWORLD_AREA_INDEX, 0);
        sprites.overworld_load_sprites();
        let page: u8 = ((0x23u8 >> 4) << 2).wrapping_add(0x45 >> 4);
        let cell: u8 = (0x45 & 0x0f) | 0x23 << 4;
        assert_eq!(
            sprites
                .game
                .get_u8(at::SPRITE_WHERE_IN_ROOM + usize::from(cell) + (usize::from(page) << 8)),
            0x22
        );
    }

    #[test]
    fn buzz_blob_drop_preserves_adjacent_table_overread_value() {
        let mut bytes = GameState::default();
        let mut hooks = Hooks;
        let mut sprites = Sprite::new(&mut bytes, &mut hooks);
        sprites.sprite_set_x(0, 0x1000);
        sprites.prepare_enemy_drop(0, 0x0d);
        assert_eq!(sprites.sprite_get_x(0), 0x1008);
        assert_eq!(sprites.game.sprite(0).velocity_z(), 0);
    }

    #[test]
    fn enemy_hit_sound_pan_follows_enemy_instead_of_link() {
        let mut bytes = GameState::default();
        let mut hooks = Hooks;
        let mut sprites = Sprite::new(&mut bytes, &mut hooks);
        sprites.game.set_u16(at::BACK_SCROLL_X, 0x300);
        sprites.game.set_u16(at::LINK_X_COORD, 0x380);
        sprites.game.set_sprite_flags5(3, 0x10);
        sprites.sprite_set_x(3, 0x330);
        sprites.sprite_give_damage(3, 1, 0x20);
        assert_eq!(sprites.game.get_u8(at::SOUND_EFFECT_2), 0x9c);
        sprites.sprite_func22(3);
        assert_eq!(sprites.game.get_u8(at::SOUND_EFFECT_1), 0xa8);

        sprites.game.set_u16(at::LINK_X_COORD, 0x330);
        sprites.sprite_set_x(3, 0x380);
        sprites.sprite_give_damage(3, 1, 0x20);
        assert_eq!(sprites.game.get_u8(at::SOUND_EFFECT_2), 0x1c);
        sprites.sprite_func22(3);
        assert_eq!(sprites.game.get_u8(at::SOUND_EFFECT_1), 0x28);
    }
}
