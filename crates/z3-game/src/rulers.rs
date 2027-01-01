//! The rulers of dungeons and the larger creatures. From the third part of
//! `c/src/sprite_main.c`, function by function.
//!
//! What other files do for them goes through [`RulersRuntime`].

mod blind;
mod catfish;
mod creatures;
mod effects;
mod fairies;
mod ganon;
mod helmasaur;
mod moldorm;
mod swamola;
mod thief;
mod trees;
mod trinexx;
mod vitreous;
mod wizard;

use crate::boss_state::*;
use crate::fields as at;
use crate::folk::{
    GANON_DRAW_CHARACTER, GANON_DRAW_CHARACTER_2, GANON_DRAW_FLAGS, GANON_DRAW_FLAGS_2,
    GANON_DRAW_X, GANON_DRAW_Y, LARGE_SHADOW_DRAW_DATA,
};
use crate::game::Game;
use crate::sprite::PrepCelCoordsRet;
use z3_engine::characters::sprite::Sprite;
use z3_engine::state::numbers::Amount;
use z3_kit::natives::gifts::GreatFish;
use z3_kit::natives::minigames;
use z3_kit::natives::trails;
use z3_kit::natives::{Head, Hooded, King, KingsCast};
use z3_kit::natives::{Mind, orbit::swing};

type DrawPiece = (i8, i8, u16, u8);

/// The numbers of the original's king and what he makes.
const KINGS_CAST: KingsCast = KingsCast {
    king: 0xd6,
    stunned: 0xd7,
    weapon: 0xc9,
};

const DIGGING: minigames::Game = minigames::Game {
    asks: 0x187,
    price: 80,
    begins: 0x188,
    no: 0x189,
    goes_on: 0x18a,
    over: 0x18b,
};

pub trait RulersRuntime: z3_engine::characters::sprite::SpriteHooks {
    fn direction_to_face_link_with_differences(
        &mut self,
        _game: &mut Game<'_>,
        _k: usize,
    ) -> (u8, u8) {
        (0, 0)
    }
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
    fn last_draw_info(&self) -> PrepCelCoordsRet {
        PrepCelCoordsRet::default()
    }
    fn draw_shadow(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn draw_shadow_custom(&mut self, _game: &mut Game<'_>, _k: usize, _size: u8) {}
    fn antfairy_draw(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn antfairy_retile(&mut self, _game: &mut Game<'_>, _chars: u8) {}
    fn is_right_of_link(&mut self, _game: &mut Game<'_>, _k: usize) -> (u8, i8) {
        (0, 0)
    }
    fn extinguish_torch(&mut self, _game: &mut Game<'_>, _adjust_translucency: bool) {}
    fn convert_velocity_to_angle(&mut self, _x: u8, _y: u8) -> u8 {
        0
    }
    fn draw_single_large(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn garnish_alloc_overwrite_old(&mut self, _game: &mut Game<'_>) -> usize {
        0
    }
    fn spawn_fireball(&mut self, _game: &mut Game<'_>, _k: usize) -> Option<usize> {
        None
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
    fn draw_single_small(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn draw_big_shadow(&mut self, _game: &mut Game<'_>, _k: usize, _animation: u8) {}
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
    fn giant_moldorm_draw_segment(&mut self, _game: &mut Game<'_>, _k: usize, _offset: u8) {}
    fn giant_moldorm_draw_segment_ab(&mut self, _game: &mut Game<'_>, _k: usize, _lookback: u8) {}
    fn draw_water_ripple_with_cel_adjust(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn cel_allocate_region_a(&mut self, _game: &mut Game<'_>, _bytes: u8) {}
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
    fn trinexx_flash_shell_palette(&mut self, _game: &mut Game<'_>, _blue: bool, _flash: bool) {}
}

pub struct Rulers<'a, 'r, R: RulersRuntime> {
    pub game: &'a mut Game<'r>,
    pub runtime: &'a mut R,
}

impl<'a, 'r, R: RulersRuntime> Rulers<'a, 'r, R> {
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

impl<R: RulersRuntime> Rulers<'_, '_, R> {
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
