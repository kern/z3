//! One-for-one translation of `c/src/sprite_main.c` definitions beginning on
//! source lines 14001 through 20000.
//!
//! State owned by the sprite bank is mutated directly in memory. Operations
//! implemented by another translation unit cross the explicit runtime seam.

#![allow(dead_code)]
#![allow(
    clippy::too_many_arguments,
    clippy::collapsible_if,
    clippy::manual_range_contains,
    clippy::needless_range_loop,
    clippy::precedence,
    clippy::possible_missing_else
)]

use crate::boss_state::*;
use crate::fields as at;
use crate::game::Game;
use crate::sprite::PrepCelCoordsRet;
use crate::sprite_main_bank0::{
    GANON_DRAW_CHARACTER, GANON_DRAW_CHARACTER_2, GANON_DRAW_FLAGS, GANON_DRAW_FLAGS_2,
    GANON_DRAW_X, GANON_DRAW_Y, LARGE_SHADOW_DRAW_DATA, SINUS_LOOKUP_TABLE,
};
use z3_engine::numbers::Amount;

type DrawPiece = (i8, i8, u16, u8);

pub trait SpriteMainBank2aRuntime {
    fn return_if_inactive(&mut self, _game: &mut Game<'_>, _k: usize) -> bool {
        false
    }
    fn return_if_recoiling(&mut self, _game: &mut Game<'_>, _k: usize) -> bool {
        false
    }
    fn move_xy(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn move_y(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn move_x(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn move_z(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn check_tile_collision(&mut self, _game: &mut Game<'_>, _k: usize) -> bool {
        false
    }
    fn check_damage_to_link(&mut self, _game: &mut Game<'_>, _k: usize) -> bool {
        false
    }
    fn check_damage_to_and_from_link(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn direction_to_face_link(&mut self, _game: &mut Game<'_>, _k: usize) -> u8 {
        0
    }
    fn direction_to_face_link_with_differences(
        &mut self,
        _game: &mut Game<'_>,
        _k: usize,
    ) -> (u8, u8) {
        (0, 0)
    }
    fn direction_to_face_location(
        &mut self,
        _game: &mut Game<'_>,
        _k: usize,
        _x: u16,
        _y: u16,
    ) -> u8 {
        0
    }
    fn apply_speed_towards_link(&mut self, _game: &mut Game<'_>, _k: usize, _speed: u8) {}
    fn project_speed_towards_link(
        &mut self,
        _game: &mut Game<'_>,
        _k: usize,
        _speed: u8,
    ) -> (u8, u8) {
        (0, 0)
    }
    fn project_speed_towards_location(
        &mut self,
        _game: &mut Game<'_>,
        _k: usize,
        _x: u16,
        _y: u16,
        _speed: u8,
    ) -> (u8, u8) {
        (0, 0)
    }
    fn approach_target_speed(&mut self, _game: &mut Game<'_>, _k: usize, _x: u8, _y: u8) {}
    fn random_number(&mut self, _game: &mut Game<'_>) -> u8 {
        0
    }
    fn spawn_dynamic(&mut self, _game: &mut Game<'_>, _source: usize, _kind: u8) -> Option<usize> {
        None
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
    fn set_spawned_coordinates(&mut self, _game: &mut Game<'_>, _slot: usize) {}
    fn spawn_fire_phlegm(&mut self, _game: &mut Game<'_>, _k: usize) -> Option<usize> {
        None
    }
    fn spawn_boss_poof(&mut self, _game: &mut Game<'_>, _k: usize) -> Option<usize> {
        None
    }
    fn spawn_poof_garnish(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn garnish_flame_trail(&mut self, _game: &mut Game<'_>, _k: usize, _low: bool) -> usize {
        0
    }
    fn sfx2_with_pan(&mut self, _game: &mut Game<'_>, _k: usize, _sound: u8) {}
    fn sfx3_with_pan(&mut self, _game: &mut Game<'_>, _k: usize, _sound: u8) {}
    fn sfx1_with_pan(&mut self, _game: &mut Game<'_>, _k: usize, _sound: u8) {}
    fn kill_friends(&mut self, _game: &mut Game<'_>) {}
    fn spawn_probe_always(&mut self, _game: &mut Game<'_>, _k: usize, _direction: u8) {}
    fn prep_cel(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn prep_cel_or_double_ret(&mut self, _game: &mut Game<'_>, _k: usize) -> Option<(u8, u8, u8)> {
        None
    }
    fn prep_cel_or_double_ret_wide(
        &mut self,
        _game: &mut Game<'_>,
        _k: usize,
    ) -> Option<(u16, u16, u8)> {
        None
    }
    fn draw_multiple(&mut self, _game: &mut Game<'_>, _k: usize, _pieces: &[DrawPiece]) {}
    fn correct_cel_entries(&mut self, _game: &mut Game<'_>, _k: usize, _count: usize, _size: u8) {}
    fn last_draw_info(&self) -> PrepCelCoordsRet {
        PrepCelCoordsRet::default()
    }
    fn draw_shadow(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn draw_shadow_custom(&mut self, _game: &mut Game<'_>, _k: usize, _size: u8) {}
    fn antfairy_draw(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn antfairy_retile(&mut self, _game: &mut Game<'_>, _chars: u8) {}
    fn get_16bit_coords(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn is_right_of_link(&mut self, _game: &mut Game<'_>, _k: usize) -> (u8, i8) {
        (0, 0)
    }
    fn show_message_minimal(&mut self, _game: &mut Game<'_>) {}
    fn extinguish_torch(&mut self, _game: &mut Game<'_>, _adjust_translucency: bool) {}
    fn convert_velocity_to_angle(&mut self, _x: u8, _y: u8) -> u8 {
        0
    }
    fn ganon_draw(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn cel_allocate_region_b(&mut self, _game: &mut Game<'_>, _bytes: u8) {}
    fn draw_single_large(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn garnish_alloc_overwrite_old(&mut self, _game: &mut Game<'_>) -> usize {
        0
    }
    fn spawn_fireball(&mut self, _game: &mut Game<'_>, _k: usize) -> Option<usize> {
        None
    }
    fn check_damage_to_link_same_layer(&mut self, _game: &mut Game<'_>, _k: usize) -> bool {
        false
    }
    fn calculate_sfx_pan(&mut self, _game: &mut Game<'_>, _k: usize) -> u8 {
        0
    }
    fn set_current_cel_char_flags(
        &mut self,
        _game: &mut Game<'_>,
        _character: u8,
        _high_flags: u8,
    ) {
    }
    fn set_cel_char_flags(
        &mut self,
        _game: &mut Game<'_>,
        _entry: usize,
        _character: u8,
        _high_flags: u8,
    ) {
    }
    fn set_current_cel_y(&mut self, _game: &mut Game<'_>, _entry: usize, _y: u8) {}
    fn garnish_alloc_overwrite_old_low(&mut self, _game: &mut Game<'_>) -> usize {
        0
    }
    fn move_xyz(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn bounce_from_tile_collision(&mut self, _game: &mut Game<'_>, _k: usize) -> bool {
        false
    }
    fn draw_single_small(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn attempt_damage_to_link_plus_recoil(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn draw_big_shadow(&mut self, _game: &mut Game<'_>, _k: usize, _animation: u8) {}
    fn load_properties(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn transmute_to_bomb(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn decode_animated_sprite_tile(&mut self, _game: &mut Game<'_>, _tile: u8) {}
    fn draw_multiple_player_deferred(
        &mut self,
        _game: &mut Game<'_>,
        _k: usize,
        _pieces: &[DrawPiece],
    ) {
    }
    fn garnish_spawn_sparkle(&mut self, _game: &mut Game<'_>, _k: usize, _x: i8, _y: i8) -> usize {
        0
    }
    fn link_cancel_dash(&mut self, _game: &mut Game<'_>) {}
    fn force_prize_drop(&mut self, _game: &mut Game<'_>, _k: usize, _a: u8, _b: u8) {}
    fn check_damage_from_link(&mut self, _game: &mut Game<'_>, _k: usize) -> bool {
        false
    }
    fn show_solicited_message(&mut self, _game: &mut Game<'_>, _k: usize, _msg: u16) -> u16 {
        0
    }
    fn show_message_unconditional(&mut self, _game: &mut Game<'_>, _msg: u16) {}
    fn giant_moldorm_draw_segment(&mut self, _game: &mut Game<'_>, _k: usize, _offset: u8) {}
    fn giant_moldorm_draw_segment_ab(&mut self, _game: &mut Game<'_>, _k: usize, _lookback: u8) {}
    fn draw_water_ripple_with_cel_adjust(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn cel_allocate_region_c(&mut self, _game: &mut Game<'_>, _bytes: u8) {}
    fn cel_allocate_region_a(&mut self, _game: &mut Game<'_>, _bytes: u8) {}
    fn link_receive_item(&mut self, _game: &mut Game<'_>, _item: u8, _method: u8) {}
    fn behave_as_barrier(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn initialize_secondary_item_minigame(&mut self, _game: &mut Game<'_>, _which: u8) {}
    fn pikit_draw(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn bomber_draw(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn draw_zirro_bomb(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn zirro_drop_bomb(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn helmasaur_hammer_overlap(&mut self, _game: &mut Game<'_>, _k: usize) -> bool {
        false
    }
    fn helmasaur_bomb_overlap(&mut self, _game: &mut Game<'_>, _k: usize, _j: usize) -> bool {
        false
    }
    fn manually_set_death_flag_uw(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn is_below_link(&mut self, _game: &mut Game<'_>, _k: usize) -> u8 {
        0
    }
    fn trinexx_flash_shell_palette(&mut self, _game: &mut Game<'_>, _blue: bool, _flash: bool) {}
}

pub struct SpriteMainBank2a<'a, 'r, R: SpriteMainBank2aRuntime> {
    pub game: &'a mut Game<'r>,
    pub runtime: &'a mut R,
}

impl<R: SpriteMainBank2aRuntime> SpriteMainBank2a<'_, '_, R> {
    pub fn dispatch_active(&mut self, k: usize, kind: u8) -> bool {
        match kind {
            0x00 => self.sprite_raven(k),
            0x92 => self.sprite_92_helmasaur_king(k),
            0xa8 | 0xa9 => self.sprite_a8_green_zirro(k),
            0xaa => self.sprite_aa_pikit(k),
            0xbd => self.sprite_bd_vitreous(k),
            0xbe => self.sprite_be_vitreous_eye(k),
            0xbf => self.sprite_bf_lightning(k),
            0xc0 => self.sprite_c0_catfish(k),
            0xc1 => self.sprite_c1_cutscene_agahnim(k),
            0xc2 => self.sprite_c2_boulder(k),
            0xc3 => self.sprite_c3_gibo(k),
            0xc4 => self.sprite_c4_thief(k),
            0xc5 => self.sprite_c5_medusa(k),
            0xc6 => self.sprite_c6_4_way_shooter(k),
            0xc7 => self.sprite_c7_pokey(k),
            0xc8 => self.sprite_c8_big_fairy(k),
            0xc9 => self.sprite_c9_tektite(k),
            0xca => self.sprite_ca_chain_chomp(k),
            0xcb => self.sprite_cb_trinexx_rock_head(k),
            0xce => self.sprite_ce_blind(k),
            0xcf => self.sprite_cf_swamola(k),
            0xd0 => self.sprite_d0_lynel(k),
            0xd1 => self.sprite_d1_bunny_beam(k),
            0xd5 => self.sprite_d5_dig_game_guy(k),
            0xd6 | 0xd7 => self.sprite_d6_ganon(k),
            _ => return false,
        }
        true
    }
    pub fn dispatch_prep(&mut self, k: usize, kind: u8) -> bool {
        match kind {
            0xcf => {
                self.sprite_prep_swamola_initialize_segments(k);
                self.game
                    .set_sprite_scratch_a(k, self.game.sprite(k).x_low());
                self.game
                    .set_sprite_scratch_b(k, self.game.sprite(k).x_high());
                self.game
                    .set_sprite_scratch_c(k, self.game.sprite(k).y_low());
                self.game
                    .set_sprite_head_direction(k, self.game.sprite(k).y_high());
            }
            _ => return false,
        }
        true
    }

    #[inline]
    fn sprite_x(&self, k: usize) -> u16 {
        u16::from_le_bytes([self.game.sprite(k).x_low(), self.game.sprite(k).x_high()])
    }
    #[inline]
    fn sprite_y(&self, k: usize) -> u16 {
        u16::from_le_bytes([self.game.sprite(k).y_low(), self.game.sprite(k).y_high()])
    }
    #[inline]
    fn set_sprite_x(&mut self, k: usize, v: u16) {
        let [lo, hi] = v.to_le_bytes();
        self.game.set_sprite_x_low(k, lo);
        self.game.set_sprite_x_high(k, hi);
    }
    #[inline]
    fn set_sprite_y(&mut self, k: usize, v: u16) {
        let [lo, hi] = v.to_le_bytes();
        self.game.set_sprite_y_low(k, lo);
        self.game.set_sprite_y_high(k, hi);
    }

    pub fn fish_draw(&mut self, k: usize) {
        const BODY: [DrawPiece; 16] = [
            (-4, 8, 0x045e, 0),
            (4, 8, 0x045f, 0),
            (-4, 8, 0x845e, 0),
            (4, 8, 0x845f, 0),
            (-4, 8, 0x445f, 0),
            (4, 8, 0x445e, 0),
            (-4, 8, 0xc45f, 0),
            (4, 8, 0xc45e, 0),
            (0, 0, 0x0461, 0),
            (0, 8, 0x0471, 0),
            (0, 0, 0x4461, 0),
            (0, 8, 0x4471, 0),
            (0, 0, 0x8471, 0),
            (0, 8, 0x8461, 0),
            (0, 0, 0xc471, 0),
            (0, 8, 0xc461, 0),
        ];
        const RIPPLE: [DrawPiece; 9] = [
            (-2, 11, 0x0438, 0),
            (0, 11, 0x0438, 0),
            (2, 11, 0x0438, 0),
            (-1, 11, 0x0438, 0),
            (0, 11, 0x0438, 0),
            (1, 11, 0x0438, 0),
            (0, 11, 0x0438, 0),
            (0, 11, 0x0438, 0),
            (0, 11, 0x0438, 0),
        ];
        let g = self.game.sprite(k).graphics();
        if g == 0 {
            self.runtime.prep_cel(self.game, k);
            return;
        }
        self.game.set_u16(
            at::CUR_SPRITE_X,
            self.game.get_u16(at::CUR_SPRITE_X).wrapping_add(4),
        );
        self.runtime.draw_multiple(
            self.game,
            k,
            &BODY[(g as usize - 1) * 2..(g as usize - 1) * 2 + 2],
        );
        self.game.set_u16(
            at::CUR_SPRITE_Y,
            self.game
                .get_u16(at::CUR_SPRITE_Y)
                .wrapping_add(self.game.sprite(k).z() as u16),
        );
        let j = (self.game.sprite(k).z() >> 2).min(2) as usize;
        self.game.set_u16(
            at::CEL_CUR_PTR,
            self.game.get_u16(at::CEL_CUR_PTR).wrapping_add(8),
        );
        self.game.set_u16(
            at::CEL_EXT_CUR_PTR,
            self.game.get_u16(at::CEL_EXT_CUR_PTR).wrapping_add(2),
        );
        self.runtime
            .draw_multiple(self.game, k, &RIPPLE[j * 3..j * 3 + 3]);
        self.runtime.get_16bit_coords(self.game, k);
    }

    pub fn chimney_smoke_draw(&mut self, k: usize) {
        const D: [DrawPiece; 8] = [
            (0, 0, 0x0086, 0),
            (8, 0, 0x0087, 0),
            (0, 8, 0x0096, 0),
            (8, 8, 0x0097, 0),
            (1, 1, 0x0086, 0),
            (7, 1, 0x0087, 0),
            (1, 7, 0x0096, 0),
            (7, 7, 0x0097, 0),
        ];
        let i = (self.game.sprite(k).graphics() as usize & 1) * 4;
        self.runtime.draw_multiple(self.game, k, &D[i..i + 4]);
    }

    pub fn sprite_d1_bunny_beam(&mut self, k: usize) {
        if self.game.get_u8(at::PLAYER_IS_INDOORS) != 0 {
            self.sprite_bunny_beam(k)
        } else {
            self.sprite_chimney(k)
        }
    }

    pub fn sprite_chimney(&mut self, k: usize) {
        self.game.set_sprite_flags3(k, 64);
        self.game.set_sprite_ignore_projectile(k, 64);
        if self.game.sprite(k).ai_state() == 0 {
            if self.runtime.return_if_inactive(self.game, k)
                || self.game.sprite(k).main_delay() != 0
            {
                return;
            }
            self.game.set_sprite_main_delay(k, 67);
            if let Some(j) = self.runtime.spawn_dynamic(self.game, k, 0xd1) {
                self.runtime.set_spawned_coordinates(self.game, j);
                let t = self.game.sprite(j).x_low().wrapping_add(8);
                let carry = u8::from(t < 8);
                self.game.set_sprite_x_low(j, t);
                self.game.set_sprite_y_low(
                    j,
                    self.game
                        .sprite(j)
                        .y_low()
                        .wrapping_add(4)
                        .wrapping_add(carry),
                );
                self.game.set_sprite_cel_flags(j, 4);
                self.game.set_sprite_ai_state(j, 4);
                self.game.set_sprite_flags2(j, 67);
                self.game.set_sprite_flags3(j, 67);
                self.game.set_sprite_velocity_x(j, (-4i8) as u8);
                self.game.set_sprite_velocity_y(j, (-6i8) as u8);
            }
        } else {
            self.game.set_sprite_object_priority(k, 0x30);
            self.chimney_smoke_draw(k);
            if self.runtime.return_if_inactive(self.game, k) {
                return;
            }
            self.runtime.move_xy(self.game, k);
            let s = self.game.sprite(k).subtype2().wrapping_add(1);
            self.game.set_sprite_subtype2(k, s);
            if s & 7 == 0 {
                let d = self.game.sprite(k).scratch_d() & 1;
                let v = self
                    .game
                    .sprite(k)
                    .velocity_x()
                    .wrapping_add(if d != 0 { 255 } else { 1 });
                self.game.set_sprite_velocity_x(k, v);
                if v == if d != 0 { (-4i8) as u8 } else { 4 } {
                    self.game
                        .set_sprite_scratch_d(k, self.game.sprite(k).scratch_d().wrapping_add(1));
                }
            }
            if s & 31 == 0 {
                self.game
                    .set_sprite_graphics(k, self.game.sprite(k).graphics().wrapping_add(1));
            }
        }
    }

    pub fn sprite_bunny_beam(&mut self, k: usize) {
        const GFX: [u8; 6] = [0xd7, 0xd7, 0xd7, 0x91, 0x91, 0x91];
        if self.game.sprite(k).ai_state() == 0 {
            self.runtime.prep_cel(self.game, k);
            if self.runtime.return_if_inactive(self.game, k) {
                return;
            }
            if !self.runtime.check_tile_collision(self.game, k) {
                self.game.set_sprite_ai_state(k, 1);
                self.game.set_sprite_main_delay(k, 128);
            }
            return;
        }
        self.runtime.antfairy_draw(self.game, k);
        if self.game.sprite(k).pause() == 0 {
            self.runtime
                .antfairy_retile(self.game, GFX[self.game.sprite(k).graphics() as usize]);
        }
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        if self.game.sprite(k).main_delay() == 0 {
            self.game.set_sprite_bump_damage(k, 0x30);
            if self.runtime.check_damage_to_link(self.game, k) {
                self.game.set_sprite_state(k, 0);
                self.game.set_u16(at::LINK_TIMER_TEMPBUNNY, 256);
            }
            if self.game.get_u8(at::LINK_IS_ON_LOWER_LEVEL) == self.game.sprite(k).floor() {
                self.runtime.apply_speed_towards_link(self.game, k, 16);
            }
            self.runtime.move_xy(self.game, k);
            if self.runtime.check_tile_collision(self.game, k) {
                self.game.set_sprite_state(k, 0);
                self.runtime.spawn_poof_garnish(self.game, k);
                self.runtime.sfx2_with_pan(self.game, k, 0x15);
            }
        }
    }

    pub fn sprite_d0_lynel(&mut self, k: usize) {
        const ATTACK: [u8; 4] = [5, 2, 8, 10];
        const GFX: [u8; 8] = [3, 0, 6, 9, 4, 1, 7, 10];
        self.lynel_draw(k);
        if self.runtime.return_if_inactive(self.game, k)
            || self.runtime.return_if_recoiling(self.game, k)
        {
            return;
        }
        let d = self.runtime.direction_to_face_link(self.game, k);
        self.game.set_sprite_scratch_d(k, d);
        self.runtime.check_damage_to_and_from_link(self.game, k);
        match self.game.sprite(k).ai_state() {
            0 => {
                if self.game.sprite(k).main_delay() == 0 {
                    const XT: [i8; 4] = [-96, 96, 0, 0];
                    const YT: [i8; 4] = [8, 8, -96, 112];
                    let x = self
                        .game
                        .get_u16(at::LINK_X_COORD)
                        .wrapping_add_signed(XT[d as usize] as i16);
                    let y = self
                        .game
                        .get_u16(at::LINK_Y_COORD)
                        .wrapping_add_signed(YT[d as usize] as i16);
                    let [a, b] = x.to_le_bytes();
                    let [c, e] = y.to_le_bytes();
                    self.game.set_sprite_scratch_a(k, a);
                    self.game.set_sprite_scratch_b(k, b);
                    self.game.set_sprite_scratch_c(k, c);
                    self.game.set_sprite_scratch_e(k, e);
                    self.game.set_sprite_ai_state(k, 1);
                    self.game.set_sprite_main_delay(k, 80);
                }
                let i = ((self.game.sprite(k).subtype2() & 4) | d) as usize;
                self.game.set_sprite_graphics(k, GFX[i]);
            }
            1 => {
                let mut advance = self.game.sprite(k).main_delay() == 0;
                if !advance {
                    if ((k as u8) ^ self.game.get_u8(at::FRAME_COUNTER)) & 3 == 0 {
                        let x = u16::from_le_bytes([
                            self.game.sprite(k).scratch_a(),
                            self.game.sprite(k).scratch_b(),
                        ]);
                        let y = u16::from_le_bytes([
                            self.game.sprite(k).scratch_c(),
                            self.game.sprite(k).scratch_e(),
                        ]);
                        advance = x
                            .wrapping_sub(self.game.get_u16(at::CUR_SPRITE_X))
                            .wrapping_add(5)
                            < 10
                            && y.wrapping_sub(self.game.get_u16(at::CUR_SPRITE_Y))
                                .wrapping_add(5)
                                < 10;
                        if !advance {
                            let (xv, yv) = self
                                .runtime
                                .project_speed_towards_location(self.game, k, x, y, 24);
                            self.game.set_sprite_velocity_x(k, xv);
                            self.game.set_sprite_velocity_y(k, yv);
                        }
                    }
                    if !advance {
                        self.runtime.move_xy(self.game, k);
                        advance = self.runtime.check_tile_collision(self.game, k);
                        if !advance {
                            let s = self.game.sprite(k).subtype2().wrapping_add(1);
                            self.game.set_sprite_subtype2(k, s);
                            self.game
                                .set_sprite_graphics(k, GFX[((s & 4) | d) as usize]);
                        }
                    }
                }
                if advance {
                    self.game.set_sprite_ai_state(k, 2);
                    self.game.set_sprite_main_delay(k, 32);
                }
            }
            2 => {
                let delay = self.game.sprite(k).main_delay();
                if delay == 0 {
                    let next = (self.runtime.random_number(self.game) & 15) + 16;
                    self.game.set_sprite_main_delay(k, next);
                    self.game.set_sprite_ai_state(k, 0);
                    return;
                }
                if delay == 16 {
                    if let Some(j) = self.runtime.spawn_fire_phlegm(self.game, k) {
                        if self.game.get_u8(at::LINK_SHIELD_TYPE) != 3 {
                            self.game.set_sprite_flags5(j, 0);
                        }
                    }
                }
                self.game.set_sprite_graphics(k, ATTACK[d as usize]);
                let _ = self.runtime.check_tile_collision(self.game, k);
            }
            _ => {}
        }
    }

    pub fn lynel_draw(&mut self, k: usize) {
        const D: [DrawPiece; 33] = [
            (-5, -11, 0x00cc, 2),
            (-4, 0, 0x00e4, 2),
            (4, 0, 0x00e5, 2),
            (-5, -10, 0x00cc, 2),
            (-4, 0, 0x00e7, 2),
            (4, 0, 0x00e8, 2),
            (-5, -11, 0x00c8, 2),
            (-4, 0, 0x00e4, 2),
            (4, 0, 0x00e5, 2),
            (5, -11, 0x40cc, 2),
            (-4, 0, 0x40e5, 2),
            (4, 0, 0x40e4, 2),
            (5, -10, 0x40cc, 2),
            (-4, 0, 0x40e8, 2),
            (4, 0, 0x40e7, 2),
            (5, -11, 0x40c8, 2),
            (-4, 0, 0x40e8, 2),
            (4, 0, 0x40e7, 2),
            (0, -9, 0x00ce, 2),
            (-4, 0, 0x00ea, 2),
            (4, 0, 0x00eb, 2),
            (0, -9, 0x00ce, 2),
            (-4, 0, 0x40eb, 2),
            (4, 0, 0x40ea, 2),
            (0, -9, 0x00ca, 2),
            (-4, 0, 0x40eb, 2),
            (4, 0, 0x00eb, 2),
            (0, -14, 0x00c6, 2),
            (-4, 0, 0x00ed, 2),
            (4, 0, 0x00ee, 2),
            (0, -14, 0x00c6, 2),
            (-4, 0, 0x40ee, 2),
            (4, 0, 0x40ed, 2),
        ];
        let i = self.game.sprite(k).graphics() as usize * 3;
        self.runtime.draw_multiple(self.game, k, &D[i..i + 3]);
        self.runtime.draw_shadow(self.game, k);
    }

    pub fn sprite_spawn_phantom_ganon(&mut self, k: usize) {
        if let Some(j) = self.runtime.spawn_dynamic(self.game, k, 0xc9) {
            self.runtime.set_spawned_coordinates(self.game, j);
            self.game.set_sprite_flags2(j, 2);
            self.game.set_sprite_ignore_projectile(j, 2);
            self.game.set_sprite_animation_clock(j, 1);
            self.game.set_sprite_cel_flags(j, 0);
        }
    }

    pub fn sprite_phantom_ganon(&mut self, k: usize) {
        const GFX: [u8; 4] = [0, 1, 2, 1];
        const XV: [u8; 2] = [32, (-32i8) as u8];
        const YV: [u8; 2] = [16, (-16i8) as u8];
        if self.game.sprite(k).ai_state() == 0 {
            self.phantom_ganon_draw(k);
            if self.runtime.return_if_inactive(self.game, k) {
                return;
            }
            self.runtime.move_y(self.game, k);
            let s = self.game.sprite(k).subtype2().wrapping_add(1);
            self.game.set_sprite_subtype2(k, s);
            if s & 31 == 0 {
                let yv = self.game.sprite(k).velocity_y().wrapping_sub(1);
                self.game.set_sprite_velocity_y(k, yv);
                if yv == 252 {
                    if let Some(j) = self.runtime.spawn_boss_poof(self.game, k) {
                        self.set_sprite_y(j, self.sprite_y(j).wrapping_sub(20));
                    }
                } else if yv == 251 {
                    self.game.set_sprite_ai_state(k, 1);
                    self.game.set_sprite_main_delay(k, 255);
                    self.game.set_sprite_velocity_y(k, (-4i8) as u8);
                }
            }
        } else {
            self.ganon_bat_draw(k);
            if self.game.sprite(k).pause() != 0 {
                self.game.set_sprite_state(k, 0);
                self.game.set_u16(
                    at::DUNG_SAVEGAME_STATE_BITS,
                    self.game.get_u16(at::DUNG_SAVEGAME_STATE_BITS) | 0x8000,
                );
            }
            if self.runtime.return_if_inactive(self.game, k) {
                return;
            }
            self.game.set_sprite_graphics(
                k,
                GFX[(self.game.get_u8(at::FRAME_COUNTER) >> 2 & 3) as usize],
            );
            if self.game.sprite(k).main_delay() != 0 {
                if self.game.sprite(k).main_delay() < 208 {
                    let j = (self.game.sprite(k).head_direction() & 1) as usize;
                    let y =
                        self.game
                            .sprite(k)
                            .velocity_y()
                            .wrapping_add(if j != 0 { 255 } else { 1 });
                    self.game.set_sprite_velocity_y(k, y);
                    if y == YV[j] {
                        self.game.set_sprite_head_direction(
                            k,
                            self.game.sprite(k).head_direction().wrapping_add(1),
                        );
                    }
                    let j = (self.game.sprite(k).scratch_d() & 1) as usize;
                    let x =
                        self.game
                            .sprite(k)
                            .velocity_x()
                            .wrapping_add(if j != 0 { 255 } else { 1 });
                    self.game.set_sprite_velocity_x(k, x);
                    if x == XV[j] {
                        self.game.set_sprite_scratch_d(
                            k,
                            self.game.sprite(k).scratch_d().wrapping_add(1),
                        );
                    }
                    if x == 0 {
                        self.runtime.sfx3_with_pan(self.game, k, 0x1e);
                    }
                }
                let x = self.game.get_u16(at::LINK_X_COORD) & 0xff00 | 0x78;
                let y = self.game.get_u16(at::LINK_Y_COORD) & 0xff00 | 0x50;
                let (ptx, pty) = self
                    .runtime
                    .project_speed_towards_location(self.game, k, x, y, 5);
                let xv = self.game.sprite(k).velocity_x();
                let yv = self.game.sprite(k).velocity_y();
                self.game.set_sprite_velocity_x(k, xv.wrapping_add(ptx));
                self.game.set_sprite_velocity_y(k, yv.wrapping_add(pty));
                self.runtime.move_xy(self.game, k);
                self.game.set_sprite_velocity_x(k, xv);
                self.game.set_sprite_velocity_y(k, yv);
            } else {
                self.runtime.move_xy(self.game, k);
                if self.game.sprite(k).velocity_x() != 64 {
                    self.game
                        .set_sprite_velocity_x(k, self.game.sprite(k).velocity_x().wrapping_add(1));
                    self.game
                        .set_sprite_velocity_y(k, self.game.sprite(k).velocity_y().wrapping_sub(1));
                }
            }
        }
    }

    pub fn ganon_bat_draw(&mut self, k: usize) {
        const D: [DrawPiece; 6] = [
            (-8, 0, 0x0560, 2),
            (8, 0, 0x4560, 2),
            (-8, 0, 0x0562, 2),
            (8, 0, 0x4562, 2),
            (-8, 0, 0x0544, 2),
            (8, 0, 0x4544, 2),
        ];
        let i = self.game.sprite(k).graphics() as usize * 2;
        self.runtime.draw_multiple(self.game, k, &D[i..i + 2]);
    }
    pub fn phantom_ganon_draw(&mut self, k: usize) {
        const D: [DrawPiece; 16] = [
            (-16, -8, 0x0d46, 2),
            (-8, -8, 0x0d47, 2),
            (8, -8, 0x4d47, 2),
            (16, -8, 0x4d46, 2),
            (-16, 8, 0x0d69, 2),
            (-8, 8, 0x0d6a, 2),
            (8, 8, 0x4d6a, 2),
            (16, 8, 0x4d69, 2),
            (-16, -8, 0x0d46, 2),
            (-8, -8, 0x0d47, 2),
            (8, -8, 0x4d47, 2),
            (16, -8, 0x4d46, 2),
            (-16, 8, 0x0d66, 2),
            (-8, 8, 0x0d67, 2),
            (8, 8, 0x4d67, 2),
            (16, 8, 0x4d66, 2),
        ];
        self.game.set_u16(at::CEL_CUR_PTR, 0x950);
        self.game.set_u16(at::CEL_EXT_CUR_PTR, 0xa74);
        let i = self.game.sprite(k).graphics() as usize * 8;
        self.runtime.draw_multiple(self.game, k, &D[i..i + 8]);
    }
    pub fn swish_every16_frames(&mut self, k: usize) {
        if self.game.get_u8(at::FRAME_COUNTER) & 15 == 0 {
            self.runtime.sfx3_with_pan(self.game, k, 6);
        }
    }

    pub fn sprite_ganon_trident(&mut self, k: usize) {
        self.trident_draw(k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        self.runtime.check_damage_to_and_from_link(self.game, k);
        self.swish_every16_frames(k);
        self.runtime.move_xy(self.game, k);
        const GF: [u8; 8] = [8, 7, 6, 5, 4, 3, 2, 1];
        let s = self.game.sprite(k).subtype2().wrapping_sub(1);
        self.game.set_sprite_subtype2(k, s);
        self.game.set_sprite_scratch_g(k, GF[(s >> 2 & 7) as usize]);
        if self.game.sprite(k).main_delay() != 0 {
            if self.game.sprite(k).main_delay() & 1 != 0 {
                return;
            }
            let (x, y) = self.runtime.project_speed_towards_link(self.game, k, 32);
            self.runtime.approach_target_speed(self.game, k, x, y);
        } else {
            let x = self
                .sprite_x(0)
                .wrapping_add_signed(if self.game.sprite(0).scratch_d() != 0 {
                    -16
                } else {
                    24
                });
            let y = self.sprite_y(0).wrapping_sub(16);
            if self.ganon_attempt_trident_catch(x, y) {
                self.game.set_sprite_state(k, 0);
                self.game.set_sprite_ai_state(0, 3);
                self.game.set_sprite_main_delay(0, 16);
            }
            let (xv, yv) = self
                .runtime
                .project_speed_towards_location(self.game, k, x, y, 32);
            self.runtime.approach_target_speed(self.game, k, xv, yv);
        }
    }
    pub fn sprite_fire_bat_trailer(&mut self, k: usize) {
        self.fire_bat_draw(k);
        if !self.runtime.return_if_inactive(self.game, k) {
            self.fire_bat_move(k);
        }
    }
    pub fn sprite_spiral_fire_bat(&mut self, k: usize) {
        self.fire_bat_draw(k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        let x = u16::from_le_bytes([
            self.game.sprite(k).scratch_a(),
            self.game.sprite(k).scratch_b(),
        ]);
        let y = u16::from_le_bytes([
            self.game.sprite(k).scratch_c(),
            self.game.sprite(k).scratch_e(),
        ]);
        let (a, b) = self
            .runtime
            .project_speed_towards_location(self.game, k, x, y, 2);
        let (c, d) = self
            .runtime
            .project_speed_towards_location(self.game, k, x, y, 80);
        self.game.set_sprite_velocity_x(k, d.wrapping_sub(a));
        self.game
            .set_sprite_velocity_y(k, (0u8).wrapping_sub(c).wrapping_sub(b));
        self.fire_bat_move(k);
    }
    pub fn fire_bat_move(&mut self, k: usize) {
        self.fire_bat_animate(k);
        self.runtime.move_xy(self.game, k);
        if self.game.sprite(k).subtype2() & 7 == 0 {
            let j = self.runtime.garnish_flame_trail(self.game, k, true);
            self.game.set_garnish_countdown(
                j,
                if self.game.sprite(k).animation_clock() == 5 {
                    0x2f
                } else {
                    0x4f
                },
            );
        }
    }
    pub fn sprite_fire_bat_launched(&mut self, k: usize) {
        self.fire_bat_draw(k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        let _ = self.runtime.check_damage_to_link(self.game, k);
        match self.game.sprite(k).ai_state() {
            0 => {
                self.get_position_relative_to_the_great_overlord_ganon(k);
                let d = self.game.sprite(k).main_delay();
                if d == 0 {
                    self.game.set_sprite_ai_state(k, 1);
                } else {
                    self.game.set_sprite_graphics(k, d >> 2 & 1);
                }
            }
            1 => {
                self.get_position_relative_to_the_great_overlord_ganon(k);
                let s = self.game.sprite(k).subtype2().wrapping_add(1);
                self.game.set_sprite_subtype2(k, s);
                self.game.set_sprite_graphics(k, s >> 2 & 1);
            }
            2 => {
                self.runtime.move_xy(self.game, k);
                self.game.set_sprite_deflection_bits(k, 64);
                let a = self.game.sprite(k).aux1_delay();
                if a == 0 {
                    let d = self.game.sprite(k).main_delay();
                    if d == 0 {
                        self.fire_bat_animate(k);
                        self.fire_bat_animate(k);
                    } else {
                        let mut t = d.wrapping_sub(1);
                        if t == 0 {
                            t = 35;
                            self.game.set_sprite_aux1_delay(k, t);
                        }
                        self.game.set_sprite_graphics(k, t >> 2 & 1);
                    }
                } else if a == 1 {
                    self.runtime.apply_speed_towards_link(self.game, k, 48);
                    self.runtime.sfx3_with_pan(self.game, k, 0x1e);
                    self.fire_bat_animate(k);
                    self.fire_bat_animate(k);
                } else {
                    const G: [u8; 9] = [4, 4, 4, 3, 3, 3, 2, 2, 2];
                    self.game.set_sprite_graphics(k, G[(a >> 2) as usize]);
                }
            }
            _ => {}
        }
    }
    pub fn get_position_relative_to_the_great_overlord_ganon(&mut self, k: usize) {
        const X: [i8; 2] = [20, -18];
        const Y: [i8; 2] = [-20, -20];
        let j = self.game.sprite(0).scratch_d() as usize;
        let x = u16::from_le_bytes([
            self.game.boss_orbit_x_low(k),
            self.game.boss_orbit_x_high(k),
        ])
        .wrapping_add_signed(X[j] as i16);
        let y = u16::from_le_bytes([
            self.game.boss_orbit_y_low(k),
            self.game.boss_orbit_y_high(k),
        ])
        .wrapping_add_signed(Y[j] as i16);
        self.set_sprite_x(k, x);
        self.set_sprite_y(k, y);
    }
    pub fn fire_bat_animate(&mut self, k: usize) {
        const G: [u8; 4] = [4, 5, 6, 5];
        let s = self.game.sprite(k).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(k, s);
        self.game.set_sprite_graphics(k, G[(s >> 2 & 3) as usize]);
    }
    pub fn fire_bat_draw(&mut self, k: usize) {
        const X: [i8; 2] = [-8, 8];
        const CH: [u8; 7] = [0x88, 0x88, 0x8a, 0x8c, 0x68, 0xaa, 0xa8];
        const FL: [u8; 14] = [
            0, 0xc0, 0x80, 0x40, 0, 0x40, 0, 0x40, 0, 0x40, 0, 0x40, 0, 0x40,
        ];
        if let Some((x, y, flags)) = self.runtime.prep_cel_or_double_ret_wide(self.game, k) {
            let g = self.game.sprite(k).graphics() as usize;
            let first = crate::cel::current_index(self.game);
            for (entry, i) in (0..2).rev().enumerate() {
                crate::cel::set_helper0(
                    self.game,
                    first + entry,
                    x.wrapping_add_signed(X[i] as i16),
                    y,
                    CH[g],
                    FL[g * 2 + i] | flags,
                    2,
                );
            }
        }
    }
    pub fn ganon_attempt_trident_catch(&self, x: u16, y: u16) -> bool {
        self.game
            .get_u16(at::CUR_SPRITE_X)
            .wrapping_sub(x)
            .wrapping_add(4)
            < 8
            && self
                .game
                .get_u16(at::CUR_SPRITE_Y)
                .wrapping_sub(y)
                .wrapping_add(4)
                < 8
    }
    pub fn ganon_handle_fire_bat_circle(&mut self, _k: usize) {
        const X: [i8; 16] = [
            0, 16, 24, 28, 32, 28, 24, 16, 0, -16, -24, -28, -32, -28, -24, -16,
        ];
        const Y: [i8; 16] = [
            32, 28, 24, 16, 0, -16, -24, -28, -32, -28, -24, -16, 0, 16, 24, 28,
        ];
        let phase = self.game.boss_orbit_phase().wrapping_sub(4);
        self.game.set_boss_orbit_phase(phase);
        for i in 0..8 {
            let t = phase.wrapping_add((i * 64) as u16) & 0x1ff;
            if self.game.sprite(i + 1).ai_state() != 2 {
                let j = (((t >> 5).wrapping_sub(4)) & 15) as usize;
                self.game.set_sprite_velocity_x(i + 1, (X[j] >> 2) as u8);
                self.game.set_sprite_velocity_y(i + 1, (Y[j] >> 2) as u8);
            }
            let x = self
                .sprite_x(0)
                .wrapping_add_signed(ganon_sin(t, self.game.boss_orbit_radius()) as i16);
            self.game.set_boss_orbit_x_low(i + 1, x as u8);
            self.game.set_boss_orbit_x_high(i + 1, (x >> 8) as u8);
            let y = self
                .sprite_y(0)
                .wrapping_add_signed(
                    ganon_sin(t.wrapping_add(0x80), self.game.boss_orbit_radius()) as i16,
                );
            self.game.set_boss_orbit_y_low(i + 1, y as u8);
            self.game.set_boss_orbit_y_high(i + 1, (y >> 8) as u8);
        }
        self.game.set_u8(at::TMP_COUNTER, 8);
    }
    pub fn ganon_spawn_spiral_bat(&mut self, k: usize) {
        if let Some(j) = self.runtime.spawn_dynamic_ex(self.game, k, 0xc9, 8) {
            self.runtime.set_spawned_coordinates(self.game, j);
            self.game.set_sprite_animation_clock(j, 4);
            self.game.set_sprite_cel_flags(j, 3);
            self.game.set_sprite_flags3(j, 0x40);
            self.game.set_sprite_flags2(j, 1);
            self.game.set_sprite_deflection_bits(j, 0x80);
            self.game.set_sprite_y_high(j, 128);
            self.game.set_sprite_main_delay(j, 48);
            self.game.set_sprite_bump_damage(j, 7);
            self.game.set_sprite_ignore_projectile(j, 7);
        }
    }

    pub fn sprite_d6_ganon(&mut self, k: usize) {
        let state = self.game.sprite(k).ai_state();
        if (state as i8) < 0 {
            if self.runtime.return_if_inactive(self.game, k) {
                return;
            }
            if self.game.sprite(k).main_delay() == 0 {
                self.game.set_sprite_state(k, 0);
            }
            if self.game.sprite(k).main_delay() & 1 == 0 {
                self.ganon_draw(k);
            }
            return;
        }
        if self.game.sprite(k).aux4_delay() != 0 {
            self.game
                .set_sprite_graphics(k, [16, 10][self.game.sprite(k).scratch_d() as usize]);
        }
        let room = self.game.get_u8(at::CURRENT_DUNGEON_ROOM);
        if room == 2 && room != self.game.sprite(k).room() {
            self.game.set_sprite_aux1_delay(k, 64);
        }
        self.game.set_sprite_room(k, room);
        self.ganon_draw(k);
        if self.game.sprite(k).aux1_delay() != 0 {
            self.game.set_sprite_graphics(k, 15);
            self.ganon_enable_invincibility(k);
            self.runtime.check_damage_to_and_from_link(self.game, k);
            return;
        }
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        match self.game.sprite(k).aux2_delay() {
            1 => self.runtime.extinguish_torch(self.game, false),
            16 => self.runtime.extinguish_torch(self.game, true),
            _ => {}
        }
        let (side, delta) = self.runtime.is_right_of_link(self.game, k);
        const HEAD: [u8; 2] = [2, 0];
        self.game.set_sprite_head_direction(
            k,
            if (delta as u8).wrapping_add(32) < 64 {
                1
            } else {
                HEAD[side as usize]
            },
        );
        if self.game.sprite(k).aux4_delay() != 0 {
            self.game
                .set_sprite_ignore_projectile(k, self.game.sprite(k).aux4_delay());
            if self.runtime.return_if_recoiling(self.game, k) {
                return;
            }
            self.game.set_sprite_main_delay(k, 0);
            return;
        }
        if self.game.sprite(k).ignore_projectile() | self.game.get_u8(at::FLAG_IS_LINK_IMMOBILIZED)
            == 0
            && room == 2
        {
            self.runtime.check_damage_to_and_from_link(self.game, k);
        }
        self.game.set_sprite_ignore_projectile(k, 0);
        match state {
            0 => {
                let d = self.game.sprite(k).main_delay();
                if d == 0 {
                    self.game.set_sprite_ai_state(k, 1);
                    self.game.set_sprite_main_delay(k, 128);
                } else if d == 32 {
                    self.game.set_u8(at::MUSIC_CONTROL, 0x1f);
                } else if d == 64 {
                    self.game.set_u16(at::DIALOGUE_MESSAGE_INDEX, 0x16f);
                    self.runtime.show_message_minimal(self.game);
                }
            }
            1 => {
                self.ganon_health_floor(k, 208);
                let d = self.game.sprite(k).main_delay();
                if d < 64 {
                    if d == 0 {
                        self.ganon_select_warp_location(k, 5);
                    } else {
                        self.game.set_sprite_graphics(
                            k,
                            [2, 10][self.game.sprite(k).scratch_d() as usize],
                        );
                    }
                } else if d != 64 {
                    self.ganon_phase1_animate_trident_spin(k);
                } else {
                    const X: [i8; 2] = [24, -16];
                    const Y: [i8; 2] = [4, 4];
                    const XV: [i8; 16] = [
                        32, 28, 24, 16, 0, -16, -24, -28, -32, -28, -24, -16, 0, 16, 24, 28,
                    ];
                    const YV: [i8; 16] = [
                        0, 16, 24, 28, 32, 28, 24, 16, 0, -16, -24, -28, -32, -28, -24, -16,
                    ];
                    self.game.set_sprite_scratch_g(k, 0);
                    if let Some(j) = self.runtime.spawn_dynamic(self.game, k, 0xc9) {
                        self.runtime.set_spawned_coordinates(self.game, j);
                        let side = self.game.sprite(k).scratch_d() as usize;
                        self.set_sprite_x(j, self.sprite_x(j).wrapping_add_signed(X[side] as i16));
                        self.set_sprite_y(j, self.sprite_y(j).wrapping_add_signed(Y[side] as i16));
                        self.runtime.apply_speed_towards_link(self.game, k, 31);
                        let a = self
                            .runtime
                            .convert_velocity_to_angle(
                                self.game.sprite(k).velocity_x(),
                                self.game.sprite(k).velocity_y(),
                            )
                            .wrapping_sub(2)
                            & 15;
                        self.game.set_sprite_velocity_x(j, XV[a as usize] as u8);
                        self.game.set_sprite_velocity_y(j, YV[a as usize] as u8);
                        self.game.set_sprite_main_delay(j, 112);
                        self.game.set_sprite_animation_clock(j, 2);
                        self.game.set_sprite_cel_flags(j, 1);
                        self.game.set_sprite_flags2(j, 4);
                        self.game.set_sprite_deflection_bits(j, 0x84);
                        self.game.set_sprite_scratch_d(j, 2);
                        self.game.set_sprite_bump_damage(j, 7);
                        self.game.set_sprite_ignore_projectile(j, 7);
                    }
                }
            }
            2 => {
                self.ganon_health_floor(k, 208);
                self.game
                    .set_sprite_graphics(k, [0, 8][self.game.sprite(k).scratch_d() as usize]);
                if self.game.sprite(k).main_delay() != 0 {
                    self.game.set_sprite_ignore_projectile(
                        k,
                        self.game.sprite(k).ignore_projectile().wrapping_add(1),
                    );
                    if self.game.sprite(k).main_delay() & 1 != 0 {
                        self.game.set_sprite_graphics(k, 255);
                    }
                }
            }
            3 => {
                self.ganon_health_floor(k, 208);
                if self.game.sprite(k).main_delay() != 0 {
                    self.ganon_phase1_animate_trident_spin(k);
                } else {
                    self.game.set_sprite_ai_state(k, 6);
                    self.game.set_sprite_main_delay(k, 127);
                    self.ganon_handle_animation_idle(k);
                }
            }
            4 => {
                self.ganon_health_floor(k, 208);
                if self.game.sprite(k).main_delay() != 0 {
                    self.ganon_shake_head(k);
                } else {
                    self.ganon_select_warp_location(k, 5);
                }
            }
            5 | 10 | 13 | 18 => {
                if state == 13 {
                    self.game.set_sprite_health(k, 100);
                }
                self.game.set_sprite_ignore_projectile(
                    k,
                    self.game.sprite(k).ignore_projectile().wrapping_add(1),
                );
                let x = u16::from_le_bytes([
                    self.game.get_u8(at::SWAMOLA_TARGET_X_LO),
                    self.game.sprite(k).x_high(),
                ]);
                let y = u16::from_le_bytes([
                    self.game.get_u8(at::SWAMOLA_TARGET_Y_LO),
                    self.game.sprite(k).y_high(),
                ]);
                if self.ganon_attempt_trident_catch(x, y) {
                    self.game
                        .set_sprite_scratch_d(k, self.game.sprite(k).subtype() >> 2);
                    let hp = self.game.sprite(k).health();
                    let (ns, delay) = if state == 5 {
                        (2, 32)
                    } else if hp >= 161 {
                        (11, 40)
                    } else if hp >= 97 {
                        (14, 40)
                    } else {
                        (17, 104)
                    };
                    self.game.set_sprite_ai_state(k, ns);
                    self.game.set_sprite_main_delay(k, delay);
                } else {
                    let (xv, yv) = self
                        .runtime
                        .project_speed_towards_location(self.game, k, x, y, 32);
                    self.runtime.approach_target_speed(self.game, k, xv, yv);
                    self.runtime.move_xy(self.game, k);
                    if self.game.sprite(k).main_delay() == 0
                        || self.game.get_u8(at::FRAME_COUNTER) & 1 != 0
                    {
                        self.game.set_sprite_graphics(k, 255);
                        return;
                    }
                    self.game
                        .set_sprite_graphics(k, [2, 10][self.game.sprite(k).scratch_d() as usize]);
                    if self.game.get_u8(at::FRAME_COUNTER) & 7 == 0 {
                        if let Some(j) = self.runtime.spawn_dynamic(self.game, k, 0xd6) {
                            self.runtime.set_spawned_coordinates(self.game, j);
                            self.game.set_sprite_ignore_projectile(j, 24);
                            self.game.set_sprite_main_delay(j, 24);
                            self.game.set_sprite_ai_state(j, 255);
                            self.game
                                .set_sprite_graphics(j, self.game.sprite(k).graphics());
                            self.game
                                .set_sprite_head_direction(j, self.game.sprite(k).head_direction());
                        }
                    }
                }
            }
            6 => {
                self.ganon_health_floor(k, 208);
                if self.game.sprite(k).main_delay() == 0 {
                    if self.game.sprite(k).health() >= 209 {
                        self.game.set_sprite_ai_state(k, 1);
                        self.game.set_sprite_main_delay(k, 128);
                    } else {
                        self.game.set_sprite_main_delay(k, 255);
                        self.game.set_sprite_ai_state(k, 7);
                    }
                } else {
                    self.ganon_shake_head(k);
                }
            }
            7 => {
                self.ganon_health_floor(k, 160);
                self.game.set_boss_orbit_radius(40);
                let d = self.game.sprite(k).main_delay();
                if d == 0 {
                    self.game.set_sprite_ai_state(k, 8);
                    self.game.set_sprite_main_delay(k, 255);
                } else {
                    if d < 0xc0 && d & 15 == 0 {
                        self.ganon_spawn_spiral_bat(k);
                    }
                    self.ganon_phase1_animate_trident_spin(k);
                    self.ganon_handle_fire_bat_circle(k);
                }
            }
            8 => {
                const TAB: [i8; 16] = [0, 0, 0, 0, -1, -1, -2, -1, 0, 0, 0, 0, 1, 2, 1, 1];
                const DEL: [u8; 8] = [0x10, 0x30, 0x50, 0x70, 0x90, 0xb0, 0xd0, 0xbd];
                self.ganon_health_floor(k, 160);
                let d = self.game.sprite(k).main_delay();
                if d == 0 {
                    self.game.set_sprite_ai_state(k, 9);
                    self.game.set_sprite_main_delay(k, 127);
                    self.ganon_handle_animation_idle(k);
                    for j in (1..=8).rev() {
                        self.game.set_sprite_ai_state(j, 2);
                        self.game.set_sprite_main_delay(j, DEL[j - 1]);
                    }
                } else {
                    self.game.set_boss_orbit_radius(
                        self.game
                            .boss_orbit_radius()
                            .wrapping_add_signed(TAB[(d >> 4 & 15) as usize]),
                    );
                    self.ganon_phase1_animate_trident_spin(k);
                    self.ganon_handle_fire_bat_circle(k);
                }
            }
            9 => {
                self.ganon_health_floor(k, 160);
                if self.game.sprite(k).main_delay() == 0 {
                    self.ganon_select_warp_location(k, 10);
                } else {
                    self.ganon_shake_head(k);
                }
            }
            11 => {
                self.game.set_sprite_ignore_projectile(
                    k,
                    self.game.sprite(k).ignore_projectile().wrapping_add(1),
                );
                self.ganon_handle_animation_idle(k);
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_main_delay(k, 255);
                    self.game.set_sprite_ai_state(k, 7);
                } else if self.game.sprite(k).main_delay() & 1 != 0 {
                    self.game.set_sprite_graphics(k, 255);
                }
            }
            _ => self.ganon_late_state(k, state),
        }
    }

    fn ganon_health_floor(&mut self, k: usize, floor: u8) {
        if self.game.sprite(k).health() < floor.wrapping_add(1) {
            self.game.set_sprite_health(k, floor);
        }
    }
    fn ganon_late_state(&mut self, k: usize, state: u8) {
        let delay = self.game.sprite(k).main_delay();
        match state {
            12 => {
                if delay == 0 {
                    self.ganon_select_warp_location(k, 13);
                    return;
                }
                let mut frame = 0usize;
                if delay < 96 {
                    frame = 1;
                    if delay < 72 {
                        if delay == 66 {
                            self.ganon_func1(k, 3);
                        }
                        frame = 2;
                    }
                }
                if self.game.sprite(k).scratch_d() != 0 {
                    frame += 3;
                }
                self.game
                    .set_sprite_graphics(k, [5, 6, 7, 13, 14, 10][frame]);
                if self.game.sprite(k).hit_timer() & 127 == 1 {
                    self.game.set_sprite_ai_state(k, 15);
                    self.game.set_sprite_velocity_z(k, 24);
                    self.game.set_sprite_main_delay(k, 0);
                }
            }
            14 => {
                self.game.set_sprite_ignore_projectile(
                    k,
                    self.game.sprite(k).ignore_projectile().wrapping_add(1),
                );
                self.ganon_handle_animation_idle(k);
                self.game.set_sprite_scratch_g(k, 0);
                if delay == 0 {
                    if self.runtime.random_number(self.game) & 1 != 0 {
                        self.ganon_select_warp_location(k, 13);
                    } else {
                        self.game.set_sprite_main_delay(k, 127);
                        self.game.set_sprite_ai_state(k, 12);
                    }
                } else if delay & 1 != 0 {
                    self.game.set_sprite_graphics(k, 255);
                }
            }
            15 => {
                if delay != 0 {
                    if delay == 1 {
                        self.game.set_sprite_ai_state(k, 16);
                        self.game.set_sprite_velocity_z(k, 160);
                        return;
                    }
                } else {
                    self.runtime.move_z(self.game, k);
                    let z = self.game.sprite(k).velocity_z().wrapping_sub(1);
                    self.game.set_sprite_velocity_z(k, z);
                    if z == 0 {
                        self.game.set_sprite_main_delay(k, 32);
                    }
                }
                self.game
                    .set_sprite_graphics(k, [6, 14][self.game.sprite(k).scratch_d() as usize]);
            }
            16 => {
                self.game.set_u16(at::BG1_Y_OFFSET, 0);
                if delay != 0 {
                    if delay == 1 {
                        self.game.set_u8(at::SOUND_EFFECT_AMBIENT, 5);
                        self.ganon_select_warp_location(k, 13);
                        self.game.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, 0);
                        self.ganon_spawn_falling_tiles_overlord(k);
                        if self.game.sprite(k).animation_clock() >= 4 {
                            self.ganon_select_warp_location(k, 10);
                            self.game.set_sprite_health(k, 96);
                            self.game.set_sprite_aux2_delay(k, 224);
                            self.game.set_u16(at::DIALOGUE_MESSAGE_INDEX, 0x170);
                            self.runtime.show_message_minimal(self.game);
                        }
                    } else {
                        self.game.set_u16(
                            at::BG1_Y_OFFSET,
                            if delay.wrapping_sub(1) & 1 != 0 {
                                u16::MAX
                            } else {
                                1
                            },
                        );
                        self.game.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, 1);
                    }
                } else {
                    self.runtime.move_z(self.game, k);
                    if (self.game.sprite(k).z() as i8) < 0 {
                        self.game.set_sprite_velocity_z(k, 0);
                        self.game.set_sprite_z(k, 0);
                        self.game.set_sprite_main_delay(k, 96);
                        self.game.set_u8(at::SOUND_EFFECT_AMBIENT, 7);
                        self.runtime.sfx2_with_pan(self.game, k, 0xc);
                    }
                    self.game
                        .set_sprite_graphics(k, [2, 10][self.game.sprite(k).scratch_d() as usize]);
                }
            }
            17 => {
                self.game
                    .set_sprite_graphics(k, [6, 14][self.game.sprite(k).scratch_d() as usize]);
                if delay == 0 {
                    self.ganon_select_warp_location(k, 18);
                    return;
                } else if delay == 52 {
                    self.ganon_func1(k, 5);
                } else if delay < 52 {
                    self.game
                        .set_sprite_graphics(k, [7, 10][self.game.sprite(k).scratch_d() as usize]);
                }
                if delay >= 72 || delay < 40 {
                    self.game.set_sprite_ignore_projectile(
                        k,
                        self.game.sprite(k).ignore_projectile().wrapping_add(1),
                    );
                    if delay & 1 != 0 {
                        self.game.set_sprite_graphics(k, 255);
                    }
                }
                self.ganon_enable_invincibility(k);
            }
            19 => {
                self.game.set_sprite_cel_flags(k, 5);
                self.game.set_sprite_flags(k, 2);
                if delay == 0 {
                    self.game.set_sprite_cel_flags(k, 1);
                    self.ganon_select_warp_location(k, 18);
                    self.game.set_sprite_kind(k, 0xd6);
                    self.game.set_sprite_hit_timer(k, 0);
                } else {
                    self.game
                        .set_sprite_graphics(k, [5, 13][self.game.sprite(k).scratch_d() as usize]);
                }
            }
            _ => {}
        }
    }
    pub fn ganon_draw(&mut self, k: usize) {
        // The runtime's Ganon callback routes back to this bank; implement the
        // C draw directly rather than recursing through that callback.
        if (self.game.sprite(k).graphics() as i8) < 0
            || (self.game.sprite(k).ai_state() != 19
                && self.game.sprite(k).aux4_delay() == 0
                && self.game.get_u8(at::CURRENT_DUNGEON_ROOM) == 0)
        {
            self.runtime.prep_cel_or_double_ret(self.game, k);
            return;
        }
        self.trident_draw(k);
        let Some((x, y, flags)) = self.runtime.prep_cel_or_double_ret_wide(self.game, k) else {
            return;
        };
        let first = crate::cel::current_index(self.game) + 5;
        let g = self.game.sprite(k).graphics() as usize;
        for i in 0..12 {
            let j = g * 12 + i;
            crate::cel::set_plain(
                self.game,
                first + i,
                x.wrapping_add_signed(GANON_DRAW_X[j] as i16) as u8,
                y.wrapping_add_signed(GANON_DRAW_Y[j] as i16) as u8,
                GANON_DRAW_CHARACTER[j],
                flags | (GANON_DRAW_FLAGS[j] & if flags & 15 >= 5 { 0xf0 } else { 0xff }),
                2,
            );
        }
        const HEAD_OFFSET: [usize; 17] = [1, 1, 1, 1, 1, 1, 15, 1, 4, 4, 4, 4, 4, 4, 4, 15, 15];
        if HEAD_OFFSET[g] != 15 {
            let entry = first + HEAD_OFFSET[g];
            let j = usize::from(self.game.sprite(k).head_direction()) * 2
                + if self.game.sprite(k).scratch_d() != 0 {
                    6
                } else {
                    0
                };
            for i in 0..2 {
                let mut cel = crate::cel::read(self.game, entry + i);
                cel.charnum = GANON_DRAW_CHARACTER_2[j + i];
                cel.flags = (cel.flags & 0x3f) | GANON_DRAW_FLAGS_2[j + i];
                crate::cel::write(self.game, entry + i, cel);
            }
        }
        if self.game.get_u8(at::SUBMODULE_INDEX) != 0 {
            self.runtime.correct_cel_entries(self.game, k, 9, 0xff);
        }
        if self.game.sprite(k).scratch_g() == 9 {
            self.game.set_u16(at::CEL_CUR_PTR, 0x828);
            self.game.set_u16(at::CEL_EXT_CUR_PTR, 0xa2a);
            self.runtime
                .draw_multiple(self.game, k, &[(16, -3, 0x4c0a, 2), (16, 5, 0x4c1a, 2)]);
        }
        let z = u16::from(self.game.sprite(k).z()).wrapping_sub(1);
        let frame = usize::from((z >> 11).min(4));
        self.game.set_u16(
            at::CUR_SPRITE_Y,
            self.game.get_u16(at::CUR_SPRITE_Y).wrapping_add(z),
        );
        self.game.set_u16(at::CEL_CUR_PTR, 0x9f4);
        self.game.set_u16(at::CEL_EXT_CUR_PTR, 0xa9d);
        let saved_flags = self.game.sprite(k).cel_flags();
        self.game.set_sprite_cel_flags(k, 0);
        self.game.set_sprite_object_priority(k, 48);
        self.runtime.draw_multiple(
            self.game,
            k,
            &LARGE_SHADOW_DRAW_DATA[frame * 3..frame * 3 + 3],
        );
        self.game.set_sprite_cel_flags(k, saved_flags);
        self.runtime.get_16bit_coords(self.game, k);
    }

    pub fn ganon_enable_invincibility(&mut self, k: usize) {
        if self.game.sprite(k).hit_timer() & 127 == 26 {
            self.game.set_sprite_hit_timer(k, 0);
            self.game.set_sprite_ai_state(k, 19);
            self.game.set_sprite_main_delay(k, 127);
            self.game.set_sprite_kind(k, 215);
        }
    }

    pub fn ganon_spawn_falling_tiles_overlord(&mut self, k: usize) {
        const TY: [u8; 4] = [12, 13, 14, 15];
        const X: [u8; 4] = [0x18, 0xd8, 0xd8, 0x18];
        const Y: [u8; 4] = [0x28, 0x28, 0xd8, 0xd8];
        let Some(j) = self.game.controllers().find_free() else {
            return;
        };
        let t = self.game.sprite(k).animation_clock() as usize;
        if t >= 4 {
            return;
        }
        self.game.set_sprite_animation_clock(k, (t + 1) as u8);
        self.game.set_controller_kind(j, TY[t]);
        self.game.set_controller_x_low(j, X[t]);
        self.game
            .set_controller_x_high(j, (self.game.get_u16(at::LINK_X_COORD) >> 8) as u8);
        self.game.set_controller_y_low(j, Y[t]);
        self.game
            .set_controller_y_high(j, (self.game.get_u16(at::LINK_Y_COORD) >> 8) as u8);
        self.game.set_controller_scratch_a(j, 0);
        self.game.set_controller_timer(j, 0);
    }

    pub fn ganon_func1(&mut self, k: usize, t: u8) {
        self.game.set_u8(at::TMP_COUNTER, t);
        let Some(j) = self.runtime.spawn_dynamic_ex(self.game, k, 0xc9, 8) else {
            return;
        };
        self.runtime.sfx2_with_pan(self.game, k, 0x2a);
        self.runtime.set_spawned_coordinates(self.game, j);
        self.game.set_sprite_ignore_projectile(j, t);
        self.game.set_sprite_animation_clock(j, t);
        self.game.set_sprite_cel_flags(j, 3);
        self.game.set_sprite_flags3(j, 0x40);
        self.game.set_sprite_flags2(j, 0x21);
        self.game.set_sprite_deflection_bits(j, 0x40);
        self.set_sprite_y(
            j,
            self.sprite_y(j)
                .wrapping_add_signed(if self.game.sprite(k).scratch_d() != 0 {
                    -16
                } else {
                    0
                }),
        );
        self.runtime.apply_speed_towards_link(self.game, j, 32);
        self.game.set_sprite_main_delay(j, 16);
        self.game
            .set_sprite_scratch_a(j, self.game.sprite(0).x_low());
        self.game
            .set_sprite_scratch_b(j, self.game.sprite(0).x_high());
        self.game
            .set_sprite_scratch_c(j, self.game.sprite(0).y_low());
        self.game
            .set_sprite_scratch_e(j, self.game.sprite(0).y_high());
        self.game.set_sprite_bump_damage(j, 7);
        self.game.set_sprite_ignore_projectile(j, 7);
    }

    pub fn ganon_phase1_animate_trident_spin(&mut self, k: usize) {
        const GF: [u8; 16] = [8, 7, 6, 5, 4, 3, 2, 1, 8, 7, 6, 5, 4, 3, 2, 1];
        const GX: [u8; 16] = [0, 0, 1, 1, 0, 0, 1, 1, 8, 8, 9, 9, 8, 8, 9, 9];
        let j = ((self.game.sprite(k).main_delay() >> 2 & 7)
            + if self.game.sprite(k).scratch_d() != 0 {
                8
            } else {
                0
            }) as usize;
        self.game.set_sprite_scratch_g(k, GF[j]);
        self.game.set_sprite_graphics(k, GX[j]);
        self.swish_every16_frames(k);
    }

    pub fn ganon_handle_animation_idle(&mut self, k: usize) {
        let d = self.game.sprite(k).scratch_d() as usize;
        self.game.set_sprite_scratch_g(k, [9, 10][d]);
        self.game.set_sprite_graphics(k, [2, 10][d]);
    }

    pub fn ganon_select_warp_location(&mut self, k: usize, state: u8) {
        const NEXT: [u8; 32] = [
            4, 5, 6, 7, 4, 5, 6, 7, 4, 5, 6, 7, 4, 5, 6, 7, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 0,
            1, 2, 3,
        ];
        const Y: [u8; 8] = [0x40, 0x30, 0x30, 0x40, 0xb0, 0xc0, 0xc0, 0xb0];
        const X: [u8; 8] = [0x30, 0x50, 0xa0, 0xc0, 0x40, 0x60, 0x90, 0xb0];
        let j = NEXT[((self.runtime.random_number(self.game) & 3)
            | self.game.sprite(k).subtype().wrapping_shl(2)) as usize];
        self.game.set_sprite_subtype(k, j);
        self.game.set_u8(at::SWAMOLA_TARGET_X_LO, X[j as usize]);
        self.game.set_u8(at::SWAMOLA_TARGET_Y_LO, Y[j as usize]);
        self.game.set_sprite_ai_state(k, state);
        self.game.set_sprite_velocity_x(k, 0);
        self.game.set_sprite_velocity_y(k, 0);
        self.game.set_sprite_main_delay(k, 48);
        self.runtime.sfx3_with_pan(self.game, k, 0x28);
    }

    pub fn ganon_shake_head(&mut self, k: usize) {
        const H: [u8; 18] = [0, 0, 0, 1, 2, 2, 2, 1, 0, 0, 0, 1, 1, 1, 1, 1, 0, 16];
        self.game
            .set_sprite_head_direction(k, H[(self.game.sprite(k).main_delay() >> 3) as usize]);
    }

    pub fn sprite_prep_swamola_initialize_segments(&mut self, k: usize) {
        const BUGGY: [usize; 6] = [0x1c, 0xa9, 0x03, 0x9d, 0x90, 0x0d];
        let mut j = if self.game.get_u32(at::ENHANCED_FEATURES) & 4096 != 0 {
            k * 32
        } else {
            BUGGY[k]
        };
        for _ in 0..32 {
            self.game
                .set_u8(at::SWAMOLA_X_LO + j, self.game.sprite(k).x_low());
            self.game
                .set_u8(at::SWAMOLA_X_HI + j, self.game.sprite(k).x_high());
            self.game
                .set_u8(at::SWAMOLA_Y_LO + j, self.game.sprite(k).y_low());
            self.game
                .set_u8(at::SWAMOLA_Y_HI + j, self.game.sprite(k).y_high());
            j += 1;
        }
    }

    pub fn sprite_cf_swamola(&mut self, k: usize) {
        const DIR: [u8; 8] = [1, 2, 3, 4, 5, 6, 7, 8];
        const X: [i8; 9] = [0, 0, 32, 32, 32, 0, -32, -32, -32];
        const Y: [i8; 9] = [0, -32, -32, 0, 32, 32, 32, 0, -32];
        let state = self.game.sprite(k).ai_state();
        if state != 0 {
            if (state as i8) < 0 {
                self.sprite_swamola_ripples(k);
                return;
            }
            self.swamola_draw(k);
        }
        self.runtime.get_16bit_coords(self.game, k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        self.game
            .set_sprite_subtype2(k, self.game.sprite(k).subtype2().wrapping_add(1));
        self.runtime.check_damage_to_and_from_link(self.game, k);
        let old = self.game.sprite(k).velocity_y();
        self.game
            .set_sprite_velocity_y(k, old.wrapping_add(self.game.sprite(k).velocity_z()));
        self.runtime.move_xy(self.game, k);
        self.game.set_sprite_velocity_y(k, old);
        match state {
            0 => {
                if self.game.sprite(k).main_delay() == 0 {
                    let j = DIR[(self.runtime.random_number(self.game) & 7) as usize];
                    if j != self.game.sprite(k).scratch_d() {
                        let x = u16::from_le_bytes([
                            self.game.sprite(k).scratch_a(),
                            self.game.sprite(k).scratch_b(),
                        ])
                        .wrapping_add_signed(X[j as usize] as i16);
                        let y = u16::from_le_bytes([
                            self.game.sprite(k).scratch_c(),
                            self.game.sprite(k).head_direction(),
                        ])
                        .wrapping_add_signed(Y[j as usize] as i16);
                        let [a, b] = x.to_le_bytes();
                        let [c, d] = y.to_le_bytes();
                        self.game.set_u8(at::SWAMOLA_TARGET_X_LO + k, a);
                        self.game.set_u8(at::SWAMOLA_TARGET_X_HI + k, b);
                        self.game.set_u8(at::SWAMOLA_TARGET_Y_LO + k, c);
                        self.game.set_u8(at::SWAMOLA_TARGET_Y_HI + k, d);
                        self.game.set_sprite_ai_state(k, 1);
                        self.game.set_sprite_velocity_x(k, 0);
                        self.game.set_sprite_velocity_y(k, 0);
                        self.game.set_sprite_velocity_z(k, (-15i8) as u8);
                        self.swamola_spawn_ripples(k);
                    }
                }
            }
            1 => {
                if self.game.sprite(k).subtype2() & 3 == 0 {
                    let z = self.game.sprite(k).velocity_z().wrapping_add(1);
                    self.game.set_sprite_velocity_z(k, z);
                    if z == 0 {
                        self.game.set_sprite_ai_state(k, 2);
                    }
                    let (x, y) = self.swamola_project_velocity_towards_target(k);
                    self.runtime.approach_target_speed(self.game, k, x, y);
                }
            }
            2 => {
                let j = (self.game.sprite(k).scratch_g() & 1) as usize;
                let z = self
                    .game
                    .sprite(k)
                    .velocity_z()
                    .wrapping_add_signed([2, -2][j]);
                self.game.set_sprite_velocity_z(k, z);
                if z == [12, (-12i8) as u8][j] {
                    self.game
                        .set_sprite_scratch_g(k, self.game.sprite(k).scratch_g().wrapping_add(1));
                }
                let x = u16::from_le_bytes([
                    self.game.get_u8(at::SWAMOLA_TARGET_X_LO + k),
                    self.game.get_u8(at::SWAMOLA_TARGET_X_HI + k),
                ]);
                let y = u16::from_le_bytes([
                    self.game.get_u8(at::SWAMOLA_TARGET_Y_LO + k),
                    self.game.get_u8(at::SWAMOLA_TARGET_Y_HI + k),
                ]);
                if self
                    .game
                    .get_u16(at::CUR_SPRITE_X)
                    .wrapping_sub(x)
                    .wrapping_add(8)
                    < 16
                    && self
                        .game
                        .get_u16(at::CUR_SPRITE_Y)
                        .wrapping_sub(y)
                        .wrapping_add(8)
                        < 16
                {
                    self.game.set_sprite_ai_state(k, 3);
                }
                let (xv, yv) = self.swamola_project_velocity_towards_target(k);
                self.game.set_sprite_velocity_x(k, xv);
                self.game.set_sprite_velocity_y(k, yv);
            }
            3 => {
                if self.game.sprite(k).subtype2() & 3 == 0 {
                    let z = self.game.sprite(k).velocity_z().wrapping_add(1);
                    self.game.set_sprite_velocity_z(k, z);
                    if z == 16 {
                        self.game.set_sprite_ai_state(k, 4);
                        self.swamola_spawn_ripples(k);
                        self.game.set_sprite_y_high(k, 128);
                        self.game.set_sprite_main_delay(k, 80);
                    }
                    self.runtime.approach_target_speed(self.game, k, 0, 0);
                }
            }
            4 if self.game.sprite(k).main_delay() == 0 => {
                let j = DIR[(self.runtime.random_number(self.game) & 7) as usize];
                self.game.set_sprite_scratch_d(k, j);
                let x = u16::from_le_bytes([
                    self.game.sprite(k).scratch_a(),
                    self.game.sprite(k).scratch_b(),
                ])
                .wrapping_add_signed(X[j as usize] as i16);
                let y = u16::from_le_bytes([
                    self.game.sprite(k).scratch_c(),
                    self.game.sprite(k).head_direction(),
                ])
                .wrapping_add_signed(Y[j as usize] as i16);
                self.set_sprite_x(k, x);
                self.set_sprite_y(k, y);
                self.game.set_sprite_ai_state(k, 0);
                self.game.set_sprite_main_delay(k, 48);
                self.game.set_sprite_velocity_x(k, 0);
                self.game.set_sprite_velocity_y(k, 0);
                self.game.set_sprite_velocity_z(k, 0);
            }
            _ => {}
        }
    }

    pub fn swamola_project_velocity_towards_target(&mut self, k: usize) -> (u8, u8) {
        let x = u16::from_le_bytes([
            self.game.get_u8(at::SWAMOLA_TARGET_X_LO + k),
            self.game.get_u8(at::SWAMOLA_TARGET_X_HI + k),
        ]);
        let y = u16::from_le_bytes([
            self.game.get_u8(at::SWAMOLA_TARGET_Y_LO + k),
            self.game.get_u8(at::SWAMOLA_TARGET_Y_HI + k),
        ]);
        self.runtime
            .project_speed_towards_location(self.game, k, x, y, 15)
    }
    pub fn swamola_spawn_ripples(&mut self, k: usize) {
        if let Some(j) = self.runtime.spawn_dynamic(self.game, k, 0xcf) {
            self.runtime.set_spawned_coordinates(self.game, j);
            self.game.set_sprite_ai_state(j, 128);
            self.game.set_sprite_main_delay(j, 32);
            self.game.set_sprite_cel_flags(j, 4);
            self.game.set_sprite_ignore_projectile(j, 4);
            self.game.set_sprite_flags2(j, 0);
        }
    }
    pub fn sprite_swamola_ripples(&mut self, k: usize) {
        self.swamola_ripples_draw(k);
        if !self.runtime.return_if_inactive(self.game, k) && self.game.sprite(k).main_delay() == 0 {
            self.game.set_sprite_state(k, 0);
        }
    }
    pub fn swamola_ripples_draw(&mut self, k: usize) {
        const D: [DrawPiece; 8] = [
            (0, 4, 0x00d8, 0),
            (8, 4, 0x40d8, 0),
            (0, 4, 0x00d9, 0),
            (8, 4, 0x40d9, 0),
            (0, 4, 0x00da, 0),
            (8, 4, 0x40da, 0),
            (0, 4, 0x00d9, 0),
            (8, 4, 0x40d9, 0),
        ];
        self.runtime.cel_allocate_region_b(self.game, 8);
        let i = (self.game.sprite(k).main_delay() >> 2 & 3) as usize * 2;
        self.runtime.draw_multiple(self.game, k, &D[i..i + 2]);
    }
    pub fn swamola_draw(&mut self, k: usize) {
        const G: [u8; 16] = [7, 6, 5, 4, 3, 4, 5, 6, 7, 6, 5, 4, 3, 4, 5, 6];
        const G2: [u8; 4] = [0, 0, 1, 2];
        const FL: [u8; 16] = [
            0xc0, 0xc0, 0xc0, 0xc0, 0x80, 0x80, 0x80, 0x80, 0, 0, 0, 0, 0, 0x40, 0x40, 0x40,
        ];
        const OFF: [u8; 4] = [8, 16, 22, 26];
        let a = self.runtime.convert_velocity_to_angle(
            self.game.sprite(k).velocity_x(),
            self.game
                .sprite(k)
                .velocity_y()
                .wrapping_add(self.game.sprite(k).velocity_z()),
        ) as usize;
        self.game.set_sprite_graphics(k, G[a]);
        self.game
            .set_sprite_cel_flags(k, self.game.sprite(k).cel_flags() & 63 | FL[a]);
        self.runtime.draw_single_large(self.game, k);
        let mut j = (self.game.sprite(k).subtype2() & 31) as usize + k * 32;
        self.game
            .set_u8(at::SWAMOLA_X_LO + j, self.game.sprite(k).x_low());
        self.game
            .set_u8(at::SWAMOLA_X_HI + j, self.game.sprite(k).x_high());
        self.game
            .set_u8(at::SWAMOLA_Y_LO + j, self.game.sprite(k).y_low());
        self.game
            .set_u8(at::SWAMOLA_Y_HI + j, self.game.sprite(k).y_high());
        let neg = (self.game.sprite(k).velocity_y() as i8) < 0;
        let delta: i16 = if neg { -1 } else { 1 };
        if neg {
            self.game.set_u16(
                at::CEL_CUR_PTR,
                self.game.get_u16(at::CEL_CUR_PTR).wrapping_add(20),
            );
            self.game.set_u16(
                at::CEL_EXT_CUR_PTR,
                self.game.get_u16(at::CEL_EXT_CUR_PTR).wrapping_add(5),
            );
        }
        for i in 0..4 {
            self.game.set_sprite_graphics(k, G2[i]);
            j = (self.game.sprite(k).subtype2().wrapping_sub(OFF[i]) & 31) as usize + k * 32;
            self.game.set_u16(
                at::CUR_SPRITE_X,
                u16::from_le_bytes([
                    self.game.get_u8(at::SWAMOLA_X_LO + j),
                    self.game.get_u8(at::SWAMOLA_X_HI + j),
                ]),
            );
            self.game.set_u16(
                at::CUR_SPRITE_Y,
                u16::from_le_bytes([
                    self.game.get_u8(at::SWAMOLA_Y_LO + j),
                    self.game.get_u8(at::SWAMOLA_Y_HI + j),
                ]),
            );
            self.game.set_u16(
                at::CEL_CUR_PTR,
                self.game
                    .get_u16(at::CEL_CUR_PTR)
                    .wrapping_add_signed(delta * 4),
            );
            self.game.set_u16(
                at::CEL_EXT_CUR_PTR,
                self.game
                    .get_u16(at::CEL_EXT_CUR_PTR)
                    .wrapping_add_signed(delta),
            );
            self.runtime.draw_single_large(self.game, k);
        }
        self.game.set_u8(at::CHARACTER_TEMP, 4);
    }

    pub fn sprite_prep_blind_prepare_battle(&mut self, k: usize) {
        if self.game.get_u8(at::FOLLOWER_INDICATOR) != 6
            && self.game.get_u16(at::DUNG_SAVEGAME_STATE_BITS) & 0x2000 != 0
        {
            self.game.set_sprite_aux2_delay(k, 96);
            self.game.set_sprite_scratch_c(k, 1);
            self.game.set_sprite_scratch_d(k, 2);
            self.game.set_sprite_head_direction(k, 4);
            self.game.set_sprite_graphics(k, 7);
            self.game.set_u8(at::BLIND_MAIDEN_STATE, 0);
        } else {
            self.game.set_sprite_state(k, 0);
        }
    }
    pub fn blind_laser_spawn_trail_garnish(&mut self, j: usize) {
        let k = self.runtime.garnish_alloc_overwrite_old(self.game);
        self.game.set_garnish_kind(k, 15);
        self.game.set_garnish_active_marker(15);
        self.game
            .set_garnish_cel_flags(k, self.game.sprite(j).graphics());
        self.game.set_garnish_source_sprite(k, j as u8);
        self.game.set_garnish_x_low(k, self.game.sprite(j).x_low());
        self.game
            .set_garnish_x_high(k, self.game.sprite(j).x_high());
        let y = self.sprite_y(j).wrapping_add(16);
        self.game.set_garnish_y_low(k, y as u8);
        self.game.set_garnish_y_high(k, (y >> 8) as u8);
        self.game.set_garnish_countdown(k, 10);
    }
    pub fn sprite_blind_head(&mut self, k: usize) {
        const XL: [u8; 2] = [0x98, 0x58];
        const YL: [u8; 2] = [0xb0, 0x50];
        const YV: [u8; 2] = [24, (-24i8) as u8];
        const XV: [u8; 2] = [32, (-32i8) as u8];
        const CH: [u8; 16] = [
            0x86, 0x86, 0x84, 0x82, 0x80, 0x82, 0x84, 0x86, 0x86, 0x86, 0x88, 0x8a, 0x8c, 0x8a,
            0x88, 0x86,
        ];
        const FL: [u8; 16] = [
            0, 0, 0, 0, 0, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0, 0, 0, 0,
        ];
        self.game
            .set_sprite_object_priority(k, self.game.sprite(k).object_priority() | 48);
        self.runtime.draw_single_large(self.game, k);
        let h = self.game.sprite(k).head_direction() as usize;
        self.runtime
            .set_current_cel_char_flags(self.game, CH[h], FL[h]);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        if self.game.sprite(k).scratch_f() == 14 {
            self.game.set_sprite_scratch_f(k, 8);
        }
        if self.runtime.return_if_recoiling(self.game, k) {
            return;
        }
        let sub = self.game.sprite(k).subtype().wrapping_sub(1);
        self.game.set_sprite_subtype(k, sub);
        if (sub as i8) < 0 {
            self.game.set_sprite_subtype(k, 2);
            self.game.set_sprite_head_direction(
                k,
                self.game.sprite(k).head_direction().wrapping_add(1) & 15,
            );
        }
        if self.game.sprite(k).main_delay() != 0 {
            return;
        }
        self.runtime.check_damage_to_and_from_link(self.game, k);
        self.game
            .set_sprite_subtype2(k, self.game.sprite(k).subtype2().wrapping_add(1));
        if let Some(j) = self.blind_spit_fireball(k, 0x1f) {
            let z = self.game.sprite(k).subpixel_z().wrapping_sub(1);
            self.game.set_sprite_subpixel_z(k, z);
            if (z as i8) < 0 {
                self.game.set_sprite_subpixel_z(k, 4);
                let (x, y) = self.runtime.project_speed_towards_link(self.game, k, 32);
                self.game.set_sprite_velocity_x(j, x);
                self.game.set_sprite_velocity_y(j, y);
            }
        }
        let j = (self.game.sprite(k).scratch_g() & 1) as usize;
        let x = self.game.sprite(k).velocity_x();
        if x != XV[j] {
            self.game
                .set_sprite_velocity_x(k, x.wrapping_add(if j != 0 { 255 } else { 1 }));
        }
        if self.game.sprite(k).x_low() & !1 == XL[j] {
            self.game
                .set_sprite_scratch_g(k, self.game.sprite(k).scratch_g().wrapping_add(1));
        }
        let j = (self.game.sprite(k).animation_clock() & 1) as usize;
        let y = self.game.sprite(k).velocity_y();
        if y != YV[j] {
            self.game
                .set_sprite_velocity_y(k, y.wrapping_add(if j != 0 { 255 } else { 1 }));
        }
        if self.game.sprite(k).y_low() & !1 == YL[j] {
            self.game.set_sprite_animation_clock(
                k,
                self.game.sprite(k).animation_clock().wrapping_add(1),
            );
        }
        if self.game.sprite(k).scratch_f() == 0 {
            self.runtime.move_xy(self.game, k);
        }
    }
    pub fn blind_spawn_head(&mut self, k: usize) {
        if let Some(j) = self.runtime.spawn_dynamic(self.game, k, 0xce) {
            self.runtime.set_spawned_coordinates(self.game, j);
            self.game.set_sprite_flags3(j, 0x5b);
            self.game.set_sprite_cel_flags(j, 0xb);
            self.game.set_sprite_deflection_bits(j, 4);
            self.game.set_sprite_scratch_a(j, 2);
            self.game.set_sprite_flags2(j, 1);
            self.game.set_sprite_flags4(j, 0);
            self.game.set_sprite_flags(j, 0);
            self.game.set_sprite_z(j, 23);
            self.game
                .set_sprite_y_low(j, self.game.sprite(j).y_low().wrapping_add(23));
            self.game
                .set_sprite_scratch_g(j, (self.game.sprite(j).x_low() >> 7) & 1);
            self.game.set_sprite_animation_clock(
                j,
                (self.game.sprite(j).y_low().wrapping_sub(23) >> 7) & 1,
            );
            self.game.set_sprite_main_delay(j, 48);
        }
    }
    pub fn sprite_ce_blind(&mut self, k: usize) {
        let a = self.game.sprite(k).scratch_a();
        if (a as i8) < 0 {
            self.sprite_blind_laser(k);
        } else if a == 2 {
            self.sprite_blind_head(k);
        } else {
            self.sprite_blind_blind_blind(k);
        }
    }
    pub fn sprite_blind_laser(&mut self, k: usize) {
        const G: [u8; 16] = [7, 7, 8, 9, 10, 9, 8, 7, 7, 7, 8, 9, 10, 9, 8, 7];
        const F: [u8; 16] = [
            0, 0, 0, 0, 0, 0x40, 0x40, 0x40, 0x40, 0x40, 0xc0, 0xc0, 0x80, 0x80, 0x80, 0x80,
        ];
        let h = self.game.sprite(k).head_direction() as usize;
        self.game.set_sprite_graphics(k, G[h]);
        self.game.set_sprite_cel_flags(k, F[h] | 3);
        self.runtime.prep_cel(self.game, k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        let d = self.game.sprite(k).main_delay();
        if d != 0 {
            if d == 1 {
                self.game.set_sprite_state(k, 0);
            }
            return;
        }
        self.runtime.check_damage_to_link_same_layer(self.game, k);
        self.set_sprite_x(
            k,
            self.sprite_x(k)
                .wrapping_add_signed(self.game.sprite(k).velocity_x() as i8 as i16),
        );
        self.set_sprite_y(
            k,
            self.sprite_y(k)
                .wrapping_add_signed(self.game.sprite(k).velocity_y() as i8 as i16),
        );
        if self.runtime.check_tile_collision(self.game, k) {
            self.game.set_sprite_main_delay(k, 12);
        }
        self.blind_laser_spawn_trail_garnish(k);
    }
    pub fn sprite_blind_blind_blind(&mut self, k: usize) {
        self.game
            .set_sprite_object_priority(k, self.game.sprite(k).object_priority() | 0x30);
        self.blind_draw(k);
        self.game.set_sprite_cel_flags(k, 1);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        let a = self.game.sprite(k).scratch_f();
        if a != 0 {
            self.game.set_sprite_scratch_f(k, a - 1);
        }
        if a == 11 {
            self.game.set_sprite_hit_timer(k, 0);
            self.game.set_sprite_wall_collision(k, 0);
            if self.game.sprite(k).aux4_delay() == 0 {
                self.game.set_sprite_health(k, 128);
                self.game.set_sprite_aux4_delay(k, 48);
                self.game
                    .set_sprite_cel_flags(k, self.game.sprite(k).cel_flags() & 1);
                let heads = self.game.sprite(k).subpixel_z().wrapping_add(1);
                self.game.set_sprite_subpixel_z(k, heads);
                if heads < 3 {
                    self.game.set_sprite_wall_collision(k, 96);
                    self.game.set_sprite_subtype(k, 1);
                } else {
                    self.game.set_sprite_subpixel_z(k, 0);
                    let defeated = self.game.get_u8(at::SPRITE_LIMIT_INSTANCE).wrapping_add(1);
                    self.game.set_u8(at::SPRITE_LIMIT_INSTANCE, defeated);
                    if defeated == 3 {
                        self.runtime.kill_friends(self.game);
                        self.game.set_sprite_state(k, 4);
                        self.game.set_sprite_scratch_a(k, 0);
                        self.game.set_sprite_main_delay(k, 255);
                        self.game.set_sprite_hit_timer(k, 255);
                        self.game.set_u8(
                            at::FLAG_BLOCK_LINK_MENU,
                            self.game.get_u8(at::FLAG_BLOCK_LINK_MENU).wrapping_add(1),
                        );
                        self.runtime.sfx3_with_pan(self.game, k, 0x22);
                        return;
                    }
                    self.game.set_sprite_velocity_y(k, 0);
                    self.game.set_sprite_velocity_x(k, 0);
                    self.game.set_sprite_scratch_c(k, 6);
                    self.game.set_sprite_aux2_delay(k, 255);
                    self.game.set_sprite_ignore_projectile(k, 255);
                    self.blind_spawn_head(k);
                }
            }
        }
        if self.game.sprite(k).scratch_a() != 0 {
            const G: [u8; 7] = [20, 19, 18, 17, 16, 15, 15];
            if self.game.sprite(k).main_delay() == 0 {
                self.game.set_sprite_state(k, 0);
            }
            self.game
                .set_sprite_graphics(k, G[(self.game.sprite(k).main_delay() >> 3) as usize]);
            return;
        }
        self.game
            .set_sprite_subtype2(k, self.game.sprite(k).subtype2().wrapping_add(1));
        if self.game.sprite(k).subtype2() & 1 == 0 {
            self.game
                .set_sprite_main_delay(k, self.game.sprite(k).main_delay().wrapping_add(1));
        }
        if self.game.sprite(k).aux1_delay() != 0 {
            self.game.set_sprite_ai_state(k, 0);
            if self.game.sprite(k).aux1_delay() == 8 {
                self.blind_spawn_laser(k);
            }
            self.blind_check_bump_damage(k);
            return;
        }
        self.game.set_u8(
            at::BLIND_MAIDEN_STATE,
            self.game.get_u8(at::BLIND_MAIDEN_STATE).wrapping_add(1),
        );
        if self.game.sprite(k).stunned() == 0 {
            if self.game.sprite(k).ai_state() != 0 {
                self.game.set_sprite_aux1_delay(k, 16);
                self.game.set_sprite_stunned(k, 128);
                self.game.set_sprite_ai_state(k, 0);
            }
        } else {
            self.game
                .set_sprite_stunned(k, self.game.sprite(k).stunned().wrapping_sub(1));
            self.game.set_sprite_ai_state(k, 0);
        }
        self.game
            .set_sprite_x_high(k, (self.game.get_u16(at::LINK_X_COORD) >> 8) as u8);
        self.game
            .set_sprite_y_high(k, (self.game.get_u16(at::LINK_Y_COORD) >> 8) as u8);
        match self.game.sprite(k).scratch_c() {
            0 => {
                self.game.set_u8(at::TRANSFER_VAR6, 0);
                self.game.set_u8(at::TRANSFER_VAR7, 0xa0);
                let d = self.game.sprite(k).aux2_delay();
                if d == 0 {
                    self.game.set_sprite_scratch_c(k, 1);
                    self.game.set_sprite_aux2_delay(k, 96);
                } else if d == 80 {
                    self.game.set_u16(at::DIALOGUE_MESSAGE_INDEX, 0x123);
                    self.runtime.show_message_minimal(self.game);
                } else if d == 24 {
                    let _ = self.spawn_boss_poof(k);
                }
            }
            1 => {
                self.blind_check_bump_damage(k);
                self.game.set_sprite_graphics(k, 9);
                let d = self.game.sprite(k).aux2_delay();
                if d == 0 {
                    self.game.set_sprite_scratch_c(k, 2);
                    self.game.set_sprite_main_delay(k, 255);
                    self.game.set_sprite_ignore_projectile(k, 0);
                } else if d < 64 {
                    self.game.set_sprite_velocity_y(k, (-8i8) as u8);
                    self.runtime.move_y(self.game, k);
                }
                self.blind_animate(k);
                self.game.set_sprite_head_direction(k, 4);
            }
            2 => {
                const YV: [u8; 2] = [18, (-18i8) as u8];
                const XV: [u8; 2] = [24, (-24i8) as u8];
                const XP: [u8; 2] = [164, 76];
                self.blind_check_bump_damage(k);
                self.blind_animate(k);
                let subtype2 = self.game.sprite(k).subtype2();
                let change_wall = ((subtype2 & 127 == 0
                    && self.runtime.is_below_link(self.game, k).wrapping_add(2)
                        != self.game.sprite(k).scratch_d())
                    || self.game.sprite(k).main_delay() == 0)
                    && self.game.sprite(k).x_low() < 0x78;
                if change_wall {
                    self.game.set_sprite_scratch_c(k, 3);
                    self.game
                        .set_sprite_velocity_y(k, self.game.sprite(k).velocity_y() & !1);
                    self.game
                        .set_sprite_velocity_x(k, self.game.sprite(k).velocity_x() & !1);
                    self.game.set_sprite_aux2_delay(k, 0x30);
                    return;
                }
                let j = (self.game.sprite(k).scratch_b() & 1) as usize;
                let y = self
                    .game
                    .sprite(k)
                    .velocity_y()
                    .wrapping_add(if j != 0 { 255 } else { 1 });
                self.game.set_sprite_velocity_y(k, y);
                if y == YV[j] {
                    self.game
                        .set_sprite_scratch_b(k, self.game.sprite(k).scratch_b().wrapping_add(1));
                }
                let j = (self.game.sprite(k).scratch_g() & 1) as usize;
                let x = self.game.sprite(k).velocity_x();
                if x != XV[j] {
                    self.game
                        .set_sprite_velocity_x(k, x.wrapping_add(if j != 0 { 255 } else { 1 }));
                }
                if self.game.sprite(k).x_low() & !1 == XP[j] {
                    self.game
                        .set_sprite_scratch_g(k, self.game.sprite(k).scratch_g().wrapping_add(1));
                }
                self.runtime.move_xy(self.game, k);
                let wallcoll = self.game.sprite(k).wall_collision();
                if wallcoll != 0 {
                    self.blind_fireball_flurry(k, wallcoll);
                } else if subtype2 & 7 == 0 {
                    self.runtime.spawn_probe_always(
                        self.game,
                        k,
                        self.game.sprite(k).head_direction() << 2,
                    );
                }
            }
            3 => {
                self.blind_check_bump_damage(k);
                if self.game.sprite(k).aux2_delay() != 0 {
                    self.blind_decelerate_x(k);
                    self.runtime.move_x(self.game, k);
                    self.blind_decelerate_y(k);
                } else {
                    const YV: [u8; 2] = [64, (-64i8) as u8];
                    const YP: [u8; 2] = [0x90, 0x50];
                    let j = self.game.sprite(k).scratch_d().wrapping_sub(2) as usize;
                    let y = self.game.sprite(k).velocity_y();
                    if y != YV[j] {
                        self.game
                            .set_sprite_velocity_y(k, y.wrapping_add(if j != 0 { 254 } else { 2 }));
                    }
                    if self.game.sprite(k).y_low() & !3 == YP[j] {
                        self.game.set_sprite_scratch_c(k, 4);
                        self.game.set_sprite_scratch_b(
                            k,
                            self.game.sprite(k).scratch_d().wrapping_sub(1),
                        );
                    }
                    self.runtime.move_xy(self.game, k);
                    self.blind_decelerate_x(k);
                }
            }
            4 => {
                self.blind_check_bump_damage(k);
                if self.game.sprite(k).subtype2() & 7 == 0 {
                    let j = self.game.sprite(k).scratch_d().wrapping_sub(2) as usize;
                    let gfx = [0, 9][j];
                    if self.game.sprite(k).graphics() == gfx {
                        self.game.set_sprite_main_delay(k, 254);
                        self.game.set_sprite_scratch_c(k, 2);
                        self.game
                            .set_sprite_scratch_d(k, self.game.sprite(k).scratch_d() ^ 1);
                        self.game
                            .set_sprite_scratch_g(k, self.game.sprite(k).x_low() >> 7);
                    } else {
                        self.game.set_sprite_graphics(
                            k,
                            self.game.sprite(k).graphics().wrapping_add(if j != 0 {
                                1
                            } else {
                                255
                            }),
                        );
                    }
                }
                self.blind_decelerate_y(k);
            }
            5 => self.blind_fireball_flurry(k, 0x65),
            6 => {
                self.game.set_sprite_hit_timer(k, 0);
                self.game.set_sprite_head_direction(k, 12);
                let d = self.game.sprite(k).aux2_delay();
                if d == 0 {
                    self.game.set_sprite_scratch_c(k, 7);
                    self.game.set_sprite_aux2_delay(k, 39);
                    self.runtime.sfx1_with_pan(self.game, k, 0x13);
                } else if d >= 224 {
                    self.game
                        .set_sprite_graphics(k, [14, 13, 12, 10][((d - 224) >> 3) as usize]);
                } else {
                    self.game.set_sprite_graphics(k, 14);
                }
            }
            7 => {
                let d = self.game.sprite(k).aux2_delay();
                if d == 0 {
                    self.game.set_sprite_scratch_c(k, 2);
                    self.game.set_sprite_main_delay(k, 128);
                    self.game.set_sprite_scratch_d(
                        k,
                        (self.game.sprite(k).y_low() >> 7).wrapping_add(2),
                    );
                    let x = self.game.sprite(k).x_low();
                    self.game
                        .set_sprite_scratch_g(k, x.wrapping_shl(2) | (x >> 7));
                    self.game.set_sprite_velocity_x(k, 0);
                    self.game.set_sprite_velocity_y(k, 0);
                    self.game.set_sprite_ignore_projectile(k, 0);
                } else {
                    self.game
                        .set_sprite_graphics(k, [10, 11, 12, 13, 14][(d >> 3) as usize]);
                }
            }
            _ => {}
        }
    }
    pub fn blind_draw(&mut self, k: usize) {
        const POOF: [DrawPiece; 37] = [
            (-16, -20, 0x0586, 2),
            (-11, -28, 0x0586, 2),
            (-23, -26, 0x0586, 2),
            (-8, -17, 0x0586, 2),
            (-20, -13, 0x0586, 2),
            (-16, -37, 0x0586, 2),
            (-27, -31, 0x0586, 2),
            (-10, -28, 0x0586, 2),
            (-5, -28, 0x0586, 2),
            (-20, -27, 0x0586, 2),
            (-27, -17, 0x0586, 2),
            (-4, -17, 0x0586, 2),
            (-16, -13, 0x0586, 2),
            (-18, -37, 0x458a, 2),
            (-5, -33, 0x458a, 2),
            (-32, -32, 0x058a, 2),
            (-23, -31, 0x458a, 2),
            (-15, -24, 0x458a, 2),
            (-23, -31, 0x458a, 2),
            (-15, -24, 0x458a, 2),
            (-29, -22, 0x058a, 2),
            (-5, -22, 0x058a, 2),
            (-16, -14, 0x058a, 2),
            (-12, -32, 0x458a, 2),
            (-26, -29, 0x458a, 2),
            (-6, -22, 0x458a, 2),
            (-19, -20, 0x058a, 2),
            (-26, -29, 0x458a, 2),
            (-6, -22, 0x458a, 2),
            (-19, -20, 0x058a, 2),
            (-17, -27, 0x059b, 0),
            (-10, -26, 0x059b, 0),
            (0, -22, 0x459b, 0),
            (-19, -16, 0x459b, 0),
            (-6, -12, 0x059b, 0),
            (0, 13, 0x0b20, 2),
            (0, 23, 0x0b22, 2),
        ];
        const POOF_OFFSETS: [usize; 8] = [0, 1, 5, 13, 23, 30, 35, 37];
        const BODY: [DrawPiece; 105] = [
            (-8, 7, 0x0c8e, 2),
            (8, 7, 0x4c8e, 2),
            (-8, 23, 0x0ca0, 2),
            (8, 23, 0x4ca4, 2),
            (0, 0, 0x0a8c, 2),
            (-19, 3, 0x0aa6, 2),
            (19, 3, 0x4aa6, 2),
            (-8, 7, 0x0c8e, 2),
            (8, 7, 0x4c8e, 2),
            (-8, 23, 0x0ca2, 2),
            (8, 23, 0x4ca0, 2),
            (0, 0, 0x0a8c, 2),
            (-19, 3, 0x0aa8, 2),
            (19, 3, 0x4aa8, 2),
            (-8, 7, 0x0c8e, 2),
            (8, 7, 0x4c8e, 2),
            (-8, 23, 0x0ca4, 2),
            (8, 23, 0x4ca2, 2),
            (0, 0, 0x0a8c, 2),
            (-19, 3, 0x0aaa, 2),
            (19, 3, 0x4aaa, 2),
            (-15, 5, 0x0aa6, 2),
            (-6, 7, 0x0c8e, 2),
            (6, 7, 0x4c8e, 2),
            (-6, 23, 0x0ca4, 2),
            (6, 23, 0x4ca0, 2),
            (0, 0, 0x0a8a, 2),
            (16, -1, 0x4aa6, 2),
            (-11, 9, 0x0aa6, 2),
            (-4, 7, 0x0c8e, 2),
            (5, 7, 0x4c8e, 2),
            (-4, 23, 0x0ca4, 2),
            (5, 23, 0x4ca0, 2),
            (0, 0, 0x0a88, 2),
            (10, -2, 0x4aa6, 2),
            (0, 0, 0x0a84, 2),
            (13, 8, 0x4aa6, 2),
            (-10, -2, 0x0aa6, 2),
            (-5, 7, 0x0c8e, 2),
            (5, 7, 0x4c8e, 2),
            (-5, 23, 0x0ca0, 2),
            (5, 23, 0x4ca4, 2),
            (0, 0, 0x0a82, 2),
            (18, 4, 0x4aa6, 2),
            (-15, -1, 0x0aa6, 2),
            (-6, 7, 0x0c8e, 2),
            (6, 7, 0x4c8e, 2),
            (-6, 23, 0x0ca0, 2),
            (6, 23, 0x4ca4, 2),
            (0, 0, 0x0a80, 2),
            (-19, 3, 0x0aa6, 2),
            (19, 3, 0x4aa6, 2),
            (-8, 7, 0x0c8e, 2),
            (8, 7, 0x4c8e, 2),
            (-8, 23, 0x0ca0, 2),
            (8, 23, 0x4ca4, 2),
            (0, 0, 0x0a80, 2),
            (-19, 3, 0x0aa8, 2),
            (19, 3, 0x4aa8, 2),
            (-8, 7, 0x0c8e, 2),
            (8, 7, 0x4c8e, 2),
            (-8, 23, 0x0ca2, 2),
            (8, 23, 0x4ca0, 2),
            (0, 0, 0x0a80, 2),
            (-19, 3, 0x0aaa, 2),
            (19, 3, 0x4aaa, 2),
            (-8, 7, 0x0c8e, 2),
            (8, 7, 0x4c8e, 2),
            (-8, 23, 0x0ca0, 2),
            (8, 23, 0x4ca4, 2),
            (-8, 9, 0x0c8e, 2),
            (8, 9, 0x4c8e, 2),
            (-8, 23, 0x0cae, 2),
            (8, 23, 0x4cae, 2),
            (8, 23, 0x4cae, 2),
            (8, 23, 0x4cae, 2),
            (0, 2, 0x0a8c, 2),
            (-8, 16, 0x0c8e, 2),
            (8, 16, 0x4c8e, 2),
            (-8, 23, 0x0cae, 2),
            (8, 23, 0x4cae, 2),
            (8, 23, 0x4cae, 2),
            (8, 23, 0x4cae, 2),
            (0, 9, 0x0a8c, 2),
            (-8, 23, 0x0cae, 2),
            (8, 23, 0x4cae, 2),
            (8, 23, 0x4cae, 2),
            (8, 23, 0x4cae, 2),
            (8, 23, 0x4cae, 2),
            (8, 23, 0x4cae, 2),
            (0, 16, 0x0a8c, 2),
            (-8, 23, 0x0cac, 2),
            (8, 23, 0x4cac, 2),
            (8, 23, 0x4cac, 2),
            (8, 23, 0x4cac, 2),
            (8, 23, 0x4cac, 2),
            (8, 23, 0x4cac, 2),
            (0, 20, 0x0a8c, 2),
            (-8, 23, 0x0cac, 2),
            (8, 23, 0x4cac, 2),
            (8, 23, 0x4cac, 2),
            (8, 23, 0x4cac, 2),
            (8, 23, 0x4cac, 2),
            (8, 23, 0x4cac, 2),
            (0, 23, 0x0a8c, 2),
        ];
        const HEAD_CHARS: [u8; 16] = [
            0x86, 0x86, 0x84, 0x82, 0x80, 0x82, 0x84, 0x86, 0x86, 0x86, 0x88, 0x8a, 0x8c, 0x8a,
            0x88, 0x86,
        ];
        const HEAD_FLAGS: [u8; 16] = [
            0, 0, 0, 0, 0, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0, 0, 0, 0,
        ];
        const HEAD_CEL_INDEX: [usize; 10] = [4, 4, 4, 5, 5, 0, 0, 0, 0, 0];

        let graphics = self.game.sprite(k).graphics() as usize;
        if graphics >= 15 {
            let frame = graphics - 15;
            let start = POOF_OFFSETS[frame];
            let end = POOF_OFFSETS[frame + 1];
            self.runtime.draw_multiple(self.game, k, &POOF[start..end]);
            return;
        }

        self.runtime
            .draw_multiple(self.game, k, &BODY[graphics * 7..graphics * 7 + 7]);
        if self.game.sprite(k).wall_collision() == 0 {
            if self.game.sprite(k).scratch_c() == 6 {
                self.runtime.set_current_cel_y(self.game, 6, 0xf0);
                return;
            }
            if self.game.sprite(k).scratch_c() == 4 {
                return;
            }
        }
        if graphics >= 10 {
            return;
        }
        let head = self.game.sprite(k).head_direction() as usize;
        self.runtime.set_cel_char_flags(
            self.game,
            HEAD_CEL_INDEX[graphics],
            HEAD_CHARS[head],
            HEAD_FLAGS[head],
        );
    }
    pub fn blind_spit_fireball(&mut self, k: usize, mask: u8) -> Option<usize> {
        const X: [i8; 16] = [
            -32, -28, -24, -16, 0, 16, 24, 28, 32, 28, 24, 16, 0, -16, -24, -28,
        ];
        const Y: [i8; 16] = [
            0, 16, 24, 28, 32, 28, 24, 16, 0, -16, -24, -28, -32, -28, -24, -16,
        ];
        if self.game.sprite(k).subtype2() & mask != 0 {
            return None;
        }
        let j = self.runtime.spawn_fireball(self.game, k)?;
        self.runtime.sfx3_with_pan(self.game, k, 0x19);
        let i = self.game.sprite(k).head_direction() as usize;
        self.game.set_sprite_velocity_x(j, X[i] as u8);
        self.game.set_sprite_velocity_y(j, Y[i] as u8);
        self.game
            .set_sprite_deflection_bits(j, self.game.sprite(j).deflection_bits() | 8);
        self.game.set_sprite_bump_damage(j, 4);
        Some(j)
    }
    pub fn spawn_boss_poof(&mut self, k: usize) -> Option<usize> {
        let j = self.runtime.spawn_dynamic(self.game, k, 0xce)?;
        self.runtime.set_spawned_coordinates(self.game, j);
        self.set_sprite_x(j, self.sprite_x(j).wrapping_add(16));
        self.set_sprite_y(j, self.sprite_y(j).wrapping_add(40));
        self.game.set_sprite_graphics(j, 15);
        self.game.set_sprite_scratch_a(j, 1);
        self.game.set_sprite_main_delay(j, 47);
        self.game.set_sprite_flags2(j, 9);
        self.game.set_sprite_ignore_projectile(j, 9);
        self.game.set_u8(at::SOUND_EFFECT_1, 12);
        Some(j)
    }
    pub fn blind_fireball_flurry(&mut self, k: usize, a: u8) {
        self.game
            .set_sprite_wall_collision(k, self.game.sprite(k).wall_collision().wrapping_sub(1));
        self.game.set_sprite_cel_flags(k, (a & 7) * 2 + 1);
        let e = self.game.sprite(k).scratch_e().wrapping_sub(1);
        self.game.set_sprite_scratch_e(k, e);
        if (e as i8) < 0 {
            self.game
                .set_sprite_scratch_e(k, self.game.sprite(k).subtype());
            self.game.set_sprite_head_direction(
                k,
                self.game.sprite(k).head_direction().wrapping_add(1) & 15,
            );
        }
        if self.game.sprite(k).subtype2() & 31 == 0 && self.game.sprite(k).subtype() != 5 {
            self.game
                .set_sprite_subtype(k, self.game.sprite(k).subtype().wrapping_add(1));
        }
        self.blind_animate_robes(k);
        let _ = self.blind_spit_fireball(k, 15);
    }
    pub fn blind_decelerate_x(&mut self, k: usize) {
        let v = self.game.sprite(k).velocity_x();
        if v != 0 {
            self.game.set_sprite_velocity_x(
                k,
                v.wrapping_add(if (v as i8) < 0 { 2 } else { (-2i8) as u8 }),
            );
        }
        self.blind_animate_robes(k);
        let w = self.game.sprite(k).wall_collision();
        if w != 0 {
            self.blind_fireball_flurry(k, w);
        }
    }
    pub fn blind_decelerate_y(&mut self, k: usize) {
        let v = self.game.sprite(k).velocity_y();
        if v != 0 {
            self.game.set_sprite_velocity_y(
                k,
                v.wrapping_add(if (v as i8) < 0 { 4 } else { (-4i8) as u8 }),
            );
        }
        self.runtime.move_y(self.game, k);
        let w = self.game.sprite(k).wall_collision();
        if w != 0 {
            self.blind_fireball_flurry(k, w);
        }
    }
    pub fn blind_check_bump_damage(&mut self, k: usize) {
        if self.game.sprite(k).aux4_delay() | self.game.sprite(k).scratch_f() == 0 {
            self.runtime.check_damage_to_and_from_link(self.game, k);
        }
        if self
            .game
            .get_u16(at::LINK_X_COORD)
            .wrapping_sub(self.game.get_u16(at::CUR_SPRITE_X))
            .wrapping_add(14)
            < 28
            && self
                .game
                .get_u16(at::LINK_Y_COORD)
                .wrapping_sub(self.game.get_u16(at::CUR_SPRITE_Y))
                < 28
            && self.game.get_u8(at::COUNTDOWN_FOR_BLINK)
                | self.game.get_u8(at::LINK_DISABLE_SPRITE_DAMAGE)
                == 0
        {
            self.game.set_u8(at::LINK_AUXILIARY_STATE, 1);
            self.game.set_u8(at::LINK_GIVE_DAMAGE, 8);
            self.game.set_u8(at::LINK_INCAPACITATED_TIMER, 16);
            self.game.set_u8(
                at::LINK_ACTUAL_VEL_X,
                self.game.get_u8(at::LINK_ACTUAL_VEL_X) ^ 255,
            );
            self.game.set_u8(
                at::LINK_ACTUAL_VEL_Y,
                self.game.get_u8(at::LINK_ACTUAL_VEL_Y) ^ 255,
            );
        }
    }
    pub fn blind_animate(&mut self, k: usize) {
        const H: [u8; 17] = [0, 1, 2, 3, 4, 3, 2, 1, 0, 15, 14, 13, 12, 13, 14, 15, 0];
        const T: [u8; 8] = [0, 1, 1, 2, 2, 3, 3, 4];
        if self.game.sprite(k).wall_collision() == 0 {
            let mut t = T[(self.game.get_u8(at::LINK_X_COORD) >> 5) as usize] as i8;
            if self.game.sprite(k).scratch_d() == 3 {
                t = -t;
            }
            let base = (self.game.sprite(k).scratch_d().wrapping_sub(2) * 8) as usize;
            let q = self.game.get_u8(at::BLIND_MAIDEN_STATE);
            let idx = (q >> 3 & 7) as usize + (q >> 2 & 1) as usize + base;
            self.game
                .set_sprite_head_direction(k, H[idx].wrapping_add_signed(t) & 15);
        }
        self.blind_animate_robes(k);
    }
    pub fn blind_animate_robes(&mut self, k: usize) {
        const G: [u8; 8] = [7, 8, 9, 8, 0, 1, 2, 1];
        let i = (self.game.sprite(k).subtype2() >> 3 & 3)
            + self
                .game
                .sprite(k)
                .scratch_d()
                .wrapping_sub(2)
                .wrapping_shl(2);
        self.game.set_sprite_graphics(k, G[i as usize]);
    }
    pub fn blind_spawn_laser(&mut self, k: usize) {
        const X: [i8; 16] = [-8, -8, -8, -4, 0, 4, 8, 8, 8, 8, 8, 4, 0, -4, -8, -8];
        const Y: [i8; 16] = [0, 0, 4, 8, 8, 8, 4, 0, 0, 0, -4, -8, -8, -8, -4, 0];
        if let Some(j) = self.runtime.spawn_dynamic(self.game, k, 0xce) {
            let sound = self.runtime.calculate_sfx_pan(self.game, k) | 0x26;
            self.game.set_u8(at::SOUND_EFFECT_2, sound);
            self.runtime.set_spawned_coordinates(self.game, j);
            self.game
                .set_sprite_x_low(j, self.game.sprite(j).x_low().wrapping_add(4));
            let i = self.game.sprite(k).head_direction() as usize;
            self.game.set_sprite_head_direction(j, i as u8);
            self.game.set_sprite_velocity_x(j, X[i] as u8);
            self.game.set_sprite_velocity_y(j, Y[i] as u8);
            self.game.set_sprite_scratch_a(j, 128);
            self.game.set_sprite_ignore_projectile(j, 128);
            self.game.set_sprite_flags2(j, 0x40);
            self.game.set_sprite_flags4(j, 0x14);
        }
    }

    pub fn sprite_cc_cd_common(&mut self, k: usize) {
        if self.game.get_u8(at::FRAME_COUNTER) & 3 == 0 {
            let m = if self.runtime.is_right_of_link(self.game, k).0 != 0 {
                -1i8
            } else {
                1
            };
            let v = self.game.sprite(k).velocity_x();
            let target = (m as i16 * 16) as i8 as u8;
            if v != target {
                self.game.set_sprite_velocity_x(k, v.wrapping_add_signed(m));
            }
        }
        if self.runtime.check_tile_collision(self.game, k) {
            self.game.set_sprite_state(k, 0);
        }
    }
    pub fn sprite_cd_spawn_garnish(&mut self, k: usize) {
        let s = self.game.sprite(k).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(k, s);
        if s & 7 != 0 {
            return;
        }
        self.runtime.sfx3_with_pan(self.game, k, 0x14);
        let j = self.runtime.garnish_alloc_overwrite_old(self.game);
        self.game.set_garnish_active_marker(0xc);
        self.game.set_garnish_kind(j, 0xc);
        self.game.set_garnish_source_sprite(j, k as u8);
        let x = self.sprite_x(k);
        let y = self.sprite_y(k).wrapping_add(16);
        self.game.set_garnish_x_low(j, x as u8);
        self.game.set_garnish_x_high(j, (x >> 8) as u8);
        self.game.set_garnish_y_low(j, y as u8);
        self.game.set_garnish_y_high(j, (y >> 8) as u8);
        self.game.set_garnish_countdown(j, 127);
    }
    pub fn sprite_trinexx_fire_add_fire_garnish(&mut self, k: usize) {
        let s = self.game.sprite(k).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(k, s);
        if s & 7 == 0 {
            self.runtime.sfx2_with_pan(self.game, k, 0x2a);
            self.garnish_flame_trail(k, false);
        }
    }
    pub fn garnish_flame_trail(&mut self, k: usize, low: bool) -> usize {
        let j = if low {
            self.runtime.garnish_alloc_overwrite_old_low(self.game)
        } else {
            self.runtime.garnish_alloc_overwrite_old(self.game)
        };
        self.game.set_garnish_active_marker(0x10);
        self.game.set_garnish_kind(j, 0x10);
        self.game.set_garnish_source_sprite(j, k as u8);
        let x = self.sprite_x(k);
        let y = self.sprite_y(k).wrapping_add(16);
        self.game.set_garnish_x_low(j, x as u8);
        self.game.set_garnish_x_high(j, (x >> 8) as u8);
        self.game.set_garnish_y_low(j, y as u8);
        self.game.set_garnish_y_high(j, (y >> 8) as u8);
        self.game.set_garnish_countdown(j, 127);
        j
    }
    pub fn sprite_ca_chain_chomp(&mut self, k: usize) {
        self.chain_chomp_draw(k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        self.runtime.check_damage_to_and_from_link(self.game, k);
        self.chain_chomp_handle_leash(k);
        if ((k as u8) ^ self.game.get_u8(at::FRAME_COUNTER)) & 3 == 0
            && (self.game.sprite(k).velocity_x() | self.game.sprite(k).velocity_y()) != 0
        {
            let a = self.runtime.convert_velocity_to_angle(
                self.game.sprite(k).velocity_x(),
                self.game.sprite(k).velocity_y(),
            ) & 15;
            self.game.set_sprite_scratch_d(k, a);
        }
        self.runtime.move_xyz(self.game, k);
        self.game
            .set_sprite_velocity_z(k, self.game.sprite(k).velocity_z().wrapping_sub(2));
        if (self.game.sprite(k).z() as i8) < 0 {
            self.game.set_sprite_z(k, 0);
            self.game.set_sprite_velocity_z(k, 0);
        }
        self.runtime.get_16bit_coords(self.game, k);
        let x = u16::from_le_bytes([
            self.game.sprite(k).scratch_a(),
            self.game.sprite(k).scratch_b(),
        ]);
        let y = u16::from_le_bytes([
            self.game.sprite(k).scratch_c(),
            self.game.sprite(k).scratch_g(),
        ]);
        let close = self
            .game
            .get_u16(at::CUR_SPRITE_X)
            .wrapping_sub(x)
            .wrapping_add(48)
            < 96
            && self
                .game
                .get_u16(at::CUR_SPRITE_Y)
                .wrapping_sub(y)
                .wrapping_add(48)
                < 96;
        self.game.set_sprite_animation_clock(k, u8::from(close));
        match self.game.sprite(k).ai_state() {
            0 => {
                if self.game.sprite(k).main_delay() == 0 {
                    const X: [i8; 16] = [
                        0, 8, 11, 14, 16, 14, 11, 8, 0, -8, -11, -14, -16, -14, -11, -8,
                    ];
                    const Y: [i8; 16] = [
                        -16, -14, -11, -8, 0, 8, 11, 14, 16, 14, 11, 8, 0, -9, -11, -14,
                    ];
                    let s = self.game.sprite(k).subtype2().wrapping_add(1);
                    self.game.set_sprite_subtype2(k, s);
                    if s == 4 {
                        let j = (self.runtime.random_number(self.game) & 15) as usize;
                        self.game.set_sprite_subtype2(k, 0);
                        self.game.set_sprite_ai_state(k, 2);
                        self.game
                            .set_sprite_velocity_x(k, X[j].wrapping_mul(4) as u8);
                        self.game
                            .set_sprite_velocity_y(k, Y[j].wrapping_mul(4) as u8);
                        let _ = self.runtime.random_number(self.game);
                        self.runtime.apply_speed_towards_link(self.game, k, 64);
                        self.runtime.sfx3_with_pan(self.game, k, 4);
                    } else {
                        let delay = (self.runtime.random_number(self.game) & 31) + 16;
                        let j = (self.runtime.random_number(self.game) & 15) as usize;
                        self.game.set_sprite_main_delay(k, delay);
                        self.game.set_sprite_velocity_x(k, X[j] as u8);
                        self.game.set_sprite_velocity_y(k, Y[j] as u8);
                        self.game.set_sprite_ai_state(k, 1);
                    }
                } else {
                    self.game.set_sprite_velocity_x(k, 0);
                    self.game.set_sprite_velocity_y(k, 0);
                }
            }
            1 => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_main_delay(k, 32);
                    self.game.set_sprite_ai_state(k, 0);
                }
                if self.game.sprite(k).main_delay() & 15 == 0 {
                    self.chain_chomp_move_chain(k);
                }
                if self.game.sprite(k).z() == 0 {
                    self.game.set_sprite_velocity_z(k, 16);
                }
                if !close {
                    let (xv, yv) = self
                        .runtime
                        .project_speed_towards_location(self.game, k, x, y, 16);
                    self.game.set_sprite_velocity_x(k, xv);
                    self.game.set_sprite_velocity_y(k, yv);
                    self.runtime.move_xy(self.game, k);
                    self.game.set_sprite_main_delay(k, 12);
                }
            }
            2 => {
                if !close {
                    self.game.set_sprite_velocity_x(
                        k,
                        (0u8).wrapping_sub(self.game.sprite(k).velocity_x()),
                    );
                    self.game.set_sprite_velocity_y(
                        k,
                        (0u8).wrapping_sub(self.game.sprite(k).velocity_y()),
                    );
                    self.runtime.move_xy(self.game, k);
                    self.game.set_sprite_velocity_x(k, 0);
                    self.game.set_sprite_velocity_y(k, 0);
                    self.game.set_sprite_ai_state(k, 3);
                    self.game.set_sprite_aux1_delay(k, 48);
                }
                self.chain_chomp_move_chain(k);
                self.chain_chomp_move_chain(k);
            }
            3 => {
                if self.game.sprite(k).aux1_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 0);
                    self.game.set_sprite_main_delay(k, 48);
                }
                self.chain_chomp_move_chain(k);
                self.chain_chomp_move_chain(k);
            }
            _ => {}
        }
    }

    fn chain_hist_x(&self, p: usize) -> u16 {
        self.game.get_u16(at::CHAINCHOMP_X_HIST + p * 2)
    }
    fn chain_hist_y(&self, p: usize) -> u16 {
        self.game.get_u16(at::CHAINCHOMP_Y_HIST + p * 2)
    }
    fn set_chain_hist_x(&mut self, p: usize, v: u16) {
        self.game.set_u16(at::CHAINCHOMP_X_HIST + p * 2, v)
    }
    fn set_chain_hist_y(&mut self, p: usize, v: u16) {
        self.game.set_u16(at::CHAINCHOMP_Y_HIST + p * 2, v)
    }
    pub fn chain_chomp_move_chain(&mut self, k: usize) {
        const M: [u8; 6] = [205, 154, 102, 51, 8, 0xbd];
        let x = u16::from_le_bytes([
            self.game.sprite(k).scratch_a(),
            self.game.sprite(k).scratch_b(),
        ]);
        let y = u16::from_le_bytes([
            self.game.sprite(k).scratch_c(),
            self.game.sprite(k).scratch_g(),
        ]);
        let mut p = k * 8;
        let dx = self.chain_hist_x(p).wrapping_sub(x);
        let dy = self.chain_hist_y(p).wrapping_sub(y);
        p += 1;
        for i in (0..6).rev() {
            let x3 = x.wrapping_add(chain_chomp_one_mult(dx, M[(p & 7) - 1]));
            let y3 = y.wrapping_add(chain_chomp_one_mult(dy, M[(p & 7) - 1]));
            let d = self.chain_hist_x(p).wrapping_sub(x3);
            if d != 0 {
                self.set_chain_hist_x(
                    p,
                    self.chain_hist_x(p)
                        .wrapping_add(if (d as i16) < 0 { 1 } else { u16::MAX }),
                );
            }
            let d = self.chain_hist_y(p).wrapping_sub(y3);
            if d != 0 {
                self.set_chain_hist_y(
                    p,
                    self.chain_hist_y(p)
                        .wrapping_add(if (d as i16) < 0 { 1 } else { u16::MAX }),
                );
            }
            let _ = i;
            p += 1;
        }
    }
    pub fn chain_chomp_handle_leash(&mut self, k: usize) {
        let mut p = k * 8;
        self.set_chain_hist_x(p, self.game.get_u16(at::CUR_SPRITE_X));
        self.set_chain_hist_y(p, self.game.get_u16(at::CUR_SPRITE_Y));
        for _ in 0..6 {
            let x = self.chain_hist_x(p).wrapping_sub(self.chain_hist_x(p + 1));
            if (x.wrapping_sub(8) as i16) >= 0 {
                self.set_chain_hist_x(p + 1, self.chain_hist_x(p).wrapping_sub(8));
            } else if (x.wrapping_add(8) as i16) < 0 {
                self.set_chain_hist_x(p + 1, self.chain_hist_x(p).wrapping_add(8));
            }
            let y = self.chain_hist_y(p).wrapping_sub(self.chain_hist_y(p + 1));
            if (y.wrapping_sub(8) as i16) >= 0 {
                self.set_chain_hist_y(p + 1, self.chain_hist_y(p).wrapping_sub(8));
            } else if (y.wrapping_add(8) as i16) < 0 {
                self.set_chain_hist_y(p + 1, self.chain_hist_y(p).wrapping_add(8));
            }
            p += 1;
        }
    }
    pub fn chain_chomp_draw(&mut self, k: usize) {
        const G: [u8; 16] = [0, 1, 2, 3, 3, 3, 2, 1, 0, 0, 0, 4, 4, 4, 0, 0];
        const F: [u8; 16] = [
            0x40, 0x40, 0x40, 0x40, 0, 0, 0, 0, 0, 0, 0, 0, 0x40, 0x40, 0x40, 0x40,
        ];
        let d = self.game.sprite(k).scratch_d() as usize;
        self.game.set_sprite_graphics(k, G[d]);
        self.game
            .set_sprite_cel_flags(k, self.game.sprite(k).cel_flags() & 0x3f | F[d]);
        self.runtime.draw_single_large(self.game, k);
        let first = crate::cel::current_index(self.game) + 1;
        let flags =
            (self.game.sprite(k).cel_flags() ^ self.game.sprite(k).object_priority()) & 0xf0 | 0x0d;
        let radius = u16::from((self.game.sprite(k).aux1_delay() & 1) + 4);
        for entry in 0..6usize {
            let history = k * 8 + entry;
            let x = self
                .chain_hist_x(history)
                .wrapping_add(radius)
                .wrapping_sub(self.game.get_u16(at::BACK_SCROLL_X));
            let y = self
                .chain_hist_y(history)
                .wrapping_add(radius)
                .wrapping_sub(self.game.get_u16(at::BACK_SCROLL_Y));
            crate::cel::set_helper0(self.game, first + entry, x, y, 0x8b, flags, 0);
        }
    }
    pub fn sprite_c9_tektite(&mut self, k: usize) {
        let j = self.game.sprite(k).animation_clock();
        if j != 0 {
            self.game.set_sprite_ignore_projectile(k, j);
            self.game.set_sprite_object_priority(k, 0x30);
        }
        match j {
            0 => self.sprite_tektite(k),
            1 => self.sprite_phantom_ganon(k),
            2 => self.sprite_ganon_trident(k),
            3 => self.sprite_spiral_fire_bat(k),
            4 => self.sprite_fire_bat_launched(k),
            5 => self.sprite_fire_bat_trailer(k),
            _ => {}
        }
    }
    pub fn tektite_draw(&mut self, k: usize) {
        const D: [DrawPiece; 6] = [
            (-8, 0, 0x00c8, 2),
            (8, 0, 0x40c8, 2),
            (-8, 0, 0x00ca, 2),
            (8, 0, 0x40ca, 2),
            (-8, 0, 0x00ea, 2),
            (8, 0, 0x40ea, 2),
        ];
        let i = self.game.sprite(k).graphics() as usize * 2;
        self.runtime.draw_multiple(self.game, k, &D[i..i + 2]);
        self.runtime.draw_shadow(self.game, k);
    }
    pub fn sprite_tektite(&mut self, k: usize) {
        if self.game.sprite(k).aux1_delay() != 0 {
            self.game.set_sprite_graphics(k, 0);
        }
        self.tektite_draw(k);
        if self.runtime.return_if_inactive(self.game, k)
            || self.runtime.return_if_recoiling(self.game, k)
        {
            return;
        }
        self.runtime.check_damage_to_and_from_link(self.game, k);
        self.runtime.move_xyz(self.game, k);
        let _ = self.runtime.bounce_from_tile_collision(self.game, k);
        self.game
            .set_sprite_velocity_z(k, self.game.sprite(k).velocity_z().wrapping_sub(1));
        if (self.game.sprite(k).z() as i8) < 0 {
            self.game.set_sprite_z(k, 0);
            self.game.set_sprite_velocity_z(k, 0);
        }
        match self.game.sprite(k).ai_state() {
            0 => {
                const DIR: [u8; 4] = [3, 2, 1, 0];
                const XV: [u8; 4] = [16, 240, 16, 240];
                const YV: [u8; 4] = [16, 16, 240, 240];
                let direction = self.runtime.direction_to_face_link(self.game, k);
                let (dx, dy) = self
                    .runtime
                    .direction_to_face_link_with_differences(self.game, k);
                if dx.wrapping_add(40) < 80
                    && dy.wrapping_add(40) < 80
                    && self.game.get_u8(at::PLAYER_CEL_Y_OFFSET) != 0x80
                    && self.game.sprite(k).z() | self.game.sprite(k).pause() == 0
                    && self.game.get_u8(at::LINK_IS_ON_LOWER_LEVEL) == self.game.sprite(k).floor()
                    && direction
                        != DIR[usize::from(self.game.get_u8(at::LINK_DIRECTION_FACING) >> 1)]
                {
                    let (x, y) = self.runtime.project_speed_towards_link(self.game, k, 32);
                    self.game.set_sprite_velocity_x(k, x.wrapping_neg());
                    self.game.set_sprite_velocity_y(k, y.wrapping_neg());
                    self.game.set_sprite_velocity_z(k, 16);
                    self.game.set_sprite_ai_state(k, 1);
                    return;
                }
                let delay = self.game.sprite(k).main_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(k, 1);
                    let hops = self.game.sprite(k).scratch_b().wrapping_add(1);
                    self.game.set_sprite_scratch_b(k, hops);
                    let j = if hops == 4 {
                        self.game.set_sprite_scratch_b(k, 0);
                        self.game.set_sprite_ai_state(k, 2);
                        let timer = (self.runtime.random_number(self.game) & 63) + 48;
                        self.game.set_sprite_main_delay(k, timer);
                        self.game.set_sprite_velocity_z(k, 12);
                        usize::from(self.runtime.is_below_link(self.game, k)) * 2
                            + usize::from(self.runtime.is_right_of_link(self.game, k).0)
                    } else {
                        let zv = (self.runtime.random_number(self.game) & 7) + 24;
                        self.game.set_sprite_velocity_z(k, zv);
                        usize::from(self.runtime.random_number(self.game) & 3)
                    };
                    self.game.set_sprite_velocity_x(k, XV[j]);
                    self.game.set_sprite_velocity_y(k, YV[j]);
                } else {
                    self.game.set_sprite_graphics(k, delay >> 4 & 1);
                }
            }
            1 => {
                if self.game.sprite(k).z() == 0 {
                    self.tektite_reset_state(k);
                } else {
                    self.game.set_sprite_graphics(k, 2);
                }
            }
            2 => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.tektite_reset_state(k);
                } else {
                    if self.game.sprite(k).z() == 0 {
                        self.game.set_sprite_velocity_z(k, 12);
                        self.game.set_sprite_z(k, 1);
                        self.game.set_sprite_aux1_delay(k, 8);
                    }
                    self.game.set_sprite_graphics(k, 2);
                }
            }
            _ => {}
        }
    }

    fn tektite_reset_state(&mut self, k: usize) {
        self.game.set_sprite_ai_state(k, 0);
        let delay = (self.runtime.random_number(self.game) & 63) + 72;
        self.game.set_sprite_main_delay(k, delay);
        self.game.set_sprite_velocity_x(k, 0);
        self.game.set_sprite_velocity_y(k, 0);
    }

    pub fn helmasaur_king_initialize(&mut self, k: usize) {
        self.game.set_boss_helmasaur_radius(0x30);
        self.game.set_boss_helmasaur_phase_low(0x80);
        self.game.set_boss_helmasaur_turn(0);
        self.game.set_boss_helmasaur_swing_state(0);
        self.game.set_boss_helmasaur_next_tail(0);
        self.game.set_boss_helmasaur_velocity_low(0);
        self.game.set_boss_helmasaur_velocity_high(0);
        self.helmasaur_king_reinitialize(k);
    }
    pub fn helmasaur_king_reinitialize(&mut self, k: usize) {
        const T: [u8; 32] = [
            0, 1, 2, 3, 4, 5, 6, 7, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 7, 6, 5, 4,
            3, 2, 1,
        ];
        let t = self.game.sprite(k).subtype2() as usize;
        for i in (0..4).rev() {
            self.game
                .set_boss_helmasaur_leg_frame(i, T[(t + i * 8) & 31]);
        }
    }
    pub fn helmasaur_king_handle_movement(&mut self, k: usize) {
        let mut n = 1
            + usize::from(self.game.get_u8(at::FRAME_COUNTER) & 3 == 0)
            + usize::from(self.game.sprite(k).scratch_c() >= 3);
        while n != 0 {
            let s = self.game.sprite(k).subtype2().wrapping_add(1);
            self.game.set_sprite_subtype2(k, s);
            if s & 15 == 0 {
                self.game.set_u8(at::SOUND_EFFECT_1, 0x21);
            }
            n -= 1;
        }
        self.runtime.move_xy(self.game, k);
    }
    pub fn helmasaur_king_attempt_damage(&mut self, k: usize) {
        if self.game.get_u8(at::FRAME_COUNTER) & 7 == 0
            && self
                .game
                .get_u16(at::LINK_X_COORD)
                .wrapping_sub(self.game.get_u16(at::CUR_SPRITE_X))
                .wrapping_add(36)
                < 72
            && self
                .game
                .get_u16(at::LINK_Y_COORD)
                .wrapping_sub(self.game.get_u16(at::CUR_SPRITE_Y))
                .wrapping_add(40)
                < 64
        {
            self.runtime
                .attempt_damage_to_link_plus_recoil(self.game, k);
        }
    }

    pub fn helmasaur_king_maybe_fireball(&mut self, k: usize) -> bool {
        let s = self.game.sprite(k).subtype().wrapping_add(1);
        self.game.set_sprite_subtype(k, s);
        if s != 4 {
            return false;
        }
        self.game.set_sprite_subtype(k, 0);
        if self.runtime.random_number(self.game) & 1 != 0 {
            self.game.set_sprite_aux2_delay(k, 127);
            self.runtime.sfx3_with_pan(self.game, k, 0x2a);
        } else {
            self.game.set_sprite_aux1_delay(k, 160);
        }
        true
    }
    pub fn helmasaur_king_chip_away_at_mask(&mut self, k: usize) {
        self.game.set_u8(
            at::TMP_COUNTER,
            self.game.sprite(k).scratch_c().wrapping_add(7),
        );
        self.helmasaur_king_spawn_mask_debris(k);
        self.runtime.sfx2_with_pan(self.game, k, 0x1f);
    }
    pub fn helmasaur_king_explode_mask(&mut self, k: usize) {
        for j in 1..16 {
            self.game.set_sprite_state(j, 0);
        }
        self.game.set_u8(at::TMP_COUNTER, 7);
        loop {
            self.helmasaur_king_spawn_mask_debris(k);
            let t = self.game.get_u8(at::TMP_COUNTER).wrapping_sub(1);
            self.game.set_u8(at::TMP_COUNTER, t);
            if (t as i8) < 0 {
                break;
            }
        }
        self.runtime.sfx2_with_pan(self.game, k, 0x1f);
    }
    pub fn helmasaur_king_spit_fireball(&mut self, k: usize) {
        if let Some(j) = self.runtime.spawn_dynamic(self.game, k, 0x70) {
            self.runtime.set_spawned_coordinates(self.game, j);
            self.set_sprite_y(j, self.sprite_y(j).wrapping_add(28));
            self.game.set_sprite_main_delay(j, 32);
            self.game.set_sprite_ignore_projectile(j, 32);
        }
    }

    pub fn helmasaur_king_spawn_mask_debris(&mut self, k: usize) {
        const X: [i8; 10] = [-16, 0, 16, -16, 0, 16, -8, 8, -16, 16];
        const Y: [i8; 10] = [24, 27, 24, 24, 27, 24, 27, 27, 24, 24];
        const Z: [i8; 10] = [29, 32, 29, 13, 16, 13, 0, 0, 13, 13];
        const XV: [i8; 10] = [-16, -4, 14, -12, 4, 18, -2, 2, -12, 18];
        const YV: [i8; 10] = [-8, -4, -6, 4, 2, 7, 6, 8, 4, 7];
        const ZV: [i8; 10] = [32, 40, 36, 37, 39, 34, 30, 33, 37, 34];
        const F: [u8; 10] = [0, 0, 0x40, 0, 0, 0x40, 0, 0x40, 0, 0x40];
        const G: [u8; 10] = [0, 1, 0, 2, 3, 2, 4, 4, 5, 5];
        if let Some(j) = self.runtime.spawn_dynamic(self.game, k, 0x92) {
            self.runtime.set_spawned_coordinates(self.game, j);
            let i = self.game.get_u8(at::TMP_COUNTER) as usize;
            self.set_sprite_x(j, self.sprite_x(j).wrapping_add_signed(X[i] as i16));
            self.set_sprite_y(j, self.sprite_y(j).wrapping_add_signed(Y[i] as i16));
            self.game.set_sprite_z(j, Z[i] as u8);
            self.game.set_sprite_velocity_x(j, XV[i] as u8);
            self.game.set_sprite_velocity_y(j, YV[i] as u8);
            self.game.set_sprite_velocity_z(j, ZV[i] as u8);
            self.game.set_sprite_cel_flags(j, F[i] | 13);
            self.game.set_sprite_graphics(j, G[i]);
            self.game.set_sprite_scratch_c(j, 128);
            self.game.set_sprite_flags2(j, 0);
            self.game.set_sprite_aux1_delay(j, 12);
            self.game.set_sprite_ignore_projectile(j, 12);
            self.game.set_sprite_subtype(j, i as u8);
        }
    }

    pub fn sprite_initialized_segmented(&mut self, k: usize) {
        for i in 0..128 {
            self.game
                .set_u8(at::CHAINCHOMP_X_HIST + i, self.game.sprite(k).x_low());
            self.game.set_u8(
                at::CHAINCHOMP_X_HIST + 128 + i,
                self.game.sprite(k).x_high(),
            );
            self.game
                .set_u8(at::CHAINCHOMP_Y_HIST + i, self.game.sprite(k).y_low());
            self.game.set_u8(
                at::CHAINCHOMP_Y_HIST + 128 + i,
                self.game.sprite(k).y_high(),
            );
        }
    }
    pub fn giant_moldorm_incremental_segment_explosion(&mut self, k: usize) {
        let d = self.game.sprite(k).aux4_delay();
        if self.game.sprite(k).state() == 9
            && d != 0
            && d < 80
            && d & 15 | self.game.get_u8(at::SUBMODULE_INDEX) | self.game.get_u8(at::FLAG_UNK1) == 0
        {
            self.game
                .set_sprite_scratch_b(k, self.game.sprite(k).scratch_b().wrapping_add(1));
            self.sprite_make_boss_explosion(k);
        }
    }
    pub fn sprite_draw_moldorm_head(&mut self, k: usize) {
        const D: [DrawPiece; 16] = [
            (-8, -8, 0x0080, 2),
            (8, -8, 0x0082, 2),
            (-8, 8, 0x00a0, 2),
            (8, 8, 0x00a2, 2),
            (-8, -8, 0x4082, 2),
            (8, -8, 0x4080, 2),
            (-8, 8, 0x40a2, 2),
            (8, 8, 0x40a0, 2),
            (-6, -6, 0x0080, 2),
            (6, -6, 0x0082, 2),
            (-6, 6, 0x00a0, 2),
            (6, 6, 0x00a2, 2),
            (-6, -6, 0x4082, 2),
            (6, -6, 0x4080, 2),
            (-6, 6, 0x40a2, 2),
            (6, 6, 0x40a0, 2),
        ];
        let t = ((self.game.sprite(k).subtype2() >> 1 & 1) + (self.game.sprite(k).aux1_delay() & 2))
            as usize
            * 4;
        self.runtime.draw_multiple(self.game, k, &D[t..t + 4]);
    }

    pub fn trinexx_components_initialize(&mut self, k: usize) {
        match self.game.sprite(k).kind() {
            0xcb => {
                self.game
                    .set_sprite_x_low(k, self.game.sprite(k).x_low().wrapping_add(8));
                self.game
                    .set_sprite_y_low(k, self.game.sprite(k).y_low().wrapping_add(16));
                self.trinexx_cache_position(k);
                for i in [2usize, 3, 5, 7] {
                    self.game.set_boss_trinexx_control(i, 0);
                }
                self.game.set_boss_trinexx_ready(0);
                self.game.set_boss_trinexx_startup_delay(255);
                self.trinexx_restore_xy(k);
            }
            0xcc | 0xcd => {
                if self.game.sprite(k).kind() == 0xcc {
                    self.game.set_sprite_graphics(k, 3);
                    self.game.set_sprite_main_delay(k, 128);
                } else {
                    self.game.set_sprite_main_delay(k, 255);
                }
                for j in (0..=0x1a).rev() {
                    self.game.set_u8(at::ALT_SPRITE_TYPE + j, 0x40);
                    self.game.set_u8(at::ALT_SPRITE_X_HI + j, 0);
                    self.game.set_u8(at::ALT_SPRITE_Y_HI + j, 0);
                }
                self.game.set_sprite_subtype2(k, 1);
                self.trinexx_cache_position(k);
            }
            _ => {}
        }
    }
    pub fn trinexx_restore_xy(&mut self, k: usize) {
        self.game
            .set_sprite_x_low(k, self.game.sprite(k).scratch_a());
        let y = u16::from_le_bytes([
            self.game.sprite(k).scratch_c(),
            self.game.sprite(k).scratch_g(),
        ])
        .wrapping_add(12);
        self.set_sprite_y(k, y);
    }
    pub fn trinexx_cache_position(&mut self, k: usize) {
        self.game
            .set_sprite_scratch_a(k, self.game.sprite(k).x_low());
        self.game
            .set_sprite_scratch_b(k, self.game.sprite(k).x_high());
        self.game
            .set_sprite_scratch_c(k, self.game.sprite(k).y_low());
        self.game
            .set_sprite_scratch_g(k, self.game.sprite(k).y_high());
    }

    pub fn vitreous_animate(&mut self, k: usize, a: u8) {
        if (0x40..=0x42).contains(&a) {
            self.sprite_spawn_lightning(k);
        }
        self.game.set_sprite_graphics(k, 0);
        let (side, delta) = self.runtime.is_right_of_link(self.game, k);
        if (delta as u8).wrapping_add(16) >= 32 {
            self.game.set_sprite_graphics(k, [2, 1][side as usize]);
        }
    }
    pub fn vitreous_set_minions_forth(&mut self, k: usize) {
        const W: [u8; 16] = [5, 6, 7, 8, 9, 10, 11, 12, 13, 5, 6, 7, 8, 9, 10, 11];
        let s = self.game.sprite(k).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(k, s);
        if s & 63 == 0 {
            let j = W[(self.runtime.random_number(self.game) & 15) as usize] as usize;
            if self.game.sprite(j).ai_state() == 0 {
                self.game.set_sprite_ai_state(j, 1);
                self.game.set_u8(at::SOUND_EFFECT_1, 0x15);
            } else {
                self.game.set_sprite_subtype2(k, s.wrapping_sub(1));
            }
        }
    }
    pub fn sprite_spawn_lightning(&mut self, k: usize) {
        const X: [i8; 8] = [-8, 8, 8, -8, 8, -8, -8, 8];
        if let Some(j) = self.runtime.spawn_dynamic(self.game, k, 0xbf) {
            self.game.set_u8(at::SOUND_EFFECT_2, 0x26);
            self.runtime.set_spawned_coordinates(self.game, j);
            let i = (self.runtime.random_number(self.game) & 7) as usize;
            self.game.set_sprite_scratch_a(j, i as u8);
            let old = self.sprite_x(j);
            let x = old.wrapping_add_signed(X[i] as i16);
            self.set_sprite_x(j, x);
            let carry = u8::from(u32::from(old) + u32::from(X[i] as u16) > 0xffff);
            self.game.set_sprite_y_low(
                j,
                self.game
                    .sprite(j)
                    .y_low()
                    .wrapping_add(12)
                    .wrapping_add(carry),
            );
            self.game.set_sprite_main_delay(j, 2);
            self.game.set_u8(at::INTRO_TIMES_PAL_FLASH, 32);
        }
    }
    pub fn toppo_flustered(&mut self, k: usize) {
        self.game.set_sprite_flags2(k, 130);
        self.game.set_sprite_ignore_projectile(k, 130);
        self.game.set_sprite_flags3(k, 73);
        let s = self.game.sprite(k).subtype();
        if s == 0 {
            if self.runtime.check_damage_to_link(self.game, k) {
                self.game.set_u16(at::DIALOGUE_MESSAGE_INDEX, 0x174);
                self.runtime.show_message_minimal(self.game);
                self.game.set_sprite_subtype(k, 1);
            }
        } else if s < 16 {
            self.game.set_sprite_subtype(k, s + 1);
        } else if s == 16 {
            self.game.set_sprite_flags5(k, 0);
            self.game.set_sprite_state(k, 6);
            self.game.set_sprite_main_delay(k, 15);
            self.game
                .set_sprite_flags2(k, self.game.sprite(k).flags2().wrapping_add(4));
            self.runtime.sfx2_with_pan(self.game, k, 0x15);
            if let Some(j) = self.runtime.spawn_dynamic(self.game, k, 0x4d) {
                self.runtime.set_spawned_coordinates(self.game, j);
                self.runtime.force_prize_drop(self.game, j, 6, 6);
            }
            self.game.set_sprite_subtype(k, 17);
        }
        let a = self.game.sprite(k).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(k, a);
        self.game.set_sprite_graphics(k, ((a & 4) >> 2) + 3);
    }
    pub fn old_mountain_man_draw(&mut self, k: usize) {
        const D0: [DrawPiece; 2] = [(0, 0, 0x00ac, 2), (0, 8, 0x00ae, 2)];
        const D1: [DrawPiece; 16] = [
            (0, 0, 0x0120, 2),
            (0, 8, 0x0122, 2),
            (0, 1, 0x0120, 2),
            (0, 9, 0x4122, 2),
            (0, 0, 0x0120, 2),
            (0, 8, 0x0122, 2),
            (0, 1, 0x0120, 2),
            (0, 9, 0x4122, 2),
            (-2, 0, 0x0120, 2),
            (0, 8, 0x0122, 2),
            (-2, 1, 0x0120, 2),
            (0, 9, 0x0122, 2),
            (2, 0, 0x4120, 2),
            (0, 8, 0x4122, 2),
            (2, 1, 0x4120, 2),
            (0, 9, 0x4122, 2),
        ];
        const TRANSFER: [u8; 16] = [
            0x20, 0xc0, 0x20, 0xc0, 0, 0xa0, 0, 0xa0, 0x40, 0x80, 0x40, 0x60, 0x40, 0x80, 0x40,
            0x60,
        ];
        if self.game.sprite(k).subtype2() != 2 {
            let j =
                (self.game.sprite(k).scratch_d() * 4 + self.game.sprite(k).graphics() * 2) as usize;
            self.game.set_u8(at::TRANSFER_VAR6, TRANSFER[j]);
            self.game.set_u8(at::TRANSFER_VAR7, TRANSFER[j + 1]);
            self.runtime
                .draw_multiple_player_deferred(self.game, k, &D1[j..j + 2]);
        } else {
            self.runtime
                .draw_multiple_player_deferred(self.game, k, &D0);
        }
    }

    pub fn helmasaur_fireball_tri_split(&mut self, k: usize) {
        const X: [i8; 3] = [0, 28, -28];
        const Y: [i8; 3] = [-32, 24, 24];
        const D: [u8; 6] = [32, 80, 128, 32, 80, 128];
        self.runtime.sfx3_with_pan(self.game, k, 0x36);
        self.game.set_sprite_state(k, 0);
        let r = self.runtime.random_number(self.game);
        self.game.set_u8(at::CHARACTER_TEMP, r);
        for i in (0..3).rev() {
            if let Some(j) = self.runtime.spawn_dynamic(self.game, k, 0x70) {
                self.runtime.set_spawned_coordinates(self.game, j);
                self.game.set_sprite_velocity_x(j, X[i] as u8);
                self.game.set_sprite_velocity_y(j, Y[i] as u8);
                self.game.set_sprite_ai_state(j, 3);
                self.game.set_sprite_ignore_projectile(j, 3);
                self.game
                    .set_sprite_main_delay(j, D[((r & 3) as usize) + i]);
                self.game.set_sprite_head_direction(j, 0);
                self.game.set_sprite_graphics(j, 1);
            }
        }
        self.game.set_u8(at::TMP_COUNTER, 255);
    }
    pub fn helmasaur_fireball_quad_split(&mut self, k: usize) {
        const X: [i8; 4] = [32, 32, -32, -32];
        const Y: [i8; 4] = [-32, 32, -32, 32];
        self.runtime.sfx3_with_pan(self.game, k, 0x36);
        self.game.set_sprite_state(k, 0);
        for i in (0..4).rev() {
            if let Some(j) = self.runtime.spawn_dynamic(self.game, k, 0x70) {
                self.runtime.set_spawned_coordinates(self.game, j);
                self.game.set_sprite_velocity_x(j, X[i] as u8);
                self.game.set_sprite_velocity_y(j, Y[i] as u8);
                self.game.set_sprite_ai_state(j, 4);
                self.game.set_sprite_ignore_projectile(j, 4);
            }
        }
        self.game.set_u8(at::TMP_COUNTER, 255);
    }
    pub fn thief_scan_for_booty(&mut self, k: usize) -> Option<usize> {
        for j in (0..16).rev() {
            let t = self.game.sprite(j).kind();
            if self.game.sprite(j).state() != 0 && (t == 0xdc || t == 0xe1 || t == 0xd9) {
                self.thief_target_booty(k, j);
                return Some(j);
            }
        }
        self.game.set_sprite_ai_state(k, 0);
        self.game.set_sprite_main_delay(k, 64);
        None
    }
    pub fn thief_target_booty(&mut self, k: usize, target: usize) {
        if ((k as u8) ^ self.game.get_u8(at::FRAME_COUNTER)) & 3 == 0 {
            let (x, y) = self.runtime.project_speed_towards_location(
                self.game,
                k,
                self.sprite_x(target),
                self.sprite_y(target),
                19,
            );
            self.game.set_sprite_velocity_x(k, x);
            self.game.set_sprite_velocity_y(k, y);
        }
        for j in (0..16).rev() {
            let t = self.game.sprite(j).kind();
            if (((j as u8) ^ self.game.get_u8(at::FRAME_COUNTER)) & 3
                | self.game.sprite(j).aux4_delay())
                == 0
                && self.game.sprite(j).state() != 0
                && (t == 0xdc || t == 0xe1 || t == 0xd9)
            {
                self.thief_grab_booty(k, j);
            }
        }
    }
    pub fn thief_grab_booty(&mut self, k: usize, j: usize) {
        if self
            .sprite_x(j)
            .wrapping_sub(self.game.get_u16(at::CUR_SPRITE_X))
            .wrapping_add(8)
            < 16
            && self
                .sprite_y(j)
                .wrapping_sub(self.game.get_u16(at::CUR_SPRITE_Y))
                .wrapping_add(12)
                < 24
        {
            self.game.set_sprite_state(j, 0);
            const S: [u8; 15] = [
                0xb, 0xa, 0xa, 0xa, 0xb, 0xb, 0xb, 0xb, 0xb, 0xb, 0xb, 0xb, 0x2f, 0x2f, 0xb,
            ];
            let t = self.game.sprite(j).kind().wrapping_sub(0xd8) as usize;
            self.runtime.sfx3_with_pan(self.game, t, S[t]);
            self.game.set_sprite_main_delay(k, 14);
        }
    }
    pub fn thief_check_collision_with_link(&mut self, k: usize) {
        if self.runtime.check_damage_to_link_same_layer(self.game, k) {
            let (x, y) = self.runtime.project_speed_towards_link(self.game, k, 32);
            self.game.set_u8(at::LINK_ACTUAL_VEL_Y, y);
            self.game.set_sprite_recoil_y(k, y ^ 255);
            self.game.set_u8(at::LINK_ACTUAL_VEL_X, x);
            self.game.set_sprite_recoil_x(k, x ^ 255);
            self.game.set_u8(at::LINK_INCAPACITATED_TIMER, 4);
            self.game.set_sprite_scratch_f(k, 12);
            self.runtime.sfx2_with_pan(self.game, k, 0xb);
        }
    }
    pub fn thief_spill_items(&mut self, k: usize) {
        const TY: [u8; 4] = [0xd9, 0xe1, 0xdc, 0xd9];
        const X: [i8; 6] = [0, 24, 24, 0, -24, -24];
        const Y: [i8; 6] = [-32, -16, 16, 32, 16, -16];
        self.game.set_u8(at::TMP_COUNTER, 5);
        loop {
            let kind = self.runtime.random_number(self.game) & 3;
            self.game.set_u8(at::CHARACTER_TEMP, kind);
            let available = match kind {
                1 => self.game.amount(Amount::Arrows),
                2 => self.game.amount(Amount::Bombs),
                _ => self.game.amount(Amount::Money),
            };
            if available == 0 {
                return;
            }
            let Some(j) = self
                .runtime
                .spawn_dynamic_ex(self.game, k, TY[kind as usize], 7)
            else {
                return;
            };
            match kind {
                1 => self.game.add_amount(Amount::Arrows, -1),
                2 => self.game.add_amount(Amount::Bombs, -1),
                _ => self.game.add_amount(Amount::Money, -1),
            }
            self.set_sprite_x(j, self.game.get_u16(at::LINK_X_COORD));
            self.set_sprite_y(j, self.game.get_u16(at::LINK_Y_COORD));
            let i = self.game.get_u8(at::TMP_COUNTER) as usize;
            self.game.set_sprite_velocity_z(j, 24);
            self.game.set_sprite_velocity_x(j, X[i] as u8);
            self.game.set_sprite_velocity_y(j, Y[i] as u8);
            self.game.set_sprite_aux4_delay(j, 32);
            self.game.set_sprite_head_direction(j, 1);
            self.game.set_sprite_stunned(j, 255);
            let t = (i as u8).wrapping_sub(1);
            self.game.set_u8(at::TMP_COUNTER, t);
            if (t as i8) < 0 {
                break;
            }
        }
    }

    pub fn sprite_draw_antfairy(&mut self, k: usize) {
        const D: [DrawPiece; 30] = [
            (4, 2, 0x02e1, 0),
            (4, -3, 0x02e3, 0),
            (-1, 2, 0x02e3, 0),
            (9, 2, 0x02e3, 0),
            (4, 7, 0x02e3, 0),
            (4, 2, 0x02e1, 0),
            (3, -3, 0x02e3, 0),
            (9, 1, 0x02e3, 0),
            (-1, 3, 0x02e3, 0),
            (5, 7, 0x02e3, 0),
            (4, 2, 0x02e1, 0),
            (1, -3, 0x02e3, 0),
            (9, -1, 0x02e3, 0),
            (-1, 5, 0x02e3, 0),
            (7, 7, 0x02e3, 0),
            (4, 2, 0x02e1, 0),
            (0, -2, 0x02e3, 0),
            (8, -2, 0x02e3, 0),
            (0, 6, 0x02e3, 0),
            (8, 6, 0x02e3, 0),
            (4, 2, 0x02e1, 0),
            (7, -3, 0x02e3, 0),
            (-1, -1, 0x02e3, 0),
            (9, 5, 0x02e3, 0),
            (1, 7, 0x02e3, 0),
            (4, 2, 0x02e1, 0),
            (5, -3, 0x02e3, 0),
            (-1, 1, 0x02e3, 0),
            (9, 3, 0x02e3, 0),
            (3, 7, 0x02e3, 0),
        ];
        let s = self.game.sprite(k).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(k, s);
        if s & 1 | self.game.get_u8(at::SUBMODULE_INDEX) | self.game.get_u8(at::FLAG_UNK1) == 0 {
            let g = self.game.sprite(k).graphics().wrapping_add(1);
            self.game.set_sprite_graphics(k, if g == 6 { 0 } else { g });
        }
        let i = self.game.sprite(k).graphics() as usize * 5;
        self.runtime.draw_multiple(self.game, k, &D[i..i + 5]);
    }

    pub fn sprite_mad_batter_bolt(&mut self, k: usize) {
        const X: [i8; 8] = [0, 4, 8, 12, 12, 4, 8, 0];
        const Y: [i8; 8] = [0, 4, 8, 12, 12, 4, 8, 0];
        if self.game.sprite(k).subtype2() & 16 != 0 {
            self.runtime.cel_allocate_region_b(self.game, 4);
        }
        self.runtime.draw_single_small(self.game, k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        if self.game.sprite(k).ai_state() == 0 {
            self.runtime.move_xy(self.game, k);
            if self.game.sprite(k).main_delay() == 0 {
                self.game.set_sprite_ai_state(k, 1);
            }
        } else {
            let a = self.game.sprite(k).ai_state().wrapping_add(1);
            self.game.set_sprite_ai_state(k, a);
            if a == 0 {
                self.game.set_sprite_state(k, 0);
            }
            let s = self.game.sprite(k).subtype2().wrapping_add(1);
            self.game.set_sprite_subtype2(k, s);
            if s & 7 == 0 {
                self.game.set_u8(at::SOUND_EFFECT_2, 48);
            }
            self.set_sprite_x(
                k,
                self.game
                    .get_u16(at::LINK_X_COORD)
                    .wrapping_add_signed(X[(s >> 2 & 7) as usize] as i16),
            );
            self.set_sprite_y(
                k,
                self.game
                    .get_u16(at::LINK_Y_COORD)
                    .wrapping_add_signed(Y[(s >> 4 & 7) as usize] as i16),
            );
        }
    }

    pub fn sprite_draw_king_helmasaur_body(&mut self, k: usize, _info: &PrepCelCoordsRet) {
        const D: [DrawPiece; 19] = [
            (-24, -32, 0x0b80, 2),
            (-8, -32, 0x0b82, 2),
            (8, -32, 0x4b82, 2),
            (24, -32, 0x4b80, 2),
            (-24, -16, 0x0b84, 2),
            (-8, -16, 0x0b86, 2),
            (8, -16, 0x4b86, 2),
            (24, -16, 0x4b84, 2),
            (-24, 0, 0x0b88, 2),
            (-8, 0, 0x0b8a, 2),
            (8, 0, 0x4b8a, 2),
            (24, 0, 0x4b88, 2),
            (-24, 16, 0x0b8c, 2),
            (-8, 16, 0x0b8e, 2),
            (8, 16, 0x4b8e, 2),
            (24, 16, 0x4b8c, 2),
            (-8, 32, 0x0ba0, 2),
            (8, 32, 0x4ba0, 2),
            (0, -40, 0x0bac, 2),
        ];
        self.runtime.draw_multiple(self.game, k, &D);
    }
    pub fn sprite_draw_king_helmasaur_mouth(&mut self, k: usize, info: &PrepCelCoordsRet) {
        const Y: [u8; 32] = [
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 9,
            8, 7, 6, 5, 4, 3, 2, 1,
        ];
        let d = self.game.sprite(k).aux2_delay();
        if d == 0 {
            return;
        }
        self.runtime.cel_allocate_region_b(self.game, 4);
        crate::cel::set_plain(
            self.game,
            crate::cel::current_index(self.game),
            info.x as u8,
            (info.y as u8)
                .wrapping_add(Y[(d >> 2) as usize])
                .wrapping_add(0x13),
            0xaa,
            info.flags ^ 0xb,
            2,
        );
    }

    pub fn sprite_spawn_bomb(&mut self, k: usize) -> Option<usize> {
        let j = self.runtime.spawn_dynamic(self.game, k, 0x4a)?;
        self.runtime.set_spawned_coordinates(self.game, j);
        self.runtime.transmute_to_bomb(self.game, j);
        self.game.set_sprite_aux1_delay(j, 80);
        self.game.set_sprite_velocity_x(j, 24);
        self.game.set_sprite_velocity_z(j, 48);
        Some(j)
    }
    pub fn catfish_regurgitate_medallion(&mut self, k: usize) {
        if let Some(j) = self.runtime.spawn_dynamic(self.game, k, 0xc0) {
            self.runtime.set_spawned_coordinates(self.game, j);
            self.game.set_sprite_velocity_x(j, 24);
            self.game.set_sprite_velocity_z(j, 48);
            self.game.set_sprite_scratch_a(j, 17);
            self.runtime.sfx2_with_pan(self.game, j, 0x20);
            self.game.set_sprite_flags2(j, 0x83);
            self.game.set_sprite_flags3(j, 0x58);
            self.game.set_sprite_cel_flags(j, 8);
            self.runtime.decode_animated_sprite_tile(self.game, 0x1c);
        }
    }
    pub fn sprite_zora_regurgitate_flippers(&mut self, k: usize) {
        if let Some(j) = self.runtime.spawn_dynamic(self.game, k, 0xc0) {
            self.runtime.set_spawned_coordinates(self.game, j);
            self.game.set_sprite_velocity_z(j, 32);
            self.game.set_sprite_velocity_y(j, 16);
            self.game.set_sprite_scratch_a(j, 30);
            self.runtime.sfx2_with_pan(self.game, j, 0x20);
            self.game.set_sprite_flags2(j, 0x83);
            self.game.set_sprite_flags3(j, 0x54);
            self.game.set_sprite_cel_flags(j, 4);
            self.game.set_sprite_aux3_delay(j, 0x30);
            self.runtime.decode_animated_sprite_tile(self.game, 0x11);
        }
    }
    pub fn catfish_spawn_plop(&mut self, k: usize) {
        if let Some(j) = self.runtime.spawn_dynamic(self.game, k, 0xec) {
            self.runtime.set_spawned_coordinates(self.game, j);
            self.game.set_sprite_state(j, 3);
            self.game.set_sprite_main_delay(j, 15);
            self.game.set_sprite_ai_state(j, 0);
            self.game.set_sprite_flags2(j, 3);
            self.runtime.sfx2_with_pan(self.game, k, 0x28);
        }
    }
    pub fn sprite_spawn_water_splash(&mut self, k: usize) -> Option<usize> {
        let j = self.runtime.spawn_dynamic(self.game, k, 0xc0)?;
        self.runtime.set_spawned_coordinates(self.game, j);
        self.game.set_sprite_scratch_a(j, 0x80);
        self.game.set_sprite_flags2(j, 2);
        self.game.set_sprite_ignore_projectile(j, 2);
        self.game.set_sprite_cel_flags(j, 4);
        self.game.set_sprite_main_delay(j, 31);
        Some(j)
    }
    pub fn sprite_catfish_splash_of_water(&mut self, k: usize) {
        const D: [DrawPiece; 8] = [
            (-8, -4, 0x0080, 0),
            (18, -7, 0x0080, 0),
            (-5, -2, 0x00bf, 0),
            (15, -4, 0x40af, 0),
            (0, -4, 0x00e7, 2),
            (0, -4, 0x00e7, 2),
            (0, -4, 0x00c0, 2),
            (0, -4, 0x00c0, 2),
        ];
        let d = self.game.sprite(k).main_delay();
        if d == 0 {
            self.game.set_sprite_state(k, 0);
        }
        let i = (d >> 3) as usize * 2;
        self.runtime.draw_multiple(self.game, k, &D[i..i + 2]);
    }

    pub fn sprite_c8_big_fairy(&mut self, k: usize) {
        if self.game.sprite(k).head_direction() != 0 {
            self.sprite_fairy_cloud(k);
        } else {
            self.sprite_big_fairy(k);
        }
    }
    pub fn big_faerie_draw(&mut self, k: usize) {
        const D: [DrawPiece; 16] = [
            (-4, -8, 0x008e, 2),
            (4, -8, 0x408e, 2),
            (-4, 8, 0x00ae, 2),
            (4, 8, 0x40ae, 2),
            (-4, -8, 0x008c, 2),
            (4, -8, 0x408c, 2),
            (-4, 8, 0x00ac, 2),
            (4, 8, 0x40ac, 2),
            (-4, -8, 0x008a, 2),
            (4, -8, 0x408a, 2),
            (-4, 8, 0x00aa, 2),
            (4, 8, 0x40aa, 2),
            (-4, -8, 0x008c, 2),
            (4, -8, 0x408c, 2),
            (-4, 8, 0x00ac, 2),
            (4, 8, 0x40ac, 2),
        ];
        let i = self.game.sprite(k).graphics() as usize * 4;
        self.runtime.draw_multiple(self.game, k, &D[i..i + 4]);
        self.runtime.draw_shadow(self.game, k);
    }
    pub fn faerie_cloud_draw(&mut self, k: usize) {
        const XY: [i8; 8] = [-12, -6, 0, 6, 12, 18, 0, 6];
        let a = self.game.sprite(k).scratch_a();
        if (a as i8) >= 0 && a & self.game.sprite(k).subtype2() == 0 {
            let x = XY[(self.runtime.random_number(self.game) & 7) as usize];
            let y = XY[(self.runtime.random_number(self.game) & 7) as usize];
            self.runtime.garnish_spawn_sparkle(self.game, k, x, y);
        }
    }
    pub fn sprite_fairy_cloud(&mut self, k: usize) {
        self.runtime.prep_cel(self.game, k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        self.game
            .set_sprite_subtype2(k, self.game.sprite(k).subtype2().wrapping_add(1));
        self.faerie_cloud_draw(k);
        if self.game.sprite(k).subtype2() & 31 == 0 {
            self.runtime.sfx2_with_pan(self.game, k, 0x31);
        }
        match self.game.sprite(k).ai_state() {
            0 => {
                self.game.set_sprite_scratch_a(k, 0);
                self.runtime.apply_speed_towards_link(self.game, k, 8);
                self.runtime.move_xy(self.game, k);
                self.runtime.get_16bit_coords(self.game, k);
                if self
                    .game
                    .get_u16(at::LINK_X_COORD)
                    .wrapping_sub(self.game.get_u16(at::CUR_SPRITE_X))
                    .wrapping_add(3)
                    < 6
                    && self
                        .game
                        .get_u16(at::LINK_Y_COORD)
                        .wrapping_sub(self.game.get_u16(at::CUR_SPRITE_Y))
                        .wrapping_add(11)
                        < 6
                {
                    self.game.add_amount(Amount::HealthRefill, 0xa0);
                    self.game.set_sprite_ai_state(k, 1);
                }
            }
            1 => {
                if self.game.amount(Amount::Health) == self.game.amount(Amount::MaxHealth) {
                    self.game.set_sprite_ai_state(k, 2);
                    self.game.set_sprite_aux2_delay(0, 112);
                }
            }
            2 => {
                let a = self.game.sprite(k).scratch_a();
                if self.game.sprite(k).subtype2() & 15 == 0 && (a as i8) >= 0 {
                    let a = a.wrapping_mul(2).wrapping_add(1);
                    self.game.set_sprite_scratch_a(k, a);
                    if a >= 0x80 {
                        self.game.set_sprite_scratch_a(k, 255);
                        self.game.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, 0);
                        self.game.set_sprite_state(k, 0);
                    }
                }
            }
            _ => {}
        }
    }
    pub fn sprite_big_fairy(&mut self, k: usize) {
        let mut i = self.game.sprite(k).aux2_delay();
        if i != 0 && i < 0x40 {
            i -= 1;
            if i == 0 {
                self.game.set_sprite_state(k, 0);
            }
            if i & 1 != 0 {
                return;
            }
        }
        self.big_faerie_draw(k);
        let g = self.game.sprite(k).scratch_g().wrapping_sub(1);
        self.game.set_sprite_scratch_g(k, g);
        if (g as i8) < 0 {
            self.game.set_sprite_scratch_g(k, 5);
            self.game
                .set_sprite_graphics(k, self.game.sprite(k).graphics().wrapping_add(1) & 3);
        }
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        self.game
            .set_sprite_subtype2(k, self.game.sprite(k).subtype2().wrapping_add(1));
        if self.game.sprite(k).ai_state() == 0 {
            self.faerie_cloud_draw(k);
            self.game.set_sprite_scratch_a(k, 1);
            let (dx, dy) = self
                .runtime
                .direction_to_face_link_with_differences(self.game, k);
            if dx.wrapping_add(0x30) < 0x60 && dy.wrapping_add(0x30) < 0x60 {
                self.runtime.link_cancel_dash(self.game);
                self.game.set_sprite_ai_state(k, 1);
                self.game.set_u16(at::DIALOGUE_MESSAGE_INDEX, 0x15a);
                self.runtime.show_message_minimal(self.game);
                self.game.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, 1);
                if let Some(j) = self.runtime.spawn_dynamic(self.game, k, 0xc8) {
                    self.runtime.set_spawned_coordinates(self.game, j);
                    self.game.set_sprite_head_direction(j, 1);
                    self.game.set_sprite_y_low(
                        j,
                        self.game
                            .sprite(j)
                            .y_low()
                            .wrapping_sub(self.game.sprite(k).z()),
                    );
                    self.game.set_sprite_z(j, 0);
                }
            }
        }
    }

    pub fn talking_tree_spawn_bomb(&mut self, k: usize) {
        if let Some(j) = self.runtime.spawn_dynamic(self.game, k, 0x4a) {
            self.runtime.transmute_to_bomb(self.game, j);
            self.runtime.set_spawned_coordinates(self.game, j);
            self.game.set_sprite_aux1_delay(j, 64);
            self.game.set_sprite_velocity_y(j, 24);
            self.game.set_sprite_velocity_z(j, 18);
        }
    }
    pub fn talking_tree_draw(&mut self, k: usize) {
        const D: [DrawPiece; 12] = [
            (1, -1, 0x00e8, 0),
            (1, 7, 0x00f8, 0),
            (7, -1, 0x40e8, 0),
            (7, 7, 0x40f8, 0),
            (0, -1, 0x00e8, 0),
            (0, 7, 0x00f8, 0),
            (8, -1, 0x40e8, 0),
            (8, 7, 0x40f8, 0),
            (0, 0, 0x00e8, 0),
            (0, 7, 0x00f8, 0),
            (8, 0, 0x40e8, 0),
            (8, 7, 0x40f8, 0),
        ];
        let g = self.game.sprite(k).graphics().wrapping_sub(1);
        if (g as i8) < 0 {
            return;
        }
        let i = g as usize * 4;
        self.runtime
            .draw_multiple_player_deferred(self.game, k, &D[i..i + 4]);
    }
    pub fn talking_tree_eye(&mut self, k: usize) {
        self.runtime.draw_single_small(self.game, k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        let j = self.game.sprite(k).head_direction() as usize;
        let bx = u16::from_le_bytes([
            self.game.sprite(k).scratch_a(),
            self.game.sprite(k).scratch_b(),
        ]);
        let by = u16::from_le_bytes([
            self.game.sprite(k).scratch_c(),
            self.game.sprite(k).scratch_e(),
        ]);
        self.set_sprite_x(k, bx.wrapping_add_signed([9, -9][j]));
        self.set_sprite_y(k, by);
        let (x, y) = self.runtime.project_speed_towards_link(self.game, k, 2);
        if (y as i8) >= 0 {
            self.game.set_sprite_scratch_d(k, x.wrapping_add(2));
        } else if self.game.sprite(k).scratch_d() != 2 {
            let d = self.game.sprite(k).scratch_d();
            self.game
                .set_sprite_scratch_d(k, d.wrapping_add(if d >= 2 { 255 } else { 1 }));
        }
        let j = self.game.sprite(k).scratch_d() as usize;
        self.set_sprite_x(k, bx.wrapping_add_signed([-2, -1, 0, 1, 2][j]));
        self.set_sprite_y(k, by.wrapping_add_signed([-1, 0, 0, 0, -1][j]));
    }
    pub fn sprite_prep_talking_tree_spawn_eyeball(&mut self, k: usize, dir: usize) {
        if let Some(j) = self.runtime.spawn_dynamic(self.game, k, 0x25) {
            let x = self.sprite_x(k).wrapping_add_signed([-4, 14][dir]);
            let y = self.sprite_y(k).wrapping_sub(11);
            self.set_sprite_x(j, x);
            self.set_sprite_y(j, y);
            let [a, b] = x.to_le_bytes();
            let [c, e] = y.to_le_bytes();
            self.game.set_sprite_head_direction(j, dir as u8);
            self.game.set_sprite_scratch_a(j, a);
            self.game.set_sprite_scratch_b(j, b);
            self.game.set_sprite_scratch_c(j, c);
            self.game.set_sprite_scratch_e(j, e);
            self.game.set_sprite_subtype2(j, 1);
        }
    }
    pub fn rupee_pull_spawn_prize(&mut self, k: usize) {
        const X: [i8; 4] = [-18, -12, 12, 18];
        const Y: [i8; 4] = [16, 24, 24, 16];
        const TY: [u8; 3] = [0xd9, 0xda, 0xdb];
        let killed = self.game.get_u8(at::NUM_SPRITES_KILLED);
        if killed != 0 {
            let kind = if killed < 4 {
                0
            } else if self.game.get_u8(at::NUMBER_OF_TIMES_HURT_BY_SPRITES) != 0 {
                1
            } else {
                2
            };
            self.game.set_u8(at::CHARACTER_TEMP, kind);
            self.game.set_u8(at::TMP_COUNTER, 3);
            loop {
                let i = self.game.get_u8(at::TMP_COUNTER) as usize;
                let Some(j) = self.runtime.spawn_dynamic(self.game, k, TY[kind as usize]) else {
                    break;
                };
                self.runtime.set_spawned_coordinates(self.game, j);
                self.game.set_sprite_velocity_x(j, X[i] as u8);
                self.game.set_sprite_velocity_y(j, Y[i] as u8);
                self.game.set_sprite_stunned(j, 255);
                self.game.set_sprite_aux4_delay(j, 32);
                self.game.set_sprite_aux3_delay(j, 32);
                self.game.set_sprite_velocity_z(j, 32);
                let t = (i as u8).wrapping_sub(1);
                self.game.set_u8(at::TMP_COUNTER, t);
                if (t as i8) < 0 {
                    break;
                }
            }
        }
        self.game.set_u8(at::NUM_SPRITES_KILLED, 0);
        self.game.set_u8(at::NUMBER_OF_TIMES_HURT_BY_SPRITES, 0);
    }
    pub fn digging_game_guy_draw(&mut self, k: usize) {
        const D: [DrawPiece; 9] = [
            (0, -8, 0x0a40, 2),
            (4, 9, 0x0c56, 0),
            (0, 0, 0x0a42, 2),
            (0, -8, 0x0a40, 2),
            (0, 0, 0x0a42, 2),
            (0, 0, 0x0a42, 2),
            (-1, -7, 0x0a40, 2),
            (-1, 0, 0x0a44, 2),
            (-1, 0, 0x0a44, 2),
        ];
        let i = self.game.sprite(k).graphics() as usize * 3;
        self.runtime
            .draw_multiple_player_deferred(self.game, k, &D[i..i + 3]);
        self.runtime.draw_shadow(self.game, k);
    }

    pub fn sprite_schedule_boss_for_death(&mut self, k: usize) {
        self.game.set_sprite_state(k, 4);
        self.game.set_sprite_scratch_a(k, 0);
        self.game.set_sprite_main_delay(k, 224);
    }
    pub fn sprite_make_boss_explosion(&mut self, k: usize) {
        self.runtime.sfx2_with_pan(self.game, k, 0xc);
        self.sprite_make_boss_death_explosion_no_sound(k);
    }
    pub fn sprite_make_boss_death_explosion_no_sound(&mut self, k: usize) {
        if let Some(j) = self.runtime.spawn_dynamic(self.game, k, 0) {
            self.game.set_u8(at::LOAD_CHR_HALFSLOT_EVEN_ODD, 11);
            self.game.set_sprite_state(j, 4);
            self.game.set_sprite_flags2(j, 3);
            self.game.set_sprite_cel_flags(j, 12);
            self.set_sprite_x(j, self.game.get_u16(at::CUR_SPRITE_X));
            self.set_sprite_y(j, self.game.get_u16(at::CUR_SPRITE_Y));
            self.game.set_sprite_main_delay(j, 31);
            self.game.set_sprite_scratch_a(j, 31);
            self.game.set_sprite_floor(j, 2);
        }
    }
    pub fn vulture_draw(&mut self, k: usize) {
        const D: [DrawPiece; 8] = [
            (-8, 0, 0x0086, 2),
            (8, 0, 0x4086, 2),
            (-8, 0, 0x0080, 2),
            (8, 0, 0x4080, 2),
            (-8, 0, 0x0082, 2),
            (8, 0, 0x4082, 2),
            (-8, 0, 0x0084, 2),
            (8, 0, 0x4084, 2),
        ];
        let i = self.game.sprite(k).graphics() as usize * 2;
        self.runtime.draw_multiple(self.game, k, &D[i..i + 2]);
        self.runtime.draw_shadow(self.game, k);
    }

    pub fn sprite_c2_boulder(&mut self, k: usize) {
        if self.game.get_u8(at::PLAYER_IS_INDOORS) == 0 {
            self.boulder_outdoors_main(k);
            return;
        }
        if self.game.get_u8(at::LOADED_PICTURE_THEME) < 3 {
            self.runtime.draw_single_small(self.game, k);
        }
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        self.game
            .set_sprite_cel_flags(k, self.game.get_u8(at::FRAME_COUNTER) << 2 & 0xc0);
        self.runtime.move_xyz(self.game, k);
        if ((k as u8) ^ self.game.get_u8(at::FRAME_COUNTER)) & 3 != 0 {
            return;
        }
        if self
            .game
            .get_u16(at::CUR_SPRITE_X)
            .wrapping_sub(self.game.get_u16(at::LINK_X_COORD))
            .wrapping_add(4)
            < 16
            && self
                .game
                .get_u16(at::CUR_SPRITE_Y)
                .wrapping_sub(self.game.get_u16(at::LINK_Y_COORD))
                .wrapping_sub(4)
                < 12
        {
            self.runtime
                .attempt_damage_to_link_plus_recoil(self.game, k);
        }
        if self.runtime.check_tile_collision(self.game, k) {
            self.game.set_sprite_state(k, 0);
        }
    }
    pub fn boulder_outdoors_main(&mut self, k: usize) {
        const Z: [u8; 2] = [32, 48];
        const Y: [u8; 2] = [8, 32];
        const X: [u8; 4] = [24, 16, (-24i8) as u8, (-16i8) as u8];
        self.game.set_sprite_object_priority(k, 0x30);
        self.boulder_draw(k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        self.game.set_sprite_subtype2(
            k,
            self.game
                .sprite(k)
                .subtype2()
                .wrapping_sub(self.game.sprite(k).scratch_d()),
        );
        self.runtime.check_damage_to_and_from_link(self.game, k);
        self.runtime.move_xyz(self.game, k);
        self.game
            .set_sprite_velocity_z(k, self.game.sprite(k).velocity_z().wrapping_sub(2));
        if (self.game.sprite(k).z() as i8) < 0 {
            self.game.set_sprite_z(k, 0);
            let collision = usize::from(self.runtime.check_tile_collision(self.game, k));
            self.game.set_sprite_velocity_z(k, Z[collision]);
            self.game.set_sprite_velocity_y(k, Y[collision]);
            let j = collision + ((self.runtime.random_number(self.game) & 1) as usize) * 2;
            self.game.set_sprite_velocity_x(k, X[j]);
            self.game
                .set_sprite_scratch_d(k, ((j & 2) as u8).wrapping_sub(1));
            self.runtime.sfx2_with_pan(self.game, k, 0xb);
        }
    }
    pub fn boulder_draw(&mut self, k: usize) {
        const D: [DrawPiece; 16] = [
            (-8, -8, 0x01cc, 2),
            (8, -8, 0x01ce, 2),
            (-8, 8, 0x01ec, 2),
            (8, 8, 0x01ee, 2),
            (-8, -8, 0x41ce, 2),
            (8, -8, 0x41cc, 2),
            (-8, 8, 0x41ee, 2),
            (8, 8, 0x41ec, 2),
            (-8, -8, 0xc1ee, 2),
            (8, -8, 0xc1ec, 2),
            (-8, 8, 0xc1ce, 2),
            (8, 8, 0xc1cc, 2),
            (-8, -8, 0x81ec, 2),
            (8, -8, 0x81ee, 2),
            (-8, 8, 0x81cc, 2),
            (8, 8, 0x81ce, 2),
        ];
        let i = (self.game.sprite(k).subtype2() >> 3 & 3) as usize * 4;
        self.runtime.draw_multiple(self.game, k, &D[i..i + 4]);
        self.sprite_draw_large_shadow2(k);
    }
    pub fn sprite_draw_big_shadow(&mut self, k: usize, animation: u8) {
        self.game.set_u16(
            at::CUR_SPRITE_Y,
            self.game
                .get_u16(at::CUR_SPRITE_Y)
                .wrapping_add(self.game.sprite(k).z() as u16),
        );
        self.game.set_u16(
            at::CEL_CUR_PTR,
            self.game.get_u16(at::CEL_CUR_PTR).wrapping_add(16),
        );
        self.game.set_u16(
            at::CEL_EXT_CUR_PTR,
            self.game.get_u16(at::CEL_EXT_CUR_PTR).wrapping_add(4),
        );
        self.runtime.draw_big_shadow(self.game, k, animation);
        self.runtime.get_16bit_coords(self.game, k);
    }
    pub fn sprite_draw_large_shadow2(&mut self, k: usize) {
        self.sprite_draw_big_shadow(k, (self.game.sprite(k).z() >> 3).min(4));
    }
    pub fn cutscene_agahnim_spawn_zelda_on_altar(&mut self, k: usize) {
        self.game
            .set_sprite_x_low(k, self.game.sprite(k).x_low().wrapping_add(8));
        self.game
            .set_sprite_y_low(k, self.game.sprite(k).y_low().wrapping_add(6));
        if let Some(j) = self.runtime.spawn_dynamic(self.game, k, 0xc1) {
            self.game.set_sprite_scratch_a(j, 1);
            self.game.set_sprite_ignore_projectile(j, 1);
            self.runtime.set_spawned_coordinates(self.game, j);
            self.game
                .set_sprite_y_low(j, self.game.sprite(j).y_low().wrapping_add(40));
            self.game.set_sprite_flags2(j, 0);
            self.game.set_sprite_cel_flags(j, 12);
        }
    }

    pub fn trident_draw(&mut self, k: usize) {
        const D: [DrawPiece; 50] = [
            (10, -10, 0x0864, 0),
            (5, -15, 0x0864, 0),
            (0, -20, 0x0864, 0),
            (-5, -25, 0x0864, 0),
            (-18, -38, 0x0844, 2),
            (1, -4, 0x0865, 0),
            (1, -11, 0x0865, 0),
            (1, -18, 0x0865, 0),
            (1, -25, 0x0865, 0),
            (-3, -40, 0x0862, 2),
            (-8, -9, 0x4864, 0),
            (-3, -14, 0x4864, 0),
            (3, -20, 0x4864, 0),
            (9, -26, 0x4864, 0),
            (12, -37, 0x4844, 2),
            (-10, -20, 0x4874, 0),
            (-3, -20, 0x4874, 0),
            (4, -20, 0x4874, 0),
            (11, -20, 0x4874, 0),
            (18, -23, 0x4860, 2),
            (-10, -30, 0xc864, 0),
            (-4, -24, 0xc864, 0),
            (2, -18, 0xc864, 0),
            (8, -12, 0xc864, 0),
            (12, -8, 0xc844, 2),
            (1, -32, 0x8865, 0),
            (1, -25, 0x8865, 0),
            (1, -18, 0x8865, 0),
            (1, -11, 0x8865, 0),
            (-3, -5, 0x8862, 2),
            (13, -30, 0x8864, 0),
            (8, -25, 0x8864, 0),
            (2, -19, 0x8864, 0),
            (-4, -13, 0x8864, 0),
            (-16, -9, 0x8844, 2),
            (14, -20, 0x0874, 0),
            (7, -20, 0x0874, 0),
            (0, -20, 0x0874, 0),
            (-7, -20, 0x0874, 0),
            (-21, -23, 0x0860, 2),
            (13, -30, 0x8864, 0),
            (8, -25, 0x8864, 0),
            (2, -19, 0x8864, 0),
            (-4, -13, 0x8864, 0),
            (-16, -9, 0x8844, 2),
            (-10, -30, 0xc864, 0),
            (-4, -24, 0xc864, 0),
            (-4, -24, 0xc864, 0),
            (-4, -24, 0xc864, 0),
            (-4, -24, 0xc864, 0),
        ];
        let g = self.game.sprite(k).scratch_g();
        if g == 0 {
            return;
        }
        const X: [i8; 5] = [24, -16, 0, 16, -8];
        const Y: [i8; 5] = [4, 4, 16, 21, 19];
        let j = if g == 9 {
            3
        } else if g >= 9 {
            4
        } else {
            self.game.sprite(k).scratch_d() as usize
        };
        self.game.set_u16(
            at::CUR_SPRITE_X,
            self.game
                .get_u16(at::CUR_SPRITE_X)
                .wrapping_add_signed(X[j] as i16),
        );
        self.game.set_u16(
            at::CUR_SPRITE_Y,
            self.game
                .get_u16(at::CUR_SPRITE_Y)
                .wrapping_add_signed(Y[j] as i16),
        );
        let bak = self.game.sprite(k).object_priority();
        self.game.set_sprite_object_priority(k, bak & !0xf);
        let i = (g as usize - 1) * 5;
        self.runtime.draw_multiple(self.game, k, &D[i..i + 5]);
        self.game.set_sprite_object_priority(k, bak);
        self.runtime.get_16bit_coords(self.game, k);
    }

    pub fn sprite_c5_medusa(&mut self, k: usize) {
        self.runtime.prep_cel(self.game, k);
        if self.game.get_u8(at::PLAYER_IS_INDOORS) == 0 {
            self.game.set_sprite_velocity_x(k, 255);
            self.game.set_sprite_subtype(k, 255);
            if !self.runtime.check_tile_collision(self.game, k)
                || self.runtime.return_if_inactive(self.game, k)
            {
                return;
            }
            self.game.set_sprite_kind(k, 0x19);
            self.runtime.load_properties(self.game, k);
            self.game
                .set_sprite_scratch_e(k, self.game.sprite(k).scratch_e().wrapping_add(1));
            self.game
                .set_sprite_x_low(k, self.game.sprite(k).x_low().wrapping_add(8));
            self.game
                .set_sprite_y_low(k, self.game.sprite(k).y_low().wrapping_sub(8));
            self.runtime.sfx3_with_pan(self.game, k, 0x19);
            self.game.set_sprite_deflection_bits(k, 0x80);
        } else {
            if self.runtime.return_if_inactive(self.game, k) {
                return;
            }
            let s = self.game.sprite(k).subtype2().wrapping_add(1);
            self.game.set_sprite_subtype2(k, s);
            if s & 0x7f == 0
                && self.game.sprite(k).floor() == self.game.get_u8(at::LINK_IS_ON_LOWER_LEVEL)
                && let Some(j) = self.runtime.spawn_fireball(self.game, k)
            {
                self.game
                    .set_sprite_deflection_bits(j, self.game.sprite(j).deflection_bits() | 8);
                self.game.set_sprite_bump_damage(j, 4);
            }
        }
    }

    pub fn sprite_c6_4_way_shooter(&mut self, k: usize) {
        const XO: [i8; 4] = [12, -12, 0, 0];
        const YO: [i8; 4] = [0, 0, 12, -12];
        const V: [i8; 6] = [0, 0, 40, -40, 0, 0];
        self.runtime.prep_cel(self.game, k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        let delay = self.game.sprite(k).main_delay();
        if delay == 24 {
            if let Some(j) = self.runtime.spawn_fireball(self.game, k) {
                self.game
                    .set_sprite_deflection_bits(j, self.game.sprite(j).deflection_bits() | 8);
                self.game.set_sprite_bump_damage(j, 4);
                let i = self.runtime.direction_to_face_link(self.game, j) as usize;
                self.game.set_sprite_velocity_x(j, V[i + 2] as u8);
                self.game.set_sprite_velocity_y(j, V[i] as u8);
                self.set_sprite_x(j, self.sprite_x(j).wrapping_add_signed(XO[i] as i16));
                self.set_sprite_y(j, self.sprite_y(j).wrapping_add_signed(YO[i] as i16));
            }
        } else if delay == 0
            && self.game.get_u8(at::BUTTON_B_FRAMES) != 0
            && self.game.sprite(k).floor() == self.game.get_u8(at::LINK_IS_ON_LOWER_LEVEL)
        {
            self.game.set_sprite_main_delay(k, 32);
        }
    }

    pub fn thief_draw(&mut self, k: usize) {
        const D: [DrawPiece; 24] = [
            (0, -6, 0x0000, 2),
            (0, 0, 0x0006, 2),
            (0, -6, 0x0000, 2),
            (0, 0, 0x4006, 2),
            (0, -6, 0x0000, 2),
            (0, 0, 0x0020, 2),
            (0, -7, 0x0004, 2),
            (0, 0, 0x0022, 2),
            (0, -7, 0x0004, 2),
            (0, 0, 0x4022, 2),
            (0, -7, 0x0004, 2),
            (0, 0, 0x0024, 2),
            (0, -8, 0x0002, 2),
            (0, 0, 0x000a, 2),
            (0, -7, 0x0002, 2),
            (0, 0, 0x000e, 2),
            (0, -7, 0x0002, 2),
            (0, 0, 0x000a, 2),
            (0, -8, 0x4002, 2),
            (0, 0, 0x400a, 2),
            (0, -7, 0x4002, 2),
            (0, 0, 0x400e, 2),
            (0, -7, 0x4002, 2),
            (0, 0, 0x400a, 2),
        ];
        let i = self.game.sprite(k).graphics() as usize * 2;
        self.runtime.draw_multiple(self.game, k, &D[i..i + 2]);
        if self.game.sprite(k).pause() == 0 {
            let j = self.game.sprite(k).head_direction() as usize;
            const CH: [u8; 4] = [2, 2, 0, 4];
            const FL: [u8; 4] = [0x40, 0, 0, 0];
            self.runtime
                .set_current_cel_char_flags(self.game, CH[j], FL[j]);
            self.runtime.draw_shadow(self.game, k);
        }
    }

    pub fn great_catfish_draw(&mut self, k: usize) {
        const D: [DrawPiece; 28] = [
            (-4, 4, 0x008c, 2),
            (4, 4, 0x008d, 2),
            (-4, 4, 0x008c, 2),
            (4, 4, 0x008d, 2),
            (-4, -4, 0x008c, 2),
            (4, -4, 0x008d, 2),
            (-4, 4, 0x009c, 2),
            (4, 4, 0x009d, 2),
            (-4, -4, 0x408d, 2),
            (4, -4, 0x408c, 2),
            (-4, 4, 0x409d, 2),
            (4, 4, 0x409c, 2),
            (-4, -4, 0xc09d, 2),
            (4, -4, 0xc09c, 2),
            (-4, 4, 0xc08d, 2),
            (4, 4, 0xc08c, 2),
            (-4, 4, 0xc09d, 2),
            (4, 4, 0xc09c, 2),
            (-4, 4, 0xc09d, 2),
            (4, 4, 0xc09c, 2),
            (0, 8, 0x00bd, 0),
            (8, 8, 0x40bd, 0),
            (8, 8, 0x40bd, 0),
            (8, 8, 0x40bd, 0),
            (-8, 0, 0x0086, 2),
            (8, 0, 0x4086, 2),
            (8, 0, 0x4086, 2),
            (8, 0, 0x4086, 2),
        ];
        let g = self.game.sprite(k).graphics();
        if g != 0 {
            let i = (g as usize - 1) * 4;
            self.runtime.draw_multiple(self.game, k, &D[i..i + 4]);
        }
    }

    pub fn lightning_spawn_garnish(&mut self, k: usize) {
        let j = self.runtime.garnish_alloc_overwrite_old(self.game);
        self.game.set_garnish_kind(j, 9);
        self.game.set_garnish_active_marker(9);
        self.game
            .set_garnish_source_sprite(j, self.game.sprite(k).scratch_a());
        self.game.set_garnish_x_low(j, self.game.sprite(k).x_low());
        self.game
            .set_garnish_x_high(j, self.game.sprite(k).x_high());
        let y = self.sprite_y(k).wrapping_add(16);
        self.game.set_garnish_y_low(j, y as u8);
        self.game.set_garnish_y_high(j, (y >> 8) as u8);
        self.game.set_garnish_countdown(j, 32);
    }

    pub fn sprite_bf_lightning(&mut self, k: usize) {
        const GFX: [u8; 8] = [0, 1, 2, 3, 0, 1, 2, 3];
        const FLAGS: [u8; 8] = [0, 0, 0, 0, 0x40, 0x40, 0x40, 0x40];
        const XO: [i8; 64] = [
            -15, 0, 0, -15, 0, -15, -15, 0, -15, 0, 0, -15, 0, -15, -15, 0, 0, 15, 15, 0, 15, 0, 0,
            15, 0, 15, 15, 0, 15, 0, 0, 15, 0, 15, 15, 0, 15, 0, 0, 15, 0, 15, 15, 0, 15, 0, 0, 15,
            -15, 0, 0, -15, 0, -15, -15, 0, -15, 0, 0, -15, 0, -15, -15, 0,
        ];
        let j = self.game.sprite(k).scratch_a() as usize;
        let f = (self.game.sprite(k).cel_flags() & 0xb1)
            | FLAGS[j]
            | (self.game.get_u8(at::FRAME_COUNTER) << 1 & 14);
        self.game.set_sprite_cel_flags(k, f);
        self.game.set_sprite_graphics(
            k,
            GFX[j] + u8::from(self.game.get_u8(at::DUNGEON_ROOM_INDEX2) == 0x20) * 4,
        );
        self.runtime.draw_single_large(self.game, k);
        if self.runtime.return_if_inactive(self.game, k) || self.game.sprite(k).main_delay() != 0 {
            return;
        }
        self.lightning_spawn_garnish(k);
        self.game.set_sprite_main_delay(k, 2);
        self.set_sprite_y(k, self.sprite_y(k).wrapping_add(16));
        if self
            .game
            .sprite(k)
            .y_low()
            .wrapping_sub(self.game.get_u8(at::BACK_SCROLL_Y))
            >= 0xd0
        {
            self.game.set_sprite_state(k, 0);
            return;
        }
        let rr = self.runtime.random_number(self.game) & 7;
        self.set_sprite_x(
            k,
            self.sprite_x(k)
                .wrapping_add_signed(XO[j * 8 + rr as usize] as i16),
        );
        self.game.set_sprite_scratch_a(k, rr);
    }

    pub fn sprite_armos_crusher(&mut self, k: usize) {
        self.game.set_sprite_cel_flags(k, 7);
        let shake = self.game.sprite(k).aux4_delay();
        self.game.set_u16(
            at::BG1_Y_OFFSET,
            if shake == 0 {
                0
            } else if shake & 1 != 0 {
                u16::MAX
            } else {
                1
            },
        );
        match self.game.sprite(k).scratch_g() {
            0 => {
                self.runtime.check_damage_to_and_from_link(self.game, k);
                if self.game.sprite(k).main_delay() | self.game.sprite(k).z() == 0 {
                    self.runtime.apply_speed_towards_link(self.game, k, 32);
                    self.game.set_sprite_velocity_z(k, 32);
                    self.game.set_sprite_scratch_g(k, 1);
                    let [xl, xh] = self.game.get_u16(at::LINK_X_COORD).to_le_bytes();
                    let [yl, yh] = self.game.get_u16(at::LINK_Y_COORD).to_le_bytes();
                    self.game.set_sprite_scratch_b(k, xl);
                    self.game.set_sprite_scratch_c(k, xh);
                    self.game.set_sprite_scratch_e(k, yl);
                    self.game.set_sprite_head_direction(k, yh);
                    self.runtime.sfx2_with_pan(self.game, k, 0x20);
                }
            }
            1 => {
                self.game
                    .set_sprite_velocity_z(k, self.game.sprite(k).velocity_z().wrapping_add(3));
                let mut advance = self.runtime.check_tile_collision(self.game, k);
                if !advance {
                    self.runtime.get_16bit_coords(self.game, k);
                    let x = u16::from_le_bytes([
                        self.game.sprite(k).scratch_b(),
                        self.game.sprite(k).scratch_c(),
                    ]);
                    let y = u16::from_le_bytes([
                        self.game.sprite(k).scratch_e(),
                        self.game.sprite(k).head_direction(),
                    ]);
                    advance = x
                        .wrapping_sub(self.game.get_u16(at::CUR_SPRITE_X))
                        .wrapping_add(16)
                        < 32
                        && y.wrapping_sub(self.game.get_u16(at::CUR_SPRITE_Y))
                            .wrapping_add(16)
                            < 32;
                }
                if advance {
                    self.game.set_sprite_scratch_g(k, 2);
                    self.game.set_sprite_main_delay(k, 16);
                    self.game.set_sprite_velocity_x(k, 0);
                    self.game.set_sprite_velocity_y(k, 0);
                }
            }
            2 => {
                self.game.set_sprite_velocity_z(k, 0);
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_scratch_g(k, 3);
                }
            }
            3 => {
                self.game.set_sprite_velocity_z(k, (-104i8) as u8);
                if (self.game.sprite(k).z() as i8) >= 0 {
                    self.game.set_sprite_main_delay(k, 32);
                    self.game.set_sprite_aux4_delay(k, 32);
                    self.game.set_sprite_scratch_g(k, 0);
                    self.runtime.sfx2_with_pan(self.game, k, 0xc);
                }
            }
            _ => {}
        }
    }

    pub fn talking_tree_mouth(&mut self, k: usize) {
        const G2: [u8; 4] = [0, 2, 3, 1];
        self.talking_tree_draw(k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        self.game.set_sprite_flags4(k, 0);
        match self.game.sprite(k).ai_state() {
            0 => {
                self.game.set_sprite_graphics(k, 0);
                if self.runtime.check_damage_to_link_same_layer(self.game, k) {
                    self.runtime.link_cancel_dash(self.game);
                    self.game.set_u8(at::LINK_INCAPACITATED_TIMER, 16);
                    let (x, y) = self.runtime.project_speed_towards_link(self.game, k, 48);
                    self.game.set_u8(at::LINK_ACTUAL_VEL_Y, y);
                    self.game.set_u8(at::LINK_ACTUAL_VEL_X, x);
                    self.runtime.sfx3_with_pan(self.game, k, 0x32);
                    self.game.set_sprite_ai_state(k, 1);
                    self.game.set_sprite_main_delay(k, 48);
                }
            }
            1 => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 2);
                    self.game.set_sprite_main_delay(k, 8);
                }
                self.game
                    .set_sprite_graphics(k, self.game.sprite(k).main_delay() >> 1 & 3);
            }
            2 => {
                let d = self.game.sprite(k).main_delay();
                self.game.set_sprite_graphics(k, G2[(d >> 1) as usize]);
                if d == 7 {
                    self.talking_tree_spawn_bomb(k);
                }
                if d == 0 {
                    self.game.set_sprite_ai_state(k, 3);
                }
            }
            3 => {
                self.game.set_sprite_flags4(k, 7);
                let mut j;
                if self.game.sprite(k).scratch_a() == 0 {
                    const M: [u16; 2] = [0x82, 0x7d];
                    j = ((self.game.sprite(k).x_low() >> 4) & 1) ^ 1;
                    self.game.set_sprite_scratch_a(k, j);
                    if self
                        .runtime
                        .show_solicited_message(self.game, k, M[j as usize])
                        & 0x100
                        == 0
                    {
                        self.game.set_sprite_scratch_a(k, 0);
                    }
                } else {
                    const M: [u16; 4] = [0x7e, 0x7f, 0x80, 0x81];
                    const S: [u8; 4] = [0x58, 0x5d, 0x72, 0x6b];
                    j = S
                        .iter()
                        .position(|&v| v == self.game.get_u8(at::OVERWORLD_SCREEN_INDEX))
                        .unwrap_or(4) as u8;
                    if (j as usize) < M.len() {
                        self.runtime
                            .show_message_unconditional(self.game, M[j as usize]);
                    }
                    self.game.set_sprite_scratch_a(k, 0);
                }
                if self.game.sprite(k).main_delay() == 0 {
                    const G: [u8; 8] = [1, 2, 3, 1, 3, 1, 2, 3];
                    const D: [u8; 8] = [13, 13, 13, 11, 11, 6, 16, 8];
                    j = self.game.sprite(k).scratch_b().wrapping_add(1) & 7;
                    self.game.set_sprite_scratch_b(k, j);
                    self.game.set_sprite_graphics(k, G[j as usize]);
                    self.game.set_sprite_main_delay(k, D[j as usize]);
                }
            }
            _ => {}
        }
    }

    pub fn sprite_c4_thief(&mut self, k: usize) {
        const GFX: [u8; 12] = [11, 8, 2, 5, 9, 6, 0, 3, 10, 7, 1, 4];
        self.thief_draw(k);
        if self.runtime.return_if_inactive(self.game, k)
            || self.runtime.return_if_recoiling(self.game, k)
        {
            return;
        }
        let _ = self.runtime.check_damage_from_link(self.game, k);
        if self.game.sprite(k).ai_state() != 3 {
            let j = self.runtime.direction_to_face_link(self.game, k);
            self.game.set_sprite_head_direction(k, j);
            if (j ^ self.game.sprite(k).scratch_d()) == 1 {
                self.game.set_sprite_scratch_d(k, j);
            }
        }
        let mut common = false;
        match self.game.sprite(k).ai_state() {
            0 => {
                self.thief_check_collision_with_link(k);
                if self.game.sprite(k).main_delay() == 0
                    && self
                        .game
                        .get_u16(at::LINK_X_COORD)
                        .wrapping_sub(self.game.get_u16(at::CUR_SPRITE_X))
                        .wrapping_add(0x50)
                        < 0xa0
                    && self
                        .game
                        .get_u16(at::LINK_Y_COORD)
                        .wrapping_sub(self.game.get_u16(at::CUR_SPRITE_Y))
                        .wrapping_add(0x50)
                        < 0xa0
                {
                    self.game.set_sprite_ai_state(k, 1);
                    self.game.set_sprite_main_delay(k, 16);
                }
                self.game
                    .set_sprite_graphics(k, GFX[self.game.sprite(k).scratch_d() as usize]);
            }
            1 => {
                self.thief_check_collision_with_link(k);
                let d = self.runtime.direction_to_face_link(self.game, k);
                self.game.set_sprite_scratch_d(k, d);
                self.game.set_sprite_head_direction(k, d);
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 2);
                    self.game.set_sprite_main_delay(k, 32);
                }
                common = true;
            }
            2 => {
                self.runtime.apply_speed_towards_link(self.game, k, 18);
                if self.game.sprite(k).wall_collision() == 0 {
                    self.runtime.move_xy(self.game, k);
                }
                let _ = self.runtime.check_tile_collision(self.game, k);
                if self.game.sprite(k).main_delay() == 0
                    && (self
                        .game
                        .get_u16(at::LINK_X_COORD)
                        .wrapping_sub(self.game.get_u16(at::CUR_SPRITE_X))
                        .wrapping_add(0x50)
                        >= 0xa0
                        || self
                            .game
                            .get_u16(at::LINK_Y_COORD)
                            .wrapping_sub(self.game.get_u16(at::CUR_SPRITE_Y))
                            .wrapping_add(0x50)
                            >= 0xa0)
                {
                    self.game.set_sprite_ai_state(k, 0);
                    self.game.set_sprite_main_delay(k, 128);
                }
                if self.runtime.check_damage_to_link(self.game, k) {
                    self.game.set_sprite_ai_state(k, 3);
                    self.game.set_sprite_main_delay(k, 32);
                    self.thief_spill_items(k);
                    self.runtime.sfx2_with_pan(self.game, k, 0xb);
                }
                common = true;
            }
            3 => {
                self.thief_check_collision_with_link(k);
                let target = self.thief_scan_for_booty(k);
                if self.game.sprite(k).main_delay() == 0 {
                    let s = self.game.sprite(k).subtype2().wrapping_add(1);
                    self.game.set_sprite_subtype2(k, s);
                    let d = self.game.sprite(k).scratch_d();
                    self.game
                        .set_sprite_graphics(k, GFX[(4 + d + (s & 4)) as usize]);
                    if self.game.sprite(k).wall_collision() == 0 {
                        self.runtime.move_xy(self.game, k);
                    }
                    let _ = self.runtime.check_tile_collision(self.game, k);
                    self.game
                        .set_sprite_scratch_d(k, self.game.sprite(k).head_direction());
                }
                if ((k as u8) ^ self.game.get_u8(at::FRAME_COUNTER)) & 3 == 0 {
                    // With nothing left to steal, the original takes the kind
                    // and timers of the last character for a position.
                    let (x, y) = target.map_or_else(
                        || {
                            let last = self.game.sprite(15);
                            (
                                u16::from_le_bytes([last.aux1_delay(), last.kind()]),
                                u16::from_le_bytes([last.main_delay(), last.aux2_delay()]),
                            )
                        },
                        |j| (self.sprite_x(j), self.sprite_y(j)),
                    );
                    let d = self.runtime.direction_to_face_location(self.game, k, x, y);
                    self.game.set_sprite_head_direction(k, d);
                }
            }
            _ => {}
        }
        if common {
            if self.game.get_u8(at::FRAME_COUNTER) & 31 == 0 {
                self.game
                    .set_sprite_scratch_d(k, self.game.sprite(k).head_direction());
            }
            let s = self.game.sprite(k).subtype2().wrapping_add(1);
            self.game.set_sprite_subtype2(k, s);
            let d = self.game.sprite(k).scratch_d();
            self.game
                .set_sprite_graphics(k, GFX[(4 + d + (s & 4)) as usize]);
        }
    }

    pub fn sprite_raven(&mut self, k: usize) {
        self.game
            .set_sprite_object_priority(k, self.game.sprite(k).object_priority() | 0x30);
        self.runtime.draw_single_large(self.game, k);
        if self.runtime.return_if_inactive(self.game, k)
            || self.runtime.return_if_recoiling(self.game, k)
        {
            return;
        }
        self.runtime.check_damage_to_and_from_link(self.game, k);
        self.runtime.move_xy(self.game, k);
        let state = self.game.sprite(k).ai_state();
        if state == 0 {
            let (right, _) = self.runtime.is_right_of_link(self.game, k);
            self.game.set_sprite_cel_flags(
                k,
                (self.game.sprite(k).cel_flags() & !0x40) | (right * 0x40),
            );
            let x = self
                .game
                .get_u16(at::LINK_X_COORD)
                .wrapping_sub(self.game.get_u16(at::CUR_SPRITE_X));
            let y = self
                .game
                .get_u16(at::LINK_Y_COORD)
                .wrapping_sub(self.game.get_u16(at::CUR_SPRITE_Y));
            if x.wrapping_add(0x50 + u16::from((x as i16) >= 0)) < 0xa0
                && y.wrapping_add(0x58 + u16::from((y as i16) >= 0)) < 0xa0
            {
                self.game.set_sprite_ai_state(k, 1);
                self.game.set_sprite_main_delay(k, 24);
                self.runtime.sfx3_with_pan(self.game, k, 0x1e);
            }
            return;
        }
        if state == 1 {
            if self.game.sprite(k).main_delay() == 0 {
                self.game.set_sprite_ai_state(k, 2);
                self.game
                    .set_sprite_main_delay(k, [16, 248][self.game.sprite(k).scratch_a() as usize]);
                self.runtime.apply_speed_towards_link(self.game, k, 32);
            }
            self.game
                .set_sprite_z(k, self.game.sprite(k).z().wrapping_add(1));
            self.game
                .set_sprite_graphics(k, (self.game.get_u8(at::FRAME_COUNTER) >> 1 & 1) + 1);
            return;
        }
        if state > 3 {
            return;
        }
        if state == 2
            && self.game.sprite(k).main_delay() == 0
            && !(self.game.get_u8(at::IS_IN_DARK_WORLD) != 0
                && self.game.sprite(k).scratch_a() != 0)
        {
            self.game.set_sprite_ai_state(k, 3);
        }
        let fleeing = state == 3;
        if ((k as u8) ^ self.game.get_u8(at::FRAME_COUNTER)) & 1 == 0 {
            let (mut xv, mut yv) = self.runtime.project_speed_towards_link(
                self.game,
                k,
                if fleeing { 48 } else { 32 },
            );
            if fleeing {
                xv = 0u8.wrapping_sub(xv);
                yv = 0u8.wrapping_sub(yv);
            }
            let ox = self.game.sprite(k).velocity_x();
            if ox != xv {
                self.game.set_sprite_velocity_x(
                    k,
                    ox.wrapping_add(if (ox.wrapping_sub(xv) as i8) < 0 {
                        1
                    } else {
                        255
                    }),
                );
            }
            let oy = self.game.sprite(k).velocity_y();
            if oy != yv {
                self.game.set_sprite_velocity_y(
                    k,
                    oy.wrapping_add(if (oy.wrapping_sub(yv) as i8) < 0 {
                        1
                    } else {
                        255
                    }),
                );
            }
        }
        self.game
            .set_sprite_graphics(k, (self.game.get_u8(at::FRAME_COUNTER) >> 1 & 1) + 1);
        let flip = (self.game.sprite(k).velocity_x() >> 7) & 1;
        self.game
            .set_sprite_cel_flags(k, (self.game.sprite(k).cel_flags() & !0x40) | (flip * 0x40));
    }

    pub fn sprite_evil_barrier(&mut self, k: usize) {
        self.evil_barrier_draw(k);
        if self.game.sprite(k).graphics() == 4 {
            return;
        }
        self.game
            .set_sprite_graphics(k, self.game.get_u8(at::FRAME_COUNTER) >> 1 & 3);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        if self.runtime.check_damage_from_link(self.game, k)
            && self.game.get_u8(at::LINK_SWORD_TYPE) < 2
        {
            self.game.set_sprite_hit_timer(k, 0);
            self.runtime
                .attempt_damage_to_link_plus_recoil(self.game, k);
            if self.game.get_u8(at::COUNTDOWN_FOR_BLINK) == 0 {
                self.game.set_u8(at::LINK_ELECTROCUTE_ON_TOUCH, 64);
            }
        }
        if self
            .game
            .get_u16(at::LINK_Y_COORD)
            .wrapping_sub(self.game.get_u16(at::CUR_SPRITE_Y))
            .wrapping_add(8)
            < 24
            && self
                .game
                .get_u16(at::LINK_X_COORD)
                .wrapping_sub(self.game.get_u16(at::CUR_SPRITE_X))
                .wrapping_add(32)
                < 64
            && (self.game.get_u8(at::LINK_ACTUAL_VEL_Y).wrapping_sub(1) as i8) < 0
        {
            self.game.set_u8(at::LINK_ELECTROCUTE_ON_TOUCH, 64);
            self.game.set_u8(at::LINK_INCAPACITATED_TIMER, 12);
            self.game.set_u8(at::LINK_AUXILIARY_STATE, 1);
            self.game.set_u8(at::LINK_GIVE_DAMAGE, 2);
            self.game.set_u8(at::LINK_ACTUAL_VEL_X, 0);
            self.game.set_u8(at::LINK_ACTUAL_VEL_Y, 48);
        }
    }

    pub fn evil_barrier_draw(&mut self, k: usize) {
        const D: [DrawPiece; 45] = [
            (0, 0, 0x00e8, 2),
            (-29, 3, 0x00ca, 0),
            (-29, 11, 0x00da, 0),
            (37, 3, 0x40ca, 0),
            (37, 11, 0x40da, 0),
            (-24, -2, 0x00e6, 2),
            (-8, -2, 0x00e6, 2),
            (8, -2, 0x40e6, 2),
            (24, -2, 0x40e6, 2),
            (0, 0, 0x00cc, 2),
            (-29, 3, 0x00cb, 0),
            (-29, 11, 0x00db, 0),
            (37, 3, 0x40cb, 0),
            (37, 11, 0x40db, 0),
            (0, 0, 0x00cc, 2),
            (0, 0, 0x00cc, 2),
            (0, 0, 0x00cc, 2),
            (0, 0, 0x00cc, 2),
            (0, 0, 0x00cc, 2),
            (-29, 3, 0x00cb, 0),
            (-29, 11, 0x00db, 0),
            (37, 3, 0x40cb, 0),
            (37, 11, 0x40db, 0),
            (-24, -2, 0x80e6, 2),
            (-8, -2, 0x80e6, 2),
            (8, -2, 0xc0e6, 2),
            (24, -2, 0xc0e6, 2),
            (0, 0, 0x00e8, 2),
            (-29, 3, 0x00ca, 0),
            (-29, 11, 0x00da, 0),
            (37, 3, 0x40ca, 0),
            (37, 11, 0x40da, 0),
            (0, 0, 0x00e8, 2),
            (0, 0, 0x00e8, 2),
            (0, 0, 0x00e8, 2),
            (0, 0, 0x00e8, 2),
            (-29, 3, 0x00cb, 0),
            (-29, 11, 0x00db, 0),
            (37, 3, 0x40cb, 0),
            (37, 11, 0x40db, 0),
            (37, 11, 0x40db, 0),
            (37, 11, 0x40db, 0),
            (37, 11, 0x40db, 0),
            (37, 11, 0x40db, 0),
            (37, 11, 0x40db, 0),
        ];
        self.game.set_u16(
            at::CUR_SPRITE_Y,
            self.game.get_u16(at::CUR_SPRITE_Y).wrapping_add(8),
        );
        let i = self.game.sprite(k).graphics() as usize * 9;
        self.runtime.draw_multiple(self.game, k, &D[i..i + 9]);
        self.runtime.get_16bit_coords(self.game, k);
    }

    pub fn sprite_c3_gibo(&mut self, k: usize) {
        const OF: [u8; 4] = [0, 0x40, 0xc0, 0x80];
        if self.game.sprite(k).scratch_b() != 0 {
            self.runtime.draw_single_large(self.game, k);
            if self.runtime.return_if_inactive(self.game, k) {
                return;
            }
            self.runtime.check_damage_to_and_from_link(self.game, k);
            let s = self.game.sprite(k).subtype2().wrapping_add(1);
            self.game.set_sprite_subtype2(k, s);
            self.game.set_sprite_cel_flags(
                k,
                (self.game.sprite(k).cel_flags() & 0x3f) | OF[(s >> 2 & 3) as usize],
            );
            if self.game.sprite(k).main_delay() != 0 {
                self.runtime.move_xy(self.game, k);
                self.runtime.bounce_from_tile_collision(self.game, k);
            }
            return;
        }
        self.gibo_draw(k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        self.game
            .set_sprite_animation_clock(k, self.game.sprite(k).animation_clock().wrapping_add(1));
        let mut j = self.game.sprite(k).head_direction() as usize;
        if self.game.sprite(j).state() == 6 {
            self.game.set_sprite_state(k, self.game.sprite(j).state());
            self.game
                .set_sprite_main_delay(k, self.game.sprite(j).main_delay());
            self.game
                .set_sprite_flags2(k, self.game.sprite(k).flags2().wrapping_add(4));
            return;
        }
        self.game
            .set_sprite_subtype2(k, self.game.get_u8(at::FRAME_COUNTER) >> 3 & 3);
        if self.game.get_u8(at::FRAME_COUNTER) & 63 == 0 {
            let (r, _) = self.runtime.is_right_of_link(self.game, k);
            self.game.set_sprite_scratch_d(k, r << 2);
        }
        let _ = self.runtime.check_damage_to_link(self.game, k);
        match self.game.sprite(k).ai_state() {
            0 => {
                let delay = self.game.sprite(k).main_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(k, 1);
                    self.game.set_sprite_main_delay(k, 48);
                    self.game
                        .set_sprite_scratch_a(k, self.game.sprite(k).scratch_a().wrapping_add(1));
                    if let Some(n) = self.runtime.spawn_dynamic(self.game, k, 0xc3) {
                        const XV: [i8; 8] = [16, 16, 0, -16, -16, -16, 0, 16];
                        const YV: [i8; 8] = [0, 0, 16, -16, 16, 16, -16, -16];
                        j = n;
                        self.runtime.set_spawned_coordinates(self.game, j);
                        self.game.set_sprite_head_direction(k, j as u8);
                        self.game.set_sprite_flags2(j, 1);
                        self.game.set_sprite_scratch_b(j, 1);
                        self.game.set_sprite_flags3(j, 16);
                        self.game
                            .set_sprite_health(j, self.game.sprite(k).scratch_g());
                        self.game.set_sprite_cel_flags(j, 7);
                        self.game.set_sprite_main_delay(j, 48);
                        let c = self.game.sprite(k).scratch_c().wrapping_add(1);
                        self.game.set_sprite_scratch_c(k, c);
                        let i = if c == 3 {
                            self.game.set_sprite_scratch_c(k, 0);
                            self.runtime.direction_to_face_link(self.game, k) as usize
                        } else {
                            (self.runtime.random_number(self.game) & 7) as usize
                        };
                        self.game.set_sprite_velocity_x(j, XV[i] as u8);
                        self.game.set_sprite_velocity_y(j, YV[i] as u8);
                    }
                } else if delay == 32 {
                    self.game.set_sprite_aux1_delay(k, 32);
                }
            }
            1 => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 2);
                }
            }
            2 => {
                if ((k as u8) ^ self.game.get_u8(at::FRAME_COUNTER)) & 3 == 0 {
                    let x = self.sprite_x(j);
                    let y = self.sprite_y(j);
                    if self
                        .game
                        .get_u16(at::CUR_SPRITE_X)
                        .wrapping_sub(x)
                        .wrapping_add(2)
                        < 4
                        && self
                            .game
                            .get_u16(at::CUR_SPRITE_Y)
                            .wrapping_sub(y)
                            .wrapping_add(2)
                            < 4
                    {
                        self.game.set_sprite_state(j, 0);
                        self.game.set_sprite_scratch_a(k, 0);
                        self.game.set_sprite_ai_state(k, 0);
                        self.game
                            .set_sprite_scratch_g(k, self.game.sprite(j).health());
                        let d = (self.runtime.random_number(self.game) & 31) + 32;
                        self.game.set_sprite_main_delay(k, d);
                        return;
                    }
                    let (xv, yv) = self
                        .runtime
                        .project_speed_towards_location(self.game, k, x, y, 16);
                    self.game.set_sprite_velocity_x(k, xv);
                    self.game.set_sprite_velocity_y(k, yv);
                }
                self.runtime.move_xy(self.game, k);
            }
            _ => {}
        }
    }

    pub fn gibo_draw(&mut self, k: usize) {
        const OF: [u8; 4] = [0, 0x40, 0xc0, 0x80];
        const OF2: [u8; 2] = [11, 7];
        const D: [DrawPiece; 32] = [
            (4, -4, 0x408a, 2),
            (-4, -4, 0x408f, 0),
            (12, 12, 0x408e, 0),
            (-4, 4, 0x408c, 2),
            (4, -4, 0x40aa, 2),
            (-4, -4, 0x409f, 0),
            (12, 12, 0x409e, 0),
            (-4, 4, 0x40ac, 2),
            (3, -3, 0x40aa, 2),
            (-3, -3, 0x409f, 0),
            (11, 11, 0x409e, 0),
            (-3, 3, 0x40ac, 2),
            (3, -3, 0x408a, 2),
            (-3, -3, 0x408f, 0),
            (11, 11, 0x408e, 0),
            (-3, 3, 0x408c, 2),
            (-3, -4, 0x008a, 2),
            (13, -4, 0x008f, 0),
            (-3, 12, 0x008e, 0),
            (5, 4, 0x008c, 2),
            (-3, -4, 0x00aa, 2),
            (13, -4, 0x009f, 0),
            (-3, 12, 0x009e, 0),
            (5, 4, 0x00ac, 2),
            (-2, -3, 0x00aa, 2),
            (12, -3, 0x009f, 0),
            (-2, 11, 0x009e, 0),
            (4, 3, 0x00ac, 2),
            (-2, -3, 0x008a, 2),
            (12, -3, 0x008f, 0),
            (-2, 11, 0x008e, 0),
            (4, 3, 0x008c, 2),
        ];
        if self.game.sprite(k).scratch_a() == 0 {
            let b0 = self.game.sprite(k).flags2();
            let b1 = self.game.sprite(k).cel_flags();
            self.game.set_sprite_flags2(k, 1);
            self.game.set_sprite_cel_flags(
                k,
                OF[(self.game.sprite(k).animation_clock() >> 2 & 3) as usize]
                    | OF2[(self.game.sprite(k).aux1_delay() >> 2 & 1) as usize],
            );
            self.runtime.draw_single_large(self.game, k);
            self.game.set_sprite_cel_flags(k, b1);
            self.game.set_sprite_flags2(k, b0);
        }
        self.game.set_u16(
            at::CEL_CUR_PTR,
            self.game.get_u16(at::CEL_CUR_PTR).wrapping_add(8),
        );
        self.game.set_u16(
            at::CEL_EXT_CUR_PTR,
            self.game.get_u16(at::CEL_EXT_CUR_PTR).wrapping_add(2),
        );
        let i = (self
            .game
            .sprite(k)
            .subtype2()
            .wrapping_add(self.game.sprite(k).scratch_d())) as usize
            * 4;
        self.runtime.draw_multiple(self.game, k, &D[i..i + 4]);
    }

    pub fn sprite_c7_pokey(&mut self, k: usize) {
        if self.game.sprite(k).scratch_c() != 0 {
            self.runtime.draw_single_large(self.game, k);
            if self.runtime.return_if_inactive(self.game, k) {
                return;
            }
            self.runtime.check_damage_to_and_from_link(self.game, k);
            self.runtime.move_xyz(self.game, k);
            self.game
                .set_sprite_velocity_z(k, self.game.sprite(k).velocity_z().wrapping_sub(2));
            if (self.game.sprite(k).z() as i8) < 0 {
                self.game.set_sprite_velocity_z(k, 16);
                self.game.set_sprite_z(k, 0);
            }
            if self.runtime.bounce_from_tile_collision(self.game, k) {
                self.runtime.sfx2_with_pan(self.game, k, 0x21);
            }
            if self.game.sprite(k).scratch_g() >= 3 {
                self.game.set_sprite_state(k, 6);
                self.game.set_sprite_main_delay(k, 10);
                self.game.set_sprite_flags5(k, 0);
                self.runtime.sfx2_with_pan(self.game, k, 0x1e);
            }
            return;
        }
        self.hokbok_draw(k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        if self.game.sprite(k).scratch_a() != 0 && self.game.sprite(k).scratch_f() == 15 {
            self.game.set_sprite_scratch_f(k, 6);
            self.game.set_sprite_z(
                k,
                self.game
                    .sprite(k)
                    .z()
                    .wrapping_add(self.game.sprite(k).scratch_b()),
            );
            let a = self.game.sprite(k).scratch_a().wrapping_sub(1);
            self.game.set_sprite_scratch_a(k, a);
            if a == 0 {
                self.game.set_sprite_health(k, 17);
            }
            let xv = self.game.sprite(k).velocity_x();
            let yv = self.game.sprite(k).velocity_y();
            self.game
                .set_sprite_velocity_x(k, xv.wrapping_add(if (xv as i8) < 0 { 252 } else { 4 }));
            self.game
                .set_sprite_velocity_y(k, yv.wrapping_add(if (yv as i8) < 0 { 252 } else { 4 }));
            if let Some(j) = self.runtime.spawn_dynamic(self.game, k, 0xc7) {
                self.runtime.set_spawned_coordinates(self.game, j);
                self.game.set_sprite_scratch_c(j, 1);
                self.game.set_sprite_health(j, 1);
                self.game
                    .set_sprite_velocity_x(j, self.game.sprite(k).recoil_x());
                self.game
                    .set_sprite_velocity_y(j, self.game.sprite(k).recoil_y());
                self.game.set_sprite_deflection_bits(j, 64);
            }
        }
        if self.runtime.return_if_recoiling(self.game, k) {
            return;
        }
        self.runtime.check_damage_to_and_from_link(self.game, k);
        match self.game.sprite(k).ai_state() {
            0 => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 1);
                    self.game.set_sprite_velocity_z(k, 16);
                } else {
                    const B: [u8; 8] = [8, 7, 6, 5, 4, 5, 6, 7];
                    self.game.set_sprite_scratch_b(
                        k,
                        B[(self.game.sprite(k).main_delay() >> 1) as usize],
                    );
                }
            }
            1 => {
                self.runtime.move_xyz(self.game, k);
                self.game
                    .set_sprite_velocity_z(k, self.game.sprite(k).velocity_z().wrapping_sub(2));
                if (self.game.sprite(k).z() as i8) < 0 {
                    self.game.set_sprite_z(k, 0);
                    self.game.set_sprite_ai_state(k, 0);
                    self.game.set_sprite_main_delay(k, 15);
                }
                self.runtime.bounce_from_tile_collision(self.game, k);
            }
            _ => {}
        }
    }

    pub fn hokbok_draw(&mut self, k: usize) {
        let Some((x, mut y, flags)) = self.runtime.prep_cel_or_double_ret_wide(self.game, k) else {
            return;
        };
        let d = self.game.sprite(k).scratch_b();
        let a = self.game.sprite(k).scratch_a();
        let cel = crate::cel::current_index(self.game) + 3;
        for i in (0..=a).rev() {
            let ch =
                (if i == 0 { 0xa2u8 } else { 0xa0u8 }).wrapping_sub(if d < 7 { 0x20 } else { 0 });
            crate::cel::set_helper0(self.game, cel - usize::from(a - i), x, y, ch, flags, 2);
            y = y.wrapping_sub(u16::from(d));
        }
        self.runtime.draw_shadow(self.game, k);
    }

    pub fn sprite_draw_moldorm_segment_c(&mut self, k: usize) {
        self.game.set_sprite_graphics(k, 0);
        self.game.set_u16(
            at::CEL_CUR_PTR,
            self.game.get_u16(at::CEL_CUR_PTR).wrapping_add(0x10),
        );
        self.game.set_u16(
            at::CEL_EXT_CUR_PTR,
            self.game.get_u16(at::CEL_EXT_CUR_PTR).wrapping_add(4),
        );
        self.runtime.giant_moldorm_draw_segment(self.game, k, 0x28);
    }

    pub fn moldorm_handle_tail(&mut self, k: usize) {
        self.sprite_draw_moldorm_tail(k);
        if self.game.sprite(k).aux2_delay() == 0 {
            self.game.set_sprite_scratch_a(k, 1);
            self.game.set_sprite_flags4(k, 0);
            self.game.set_sprite_deflection_bits(k, 0);
            let x = self.sprite_x(k);
            let y = self.sprite_y(k);
            self.set_sprite_x(k, self.game.get_u16(at::CUR_SPRITE_X));
            self.set_sprite_y(k, self.game.get_u16(at::CUR_SPRITE_Y));
            let _ = self.runtime.check_damage_from_link(self.game, k);
            self.game.set_sprite_scratch_a(k, 0);
            self.game.set_sprite_flags4(k, 9);
            self.game.set_sprite_deflection_bits(k, 4);
            self.set_sprite_x(k, x);
            self.set_sprite_y(k, y);
        }
    }

    pub fn sprite_draw_moldorm_tail(&mut self, k: usize) {
        self.game.set_u16(
            at::CEL_CUR_PTR,
            self.game.get_u16(at::CEL_CUR_PTR).wrapping_add(4),
        );
        self.game.set_u16(
            at::CEL_EXT_CUR_PTR,
            self.game.get_u16(at::CEL_EXT_CUR_PTR).wrapping_add(1),
        );
        self.game
            .set_sprite_graphics(k, self.game.sprite(k).graphics().wrapping_add(1));
        self.game.set_sprite_cel_flags(k, 13);
        self.runtime.giant_moldorm_draw_segment(self.game, k, 0x30);
    }

    pub fn sprite_draw_moldorm_eyeballs(&mut self, k: usize, info: &PrepCelCoordsRet) {
        const X: [i16; 16] = [
            16, 15, 12, 6, 0, -6, -12, -13, -16, -13, -12, -6, 0, 6, 12, 15,
        ];
        const Y: [i16; 16] = [
            0, 6, 12, 15, 16, 15, 12, 6, 0, -6, -12, -13, -16, -13, -12, -6,
        ];
        const CH: [u8; 16] = [
            0xaa, 0xaa, 0xa8, 0xa8, 0x8a, 0x8a, 0xa8, 0xa8, 0xaa, 0xaa, 0xa8, 0xa8, 0x8a, 0x8a,
            0xa8, 0xa8,
        ];
        const FL: [u8; 16] = [
            0, 0, 0, 0, 0x80, 0x80, 0x40, 0x40, 0x40, 0x40, 0xc0, 0xc0, 0, 0, 0x80, 0x80,
        ];
        let r7 = if self.game.sprite(k).scratch_f() != 0 {
            self.game.get_u8(at::FRAME_COUNTER)
        } else {
            0
        };
        let mut r6 = self.game.sprite(k).scratch_d().wrapping_sub(1);
        let first = crate::cel::current_index(self.game);
        for offset in 0..2 {
            let p = (r6 & 15) as usize;
            let q = (r6.wrapping_add(r7) & 15) as usize;
            crate::cel::set_helper0(
                self.game,
                first + offset,
                info.x.wrapping_add_signed(X[p]),
                info.y.wrapping_add_signed(Y[p]),
                CH[q],
                info.flags | FL[q],
                2,
            );
            r6 = r6.wrapping_add(2);
        }
    }

    pub fn helmasaur_king_swing_tail(&mut self, k: usize) {
        self.game.set_boss_helmasaur_animation_clock(
            self.game.boss_helmasaur_animation_clock().wrapping_add(1),
        );
        self.helmasaur_king_reinitialize(k);
        let mask = if self.game.sprite(k).animation_clock() != 0 {
            0
        } else {
            1
        };
        if self.game.get_u8(at::FRAME_COUNTER) & mask == 0 {
            let j = self.game.sprite(k).scratch_d() & 1;
            let v = self
                .game
                .boss_helmasaur_swing_state()
                .wrapping_add(if j != 0 { 255 } else { 1 });
            self.game.set_boss_helmasaur_swing_state(v);
            if v == [16u8, 240][j as usize] {
                self.game
                    .set_sprite_scratch_d(k, self.game.sprite(k).scratch_d().wrapping_add(1));
            }
            self.game.set_boss_helmasaur_phase(
                self.game
                    .boss_helmasaur_phase()
                    .wrapping_add_signed(v as i8 as i16),
            );
        }
        let a = self.game.sprite(k).animation_clock();
        if a == 0 {
            return;
        }
        if self.game.boss_helmasaur_swing_state() == 0 {
            self.runtime.sfx3_with_pan(self.game, k, 6);
        }
        if a == 2 {
            let j = self.game.sprite(k).head_direction();
            let v = self
                .game
                .boss_helmasaur_velocity()
                .wrapping_add_signed(if j != 0 { -4 } else { 4 });
            self.game.set_boss_helmasaur_velocity(v);
            if v as u8 == if j != 0 { 132 } else { 124 } {
                self.game.set_sprite_animation_clock(k, 3);
            }
            self.game
                .set_boss_helmasaur_radius(self.game.boss_helmasaur_radius().wrapping_add(3));
        } else if a == 3 {
            let j = self.game.sprite(k).head_direction() ^ 1;
            let v = self
                .game
                .boss_helmasaur_velocity()
                .wrapping_add_signed(if j != 0 { -4 } else { 4 });
            self.game.set_boss_helmasaur_velocity(v);
            if v == 0 {
                self.game.set_sprite_animation_clock(k, 0);
            }
            self.game
                .set_boss_helmasaur_radius(self.game.boss_helmasaur_radius().wrapping_sub(3));
        } else if self.game.boss_helmasaur_swing_state() | self.game.sprite(k).aux3_delay() == 0 {
            let hd = self.game.boss_helmasaur_turn() & 1;
            self.game.set_sprite_head_direction(k, hd);
            let (r, _) = self.runtime.is_right_of_link(self.game, k);
            if (r ^ 1) == hd {
                self.game.set_sprite_animation_clock(k, 2);
                let p = self.runtime.calculate_sfx_pan(self.game, k);
                self.game.set_u8(at::SOUND_EFFECT_2, p | 0x26);
            }
        }
    }

    pub fn helmasaur_king_draw(&mut self, k: usize) {
        self.game.set_u16(at::CEL_CUR_PTR, 0x89c);
        self.game.set_u16(at::CEL_EXT_CUR_PTR, 0xa47);
        let Some((x, y, flags)) = self.runtime.prep_cel_or_double_ret(self.game, k) else {
            return;
        };
        let info = PrepCelCoordsRet {
            x: x.into(),
            y: y.into(),
            r4: 0,
            flags,
        };
        self.king_helmasaur_operate_tail(k, &info);
        self.sprite_draw_king_helmasaur_eyes(k, &info);
        self.king_helmasaur_mask(k, &info);
        self.sprite_draw_king_helmasaur_body(k, &info);
        self.sprite_draw_king_helmasaur_legs(k, &info);
        self.sprite_draw_king_helmasaur_mouth(k, &info);
    }

    pub fn sprite_draw_king_helmasaur_eyes(&mut self, k: usize, info: &PrepCelCoordsRet) {
        const X: [i8; 2] = [-3, 11];
        const CH: [u8; 8] = [0xce, 0xcf, 0xde, 0xde, 0xde, 0xde, 0xcf, 0xce];
        const FL: [u8; 2] = [0x3b, 0x7b];
        self.game.set_u16(
            at::CEL_CUR_PTR,
            self.game.get_u16(at::CEL_CUR_PTR).wrapping_add(0x40),
        );
        self.game.set_u16(
            at::CEL_EXT_CUR_PTR,
            self.game.get_u16(at::CEL_EXT_CUR_PTR).wrapping_add(0x10),
        );
        let j = (self.game.boss_helmasaur_animation_clock() >> 2 & 7) as usize;
        let first = crate::cel::current_index(self.game);
        for i in (0..2).rev() {
            crate::cel::set_plain(
                self.game,
                first + (1 - i),
                info.x.wrapping_add_signed(X[i] as i16) as u8,
                info.y.wrapping_add(0x14) as u8,
                CH[j],
                FL[i],
                0,
            );
        }
        if self.game.get_u8(at::SUBMODULE_INDEX) != 0 {
            self.helmasaur_correct_cel_entries(k, 1, 0);
        }
    }

    pub fn king_helmasaur_mask(&mut self, k: usize, _info: &PrepCelCoordsRet) {
        const D: [DrawPiece; 24] = [
            (-16, -5, 0x0dae, 2),
            (0, -5, 0x0dc0, 2),
            (16, -5, 0x4dae, 2),
            (-16, 11, 0x0dc2, 2),
            (0, 11, 0x0dc4, 2),
            (16, 11, 0x4dc2, 2),
            (-8, 27, 0x0dc6, 2),
            (8, 27, 0x4dc6, 2),
            (-16, -5, 0x0dae, 2),
            (0, -5, 0x0dc0, 2),
            (16, -5, 0x4dae, 2),
            (-16, 11, 0x0dc8, 2),
            (0, 11, 0x0dc4, 2),
            (16, 11, 0x4dc2, 2),
            (-8, 27, 0x0dc6, 2),
            (8, 27, 0x4dc6, 2),
            (-16, -5, 0x0dae, 2),
            (0, -5, 0x0dc0, 2),
            (16, -5, 0x4dae, 2),
            (-16, 11, 0x0dc8, 2),
            (0, 11, 0x0dc4, 2),
            (16, 11, 0x4dc8, 2),
            (-8, 27, 0x0dc6, 2),
            (8, 27, 0x4dc6, 2),
        ];
        self.game.set_u16(
            at::CEL_CUR_PTR,
            self.game.get_u16(at::CEL_CUR_PTR).wrapping_add(8),
        );
        self.game.set_u16(
            at::CEL_EXT_CUR_PTR,
            self.game.get_u16(at::CEL_EXT_CUR_PTR).wrapping_add(2),
        );
        let c = self.game.sprite(k).scratch_c();
        if c >= 3 {
            return;
        }
        let i = c as usize * 8;
        self.runtime.draw_multiple(self.game, k, &D[i..i + 8]);
        self.game.set_u16(
            at::CEL_CUR_PTR,
            self.game.get_u16(at::CEL_CUR_PTR).wrapping_add(0x20),
        );
        self.game.set_u16(
            at::CEL_EXT_CUR_PTR,
            self.game.get_u16(at::CEL_EXT_CUR_PTR).wrapping_add(8),
        );
    }

    pub fn sprite_draw_king_helmasaur_legs(&mut self, k: usize, info: &PrepCelCoordsRet) {
        const X: [i8; 4] = [-28, -28, 28, 28];
        const Y: [i8; 4] = [-28, 4, -28, 4];
        const CH: [u8; 4] = [0xa2, 0xa6, 0xa2, 0xa6];
        const FL: [u8; 4] = [0xb, 0xb, 0x4b, 0x4b];
        self.game.set_u16(
            at::CEL_CUR_PTR,
            self.game.get_u16(at::CEL_CUR_PTR).wrapping_add(76),
        );
        self.game.set_u16(
            at::CEL_EXT_CUR_PTR,
            self.game.get_u16(at::CEL_EXT_CUR_PTR).wrapping_add(19),
        );
        let first = crate::cel::current_index(self.game);
        for i in (0..4).rev() {
            let x = info.x.wrapping_add_signed(X[i] as i16) as u8;
            let y = info
                .y
                .wrapping_add_signed(Y[i] as i16)
                .wrapping_add(self.game.boss_helmasaur_leg_frame(i) as u16)
                as u8;
            let f = FL[i] ^ info.flags;
            let entry = first + 2 * (3 - i);
            crate::cel::set_plain(self.game, entry, x, y, CH[i], f, 2);
            crate::cel::set_plain(self.game, entry + 1, x, y.wrapping_add(16), CH[i] + 2, f, 2);
        }
        self.game.set_u8(at::TMP_COUNTER, 0xff);
        if self.game.get_u8(at::SUBMODULE_INDEX) != 0 {
            self.helmasaur_correct_cel_entries(k, 7, 2);
        }
    }

    fn helmasaur_correct_cel_entries(&mut self, k: usize, last: usize, size: u8) {
        let cel_ptr = crate::cel::current_entry(self.game);
        let ext_ptr = crate::cel::current_size(self.game);
        let sprite_x =
            u16::from_le_bytes([self.game.sprite(k).x_low(), self.game.sprite(k).x_high()]);
        let sprite_y =
            u16::from_le_bytes([self.game.sprite(k).y_low(), self.game.sprite(k).y_high()]);
        let scroll_x = sprite_x.wrapping_sub(self.game.get_u16(at::BACK_SCROLL_X)) as u8;
        let scroll_y = sprite_y.wrapping_sub(self.game.get_u16(at::BACK_SCROLL_Y)) as u8;
        for offset in 0..=last {
            let addr = cel_ptr + offset * 4;
            let x = sprite_x
                .wrapping_add((self.game.get_u8(addr).wrapping_sub(scroll_x) as i8) as i16 as u16);
            let y = sprite_y.wrapping_add(
                (self.game.get_u8(addr + 1).wrapping_sub(scroll_y) as i8) as i16 as u16,
            );
            self.game.set_u8(
                ext_ptr + offset,
                size.wrapping_add(u8::from(
                    x.wrapping_sub(self.game.get_u16(at::BACK_SCROLL_X)) >= 0x100,
                )),
            );
            if y.wrapping_add(0x10)
                .wrapping_sub(self.game.get_u16(at::BACK_SCROLL_Y))
                >= 0x100
            {
                self.game.set_u8(addr + 1, 0xf0);
            }
        }
    }

    pub fn king_helmasaur_operate_tail(&mut self, k: usize, info: &PrepCelCoordsRet) {
        const M: [u8; 32] = [
            0xff, 0xf0, 0xe0, 0xd0, 0xc0, 0xb0, 0xa0, 0x90, 0x80, 0x70, 0x60, 0x50, 0x40, 0x30,
            0x20, 0x10, 0xff, 0xf8, 0xf0, 0xe8, 0xe0, 0xd8, 0xd0, 0xc8, 0xbc, 0xb0, 0xa0, 0x90,
            0x70, 0x40, 0x20, 0x10,
        ];
        const MB: [u8; 16] = [
            0xff, 0xf0, 0xe0, 0xd0, 0xc0, 0xb0, 0xa0, 0x90, 0x80, 0x70, 0x60, 0x50, 0x40, 0x30,
            0x20, 0x10,
        ];
        for i in 0..16 {
            let j = i + if self.game.sprite(k).animation_clock() != 0 {
                16
            } else {
                0
            };
            let rs = self
                .game
                .boss_helmasaur_phase()
                .wrapping_add(self.game.boss_helmasaur_velocity());
            let f = ((rs >> 8) as u8).wrapping_sub(1);
            let r6 = ((if (f as i8) < 0 {
                0u16.wrapping_sub(rs)
            } else {
                rs
            }) as u8 as u16
                * M[j] as u16
                >> 8) as u8;
            let angle = (rs & 0xff00)
                | if (f as i8) < 0 {
                    (r6 ^ 0xff) as u16
                } else {
                    r6 as u16
                };
            let r15 = ((self.game.boss_helmasaur_radius() as u16 * MB[i] as u16) >> 8) as u8;
            self.game
                .set_boss_helmasaur_tail_x(i, ganon_sin(angle, r15) as u8);
            self.game.set_boss_helmasaur_tail_y(
                i,
                ganon_sin(angle.wrapping_add(0x80), r15).wrapping_sub(40) as u8,
            );
        }
        let start = self.game.boss_helmasaur_next_tail();
        let cel_ptr = self.game.get_u16(at::CEL_CUR_PTR);
        let first_size = crate::cel::current_size(self.game);
        for i in start..16 {
            let entry = crate::cel::index_of(cel_ptr) + usize::from(i - start);
            crate::cel::set_plain(
                self.game,
                entry,
                info.x
                    .wrapping_add(self.game.boss_helmasaur_tail_x(i as usize) as u16)
                    as u8,
                info.y
                    .wrapping_add(self.game.boss_helmasaur_tail_y(i as usize) as u16)
                    as u8,
                if i == start { 0xe4 } else { 0xac },
                info.flags ^ 0x1b,
                2,
            );
        }
        // The C draw loop writes through a local cel pointer. It leaves the
        // global cursors at the tail's start for the following correction and
        // the eyes, mask, body and legs that use fixed offsets from it.
        let sprite_x =
            u16::from_le_bytes([self.game.sprite(k).x_low(), self.game.sprite(k).x_high()]);
        let sprite_y =
            u16::from_le_bytes([self.game.sprite(k).y_low(), self.game.sprite(k).y_high()]);
        let scroll_x = sprite_x.wrapping_sub(self.game.get_u16(at::BACK_SCROLL_X)) as u8;
        let scroll_y = sprite_y.wrapping_sub(self.game.get_u16(at::BACK_SCROLL_Y)) as u8;
        for offset in 0..=16usize {
            let entry = crate::cel::index_of(cel_ptr) + offset;
            let cel_addr = at::CEL_BUF + entry * 4;
            let x = sprite_x.wrapping_add(
                (self.game.get_u8(cel_addr).wrapping_sub(scroll_x) as i8) as i16 as u16,
            );
            let y = sprite_y.wrapping_add(
                (self.game.get_u8(cel_addr + 1).wrapping_sub(scroll_y) as i8) as i16 as u16,
            );
            let ext_addr = first_size + offset;
            let ext = 2u8;
            self.game.set_u8(
                ext_addr,
                ext.wrapping_add(u8::from(
                    x.wrapping_sub(self.game.get_u16(at::BACK_SCROLL_X)) >= 0x100,
                )),
            );
            if y.wrapping_add(0x10)
                .wrapping_sub(self.game.get_u16(at::BACK_SCROLL_Y))
                >= 0x100
            {
                self.game.set_u8(cel_addr + 1, 0xf0);
            }
        }
        self.game.set_u8(at::TMP_COUNTER, 16);
    }

    pub fn goriya_draw(&mut self, k: usize) {
        const D2: [DrawPiece; 3] = [(10, 4, 0x4077, 0), (-2, 4, 0x0077, 0), (4, 4, 0x0076, 0)];
        const D: [DrawPiece; 32] = [
            (-4, -8, 0x0044, 2),
            (12, -8, 0x4044, 0),
            (-4, 8, 0x0064, 0),
            (4, 0, 0x4054, 2),
            (-4, -8, 0x0044, 2),
            (12, -8, 0x4044, 0),
            (-4, 8, 0x4074, 0),
            (4, 0, 0x4062, 2),
            (-4, -8, 0x0044, 0),
            (4, -8, 0x4044, 2),
            (-4, 0, 0x0062, 2),
            (12, 8, 0x4064, 0),
            (-4, -8, 0x0046, 2),
            (12, -8, 0x4046, 0),
            (-4, 8, 0x0066, 0),
            (4, 0, 0x4056, 2),
            (-4, -8, 0x0046, 2),
            (12, -8, 0x4046, 0),
            (-4, 8, 0x4075, 0),
            (4, 0, 0x406a, 2),
            (-4, -8, 0x0046, 0),
            (4, -8, 0x4046, 2),
            (-4, 0, 0x006a, 2),
            (12, 8, 0x0075, 0),
            (-2, -8, 0x004e, 2),
            (0, 0, 0x006c, 2),
            (-2, -7, 0x004e, 2),
            (0, 0, 0x006e, 2),
            (2, -8, 0x404e, 2),
            (0, 0, 0x406c, 2),
            (2, -7, 0x404e, 2),
            (0, 0, 0x406e, 2),
        ];
        const O: [usize; 11] = [0, 4, 8, 12, 16, 20, 24, 26, 28, 30, 32];
        let d = self.game.sprite(k).scratch_d() as usize;
        if self.game.sprite(k).aux1_delay() != 0 && d != 3 {
            self.runtime.draw_multiple(self.game, k, &D2[d..d + 1]);
        }
        self.game.set_u16(
            at::CEL_CUR_PTR,
            self.game.get_u16(at::CEL_CUR_PTR).wrapping_add(4),
        );
        self.game.set_u16(
            at::CEL_EXT_CUR_PTR,
            self.game.get_u16(at::CEL_EXT_CUR_PTR).wrapping_add(1),
        );
        let g = self.game.sprite(k).graphics() as usize;
        self.runtime.draw_multiple(self.game, k, &D[O[g]..O[g + 1]]);
        self.game
            .set_sprite_flags2(k, self.game.sprite(k).flags2().wrapping_sub(1));
        self.runtime.draw_shadow(self.game, k);
        self.game
            .set_sprite_flags2(k, self.game.sprite(k).flags2().wrapping_add(1));
    }

    pub fn vitreous_spawn_smaller_eyes(&mut self, k: usize) {
        const X: [i8; 13] = [8, 22, -8, -22, 0, 14, 19, 33, 26, -14, -19, -33, -26];
        const Y: [i8; 13] = [-8, -12, -8, -12, 0, -20, -1, -12, -24, -20, -1, -12, -24];
        const G: [u8; 13] = [1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        self.game.set_sprite_scratch_g(k, 9);
        self.game.set_sprite_graphics(k, 4);
        let bx = self.sprite_x(k);
        let by = self.sprite_y(k);
        let _ = self.runtime.spawn_dynamic_ex(self.game, k, 4, 13);
        for j in (1usize..=13).rev() {
            self.game.set_sprite_state(j, 9);
            self.game.set_sprite_kind(j, 0xbe);
            self.runtime.load_properties(self.game, j);
            self.game.set_sprite_floor(j, 0);
            self.set_sprite_x(j, bx.wrapping_add_signed(X[j - 1] as i16));
            self.set_sprite_y(j, by.wrapping_add_signed(Y[j - 1] as i16 + 32));
            self.game
                .set_sprite_scratch_a(j, self.game.sprite(j).x_low());
            self.game
                .set_sprite_scratch_b(j, self.game.sprite(j).x_high());
            self.game
                .set_sprite_scratch_c(j, self.game.sprite(j).y_low());
            self.game
                .set_sprite_scratch_d(j, self.game.sprite(j).y_high());
            self.game.set_sprite_ignore_projectile(j, G[j - 1]);
            self.game.set_sprite_graphics(j, G[j - 1]);
            let r = self.runtime.random_number(self.game);
            self.game
                .set_sprite_subtype2(j, (((j - 1) * 8) as u8).wrapping_add(r));
        }
    }

    pub fn sprite_c0_catfish(&mut self, k: usize) {
        let a = self.game.sprite(k).scratch_a();
        if a & 0x80 != 0 {
            self.sprite_catfish_splash_of_water(k)
        } else if a == 0 {
            self.catfish_big_fish(k)
        } else {
            self.sprite_catfish_quake_medallion(k)
        }
    }

    pub fn sprite_catfish_quake_medallion(&mut self, k: usize) {
        if self.game.sprite(k).z() == 0 {
            self.runtime.draw_water_ripple_with_cel_adjust(self.game, k);
            if self.game.get_u8(at::SUBMODULE_INDEX) == 0
                && self.runtime.check_damage_to_link_same_layer(self.game, k)
            {
                self.game.set_sprite_state(k, 0);
                self.game.set_u8(at::ITEM_RECEIPT_METHOD, 0);
                self.runtime
                    .link_receive_item(self.game, self.game.sprite(k).scratch_a(), 0);
            }
        }
        if self.game.sprite(k).aux3_delay() != 0 {
            self.runtime.cel_allocate_region_c(self.game, 8);
        }
        self.runtime.draw_single_large(self.game, k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        self.runtime.move_xyz(self.game, k);
        self.game
            .set_sprite_velocity_z(k, self.game.sprite(k).velocity_z().wrapping_sub(2));
        if (self.game.sprite(k).z() as i8) < 0 {
            self.game.set_sprite_z(k, 0);
            self.game
                .set_sprite_velocity_x(k, ((self.game.sprite(k).velocity_x() as i8) >> 1) as u8);
            self.game
                .set_sprite_velocity_y(k, ((self.game.sprite(k).velocity_y() as i8) >> 1) as u8);
            let j = self.game.sprite(k).ai_state();
            if j == 4 {
                self.game.set_sprite_velocity_x(k, 0);
                self.game.set_sprite_velocity_y(k, 0);
                self.game.set_sprite_velocity_z(k, 0);
            } else {
                self.game.set_sprite_ai_state(k, j + 1);
                self.game
                    .set_sprite_velocity_z(k, [0x20, 0x10, 8, 0][j as usize]);
                if j < 2
                    && let Some(n) = self.sprite_spawn_water_splash(k)
                {
                    self.game.set_sprite_main_delay(n, 16);
                }
            }
        }
    }

    pub fn catfish_big_fish(&mut self, k: usize) {
        self.great_catfish_draw(k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        match self.game.sprite(k).ai_state() {
            0 => {
                for j in (0usize..16).rev() {
                    if j != k
                        && self.game.sprite(j).state() == 3
                        && self
                            .game
                            .get_u16(at::CUR_SPRITE_X)
                            .wrapping_sub(self.sprite_x(j))
                            .wrapping_add(32)
                            < 64
                        && self
                            .game
                            .get_u16(at::CUR_SPRITE_Y)
                            .wrapping_sub(self.sprite_y(j))
                            .wrapping_add(32)
                            < 64
                    {
                        self.game.set_sprite_ai_state(k, 1);
                        self.game.set_sprite_main_delay(k, 255);
                        return;
                    }
                }
            }
            1 => {
                let j = self.game.sprite(k).main_delay();
                if j == 0 {
                    self.game.set_sprite_ai_state(k, 2);
                    self.game.set_sprite_main_delay(k, 255);
                    self.game.set_u16(at::BG1_X_OFFSET, 0);
                    self.game.set_u8(at::SOUND_EFFECT_AMBIENT, 5);
                    self.game.set_sprite_velocity_z(k, 48);
                    self.game.set_sprite_velocity_x(k, 0);
                    self.catfish_spawn_plop(k);
                } else if j < 0xc0 {
                    if j == 0xbf {
                        self.game.set_u8(at::SOUND_EFFECT_AMBIENT, 7);
                    }
                    self.game
                        .set_u16(at::BG1_X_OFFSET, if j & 1 != 0 { u16::MAX } else { 1 });
                    self.game.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, 1);
                }
            }
            2 => {
                const G: [u8; 16] = [1, 2, 2, 2, 2, 3, 3, 3, 4, 4, 4, 5, 0, 0, 0, 0];
                let s = self.game.sprite(k).subtype2().wrapping_add(1);
                self.game.set_sprite_subtype2(k, s);
                self.runtime.move_xyz(self.game, k);
                let z = self.game.sprite(k).velocity_z().wrapping_sub(2);
                self.game.set_sprite_velocity_z(k, z);
                if z == (-48i8) as u8 {
                    self.catfish_spawn_plop(k);
                }
                if (self.game.sprite(k).z() as i8) < 0 {
                    self.game.set_sprite_z(k, 0);
                    self.game.set_sprite_ai_state(k, 3);
                    self.game.set_sprite_main_delay(k, 255);
                }
                self.game.set_sprite_graphics(k, G[(s >> 2) as usize]);
            }
            3 => {
                const G: [u8; 20] = [0, 6, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 6, 6];
                let j = self.game.sprite(k).main_delay();
                if j == 0 {
                    self.game.set_sprite_state(k, 0);
                } else {
                    if j == 160 || j == 252 || j == 4 {
                        self.sprite_spawn_water_splash(k);
                    } else if j == 10 {
                        self.catfish_spawn_plop(k);
                    } else if j == 96 {
                        self.game.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, 0);
                        self.game.set_u16(
                            at::DIALOGUE_MESSAGE_INDEX,
                            if self.game.get_u8(at::LINK_ITEM_QUAKE_MEDALLION) != 0 {
                                0x12b
                            } else {
                                0x12a
                            },
                        );
                        self.runtime.show_message_minimal(self.game);
                        return;
                    } else if j == 80 {
                        if self.game.get_u8(at::LINK_ITEM_QUAKE_MEDALLION) != 0 {
                            if self.runtime.random_number(self.game) & 1 != 0 {
                                self.sprite_spawn_bomb(k);
                            } else {
                                self.runtime.spawn_fireball(self.game, k);
                            }
                        } else {
                            self.catfish_regurgitate_medallion(k);
                        }
                    }
                    if j < 160 {
                        self.game.set_sprite_graphics(k, G[(j >> 3) as usize]);
                    }
                }
            }
            _ => {}
        }
    }

    pub fn vitreous_draw(&mut self, k: usize) {
        const D: [DrawPiece; 24] = [
            (-8, -8, 0x01c0, 2),
            (8, -8, 0x41c0, 2),
            (-8, 8, 0x01e0, 2),
            (8, 8, 0x41e0, 2),
            (-8, -8, 0x01c8, 2),
            (8, -8, 0x01ca, 2),
            (-8, 8, 0x01e8, 2),
            (8, 8, 0x01ea, 2),
            (-8, -8, 0x41ca, 2),
            (8, -8, 0x41c8, 2),
            (-8, 8, 0x41ea, 2),
            (8, 8, 0x41e8, 2),
            (-8, -8, 0x01c2, 2),
            (8, -8, 0x41c2, 2),
            (-8, 8, 0x01e2, 2),
            (8, 8, 0x41e2, 2),
            (-8, -8, 0x01c4, 2),
            (8, -8, 0x41c4, 2),
            (-8, 8, 0x01e4, 2),
            (8, 8, 0x41e4, 2),
            (-7, -7, 0x01c4, 2),
            (7, -7, 0x41c4, 2),
            (-7, 7, 0x01e4, 2),
            (7, 7, 0x41e4, 2),
        ];
        if self.game.sprite(k).ai_state() == 2 && self.game.sprite(k).state() == 9 {
            self.game.set_u16(at::CEL_CUR_PTR, 0x800);
            self.game.set_u16(at::CEL_EXT_CUR_PTR, 0xa20);
        }
        let i = self.game.sprite(k).graphics() as usize * 4;
        self.runtime.draw_multiple(self.game, k, &D[i..i + 4]);
        if self.game.sprite(k).ai_state() == 2 {
            self.game
                .set_sprite_object_priority(k, self.game.sprite(k).object_priority() & !0xe);
            self.sprite_draw_large_shadow2(k);
        }
    }

    pub fn sprite_bd_vitreous(&mut self, k: usize) {
        if self.game.sprite(k).aux4_delay() != 0 {
            self.game.set_sprite_graphics(k, 3);
        }
        self.vitreous_draw(k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        self.vitreous_set_minions_forth(k);
        self.runtime.check_damage_to_and_from_link(self.game, k);
        match self.game.sprite(k).ai_state() {
            0 => {
                self.game.set_u8(at::GARNISH_OVERWRITE_CURSOR, 0);
                self.game.set_sprite_scratch_f(k, 0);
                self.game
                    .set_sprite_flags3(k, self.game.sprite(k).flags3() | 64);
                if self.game.get_u8(at::FRAME_COUNTER) & 1 == 0 {
                    let a = self.game.sprite(k).scratch_a().wrapping_sub(1);
                    self.game.set_sprite_scratch_a(k, a);
                    if a == 0 {
                        self.game
                            .set_sprite_flags3(k, self.game.sprite(k).flags3() & !0x40);
                        self.game.set_sprite_aux4_delay(k, 16);
                        self.game.set_sprite_ai_state(k, 1);
                        self.game.set_sprite_main_delay(k, 128);
                        if self.game.sprite(k).scratch_g() == 0 {
                            self.game.set_sprite_ai_state(k, 2);
                            self.game.set_sprite_main_delay(k, 64);
                            self.game.set_sprite_ignore_projectile(k, 0);
                            self.game.set_u8(at::SOUND_EFFECT_1, 0x35);
                            return;
                        }
                    }
                }
                self.game.set_sprite_graphics(
                    k,
                    if self.game.get_u8(at::FRAME_COUNTER) & 0x30 != 0 {
                        4
                    } else {
                        5
                    },
                );
            }
            1 => {
                self.game.set_sprite_scratch_f(k, 0);
                let d = self.game.sprite(k).main_delay();
                if d == 0 {
                    const A: [u8; 10] = [0x20, 0x20, 0x20, 0x40, 0x60, 0x80, 0xa0, 0xc0, 0xe0, 0];
                    self.game.set_sprite_aux4_delay(k, 16);
                    self.game.set_sprite_ai_state(k, 0);
                    self.game
                        .set_sprite_scratch_a(k, A[self.game.sprite(k).scratch_g() as usize]);
                } else {
                    self.vitreous_animate(k, d);
                }
            }
            2 => {
                self.vitreous_animate(k, 0x8b);
                if self.runtime.return_if_recoiling(self.game, k) {
                    return;
                }
                if self.game.sprite(k).main_delay() != 0 {
                    let v = [8u8, 248][((self.game.sprite(k).main_delay() & 2) >> 1) as usize];
                    self.game.set_sprite_velocity_x(k, v);
                    self.runtime.move_x(self.game, k);
                } else {
                    self.runtime.move_xyz(self.game, k);
                    self.runtime.check_tile_collision(self.game, k);
                    self.game
                        .set_sprite_velocity_z(k, self.game.sprite(k).velocity_z().wrapping_sub(2));
                    if (self.game.sprite(k).z() as i8) < 0 {
                        self.game.set_sprite_z(k, 0);
                        self.game.set_sprite_velocity_z(k, 32);
                        self.runtime.apply_speed_towards_link(self.game, k, 16);
                        self.runtime.sfx2_with_pan(self.game, k, 0x21);
                    }
                }
            }
            _ => {}
        }
    }

    pub fn sprite_be_vitreous_eye(&mut self, k: usize) {
        const DX: [i8; 4] = [1, 0, -1, 0];
        const DY: [i8; 4] = [0, 1, 0, -1];
        let q = (self.game.sprite(k).subtype2() >> 4 & 3) as usize;
        self.game.set_u16(
            at::CUR_SPRITE_X,
            self.game
                .get_u16(at::CUR_SPRITE_X)
                .wrapping_add_signed(DX[q] as i16),
        );
        self.game.set_u16(
            at::CUR_SPRITE_Y,
            self.game
                .get_u16(at::CUR_SPRITE_Y)
                .wrapping_add_signed(DY[q] as i16),
        );
        self.runtime.draw_single_large(self.game, k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        self.game
            .set_sprite_subtype2(k, self.game.sprite(k).subtype2().wrapping_add(1));
        if self.game.sprite(k).graphics() != 0 {
            return;
        }
        let _ = self.runtime.check_damage_from_link(self.game, k);
        let _ = self.runtime.check_damage_to_link(self.game, k);
        if self.game.sprite(k).scratch_f() == 14 {
            self.game.set_sprite_scratch_f(k, 5);
        }
        match self.game.sprite(k).ai_state() {
            0 => {
                let [xl, xh] = self.game.get_u16(at::LINK_X_COORD).to_le_bytes();
                let [yl, yh] = self.game.get_u16(at::LINK_Y_COORD).to_le_bytes();
                self.game.set_sprite_scratch_g(k, xl);
                self.game.set_sprite_head_direction(k, xh);
                self.game.set_sprite_animation_clock(k, yl);
                self.game.set_sprite_subtype(k, yh);
            }
            1 | 2 => {
                if self.runtime.return_if_recoiling(self.game, k) {
                    return;
                }
                let returning = self.game.sprite(k).ai_state() == 2;
                if ((k as u8) ^ self.game.get_u8(at::FRAME_COUNTER)) & 1 == 0 {
                    let (x, y) = if returning {
                        (
                            u16::from_le_bytes([
                                self.game.sprite(k).scratch_a(),
                                self.game.sprite(k).scratch_b(),
                            ]),
                            u16::from_le_bytes([
                                self.game.sprite(k).scratch_c(),
                                self.game.sprite(k).scratch_d(),
                            ]),
                        )
                    } else {
                        (
                            u16::from_le_bytes([
                                self.game.sprite(k).scratch_g(),
                                self.game.sprite(k).head_direction(),
                            ]),
                            u16::from_le_bytes([
                                self.game.sprite(k).animation_clock(),
                                self.game.sprite(k).subtype(),
                            ]),
                        )
                    };
                    let (xv, yv) = self
                        .runtime
                        .project_speed_towards_location(self.game, k, x, y, 16);
                    self.game.set_sprite_velocity_x(k, xv);
                    self.game.set_sprite_velocity_y(k, yv);
                }
                self.runtime.move_xy(self.game, k);
                let tx = if returning {
                    self.game.sprite(k).scratch_a()
                } else {
                    self.game.sprite(k).scratch_g()
                };
                let ty = if returning {
                    self.game.sprite(k).scratch_c()
                } else {
                    self.game.sprite(k).animation_clock()
                };
                if tx.wrapping_sub(self.game.sprite(k).x_low()).wrapping_add(4) < 8
                    && ty.wrapping_sub(self.game.sprite(k).y_low()).wrapping_add(4) < 8
                {
                    if returning {
                        self.game
                            .set_sprite_x_low(k, self.game.sprite(k).scratch_a());
                        self.game
                            .set_sprite_x_high(k, self.game.sprite(k).scratch_b());
                        self.game
                            .set_sprite_y_low(k, self.game.sprite(k).scratch_c());
                        self.game
                            .set_sprite_y_high(k, self.game.sprite(k).scratch_d());
                        self.game.set_sprite_ai_state(k, 0);
                    } else {
                        self.game.set_sprite_ai_state(k, 2);
                    }
                }
            }
            _ => {}
        }
    }

    pub fn sprite_d5_dig_game_guy(&mut self, k: usize) {
        self.digging_game_guy_draw(k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        self.runtime.behave_as_barrier(self.game, k);
        self.runtime.move_xy(self.game, k);
        self.game.set_sprite_velocity_x(k, 0);
        match self.game.sprite(k).ai_state() {
            0 => {
                if self.game.sprite(k).y_low().wrapping_add(7) < self.game.get_u8(at::LINK_Y_COORD)
                    && self.runtime.direction_to_face_link(self.game, k) == 2
                {
                    if self.game.get_u8(at::FOLLOWER_INDICATOR) == 0 {
                        if self.runtime.show_solicited_message(self.game, k, 0x187) & 0x100 != 0 {
                            self.game.set_sprite_ai_state(k, 1);
                        }
                    } else {
                        self.runtime.show_solicited_message(self.game, k, 0x18c);
                    }
                }
            }
            1 => {
                if self.game.get_u8(at::CHOICE_IN_MULTISELECT_BOX) == 0
                    && self.game.amount(Amount::Money) >= 80
                {
                    self.game.add_amount(Amount::Money, -80);
                    self.runtime.show_message_unconditional(self.game, 0x188);
                    self.game.set_sprite_ai_state(k, 2);
                    self.game.set_sprite_graphics(k, 1);
                    self.game.set_sprite_main_delay(k, 80);
                    self.game.set_u8(at::BEAMOS_X_HI, 0);
                    self.game.set_u8(at::BEAMOS_X_HI + 1, 0);
                    self.game.set_sprite_aux1_delay(k, 5);
                    self.runtime
                        .initialize_secondary_item_minigame(self.game, 1);
                    self.game.set_u8(at::MUSIC_CONTROL, 14);
                } else {
                    self.runtime.show_message_unconditional(self.game, 0x189);
                    self.game.set_sprite_ai_state(k, 0);
                }
            }
            2 => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 3);
                    self.game.set_sprite_graphics(k, 1);
                } else if self.game.sprite(k).aux1_delay() == 0 {
                    let g = self.game.sprite(k).graphics() ^ 3;
                    self.game.set_sprite_graphics(k, g);
                    if g & 1 != 0 {
                        self.game.set_sprite_velocity_x(k, (-16i8) as u8);
                    }
                    self.game.set_sprite_aux1_delay(k, 5);
                }
            }
            3 => {
                self.game.set_sprite_ai_state(k, 4);
                self.game.set_u8(at::SUPER_BOMB_INDICATOR_UNK1, 0);
                self.game.set_u8(at::SUPER_BOMB_INDICATOR_UNK2, 30);
            }
            4 => {
                if (self.game.get_u8(at::SUPER_BOMB_INDICATOR_UNK2) as i8) > 0
                    || self.game.get_u8(at::LINK_POSITION_MODE) & 1 != 0
                {
                    return;
                }
                self.game.set_u8(at::MUSIC_CONTROL, 9);
                self.game.set_sprite_ai_state(k, 5);
                self.game.set_u8(at::IS_ARCHER_OR_SHOVEL_GAME, 0);
                self.game.set_u16(at::DIALOGUE_MESSAGE_INDEX, 0x18a);
                self.runtime.show_message_minimal(self.game);
                self.game.set_u8(at::SUPER_BOMB_INDICATOR_UNK2, 254);
            }
            5 => {
                self.runtime.show_solicited_message(self.game, k, 0x18b);
            }
            _ => {}
        }
    }

    pub fn sprite_aa_pikit(&mut self, k: usize) {
        const G: [u8; 24] = [
            2, 2, 2, 2, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 2, 2, 2, 2,
        ];
        const O: [i8; 72] = [
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 12, 16, 24, 32, 32, 24, 16, 12, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, -12, -16, -24, -32, -32, -24, -16, -12, 0, 0, 0, 0, 0, 0, 0, 0,
        ];
        const T0: [usize; 8] = [24, 24, 0, 48, 48, 48, 0, 24];
        const T1: [usize; 8] = [0, 24, 24, 24, 0, 48, 48, 48];
        self.runtime.pikit_draw(self.game, k);
        if self.runtime.return_if_inactive(self.game, k)
            || self.runtime.return_if_recoiling(self.game, k)
        {
            return;
        }
        self.runtime.check_damage_to_and_from_link(self.game, k);
        match self.game.sprite(k).ai_state() {
            0 => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 1);
                    let c = self.game.sprite(k).scratch_c().wrapping_add(1);
                    self.game.set_sprite_scratch_c(k, c);
                    let j = if c == 4 {
                        self.game.set_sprite_scratch_c(k, 0);
                        self.runtime.direction_to_face_link(self.game, k)
                    } else {
                        self.runtime.random_number(self.game) & 3
                    };
                    self.game
                        .set_sprite_velocity_x(k, [16u8, 240, 0, 0][j as usize]);
                    self.game
                        .set_sprite_velocity_y(k, [0u8, 0, 16, 240][j as usize]);
                    let r = self.runtime.random_number(self.game);
                    self.game.set_sprite_velocity_z(k, (r & 7) + 19);
                }
                let s = self.game.sprite(k).subtype2().wrapping_add(1);
                self.game.set_sprite_subtype2(k, s);
                self.game.set_sprite_graphics(k, s >> 3 & 1);
            }
            1 => {
                self.runtime.move_xyz(self.game, k);
                self.runtime.check_tile_collision(self.game, k);
                self.game
                    .set_sprite_velocity_z(k, self.game.sprite(k).velocity_z().wrapping_sub(2));
                if (self.game.sprite(k).z() as i8) < 0 {
                    self.game.set_sprite_z(k, 0);
                    self.game.set_sprite_velocity_z(k, 0);
                    // Sprite_DirectionToFaceLink supplies the low-byte deltas
                    // used by C's proximity test.  Its Y delta includes the
                    // player's +8 origin adjustment and the sprite Z height.
                    // Calling the route also preserves tmp_counter.
                    let _ = self.runtime.direction_to_face_link(self.game, k);
                    let sprite_x = u16::from(self.game.sprite(k).x_low())
                        | (u16::from(self.game.sprite(k).x_high()) << 8);
                    let dx = self.game.get_u16(at::LINK_X_COORD).wrapping_sub(sprite_x) as u8;
                    let dy = self
                        .game
                        .get_u8(at::LINK_Y_COORD)
                        .wrapping_add(8)
                        .wrapping_add(self.game.sprite(k).z())
                        .wrapping_sub(self.game.sprite(k).y_low());
                    if dx.wrapping_add(48) < 96 && dy.wrapping_add(48) < 96 {
                        self.game.set_sprite_ai_state(k, 2);
                        let (xv, yv) = self.runtime.project_speed_towards_link(self.game, k, 31);
                        self.game.set_sprite_scratch_d(
                            k,
                            self.runtime.convert_velocity_to_angle(xv, yv) >> 1,
                        );
                        self.game.set_sprite_main_delay(k, 95);
                        return;
                    }
                    self.game.set_sprite_ai_state(k, 0);
                    self.game.set_sprite_main_delay(k, 16);
                }
                let s = self.game.sprite(k).subtype2().wrapping_add(1);
                self.game.set_sprite_subtype2(k, s);
                self.game.set_sprite_graphics(k, s >> 3 & 1);
            }
            2 => {
                let mut j = self.game.sprite(k).main_delay();
                if j == 0 {
                    self.game.set_sprite_ai_state(k, 0);
                    self.game.set_sprite_main_delay(k, 16);
                    self.game.set_sprite_scratch_a(k, 0);
                    self.game.set_sprite_scratch_b(k, 0);
                    self.game.set_sprite_scratch_g(k, 0);
                    return;
                }
                j >>= 2;
                self.game.set_sprite_graphics(k, G[j as usize]);
                let d = self.game.sprite(k).scratch_d() as usize;
                let xo = O[j as usize + T0[d]];
                let yo = O[j as usize + T1[d]];
                self.game.set_sprite_scratch_a(k, xo as u8);
                self.game.set_sprite_scratch_b(k, yo as u8);
                if self.game.sprite(k).scratch_g() == 0
                    && self
                        .game
                        .get_u16(at::CUR_SPRITE_X)
                        .wrapping_add_signed(xo as i16)
                        .wrapping_sub(self.game.get_u16(at::LINK_X_COORD))
                        .wrapping_add(12)
                        < 24
                    && self
                        .game
                        .get_u16(at::CUR_SPRITE_Y)
                        .wrapping_add_signed(yo as i16)
                        .wrapping_sub(self.game.get_u16(at::LINK_Y_COORD))
                        .wrapping_add(12)
                        < 32
                    && self.game.sprite(k).main_delay() < 46
                {
                    let p = self.runtime.calculate_sfx_pan(self.game, k);
                    self.game.set_u8(at::SOUND_EFFECT_1, p | 0x26);
                    let item = (self.runtime.random_number(self.game) & 3) + 1;
                    self.game.set_sprite_scratch_e(k, item);
                    self.game.set_sprite_scratch_g(k, item);
                    let addr = match item {
                        1 => at::LINK_ITEM_BOMBS,
                        2 => at::LINK_NUM_ARROWS,
                        3 => at::LINK_RUPEES_GOAL,
                        _ => at::LINK_SHIELD_TYPE,
                    };
                    if item == 4 {
                        // The shield is remembered on the Pikit so its stolen-item
                        // draw uses the right palette, then removed wholesale from
                        // Link.  Level 3 is intentionally immune to theft.
                        let shield = self.game.get_u8(addr);
                        self.game.set_sprite_subtype(k, shield);
                        if shield != 0 && shield != 3 {
                            self.game.set_u8(addr, 0);
                        } else {
                            self.game.set_sprite_scratch_g(k, 0);
                        }
                    } else if self.game.limits().is_some() {
                        let stolen = [Amount::Bombs, Amount::Arrows, Amount::Money];
                        let stolen = stolen[usize::from(item - 1)];
                        if self.game.amount(stolen) == 0 {
                            self.game.set_sprite_scratch_g(k, 0);
                        }
                        self.game.add_amount(stolen, -1);
                    } else if self.game.get_u8(addr) != 0 {
                        self.game
                            .set_u8(addr, self.game.get_u8(addr).wrapping_sub(1));
                    } else {
                        self.game.set_sprite_scratch_g(k, 0);
                    }
                }
            }
            _ => {}
        }
    }

    pub fn sprite_a8_green_zirro(&mut self, k: usize) {
        const G: [u8; 4] = [9, 10, 8, 7];
        self.game.set_sprite_object_priority(k, 0x30);
        if self.game.sprite(k).scratch_a() != 0 {
            if self.game.sprite(k).ai_state() == 0 {
                self.runtime.draw_single_small(self.game, k);
                if self.runtime.return_if_inactive(self.game, k) {
                    return;
                }
                self.runtime.move_xy(self.game, k);
                self.runtime.move_z(self.game, k);
                self.game
                    .set_sprite_velocity_z(k, self.game.sprite(k).velocity_z().wrapping_sub(2));
                if (self.game.sprite(k).z() as i8) < 0 {
                    self.game.set_sprite_z(k, 0);
                    self.game.set_sprite_ai_state(k, 1);
                    self.game.set_sprite_main_delay(k, 19);
                    self.game
                        .set_sprite_flags2(k, self.game.sprite(k).flags2().wrapping_add(1));
                    self.runtime.sfx2_with_pan(self.game, k, 0xc);
                }
            } else if self.game.sprite(k).ai_state() == 1 {
                self.runtime.draw_zirro_bomb(self.game, k);
                if self.runtime.return_if_inactive(self.game, k) {
                    return;
                }
                if self.game.get_u8(at::FRAME_COUNTER) & 3 == 0 {
                    self.game
                        .set_sprite_main_delay(k, self.game.sprite(k).main_delay().wrapping_add(1));
                }
                let _ = self.runtime.check_damage_to_link(self.game, k);
            }
            return;
        }
        if self.game.sprite(k).aux1_delay() != 0 {
            self.game
                .set_sprite_graphics(k, G[self.game.sprite(k).scratch_d() as usize]);
        }
        self.game
            .set_sprite_object_priority(k, self.game.sprite(k).object_priority() | 0x30);
        self.runtime.bomber_draw(self.game, k);
        if self.runtime.return_if_inactive(self.game, k)
            || self.runtime.return_if_recoiling(self.game, k)
        {
            return;
        }
        if self.game.sprite(k).aux1_delay() == 8 {
            self.runtime.zirro_drop_bomb(self.game, k);
        }
        self.runtime.check_damage_to_and_from_link(self.game, k);
        if self.game.get_u8(at::FRAME_COUNTER) & 1 == 0 {
            let j = self.game.sprite(k).scratch_g() & 1;
            let z = self
                .game
                .sprite(k)
                .velocity_z()
                .wrapping_add(if j != 0 { 255 } else { 1 });
            self.game.set_sprite_velocity_z(k, z);
            if z == if j != 0 { 248 } else { 8 } {
                self.game
                    .set_sprite_scratch_g(k, self.game.sprite(k).scratch_g().wrapping_add(1));
            }
        }
        self.runtime.move_z(self.game, k);
        // The height counts too, as it does for everyone else.
        let (dx, dy) = self
            .runtime
            .direction_to_face_link_with_differences(self.game, k);
        if dx.wrapping_add(40) < 80
            && dy.wrapping_add(40) < 80
            && self.game.get_u8(at::PLAYER_CEL_Y_OFFSET) != 0x80
            && (self.game.get_u8(at::LINK_IS_RUNNING) != 0
                || (self.game.get_u8(at::BUTTON_B_FRAMES).wrapping_sub(9) as i8) < 0)
        {
            let (x, y) = self.runtime.project_speed_towards_link(self.game, k, 0x30);
            self.game.set_sprite_velocity_x(k, 0u8.wrapping_sub(x));
            self.game.set_sprite_velocity_y(k, 0u8.wrapping_sub(y));
            self.game.set_sprite_main_delay(k, 8);
            self.game.set_sprite_ai_state(k, 2);
        }
        let state = self.game.sprite(k).ai_state();
        // The C switch reaches `set_dir` from every state-0/state-2 path and
        // only from the non-expired state-1 path.  In particular, state 1
        // transitioning back to state 0 must not advance `sprite_subtype2`.
        let mut set_dir = matches!(state, 0 | 2);
        if state == 0 && self.game.sprite(k).main_delay() == 0 {
            const XV: [i8; 8] = [16, 12, 0, -12, -16, -12, 0, 12];
            const YV: [i8; 8] = [0, 12, 16, 12, 0, -12, -16, -12];
            const T: [u8; 4] = [0, 4, 2, 6];
            self.game.set_sprite_ai_state(k, 1);
            let b = self.game.sprite(k).scratch_b().wrapping_add(1);
            self.game.set_sprite_scratch_b(k, b);
            let i = if b == 3 {
                self.game.set_sprite_scratch_b(k, 0);
                self.game.set_sprite_main_delay(k, 48);
                T[self.runtime.direction_to_face_link(self.game, k) as usize]
            } else {
                let r = self.runtime.random_number(self.game);
                self.game.set_sprite_main_delay(k, (r & 0x1f) | 0x20);
                r & 7
            };
            self.game.set_sprite_velocity_x(k, XV[i as usize] as u8);
            self.game.set_sprite_velocity_y(k, YV[i as usize] as u8);
        } else if state == 1 {
            if self.game.sprite(k).main_delay() == 0 {
                set_dir = false;
                self.game.set_sprite_ai_state(k, 0);
                self.game.set_sprite_main_delay(k, 10);
                if self.game.sprite(k).kind() == 0xa8 {
                    self.game.set_sprite_aux1_delay(k, 16);
                }
            } else {
                set_dir = true;
                self.runtime.move_xy(self.game, k);
            }
        } else if state == 2 {
            if self.game.sprite(k).main_delay() == 0 {
                self.game.set_sprite_ai_state(k, 0);
            }
            self.game
                .set_sprite_subtype2(k, self.game.sprite(k).subtype2().wrapping_add(2));
            self.runtime.move_xy(self.game, k);
        }
        if set_dir {
            let d = self.runtime.direction_to_face_link(self.game, k);
            self.game.set_sprite_scratch_d(k, d);
            let s = self.game.sprite(k).subtype2().wrapping_add(1);
            self.game.set_sprite_subtype2(k, s);
            self.game.set_sprite_graphics(k, d << 1 | (s >> 3 & 1));
        }
    }

    pub fn moldorm_draw(&mut self, k: usize) {
        const X: [i8; 16] = [11, 10, 9, 6, 3, 0, -2, -3, -4, -3, -2, 1, 4, 7, 9, 10];
        const Y: [i8; 16] = [4, 6, 9, 10, 11, 10, 9, 6, 3, 0, -2, -3, -4, -3, -2, 1];
        const CH: [u8; 3] = [0x5d, 0x62, 0x60];
        const XY: [i8; 3] = [4, 0, 0];
        const BIG: [u8; 3] = [0, 2, 2];
        const OFF: [u8; 3] = [21, 26, 0];
        let Some((_, _, flags)) = self.runtime.prep_cel_or_double_ret(self.game, k) else {
            return;
        };
        // The compact runtime return loses the high coordinate bits. C's
        // SetCelHelper0 needs them when the head straddles the screen edge.
        let x = u16::from_le_bytes([self.game.sprite(k).x_low(), self.game.sprite(k).x_high()])
            .wrapping_sub(self.game.get_u16(at::BACK_SCROLL_X));
        let y = u16::from_le_bytes([self.game.sprite(k).y_low(), self.game.sprite(k).y_high()])
            .wrapping_sub(self.game.get_u16(at::BACK_SCROLL_Y))
            .wrapping_sub(u16::from(self.game.sprite(k).z()));
        let cel_entry = crate::cel::current_index(self.game);
        let mut base = self.game.sprite(k).scratch_d().wrapping_sub(1);
        for piece in 0..2 {
            crate::cel::set_helper0(
                self.game,
                cel_entry + piece,
                x.wrapping_add_signed(i16::from(X[(base & 15) as usize])),
                y.wrapping_add_signed(i16::from(Y[(base & 15) as usize])),
                0x4d,
                flags,
                0,
            );
            base = base.wrapping_add(2);
        }
        self.game.set_u16(
            at::CEL_CUR_PTR,
            self.game.get_u16(at::CEL_CUR_PTR).wrapping_add(8),
        );
        self.game.set_u16(
            at::CEL_EXT_CUR_PTR,
            self.game.get_u16(at::CEL_EXT_CUR_PTR).wrapping_add(2),
        );
        let j = (self.game.sprite(k).subtype2() & 0x1f) as usize + k * 32;
        self.game
            .set_u8(at::MOLDORM_X_LO + j, self.game.sprite(k).x_low());
        self.game
            .set_u8(at::MOLDORM_X_HI + j, self.game.sprite(k).x_high());
        self.game
            .set_u8(at::MOLDORM_Y_LO + j, self.game.sprite(k).y_low());
        self.game
            .set_u8(at::MOLDORM_Y_HI + j, self.game.sprite(k).y_high());
        for (piece, i) in (0..3).rev().enumerate() {
            let j = (self.game.sprite(k).subtype2().wrapping_add(OFF[i]) & 0x1f) as usize + k * 32;
            let xx = u16::from_le_bytes([
                self.game.get_u8(at::MOLDORM_X_LO + j),
                self.game.get_u8(at::MOLDORM_X_HI + j),
            ])
            .wrapping_sub(self.game.get_u16(at::BACK_SCROLL_X))
            .wrapping_add_signed(XY[i] as i16);
            let yy = u16::from_le_bytes([
                self.game.get_u8(at::MOLDORM_Y_LO + j),
                self.game.get_u8(at::MOLDORM_Y_HI + j),
            ])
            .wrapping_sub(self.game.get_u16(at::BACK_SCROLL_Y))
            .wrapping_add_signed(XY[i] as i16);
            crate::cel::set_helper0(
                self.game,
                cel_entry + 2 + piece,
                xx,
                yy,
                CH[i],
                flags,
                BIG[i],
            );
        }
    }

    pub fn giant_moldorm_draw(&mut self, k: usize) {
        let Some((x, y, flags)) = self.runtime.prep_cel_or_double_ret_wide(self.game, k) else {
            return;
        };
        let info = PrepCelCoordsRet { x, y, r4: 0, flags };
        self.game.set_sprite_cel_flags(k, 11);
        self.sprite_draw_moldorm_eyeballs(k, &info);
        self.game.set_u16(
            at::CEL_CUR_PTR,
            self.game.get_u16(at::CEL_CUR_PTR).wrapping_add(8),
        );
        self.game.set_u16(
            at::CEL_EXT_CUR_PTR,
            self.game.get_u16(at::CEL_EXT_CUR_PTR).wrapping_add(2),
        );
        let j = (self.game.sprite(k).subtype2() & 0x7f) as usize;
        self.game
            .set_u8(at::MOLDORM_X_LO + j, self.game.sprite(k).x_low());
        self.game
            .set_u8(at::MOLDORM_X_HI + j, self.game.sprite(k).x_high());
        self.game
            .set_u8(at::MOLDORM_Y_LO + j, self.game.sprite(k).y_low());
        self.game
            .set_u8(at::MOLDORM_Y_HI + j, self.game.sprite(k).y_high());
        self.sprite_draw_moldorm_head(k);
        if self.game.sprite(k).scratch_b() < 4 {
            self.runtime.giant_moldorm_draw_segment_ab(self.game, k, 16);
            if self.game.sprite(k).scratch_b() < 3 {
                self.runtime.giant_moldorm_draw_segment_ab(self.game, k, 28);
                if self.game.sprite(k).scratch_b() < 2 {
                    self.sprite_draw_moldorm_segment_c(k);
                    if self.game.sprite(k).scratch_b() == 0 {
                        self.moldorm_handle_tail(k);
                    }
                }
            }
        }
        self.giant_moldorm_incremental_segment_explosion(k);
        self.runtime.get_16bit_coords(self.game, k);
    }

    pub fn sprite_cutscene_agahnim_zelda(&mut self, k: usize) {
        const D: [DrawPiece; 4] = [
            (-4, 0, 0x0103, 2),
            (4, 0, 0x0104, 2),
            (-4, 0, 0x0100, 2),
            (4, 0, 0x0101, 2),
        ];
        let j = self.game.sprite(k).main_delay();
        if j != 0 {
            self.sprite_draw_altar_zelda_warp(k);
            if j == 1 {
                self.game.set_sprite_state(k, 0);
            }
            if j < 12 {
                return;
            }
        }
        self.runtime.cel_allocate_region_a(self.game, 8);
        let i = self.game.sprite(k).graphics() as usize * 2;
        self.runtime.draw_multiple(self.game, k, &D[i..i + 2]);
        let info = self.runtime.last_draw_info();
        self.altar_zelda_draw_body(k, &info);
    }

    pub fn altar_zelda_draw_body(&mut self, k: usize, info: &PrepCelCoordsRet) {
        const XO: [u8; 16] = [4, 4, 3, 3, 2, 2, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0];
        self.runtime.cel_allocate_region_a(self.game, 8);
        let z = self.game.sprite(k).z().min(31);
        let x = XO[(z >> 1) as usize];
        let y = self
            .sprite_y(k)
            .wrapping_sub(self.game.get_u16(at::BACK_SCROLL_Y));
        let entry = crate::cel::current_index(self.game);
        crate::cel::set_helper0(
            self.game,
            entry,
            info.x.wrapping_add(x as u16),
            y.wrapping_add(7),
            0x6c,
            0x24,
            2,
        );
        crate::cel::set_helper0(
            self.game,
            entry + 1,
            info.x.wrapping_sub(x as u16),
            y.wrapping_add(7),
            0x6c,
            0x24,
            2,
        );
    }

    pub fn sprite_draw_altar_zelda_warp(&mut self, k: usize) {
        const D: [DrawPiece; 10] = [
            (4, 4, 0x0480, 0),
            (4, 4, 0x0480, 0),
            (4, 4, 0x04b7, 0),
            (4, 4, 0x04b7, 0),
            (-6, 0, 0x0524, 2),
            (6, 0, 0x4524, 2),
            (-8, 0, 0x0524, 2),
            (8, 0, 0x4524, 2),
            (0, 0, 0x05c6, 2),
            (0, 0, 0x05c6, 2),
        ];
        self.runtime.cel_allocate_region_a(self.game, 8);
        let i = (self.game.sprite(k).main_delay() >> 2) as usize * 2;
        self.runtime.draw_multiple(self.game, k, &D[i..i + 2]);
    }

    pub fn helmasaur_king_check_mask_damage_from_hammer(&mut self, k: usize) {
        if self.game.sprite(k).scratch_c() >= 3
            || self.game.get_u8(at::LINK_ITEM_IN_HAND) & 10 == 0
            || self.game.get_u8(at::PLAYER_CEL_Y_OFFSET) == 0x80
        {
            return;
        }
        if !self.runtime.helmasaur_hammer_overlap(self.game, k) {
            return;
        }
        self.game
            .set_sprite_health(k, self.game.sprite(k).health().wrapping_sub(1));
        self.game.set_u8(at::SOUND_EFFECT_2, 0x21);
        let (x, y) = self.runtime.project_speed_towards_link(self.game, k, 0x30);
        self.game.set_u8(at::LINK_ACTUAL_VEL_Y, y);
        self.game.set_u8(at::LINK_ACTUAL_VEL_X, x);
        self.game.set_u8(at::LINK_INCAPACITATED_TIMER, 8);
        if self.game.get_u8(at::REPULSESPARK_TIMER) == 0 {
            self.game.set_u8(at::REPULSESPARK_X_LO, y);
            self.game.set_u8(at::REPULSESPARK_Y_LO, x);
            self.game.set_u8(at::REPULSESPARK_TIMER, 5);
        }
        self.runtime.sfx2_with_pan(self.game, k, 5);
    }

    pub fn king_helmasaur_check_bomb_damage(&mut self, k: usize, j: usize) {
        if self.runtime.helmasaur_bomb_overlap(self.game, k, j) {
            self.game.set_u8(
                at::ANCILLA_X_VEL + j,
                0u8.wrapping_sub(self.game.get_u8(at::ANCILLA_X_VEL + j)),
            );
            self.game.set_u8(
                at::ANCILLA_Y_VEL + j,
                ((0i8.wrapping_sub(self.game.get_u8(at::ANCILLA_Y_VEL + j) as i8)) >> 1) as u8,
            );
            self.game.set_sprite_aux4_delay(k, 32);
            self.game.set_u8(at::REPULSESPARK_TIMER, 5);
            self.game.set_u8(
                at::REPULSESPARK_X_LO,
                self.game.get_u8(at::ANCILLA_X_LO + j),
            );
            self.game.set_u8(
                at::REPULSESPARK_Y_LO,
                self.game
                    .get_u8(at::ANCILLA_Y_LO + j)
                    .wrapping_sub(self.game.get_u8(at::ANCILLA_Z + j)),
            );
            self.game.set_u8(at::SOUND_EFFECT_1, 5);
        }
    }

    pub fn sprite_trinexx_final_phase(&mut self, k: usize) {
        const G3: [u8; 8] = [6, 7, 0, 1, 2, 3, 4, 5];
        const G: [u8; 8] = [7, 7, 1, 1, 3, 3, 5, 5];
        const XV: [i8; 4] = [0, -31, 0, 31];
        const YV: [i8; 4] = [31, 0, -31, 0];
        let j = (self.runtime.convert_velocity_to_angle(
            self.game.sprite(k).velocity_x(),
            self.game.sprite(k).velocity_y(),
        ) >> 1) as usize;
        let gfx = G3[j];
        self.game.set_sprite_graphics(
            k,
            if self.game.sprite(k).aux1_delay() != 0 {
                G[gfx as usize]
            } else {
                gfx
            },
        );
        self.sprite_trinexx_d_draw(k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        if (self.game.sprite(k).ai_state() as i8) < 0 {
            let t = self.game.sprite(k).main_delay();
            self.game.set_sprite_hit_timer(k, t | 0xe0);
            if t == 0 {
                self.game.set_sprite_main_delay(k, 12);
                if self.game.sprite(k).animation_clock() == 0 {
                    self.game.set_sprite_hit_timer(k, 255);
                    self.sprite_schedule_boss_for_death(k);
                } else {
                    self.game.set_sprite_animation_clock(
                        k,
                        self.game.sprite(k).animation_clock().wrapping_sub(1),
                    );
                    self.sprite_make_boss_explosion(k);
                }
            }
            return;
        }
        if self.game.get_u8(at::FRAME_COUNTER) & 7 == 0 {
            self.runtime.sfx3_with_pan(self.game, k, 0x31);
        }
        let s = self.game.sprite(k).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(k, s);
        let q = (s & 0x7f) as usize;
        self.game
            .set_u8(at::MOLDORM_X_LO + q, self.game.sprite(k).x_low());
        self.game
            .set_u8(at::MOLDORM_Y_LO + q, self.game.sprite(k).y_low());
        self.game
            .set_u8(at::MOLDORM_X_HI + q, self.game.sprite(k).x_high());
        self.game
            .set_u8(at::MOLDORM_Y_HI + q, self.game.sprite(k).y_high());
        if self.game.sprite(k).scratch_f() == 14 {
            self.game.set_sprite_scratch_f(k, 8);
            if self.game.sprite(k).ai_state() == 0 {
                self.game.set_sprite_ai_state(k, 2);
            }
        }
        self.runtime.move_xy(self.game, k);
        self.runtime.check_damage_to_and_from_link(self.game, k);
        if self.game.sprite(k).ai_state() == 0 {
            let a = self.game.sprite(k).scratch_a().wrapping_sub(1);
            self.game.set_sprite_scratch_a(k, a);
            if a == 0 {
                self.game.set_sprite_ai_state(k, 1);
                self.game.set_sprite_main_delay(k, 192);
            }
            self.runtime.get_16bit_coords(self.game, k);
            if self.runtime.check_tile_collision(self.game, k) {
                self.game
                    .set_sprite_scratch_d(k, self.game.sprite(k).scratch_d().wrapping_add(1) & 3);
                self.game.set_sprite_aux1_delay(k, 8);
            }
            let d = self.game.sprite(k).scratch_d() as usize;
            self.game.set_sprite_velocity_x(k, XV[d] as u8);
            self.game.set_sprite_velocity_y(k, YV[d] as u8);
        } else if self.game.sprite(k).ai_state() == 1
            && self.game.get_u8(at::FRAME_COUNTER) & 1 == 0
        {
            let (x, y) = self.runtime.project_speed_towards_link(self.game, k, 31);
            self.runtime.approach_target_speed(self.game, k, x, y);
        }
    }
    pub fn sprite_trinexx_d_draw(&mut self, k: usize) {
        const HP: [u8; 24] = [
            8, 12, 16, 24, 32, 40, 48, 52, 56, 60, 64, 68, 72, 76, 80, 84, 88, 92, 96, 100, 104,
            108, 112, 116,
        ];
        const G: [u8; 24] = [
            2, 2, 2, 3, 3, 3, 2, 2, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ];
        const OO: [u16; 24] = [
            16, 4, 4, 4, 16, 16, 16, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4,
        ];
        self.game
            .set_sprite_object_priority(k, self.game.sprite(k).object_priority() | 0x30);
        let info = PrepCelCoordsRet {
            x: self.game.get_u16(at::CUR_SPRITE_X),
            y: self.game.get_u16(at::CUR_SPRITE_Y),
            r4: 0,
            flags: self.game.sprite(k).cel_flags(),
        };
        self.sprite_draw_trinexx_rock_head(k, &info);
        for i in 0..self.game.sprite(k).animation_clock() as usize {
            let j = (self.game.sprite(k).subtype2().wrapping_sub(HP[i]) & 0x7f) as usize;
            self.game.set_u16(
                at::CUR_SPRITE_X,
                u16::from_le_bytes([
                    self.game.get_u8(at::MOLDORM_X_LO + j),
                    self.game.get_u8(at::MOLDORM_X_HI + j),
                ]),
            );
            self.game.set_u16(
                at::CUR_SPRITE_Y,
                u16::from_le_bytes([
                    self.game.get_u8(at::MOLDORM_Y_LO + j),
                    self.game.get_u8(at::MOLDORM_Y_HI + j),
                ]),
            );
            if self
                .game
                .get_u16(at::LINK_X_COORD)
                .wrapping_sub(self.game.get_u16(at::CUR_SPRITE_X))
                .wrapping_add(8)
                < 16
                && self
                    .game
                    .get_u16(at::LINK_Y_COORD)
                    .wrapping_sub(self.game.get_u16(at::CUR_SPRITE_Y))
                    .wrapping_add(16)
                    < 16
                && (self.game.sprite(k).ai_state() as i8) >= 0
                && (self.game.get_u8(at::COUNTDOWN_FOR_BLINK)
                    | self.game.get_u8(at::LINK_DISABLE_SPRITE_DAMAGE)
                    | self.game.get_u8(at::SUBMODULE_INDEX)
                    | self.game.get_u8(at::FLAG_UNK1))
                    == 0
            {
                self.game.set_u8(at::LINK_AUXILIARY_STATE, 1);
                self.game.set_u8(at::LINK_GIVE_DAMAGE, 8);
                self.game.set_u8(at::LINK_INCAPACITATED_TIMER, 16);
                self.game.set_u8(
                    at::LINK_ACTUAL_VEL_X,
                    self.game.get_u8(at::LINK_ACTUAL_VEL_X) ^ 255,
                );
                self.game.set_u8(
                    at::LINK_ACTUAL_VEL_Y,
                    self.game.get_u8(at::LINK_ACTUAL_VEL_Y) ^ 255,
                );
            }
            self.game.set_u16(
                at::CEL_CUR_PTR,
                self.game.get_u16(at::CEL_CUR_PTR).wrapping_add(OO[i]),
            );
            self.game.set_u16(
                at::CEL_EXT_CUR_PTR,
                self.game
                    .get_u16(at::CEL_EXT_CUR_PTR)
                    .wrapping_add(OO[i] >> 2),
            );
            self.game.set_sprite_cel_flags(k, 1);
            if i == 4 && self.game.sprite(k).ai_state() != 0 {
                self.sprite_trinexx_check_damage_to_flashing_segment(k);
                self.game.set_sprite_cel_flags(
                    k,
                    (self.game.sprite(k).subtype2() & 6) ^ self.game.sprite(k).cel_flags(),
                );
            }
            self.game.set_sprite_graphics(k, G[i]);
            if G[i] != 3 {
                self.runtime.draw_single_large(self.game, k);
            } else {
                self.game.set_sprite_graphics(k, 8);
                self.sprite_draw_trinexx_rock_head(k, &info);
            }
        }
        self.game
            .set_u8(at::CHARACTER_TEMP, self.game.sprite(k).animation_clock());
    }
    pub fn sprite_trinexx_check_damage_to_flashing_segment(&mut self, k: usize) {
        let x = self.sprite_x(k);
        let y = self.sprite_y(k);
        self.set_sprite_x(k, self.game.get_u16(at::CUR_SPRITE_X));
        self.set_sprite_y(k, self.game.get_u16(at::CUR_SPRITE_Y));
        self.game.set_sprite_deflection_bits(k, 0x80);
        self.game.set_sprite_flags3(k, 0);
        let _ = self.runtime.check_damage_from_link(self.game, k);
        self.game.set_sprite_deflection_bits(k, 0x84);
        self.game.set_sprite_flags3(k, 0x40);
        self.set_sprite_x(k, x);
        self.set_sprite_y(k, y);
    }
    pub fn sprite_cb_trinexx_rock_head(&mut self, k: usize) {
        if self.game.boss_trinexx_ready() != 0 {
            self.sprite_trinexx_final_phase(k);
            return;
        }
        self.game.set_u8(at::VISIBLE_LAYERS, 0x17);
        self.game.set_u8(at::BLEND_LAYERS, 0);
        self.sprite_draw_trinexx_rock_head_and_body(k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        if (self.game.sprite(k).ai_state() as i8) < 0 {
            let a = self.game.sprite(k).ai_state();
            self.game.set_u8(at::FLAG_BLOCK_LINK_MENU, a);
            let d = self.game.sprite(k).main_delay();
            if d == 0 {
                self.game.set_boss_trinexx_ready(1);
                self.sprite_initialized_segmented(k);
                self.game.set_sprite_subtype2(k, 0);
                self.game.set_sprite_head_direction(k, 0);
                self.game
                    .set_sprite_flags3(k, self.game.sprite(k).flags3() & !0x40);
                self.game.set_sprite_deflection_bits(k, 0x80);
                self.game.set_sprite_ai_state(k, 0);
                self.game.set_sprite_scratch_d(k, 0);
                self.game.set_sprite_animation_clock(k, 16);
                self.game.set_sprite_velocity_x(k, 0);
                self.game.set_sprite_velocity_y(k, 0);
                self.game.set_sprite_scratch_a(k, 128);
                self.game.set_u8(at::DUNG_FLOOR_Y_VEL + 1, 255);
            } else if d < 0xe0 {
                if d & 3 == 0 {
                    self.runtime.sfx2_with_pan(self.game, k, 0xc);
                }
                if d & 1 == 0 {
                    const O: [i8; 8] = [0, 8, 16, 24, -24, -16, -8, 0];
                    let rx = (self.runtime.random_number(self.game) & 7) as usize;
                    let ry = (self.runtime.random_number(self.game) & 7) as usize;
                    self.game.set_u16(
                        at::CUR_SPRITE_X,
                        self.sprite_x(k).wrapping_add_signed(O[rx] as i16),
                    );
                    self.game.set_u16(
                        at::CUR_SPRITE_Y,
                        self.sprite_y(k)
                            .wrapping_add_signed(O[ry] as i16)
                            .wrapping_sub(8),
                    );
                    self.sprite_make_boss_death_explosion_no_sound(k);
                }
                self.game.set_sprite_head_direction(k, 255);
            } else if d < 255 {
                if d & 3 == 0 {
                    self.game.set_u16(at::DUNG_FLOOR_Y_VEL, u16::MAX);
                    self.game.set_u8(at::DUNG_HDR_COLLISION_2_MIRROR, 1);
                }
                self.game.set_sprite_velocity_y(k, 248);
                self.runtime.move_y(self.game, k);
                self.trinexx_cache_position(k);
                self.game
                    .set_sprite_scratch_c(k, self.game.sprite(k).y_low().wrapping_sub(12));
                self.game.set_boss_trinexx_tail_phase(
                    self.game.boss_trinexx_tail_phase().wrapping_add(2),
                );
            }
            return;
        }
        if (self.game.sprite(1).state() | self.game.sprite(2).state()) == 0
            && self.game.sprite(k).ai_state() < 2
        {
            self.game.set_sprite_main_delay(k, 255);
            self.game.set_sprite_ai_state(k, 255);
            self.game.set_u8(at::SOUND_EFFECT_2, 0x22);
            return;
        }
        self.trinexx_wag_tail(k);
        self.trinexx_handle_shell_collision(k);
        self.runtime.check_damage_to_and_from_link(self.game, k);
        if self.game.get_u8(at::FRAME_COUNTER) & 63 == 0 {
            let (a, b) = self.runtime.is_right_of_link(self.game, k);
            self.game.set_sprite_graphics(
                k,
                if (b as u8).wrapping_add(24) < 48 {
                    0
                } else if a != 0 {
                    1
                } else {
                    7
                },
            );
        }
        if self.game.boss_trinexx_startup_delay() != 0 {
            if self.game.get_u8(at::FRAME_COUNTER) & 1 == 0 {
                self.game.set_boss_trinexx_startup_delay(
                    self.game.boss_trinexx_startup_delay().wrapping_sub(1),
                );
            }
            return;
        }
        if (self.game.sprite(1).state() != 0 && self.game.sprite(1).ai_state() == 3)
            || (self.game.sprite(2).state() != 0 && self.game.sprite(2).ai_state() == 3)
        {
            return;
        }
        match self.game.sprite(k).ai_state() {
            0 => {
                if self.game.sprite(k).main_delay() == 0 {
                    let j = self.runtime.random_number(self.game) & 3;
                    if self.game.sprite(k).subtype() & 0x7f == j {
                        return;
                    }
                    let a = self.game.sprite(k).animation_clock().wrapping_add(1);
                    self.game.set_sprite_animation_clock(k, a);
                    if a == 2 {
                        self.game.set_sprite_animation_clock(k, 0);
                        self.game.set_sprite_ai_state(k, 2);
                        self.game.set_sprite_main_delay(k, 80);
                        return;
                    }
                    self.game
                        .set_boss_trinexx_target_x_low([0x60, 0x78, 0x78, 0x90][j as usize]);
                    self.game
                        .set_boss_trinexx_target_y_low([0x80, 0x70, 0x60, 0x80][j as usize]);
                    let r = self.runtime.random_number(self.game);
                    self.game
                        .set_sprite_subtype(k, j + u8::from(r & 3 == 0) * 0x80);
                    self.game.set_sprite_ai_state(k, 1);
                }
            }
            1 => {
                if self.game.sprite(k).subtype() == 0xff
                    && (self.game.sprite(k).main_delay() == 0
                        || self.runtime.is_below_link(self.game, k) == 0)
                {
                    self.game.set_sprite_subtype(k, 0);
                    self.game.set_sprite_ai_state(k, 0);
                    self.game.set_sprite_main_delay(k, 48);
                } else {
                    let x = (self.game.sprite(k).x_high() as u16) << 8
                        | self.game.boss_trinexx_target_x_low() as u16;
                    let y = (self.game.sprite(k).y_high() as u16) << 8
                        | self.game.boss_trinexx_target_y_low() as u16;
                    let speed = if (self.game.sprite(k).subtype() as i8) < 0 {
                        16
                    } else {
                        8
                    };
                    let (xv, yv) = self
                        .runtime
                        .project_speed_towards_location(self.game, k, x, y, speed);
                    self.game.set_sprite_velocity_x(k, xv);
                    self.game.set_sprite_velocity_y(k, yv);
                    let bx = self.game.sprite(k).x_low();
                    let by = self.game.sprite(k).y_low();
                    self.runtime.move_xy(self.game, k);
                    self.game.set_u16(
                        at::DUNG_FLOOR_Y_VEL,
                        (by.wrapping_sub(self.game.sprite(k).y_low()) as i8 as i16) as u16,
                    );
                    self.game.set_u16(
                        at::DUNG_FLOOR_X_VEL,
                        (bx.wrapping_sub(self.game.sprite(k).x_low()) as i8 as i16) as u16,
                    );
                    self.game.set_u8(at::DUNG_HDR_COLLISION_2_MIRROR, 1);
                    self.trinexx_cache_position(k);
                    self.game
                        .set_sprite_scratch_c(k, self.game.sprite(k).y_low().wrapping_sub(12));
                    if self
                        .game
                        .boss_trinexx_target_x_low()
                        .wrapping_sub(self.game.sprite(k).x_low())
                        .wrapping_add(2)
                        < 4
                        && self
                            .game
                            .boss_trinexx_target_y_low()
                            .wrapping_sub(self.game.sprite(k).y_low())
                            .wrapping_add(2)
                            < 4
                    {
                        self.game.set_sprite_ai_state(k, 0);
                        self.game.set_sprite_main_delay(k, 48);
                    }
                }
                let steps = if (self.game.sprite(k).subtype() as i8) < 0 {
                    2
                } else {
                    1
                };
                for _ in 0..steps {
                    let delta = if (self.game.sprite(k).velocity_x() as i8) < 0 {
                        1
                    } else {
                        255
                    };
                    let subtype2 = self.game.sprite(k).subtype2().wrapping_add(delta);
                    self.game.set_sprite_subtype2(k, subtype2);
                    if subtype2 & 0xf == 0 {
                        self.runtime.sfx2_with_pan(self.game, k, 0x21);
                    }
                }
            }
            2 => {
                self.trinexx_wag_tail(k);
                self.trinexx_wag_tail(k);
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 3);
                    self.runtime.apply_speed_towards_link(self.game, k, 48);
                    self.game.set_sprite_main_delay(k, 64);
                    self.game.set_u8(at::SOUND_EFFECT_2, 0x26);
                }
            }
            3 => {
                self.runtime.move_xy(self.game, k);
                if self.game.sprite(k).main_delay() == 0 {
                    self.trinexx_restore_xy(k);
                    self.game.set_sprite_ai_state(k, 0);
                    self.game.set_sprite_main_delay(k, 48);
                } else if self.game.sprite(k).main_delay() == 0x20 {
                    self.game.set_sprite_velocity_x(
                        k,
                        0u8.wrapping_sub(self.game.sprite(k).velocity_x()),
                    );
                    self.game.set_sprite_velocity_y(
                        k,
                        0u8.wrapping_sub(self.game.sprite(k).velocity_y()),
                    );
                }
            }
            _ => {}
        }
    }
    pub fn trinexx_wag_tail(&mut self, _k: usize) {
        if self.game.boss_trinexx_delay() == 0 {
            let v = self.game.boss_trinexx_clock().wrapping_add(1);
            self.game.set_boss_trinexx_clock(v);
            if v & 3 == 0 {
                let j = self.game.boss_trinexx_direction() & 1;
                let p = self
                    .game
                    .boss_trinexx_bend()
                    .wrapping_add(if j != 0 { 255 } else { 1 });
                self.game.set_boss_trinexx_bend(p);
                if p == if j != 0 { 0 } else { 6 } {
                    self.game.set_boss_trinexx_direction(
                        self.game.boss_trinexx_direction().wrapping_add(1),
                    );
                    self.game.set_boss_trinexx_delay(8);
                }
            }
        } else {
            self.game
                .set_boss_trinexx_delay(self.game.boss_trinexx_delay().wrapping_sub(1));
        }
    }
    pub fn trinexx_handle_shell_collision(&mut self, k: usize) {
        let x = u16::from_le_bytes([
            self.game.sprite(k).scratch_a(),
            self.game.sprite(k).scratch_b(),
        ]);
        let y = u16::from_le_bytes([
            self.game.sprite(k).scratch_c(),
            self.game.sprite(k).scratch_g(),
        ]);
        if x.wrapping_sub(self.game.get_u16(at::LINK_X_COORD))
            .wrapping_add(40)
            < 80
            && y.wrapping_sub(self.game.get_u16(at::LINK_Y_COORD))
                .wrapping_add(16)
                < 64
            && (self.game.get_u8(at::COUNTDOWN_FOR_BLINK)
                | self.game.get_u8(at::LINK_DISABLE_SPRITE_DAMAGE))
                == 0
        {
            self.game.set_u8(at::LINK_AUXILIARY_STATE, 1);
            self.game.set_u8(at::LINK_GIVE_DAMAGE, 8);
            self.game.set_u8(at::LINK_INCAPACITATED_TIMER, 16);
            let (xv, yv) = self.runtime.project_speed_towards_link(self.game, k, 32);
            self.game.set_u8(at::LINK_ACTUAL_VEL_X, xv);
            self.game.set_u8(at::LINK_ACTUAL_VEL_Y, yv);
        }
    }
    pub fn sprite_draw_trinexx_rock_head(&mut self, k: usize, _info: &PrepCelCoordsRet) {
        const D: [DrawPiece; 36] = [
            (-8, -8, 0x40c0, 2),
            (8, -8, 0x00c0, 2),
            (-8, 8, 0x40e0, 2),
            (8, 8, 0x00e0, 2),
            (-8, -8, 0x0000, 2),
            (8, -8, 0x0002, 2),
            (-8, 8, 0x0020, 2),
            (8, 8, 0x0022, 2),
            (-8, -8, 0x00c2, 2),
            (8, -8, 0x00c4, 2),
            (-8, 8, 0x80c2, 2),
            (8, 8, 0x80c4, 2),
            (-8, -8, 0x8020, 2),
            (8, -8, 0x8022, 2),
            (-8, 8, 0x8000, 2),
            (8, 8, 0x8002, 2),
            (-8, -8, 0xc0e0, 2),
            (8, -8, 0x80e0, 2),
            (-8, 8, 0xc0c0, 2),
            (8, 8, 0x80c0, 2),
            (-8, -8, 0xc022, 2),
            (8, -8, 0xc020, 2),
            (-8, 8, 0xc002, 2),
            (8, 8, 0xc000, 2),
            (-8, -8, 0x40c4, 2),
            (8, -8, 0x40c2, 2),
            (-8, 8, 0xc0c4, 2),
            (8, 8, 0xc0c2, 2),
            (-8, -8, 0x4002, 2),
            (8, -8, 0x4000, 2),
            (-8, 8, 0x4022, 2),
            (8, 8, 0x4020, 2),
            (-8, -8, 0x0026, 2),
            (8, -8, 0x4026, 2),
            (-8, 8, 0x8026, 2),
            (8, 8, 0xc026, 2),
        ];
        if (self.game.sprite(k).ai_state() as i8) >= 0 {
            self.game
                .set_sprite_object_priority(k, self.game.sprite(k).object_priority() | 0x30);
        }
        let i = self.game.sprite(k).graphics() as usize * 4;
        self.runtime.draw_multiple(self.game, k, &D[i..i + 4]);
    }
    pub fn sprite_draw_trinexx_rock_head_and_body(&mut self, k: usize) {
        if (self.game.sprite(k).head_direction() as i8) < 0 {
            return;
        }
        self.sprite_draw_trinexx_rock_head(k, &PrepCelCoordsRet::default());
        // C keeps drawing the body even if Sprite_DrawMultiple culls the head.
        // The prep call still fills `info` in that case.
        let info = self.runtime.last_draw_info();
        let ix = info.x as u8;
        let iy = info.y as u8;
        let mut flags = info.flags;
        flags &= !0x10;
        if self.game.sprite(k).ai_state() == 3 {
            const M: [u8; 8] = [0xfc, 0xe0, 0xc0, 0xa0, 0x80, 0x60, 0x40, 0x20];
            let xb = self
                .game
                .sprite(k)
                .scratch_a()
                .wrapping_sub(self.game.sprite(k).x_low());
            let yb = self
                .game
                .sprite(k)
                .scratch_c()
                .wrapping_sub(self.game.sprite(k).y_low());
            let base = crate::cel::current_index(self.game) + 4;
            for (entry, i) in (0..8).rev().enumerate() {
                let m = M[i];
                crate::cel::set_plain(
                    self.game,
                    base + entry,
                    ix.wrapping_add(trinexx_mult(xb, m)),
                    iy.wrapping_add(trinexx_mult(yb, m)),
                    0x28,
                    flags,
                    2,
                );
            }
            self.game.set_u8(at::CHARACTER_TEMP, 0x30);
        }
        self.game.set_u16(at::CEL_CUR_PTR, 0x9f0);
        self.game.set_u16(at::CEL_EXT_CUR_PTR, 0xa9c);
        const XO: [i8; 16] = [0, 2, 3, 4, 4, 4, 3, 2, 0, -2, -3, -4, -4, -4, -3, -2];
        const YO: [i8; 16] = [-4, -4, -3, -2, 0, 2, 3, 4, 4, 4, 3, 2, 0, -2, -3, -4];
        let xb = self
            .game
            .sprite(k)
            .scratch_a()
            .wrapping_sub(self.game.get_u8(at::BACK_SCROLL_X));
        let yb = u16::from_le_bytes([
            self.game.sprite(k).scratch_c(),
            self.game.sprite(k).y_high(),
        ])
        .wrapping_sub(self.game.get_u16(at::BACK_SCROLL_Y));
        let xi = if self.game.sprite(k).velocity_x().wrapping_add(3) < 7 {
            0
        } else {
            self.game.sprite(k).subtype2() >> 2
        };
        let yi = self.game.sprite(k).subtype2() >> 2;
        for (entry, i) in (0..2).rev().enumerate() {
            let x = xb
                .wrapping_add(if i != 0 { 228 } else { 28 })
                .wrapping_add_signed(XO[((xi as usize) + (1 - i) * 8) & 15]);
            let y = (yb as u8)
                .wrapping_sub(8)
                .wrapping_add_signed(YO[((yi as usize) + i * 8) & 15]);
            let f = flags | if i == 0 { 0x40 } else { 0 };
            crate::cel::set_plain(self.game, 124 + entry * 2, x, y, 0xc, f, 2);
            crate::cel::set_plain(
                self.game,
                125 + entry * 2,
                x,
                y.wrapping_add(16),
                0x2a,
                f,
                2,
            );
        }
        const X: [i8; 35] = [
            0, 3, 9, 16, 24, 0, 2, 7, 13, 20, 0, 1, 4, 9, 15, 0, 0, 0, 0, 0, 0, -1, -4, -9, -15, 0,
            -2, -7, -13, -20, 0, -3, -9, -16, -24,
        ];
        const Y: [i8; 35] = [
            24, 32, 37, 37, 33, 24, 32, 39, 42, 44, 24, 32, 40, 47, 52, 24, 33, 42, 52, 61, 24, 32,
            40, 47, 52, 24, 32, 39, 42, 44, 24, 32, 37, 37, 33,
        ];
        const CH: [u8; 5] = [6, 0x28, 0x28, 0x2c, 0x2c];
        let g = self.game.boss_trinexx_bend() as usize;
        let tail = self.game.boss_trinexx_tail_phase();
        for i in 0..5 {
            let j = g * 5 + i;
            crate::cel::set_helper0(
                self.game,
                91 + i,
                u16::from(xb).wrapping_add_signed(i16::from(X[j])),
                yb.wrapping_sub(Y[j] as u16)
                    .wrapping_sub(0x20)
                    .wrapping_add(tail),
                CH[i],
                flags,
                2,
            );
        }
        self.game.set_u8(at::TMP_COUNTER, 0xff);
        if self.game.get_u8(at::SUBMODULE_INDEX) != 0 {
            let sprite_x = self.sprite_x(k);
            let sprite_y = self.sprite_y(k);
            let scroll_x = sprite_x.wrapping_sub(self.game.get_u16(at::BACK_SCROLL_X)) as u8;
            let scroll_y = sprite_y.wrapping_sub(self.game.get_u16(at::BACK_SCROLL_Y)) as u8;
            for entry in 0..4usize {
                let index = 124 + entry;
                let mut cel = crate::cel::read(self.game, index);
                let x = sprite_x.wrapping_add((cel.x.wrapping_sub(scroll_x) as i8) as i16 as u16);
                let y = sprite_y.wrapping_add((cel.y.wrapping_sub(scroll_y) as i8) as i16 as u16);
                self.game.set_u8(
                    at::BYTEWISE_EXTENDED_CEL + 0x7c + entry,
                    2 + u8::from(x.wrapping_sub(self.game.get_u16(at::BACK_SCROLL_X)) >= 0x100),
                );
                if y.wrapping_add(0x10)
                    .wrapping_sub(self.game.get_u16(at::BACK_SCROLL_Y))
                    >= 0x100
                {
                    cel.y = 0xf0;
                    crate::cel::write(self.game, index, cel);
                }
            }
        }
    }
    pub fn sprite_sidenexx(&mut self, k: usize) {
        let ty = self.game.sprite(k).kind();
        let xx = u16::from_le_bytes([
            self.game.sprite(0).scratch_a(),
            self.game.sprite(0).scratch_b(),
        ])
        .wrapping_add_signed([-14i8, 13][ty.wrapping_sub(0xcc) as usize] as i16);
        let yy = u16::from_le_bytes([
            self.game.sprite(0).scratch_c(),
            self.game.sprite(0).scratch_g(),
        ])
        .wrapping_sub(0x20);
        let [xl, xh] = xx.to_le_bytes();
        let [yl, yh] = yy.to_le_bytes();
        self.game.set_sprite_scratch_a(k, xl);
        self.game.set_sprite_scratch_b(k, xh);
        self.game.set_sprite_scratch_c(k, yl);
        self.game.set_sprite_scratch_g(k, yh);
        self.game
            .set_sprite_object_priority(k, self.game.sprite(k).object_priority() | 0x30);
        self.trinexx_head_draw(k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        if (self.game.sprite(k).ai_state() as i8) < 0 {
            self.game
                .set_sprite_ignore_projectile(k, self.game.sprite(k).ai_state());
            self.sidenexx_explode(k);
            return;
        }
        if self.game.sprite(k).hit_timer() != 0 && self.game.sprite(k).ai_state() != 4 {
            self.game.set_sprite_hit_timer(k, 0);
            self.game.set_sprite_main_delay(k, 128);
            self.game.set_sprite_ai_state(k, 4);
            self.game
                .set_sprite_velocity_z(k, self.game.sprite(k).cel_flags());
            self.game.set_sprite_cel_flags(k, 3);
        }
        self.runtime.check_damage_to_and_from_link(self.game, k);
        self.game
            .set_sprite_deflection_bits(k, self.game.sprite(k).deflection_bits() | 4);
        match self.game.sprite(k).ai_state() {
            0 => {
                self.game
                    .set_sprite_flags3(k, self.game.sprite(k).flags3() | 0x40);
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 2);
                    self.game.set_sprite_subtype2(k, 9);
                    self.game
                        .set_sprite_flags3(k, self.game.sprite(k).flags3() & !0x40);
                }
            }
            1 => {
                if self.game.sprite(k).main_delay() == 0 {
                    let i = (self.runtime.random_number(self.game) & 7) + 1;
                    let old = self.game.sprite(k).scratch_d();
                    if i < 5 && old != i {
                        self.game.set_sprite_scratch_d(k, i);
                        self.game.set_sprite_ai_state(k, 2);
                        if old == 1
                            && self.runtime.random_number(self.game) & 1 == 0
                            && self.game.sprite(0).ai_state() < 2
                        {
                            self.game.set_sprite_graphics(k, 0);
                            self.game.set_sprite_ai_state(k, 3);
                            self.game.set_sprite_main_delay(k, 127);
                        }
                    }
                }
            }
            2 => {
                const T0: [u8; 45] = [
                    0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x58, 0x64, 0x6a, 0x6f,
                    0x74, 0x7a, 0x7e, 0x80, 0x80, 0x39, 0x48, 0x52, 0x5c, 0x65, 0x73, 0x77, 0x7a,
                    0x80, 0x1e, 0x24, 0x29, 0x2e, 0x34, 0x3a, 0x44, 0x4d, 0x80, 0x0a, 0x11, 0x17,
                    0x1c, 0x22, 0x2a, 0x36, 0x3a, 0x80,
                ];
                const T1: [u8; 45] = [
                    0x30, 0x28, 0x23, 0x1e, 0x19, 0x13, 0x0c, 6, 0, 0x2f, 0x26, 0x21, 0x1d, 0x18,
                    0x12, 0x0c, 6, 0, 0x2f, 0x27, 0x22, 0x1d, 0x18, 0x12, 0x0c, 6, 0, 0x2f, 0x27,
                    0x22, 0x1d, 0x18, 0x12, 0x0c, 6, 0, 0x48, 0x3a, 0x32, 0x29, 0x22, 0x19, 0x10,
                    7, 0,
                ];
                let mut j = self.game.sprite(k).scratch_d() as usize * 9;
                let mut f = k * 9;
                let mut n = 0;
                for _ in (0..9).rev() {
                    for _ in 0..2 {
                        let v = self.game.get_u8(at::ALT_SPRITE_TYPE + f);
                        if v != T0[j] {
                            self.game.set_u8(
                                at::ALT_SPRITE_TYPE + f,
                                v.wrapping_add(if (v.wrapping_sub(T0[j]) as i8) < 0 {
                                    1
                                } else {
                                    255
                                }),
                            );
                            n += 1;
                        }
                    }
                    let v = self.game.get_u8(at::ALT_SPRITE_Y_HI + f);
                    if v != T1[j] {
                        self.game.set_u8(
                            at::ALT_SPRITE_Y_HI + f,
                            v.wrapping_add(if (v.wrapping_sub(T1[j]) as i8) < 0 {
                                1
                            } else {
                                255
                            }),
                        );
                        n += 1;
                    }
                    j += 1;
                    f += 1;
                }
                if n == 0 {
                    self.game.set_sprite_ai_state(k, 1);
                    let r = self.runtime.random_number(self.game);
                    self.game.set_sprite_main_delay(k, r & 15);
                }
            }
            3 => {
                const M: [u8; 8] = [1, 1, 3, 3, 7, 15, 31, 31];
                let j = self.game.sprite(k).main_delay();
                if j == 0 {
                    self.game.set_sprite_ai_state(k, 0);
                    self.game.set_sprite_main_delay(k, 32);
                    return;
                }
                if j == 64 {
                    self.sidenexx_exhale_danger(k);
                }
                self.game.set_sprite_subtype(
                    k,
                    if j < 8 {
                        j
                    } else if j < 121 {
                        8
                    } else {
                        !j.wrapping_add(0x80)
                    },
                );
                if j >= 64 && self.game.get_u8(at::FRAME_COUNTER) & M[((j - 64) >> 3) as usize] == 0
                {
                    let x = (self.runtime.random_number(self.game) & 15) as i8 - 3;
                    let y = (self.runtime.random_number(self.game) & 15) as i8 + 12;
                    let g = self.runtime.garnish_spawn_sparkle(self.game, k, x, y);
                    if ty == 0xcc {
                        self.game.set_garnish_kind(g, 0xe);
                    }
                }
            }
            4 => {
                self.game
                    .set_sprite_deflection_bits(k, self.game.sprite(k).deflection_bits() & !4);
                self.game.set_sprite_subtype(k, 0);
                let j = self.game.sprite(k).main_delay();
                if j == 0 {
                    self.game.set_sprite_ai_state(k, 1);
                    self.game.set_sprite_main_delay(k, 32);
                    self.game
                        .set_sprite_cel_flags(k, self.game.sprite(k).velocity_z());
                    self.game.set_sprite_hit_timer(k, 0);
                }
                if j >= 63 && j < 78 {
                    self.runtime
                        .trinexx_flash_shell_palette(self.game, ty == 0xcd, true);
                } else if j < 15 {
                    self.runtime
                        .trinexx_flash_shell_palette(self.game, ty == 0xcd, false);
                }
            }
            _ => {}
        }
    }
    pub fn sidenexx_exhale_danger(&mut self, k: usize) {
        let ty = self.game.sprite(k).kind();
        if ty == 0xcd {
            for i in 0..2 {
                if let Some(j) = self.runtime.spawn_dynamic(self.game, k, 0xcd) {
                    self.runtime.set_spawned_coordinates(self.game, j);
                    self.game
                        .set_sprite_scratch_c(j, if i != 0 { 1 } else { 254 });
                    self.runtime.sfx3_with_pan(self.game, k, 0x19);
                    self.game.set_sprite_ignore_projectile(j, 1);
                    self.game.set_sprite_scratch_e(j, 1);
                    self.game.set_sprite_velocity_y(j, 24);
                    self.game.set_sprite_flags2(j, 0);
                    self.game.set_sprite_flags3(j, 0x40);
                }
            }
            self.game.set_u8(at::CHARACTER_TEMP, 1);
        } else if let Some(j) = self.runtime.spawn_dynamic(self.game, k, ty) {
            self.runtime.set_spawned_coordinates(self.game, j);
            self.runtime.sfx2_with_pan(self.game, k, 0x2a);
            self.game.set_sprite_ignore_projectile(j, 1);
            self.game.set_sprite_scratch_e(j, 1);
            self.game.set_sprite_velocity_y(j, 24);
            self.game.set_sprite_flags2(j, 0);
            self.game.set_sprite_flags3(j, 0x40);
        }
    }
    pub fn sidenexx_explode(&mut self, k: usize) {
        if self.game.sprite(k).main_delay() == 0 {
            self.game.set_sprite_main_delay(k, 12);
            if self.game.sprite(k).subtype2() == 1 {
                self.game.set_sprite_state(k, 0);
            }
            self.game
                .set_sprite_subtype2(k, self.game.sprite(k).subtype2().wrapping_sub(1));
            self.game.set_u8(
                at::CUR_SPRITE_X,
                self.game
                    .get_u8(at::CUR_SPRITE_X)
                    .wrapping_add(self.game.get_u8(at::BACK_SCROLL_X)),
            );
            self.game.set_u8(
                at::CUR_SPRITE_Y,
                self.game
                    .get_u8(at::CUR_SPRITE_Y)
                    .wrapping_add(self.game.get_u8(at::BACK_SCROLL_Y)),
            );
            self.sprite_make_boss_explosion(k);
        }
    }
    pub fn trinexx_head_draw(&mut self, k: usize) {
        self.game
            .set_sprite_x_low(k, self.game.sprite(k).scratch_a());
        self.game
            .set_sprite_x_high(k, self.game.sprite(k).scratch_b());
        self.game
            .set_sprite_y_low(k, self.game.sprite(k).scratch_c());
        self.game
            .set_sprite_y_high(k, self.game.sprite(k).scratch_g());
        self.runtime.get_16bit_coords(self.game, k);
        let Some((ix, iy, flags)) = self.runtime.prep_cel_or_double_ret(self.game, k) else {
            return;
        };
        let cel_base = crate::cel::current_index(self.game);
        let mut cel_entry = cel_base;
        let mut i = 0u8;
        loop {
            let j = i as usize + k * 9;
            let r6 = if k != 2 {
                0x100u16.wrapping_add(
                    (0u8.wrapping_sub(self.game.get_u8(at::ALT_SPRITE_TYPE + j))) as u16,
                )
            } else {
                self.game.get_u8(at::ALT_SPRITE_TYPE + j) as u16
            };
            let amp = self.game.get_u8(at::ALT_SPRITE_Y_HI + j);
            let dx = ganon_sin(r6, amp);
            let dy = ganon_sin(r6.wrapping_add(0x80), amp);
            self.game.set_u8(at::DUNGMAP_VAR7, dx as u8);
            self.game.set_u8(at::DUNGMAP_VAR7 + 0x1, dy as u8);
            if i == 0 {
                const X: [i8; 5] = [-8, 8, -8, 8, 0];
                const Y: [i8; 5] = [-8, -8, 8, 8, 2];
                const CH: [u8; 5] = [4, 4, 0x24, 0x24, 0xa];
                const FL: [u8; 5] = [0x40, 0, 0x40, 0, 0];
                for m in 0..5 {
                    let center_x = ix.wrapping_add(dx as u8);
                    let center_y = iy.wrapping_add(dy as u8);
                    self.game.set_u8(at::CUR_SPRITE_X, center_x);
                    self.game.set_u8(at::CUR_SPRITE_Y, center_y);
                    let x = center_x.wrapping_add_signed(X[m]);
                    let y = center_y.wrapping_add_signed(Y[m]).wrapping_add(if m == 4 {
                        self.game.sprite(k).subtype()
                    } else {
                        0
                    });
                    crate::cel::set_plain(self.game, cel_entry, x, y, CH[m], flags | FL[m], 2);
                    cel_entry += 1;
                }
                self.set_sprite_x(
                    k,
                    u16::from_le_bytes([
                        self.game.sprite(k).scratch_a(),
                        self.game.sprite(k).scratch_b(),
                    ])
                    .wrapping_add_signed(dx as i16),
                );
                self.set_sprite_y(
                    k,
                    u16::from_le_bytes([
                        self.game.sprite(k).scratch_c(),
                        self.game.sprite(k).scratch_g(),
                    ])
                    .wrapping_add_signed(dy as i16),
                );
            } else {
                let x = ix.wrapping_add(dx as u8);
                let y = iy.wrapping_add(dy as u8);
                self.game.set_u8(at::CUR_SPRITE_X, x);
                self.game.set_u8(at::CUR_SPRITE_Y, y);
                crate::cel::set_plain(self.game, cel_entry, x, y, 8, flags, 2);
                cel_entry += 1;
            }
            i = i.wrapping_add(1);
            if i == self.game.sprite(k).subtype2() {
                break;
            }
        }
        self.game.set_u8(at::TMP_COUNTER, i);
        self.game
            .set_u8(at::CHARACTER_TEMP, i.wrapping_mul(4).wrapping_add(16));
        if self.game.get_u8(at::SUBMODULE_INDEX) != 0 {
            self.runtime.correct_cel_entries(self.game, k, 4, 2);
        }
    }
    pub fn sprite_c1_cutscene_agahnim(&mut self, k: usize) {
        match self.game.sprite(k).scratch_a() {
            0 => self.cutscene_agahnim_agahnim(k),
            1 => self.sprite_cutscene_agahnim_zelda(k),
            _ => {}
        }
    }
    pub fn cutscene_agahnim_agahnim(&mut self, k: usize) {
        const G: [u8; 4] = [2, 0, 3, 0];
        let mut info = PrepCelCoordsRet {
            x: self.game.get_u16(at::CUR_SPRITE_X),
            y: self.game.get_u16(at::CUR_SPRITE_Y),
            r4: 0,
            flags: self.game.sprite(k).cel_flags(),
        };
        if self.game.sprite(k).scratch_c() != 0 {
            if self.game.sprite(k).main_delay() == 0 {
                self.game.set_sprite_state(k, 0);
            }
            if self.game.sprite(k).main_delay() & 1 == 0 {
                self.chatty_agahnim_draw(k, &mut info);
            }
            return;
        }
        self.chatty_agahnim_draw(k, &mut info);
        self.sprite_draw_cutscene_agahnim_spell(k, &info);
        if self.game.sprite(k).pause() != 0 {
            self.game.set_sprite_ai_state(k, 0);
            self.game.set_sprite_scratch_b(k, 0);
            self.game.set_sprite_graphics(k, 0);
            self.game.set_sprite_main_delay(k, 64);
        }
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        match self.game.sprite(k).ai_state() {
            0 => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, 1);
                    self.game.set_u16(at::DIALOGUE_MESSAGE_INDEX, 0x13d);
                    self.runtime.show_message_minimal(self.game);
                    self.game.set_sprite_ai_state(k, 1);
                }
            }
            1 => {
                let j = self.game.sprite(k).scratch_b().wrapping_add(1);
                self.game.set_sprite_scratch_b(k, j);
                self.game.set_sprite_graphics(
                    k,
                    if self.game.sprite(15).z() < 16 {
                        G[(j >> 5 & 3) as usize]
                    } else {
                        1
                    },
                );
                if j & 15 == 0 {
                    self.game.set_sprite_graphics(15, 1);
                    let z = self.game.sprite(15).z().wrapping_add(1);
                    self.game.set_sprite_z(15, z);
                    if z == 22 {
                        self.game.set_u8(at::SOUND_EFFECT_2, 0x27);
                        self.game.set_sprite_ai_state(k, 2);
                        self.game.set_sprite_main_delay(k, 255);
                        self.game.set_sprite_subtype2(k, 2);
                        self.game.set_sprite_subtype(k, 255);
                    }
                }
            }
            2 => {
                let d = self.game.sprite(k).main_delay();
                if d == 0 {
                    self.game.set_sprite_ai_state(k, 3);
                    self.game.set_sprite_main_delay(k, 80);
                } else if d == 120 {
                    self.game.set_u8(at::INTRO_TIMES_PAL_FLASH, 120);
                } else if d < 128 && d & 3 == 0 {
                    self.game.set_u8(at::SOUND_EFFECT_2, 0x2b);
                    if self.game.sprite(k).subtype2() != 14 {
                        self.game
                            .set_sprite_subtype2(k, self.game.sprite(k).subtype2().wrapping_add(4));
                    }
                }
            }
            3 => {
                let d = self.game.sprite(k).main_delay();
                if d != 0 {
                    if d & 3 == 0 && self.game.sprite(k).subtype() != 9 {
                        self.game
                            .set_sprite_subtype(k, self.game.sprite(k).subtype().wrapping_add(2));
                    }
                } else {
                    self.game.set_sprite_main_delay(15, 19);
                    self.game.set_sprite_ai_state(k, 4);
                    self.game.set_sprite_main_delay(k, 80);
                    self.game.set_sprite_subtype2(k, 0);
                    self.game.set_u8(at::SOUND_EFFECT_1, 0x33);
                }
            }
            4 => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_u16(at::DIALOGUE_MESSAGE_INDEX, 0x13e);
                    self.runtime.show_message_minimal(self.game);
                    self.game.set_sprite_ai_state(k, 5);
                    self.game.set_sprite_main_delay(k, 2);
                }
            }
            5 => {
                if self.game.sprite(k).main_delay() == 1 {
                    self.game.set_u8(at::SOUND_EFFECT_2, 0x28);
                }
                self.game.set_sprite_velocity_y(k, (-32i8) as u8);
                self.runtime.move_y(self.game, k);
                if self.game.sprite(k).y_low() < 48 {
                    self.game.set_sprite_aux4_delay(k, 66);
                    self.game.set_sprite_ai_state(k, 6);
                }
                self.sprite_agahnim_apply_motion_blur(k);
            }
            6 if self.game.sprite(k).aux4_delay() == 0 => {
                self.game.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, 0);
                self.game.set_sprite_state(k, 0);
                self.runtime.manually_set_death_flag_uw(self.game, k);
                self.game.set_u16(
                    at::DUNG_SAVEGAME_STATE_BITS,
                    self.game.get_u16(at::DUNG_SAVEGAME_STATE_BITS) | 0x4000,
                );
            }
            _ => {}
        }
    }
    pub fn sprite_agahnim_apply_motion_blur(&mut self, k: usize) -> i32 {
        if self.game.get_u8(at::FRAME_COUNTER) & 3 != 0 {
            return -1;
        }
        if let Some(j) = self.runtime.spawn_dynamic(self.game, k, 0xc1) {
            self.runtime.set_spawned_coordinates(self.game, j);
            self.game
                .set_sprite_graphics(j, self.game.sprite(k).graphics());
            self.game.set_sprite_main_delay(j, 32);
            self.game.set_sprite_ignore_projectile(j, 32);
            self.game.set_sprite_scratch_c(j, 32);
            j as i32
        } else {
            -1
        }
    }
    pub fn chatty_agahnim_draw(&mut self, k: usize, info: &mut PrepCelCoordsRet) {
        const D: [DrawPiece; 16] = [
            (-8, -8, 0x0b82, 2),
            (8, -8, 0x4b82, 2),
            (-8, 8, 0x0ba2, 2),
            (8, 8, 0x4ba2, 2),
            (-8, -8, 0x0b80, 2),
            (8, -8, 0x4b80, 2),
            (-8, 8, 0x0ba0, 2),
            (8, 8, 0x4ba0, 2),
            (-8, -8, 0x0b80, 2),
            (8, -8, 0x4b82, 2),
            (-8, 8, 0x0ba0, 2),
            (8, 8, 0x4ba2, 2),
            (-8, -8, 0x0b82, 2),
            (8, -8, 0x4b80, 2),
            (-8, 8, 0x0ba2, 2),
            (8, 8, 0x4ba0, 2),
        ];
        if self.game.sprite(k).aux4_delay() & 1 != 0 {
            return;
        }
        if self.game.sprite(k).scratch_c() == 0 {
            self.game.set_u16(at::CEL_CUR_PTR, 0x900);
            self.game.set_u16(at::CEL_EXT_CUR_PTR, 0xa60);
        }
        let i = self.game.sprite(k).graphics() as usize * 4;
        self.runtime.draw_multiple(self.game, k, &D[i..i + 4]);
        self.runtime.draw_shadow_custom(self.game, k, 18);
        *info = self.runtime.last_draw_info();
    }
    pub fn sprite_draw_cutscene_agahnim_spell(&mut self, k: usize, info: &PrepCelCoordsRet) {
        const D: [(i8, i8, u8, u8); 28] = [
            (-10, -16, 0xce, 0x06),
            (18, -16, 0xce, 0x06),
            (20, -13, 0x26, 0x06),
            (20, -5, 0x36, 0x06),
            (-12, -13, 0x26, 0x46),
            (-12, -5, 0x36, 0x46),
            (18, 0, 0x26, 0x06),
            (18, 8, 0x36, 0x06),
            (-10, 0, 0x26, 0x46),
            (-10, 8, 0x36, 0x46),
            (-8, 0, 0x22, 0x06),
            (8, 0, 0x22, 0x46),
            (-8, 16, 0x22, 0x86),
            (8, 16, 0x22, 0xc6),
            (-10, -16, 0xce, 0x04),
            (18, -16, 0xce, 0x04),
            (20, -13, 0x26, 0x44),
            (20, -5, 0x36, 0x44),
            (-12, -13, 0x26, 0x04),
            (-12, -5, 0x36, 0x04),
            (18, 0, 0x26, 0x44),
            (18, 8, 0x36, 0x44),
            (-10, 0, 0x26, 0x04),
            (-10, 8, 0x36, 0x04),
            (-8, 0, 0x20, 0x04),
            (8, 0, 0x20, 0x44),
            (-8, 16, 0x20, 0x84),
            (8, 16, 0x20, 0xc4),
        ];
        const B: [u8; 14] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 2, 2, 2];
        self.runtime.cel_allocate_region_a(self.game, 0x38);
        let base = if self.game.get_u8(at::FRAME_COUNTER) & 2 == 0 {
            14
        } else {
            0
        };
        let sub = self.game.sprite(k).subtype2();
        if sub == 0 {
            return;
        }
        let mut kn = sub.wrapping_sub(1);
        let end = self.game.sprite(k).subtype();
        let mut t = end.wrapping_add(1) as usize;
        let cel_entry = crate::cel::current_index(self.game);
        loop {
            let d = D[base + t];
            crate::cel::set_plain(
                self.game,
                cel_entry + t,
                info.x.wrapping_add_signed(d.0 as i16) as u8,
                info.y.wrapping_add_signed(d.1 as i16).wrapping_sub(8) as u8,
                d.2,
                d.3 | 0x31,
                B[t],
            );
            kn = kn.wrapping_sub(1);
            if kn == end {
                break;
            }
            t += 1;
        }
    }
    pub fn sprite_92_helmasaur_king(&mut self, k: usize) {
        if (self.game.sprite(k).scratch_c() as i8) < 0 {
            if self.game.sprite(k).main_delay() == 1 {
                self.game.set_sprite_state(k, 0);
            }
            self.runtime.draw_single_large(self.game, k);
            if self.runtime.return_if_inactive(self.game, k) {
                return;
            }
            if (self.game.get_u8(at::FRAME_COUNTER) & 7) | self.game.sprite(k).aux1_delay() == 0 {
                self.game
                    .set_sprite_cel_flags(k, self.game.sprite(k).cel_flags() ^ 0x40);
            }
            self.runtime.move_xyz(self.game, k);
            self.game
                .set_sprite_velocity_z(k, self.game.sprite(k).velocity_z().wrapping_sub(2));
            if (self.game.sprite(k).z() as i8) < 0 {
                self.game.set_sprite_z(k, 0);
                self.game.set_sprite_main_delay(k, 12);
                self.game.set_sprite_velocity_z(k, 24);
                self.game.set_sprite_graphics(k, 6);
            }
            return;
        }
        if self.game.sprite(k).scratch_c() < 3 {
            self.game
                .set_sprite_object_priority(k, self.game.sprite(k).object_priority() & !0xe);
            self.game.set_sprite_flags(k, 0xa);
        } else {
            self.game.set_sprite_flags4(k, 0x1f);
            self.game.set_sprite_flags(k, 2);
        }
        self.helmasaur_king_draw(k);
        if self.game.sprite(k).state() == 6 {
            let t = self.game.sprite(k).main_delay();
            if t == 0 {
                self.game.set_sprite_state(k, 4);
                self.game.set_sprite_scratch_a(k, 0);
                self.game.set_sprite_main_delay(k, 224);
                return;
            }
            self.game.set_sprite_hit_timer(k, t | 240);
            let j = self.game.boss_helmasaur_next_tail();
            if t < 128 && t & 7 == 0 && j != 16 {
                self.game.set_boss_helmasaur_next_tail(j + 1);
                self.game.set_u16(
                    at::CUR_SPRITE_X,
                    self.sprite_x(k).wrapping_add_signed(
                        self.game.boss_helmasaur_tail_x(j as usize) as i8 as i16,
                    ),
                );
                self.game.set_u16(
                    at::CUR_SPRITE_Y,
                    self.sprite_y(k).wrapping_add_signed(
                        self.game.boss_helmasaur_tail_y(j as usize) as i8 as i16,
                    ),
                );
                self.sprite_make_boss_explosion(k);
            }
            return;
        }
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        const TAB: [u8; 13] = [3, 3, 3, 3, 3, 3, 3, 3, 2, 2, 1, 1, 0];
        let t = TAB[(self.game.sprite(k).health() >> 2) as usize];
        self.game.set_sprite_scratch_c(k, t);
        if t != self.game.sprite(k).scratch_e() {
            if t == 3 {
                self.game.set_sprite_hit_timer(k, 0);
                self.helmasaur_king_explode_mask(k);
            } else {
                self.helmasaur_king_chip_away_at_mask(k);
            }
        }
        self.game.set_sprite_scratch_e(k, t);
        let _ = self.runtime.check_damage_from_link(self.game, k);
        self.helmasaur_king_swing_tail(k);
        self.helmasaur_king_attempt_damage(k);
        self.helmasaur_king_check_mask_damage_from_hammer(k);
        let a1 = self.game.sprite(k).aux1_delay();
        let a2 = self.game.sprite(k).aux2_delay();
        if a1 == 0 && a2 != 0 {
            if a2 == 0x40 {
                self.helmasaur_king_spit_fireball(k);
                if t >= 3 && self.game.sprite(k).animation_clock() == 0 {
                    self.game.set_sprite_animation_clock(k, 1);
                    self.game.set_sprite_aux3_delay(k, 32);
                }
            }
            return;
        } else if a1 != 0 {
            if a1 == 96 && self.game.sprite(k).animation_clock() == 0 {
                self.game.set_sprite_animation_clock(k, 1);
                self.game.set_sprite_aux3_delay(k, 32);
            }
            return;
        }
        const XV: [i8; 8] = [-12, -12, -4, 0, 4, 12, 12, 0];
        const YV: [i8; 8] = [0, 4, 12, 12, 12, 4, 0, 12];
        match self.game.sprite(k).ai_state() {
            0 => {
                if (self.game.sprite(k).hit_timer() != 0 || self.game.sprite(k).main_delay() == 0)
                    && !self.helmasaur_king_maybe_fireball(k)
                {
                    let j = (self.runtime.random_number(self.game) & 7) as usize;
                    self.game.set_sprite_velocity_x(k, XV[j] as u8);
                    self.game.set_sprite_velocity_y(k, YV[j] as u8);
                    self.game.set_sprite_main_delay(k, 64);
                    if t >= 3 {
                        self.game
                            .set_sprite_velocity_x(k, self.game.sprite(k).velocity_x() << 1);
                        self.game
                            .set_sprite_velocity_y(k, self.game.sprite(k).velocity_y() << 1);
                        self.game
                            .set_sprite_main_delay(k, self.game.sprite(k).main_delay() >> 1);
                    }
                    self.game.set_sprite_ai_state(k, 1);
                }
            }
            1 => {
                self.helmasaur_king_handle_movement(k);
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_main_delay(k, 32);
                    self.game.set_sprite_ai_state(k, 2);
                }
            }
            2 => {
                if (self.game.sprite(k).hit_timer() != 0 || self.game.sprite(k).main_delay() == 0)
                    && !self.helmasaur_king_maybe_fireball(k)
                {
                    self.game.set_sprite_main_delay(
                        k,
                        if self.game.sprite(k).scratch_e() >= 3 {
                            32
                        } else {
                            64
                        },
                    );
                    self.game.set_sprite_velocity_x(
                        k,
                        0u8.wrapping_sub(self.game.sprite(k).velocity_x()),
                    );
                    self.game.set_sprite_velocity_y(
                        k,
                        0u8.wrapping_sub(self.game.sprite(k).velocity_y()),
                    );
                    self.game.set_sprite_ai_state(k, 3);
                }
            }
            3 => {
                self.helmasaur_king_handle_movement(k);
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 0);
                    self.game.set_sprite_main_delay(k, 64);
                }
            }
            _ => {}
        }
    }
}

fn ganon_sin(angle: u16, amplitude: u8) -> i8 {
    let a = SINUS_LOOKUP_TABLE[(angle & 0xff) as usize];
    let t = if a >= 256 {
        amplitude
    } else {
        let p = a * amplitude as u16;
        ((p >> 8) + ((p >> 7) & 1)) as u8
    };
    if angle & 0x100 != 0 {
        (0u8).wrapping_sub(t) as i8
    } else {
        t as i8
    }
}

fn trinexx_mult(a: u8, b: u8) -> u8 {
    let n = if (a as i8) < 0 {
        0u8.wrapping_sub(a)
    } else {
        a
    };
    let p = n as u16 * b as u16;
    let r = ((p >> 8) + ((p >> 7) & 1)) as u8;
    if (a as i8) < 0 {
        0u8.wrapping_sub(r)
    } else {
        r
    }
}

fn chain_chomp_one_mult(a: u16, b: u8) -> u16 {
    let lo = a as u8;
    let magnitude = if (lo as i8) < 0 {
        (0u8).wrapping_sub(lo)
    } else {
        lo
    };
    let product = ((magnitude as u16 * b as u16) >> 8) as u8;
    if (lo as i8) < 0 {
        !(product as u16)
    } else {
        product as u16
    }
}
