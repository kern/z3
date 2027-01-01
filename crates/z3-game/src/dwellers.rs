//! What lives in dungeons, shops and caves. From the last part of
//! `c/src/sprite_main.c`, function by function.
//!
//! What other files do for them goes through [`DwellersRuntime`].

mod arrghus;
mod bees;
mod bones;
mod bullies;
mod creatures;
mod grove;
mod hazards;
mod kholdstare;
mod kiki;
mod mothula;
mod old_man;
mod platforms;
mod shops;
mod wizard;

use crate::fields as at;
use crate::sprite::SpriteHitBox;
use crate::sprite_state::SpriteField;
use crate::story_state::StoryAccess;
use crate::{cel, game::Game};
use z3_engine::characters::sprite::Sprite;
use z3_engine::hero::Hero;
use z3_engine::state::numbers::Amount;
use z3_kit::natives::Warlock;
use z3_kit::natives::minigames::Game as ChestGame;
use z3_kit::natives::{Mind, orbit::swing};
use z3_kit::shop::{Deal, deal};

pub type DrawPiece = (i8, i8, u16, u8);

pub trait DwellersRuntime: z3_engine::characters::sprite::SpriteHooks {
    fn random(&mut self, _game: &mut Game<'_>) -> u8 {
        0
    }
    fn project_speed(
        &mut self,
        _game: &mut Game<'_>,
        _k: usize,
        _x: u16,
        _y: u16,
        _speed: u8,
    ) -> (i8, i8) {
        (0, 0)
    }
    fn hit_boxes_overlap(&mut self, _hb: &SpriteHitBox) -> bool {
        false
    }
    fn player_bee_hone_in_on_target(&mut self, _game: &mut Game<'_>, _target: usize, _bee: usize) {}
    fn spawn_bee_sparkle(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn prep_cel(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn firebar_prep_cel(&mut self, _game: &mut Game<'_>, _k: usize) -> Option<(u16, u16, u8)> {
        None
    }
    fn prep_cel_coords(&mut self, _game: &mut Game<'_>, _k: usize) -> Option<(u16, u16, u8)> {
        None
    }
    fn spawn_poof_garnish(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn draw_multiple(&mut self, _game: &mut Game<'_>, _k: usize, _pieces: &[DrawPiece]) {}
    fn draw_multiple_player_deferred_with_shadow(
        &mut self,
        _game: &mut Game<'_>,
        _k: usize,
        _pieces: &[DrawPiece],
    ) {
    }
    fn draw_single_large(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn draw_single_small(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn draw_distress(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn allocate_cel_region_b(&mut self, _game: &mut Game<'_>, _bytes: u8) {}
    fn draw_large_shadow2(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn draw_shadow_custom(&mut self, _game: &mut Game<'_>, _k: usize, _y: u8) {}
    fn show_message(&mut self, _game: &mut Game<'_>, _message: u16) {}
    /// Shows a message without stopping what the hero is doing.
    fn show_message_quietly(&mut self, _game: &mut Game<'_>, _message: u16) {}
    fn queue_sfx2(&mut self, _game: &mut Game<'_>, _k: usize, _sfx: u8) {}
    fn queue_sfx3(&mut self, _game: &mut Game<'_>, _k: usize, _sfx: u8) {}
    fn link_receive_item_same_way(&mut self, _game: &mut Game<'_>, _item: u8) {}
    fn rapid_terminate_receive_item(&mut self, _game: &mut Game<'_>) {}
    fn link_handle_velocity(&mut self, _game: &mut Game<'_>) {}
    fn link_handle_moving_animation(&mut self, _game: &mut Game<'_>) {}
    fn spawn_superficial_bomb_blast(&mut self, _game: &mut Game<'_>, _k: usize) -> Option<usize> {
        None
    }
    fn pipe_validate_entry(&mut self, _game: &mut Game<'_>) -> bool {
        false
    }
    fn link_reset_properties_a(&mut self, _game: &mut Game<'_>) {}
    fn load_follower_graphics(&mut self, _game: &mut Game<'_>) {}
    fn become_follower(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn set_enemy_damage(&mut self, _game: &mut Game<'_>, _index: usize, _value: u8) {}
    fn update_common_tile(&mut self, _game: &mut Game<'_>, _x: u16, _y: u16, _tile: u8) {}
    fn garnish_alloc_low(&mut self, _game: &mut Game<'_>) -> Option<usize> {
        None
    }
    fn garnish_alloc(&mut self, _game: &mut Game<'_>) -> Option<usize> {
        None
    }
    fn garnish_alloc_with_limit(&mut self, game: &mut Game<'_>, limit: usize) -> Option<usize> {
        self.garnish_alloc(game).filter(|slot| *slot <= limit)
    }
    fn garnish_alloc_overwrite_old(&mut self, _game: &mut Game<'_>) -> usize {
        0
    }
    fn spawn_dynamic(
        &mut self,
        _game: &mut Game<'_>,
        _parent: usize,
        _kind: u8,
    ) -> Option<(usize, u16, u16, u8)> {
        None
    }
    fn spawn_dynamic_ex(
        &mut self,
        game: &mut Game<'_>,
        parent: usize,
        kind: u8,
        _slots: usize,
    ) -> Option<(usize, u16, u16, u8)> {
        self.spawn_dynamic(game, parent, kind)
    }
    fn project_speed_towards_link(
        &mut self,
        _game: &mut Game<'_>,
        _k: usize,
        _speed: u8,
    ) -> (i8, i8) {
        (0, 0)
    }
    fn link_reset_swimming(&mut self, _game: &mut Game<'_>) {}
    fn agahnim_warp_shadow_filter(&mut self, _game: &mut Game<'_>, _index: usize) {}
    fn agahnim_apply_motion_blur(&mut self, _game: &mut Game<'_>, _k: usize) -> Option<usize> {
        None
    }
    fn spawn_phantom_ganon(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn dwellers_prepare_dungeon_exit_from_boss_fight(&mut self, _game: &mut Game<'_>) {}
    fn palette_filter_sp5f(&mut self, _game: &mut Game<'_>) {}
    fn dwellers_stalfos_draw(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn dwellers_zazak_draw(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn dwellers_spawn_big_splash(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn dwellers_old_mountain_man_draw(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn dwellers_cache_camera_properties(&mut self, _game: &mut Game<'_>) {}
    fn kiki_lying_in_wait(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn draw_shadow(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn draw_big_shadow(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn draw_large_water_turbulence(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn repel_dash(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn kholdstare_shell_palette_filtering(&mut self, _game: &mut Game<'_>) {}
    fn freezor_draw(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn spawn_lightning(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn spike_trap_draw(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn shopkeeper_draw(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn maze_game_guy_draw(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn babusu_draw(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn draw_antifairy(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn add_sword_charge_sparkle(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn flute_boy_ostrich_draw(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn wizzbeam(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn wizzrobe_draw(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn wallmaster_send_player_to_last_entrance(&mut self, _game: &mut Game<'_>) {}
    fn link_initialize(&mut self, _game: &mut Game<'_>) {}
    fn bee_put_in_bottle(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn mothula_draw(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn thief_draw(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn drinking_guy_draw(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn goriya_draw(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn crystal_maiden_draw(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn kholdstare_draw(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn sprite_94_tile(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn spawn_small_splash(&mut self, _game: &mut Game<'_>, _k: usize) {}
}

/// What lies in shops.
#[derive(Clone, Copy)]
enum Ware {
    Potion,
    FighterShield,
    FireShield,
    Heart,
    Arrows,
    Bombs,
    Bee,
}

/// How a shop turns the hero away, always with a beep.
#[derive(Clone, Copy)]
enum Refusal {
    Says(u16),
    /// The same, but only if the hero is still asking.
    Answers(u16),
    Beeps,
}

pub struct Dwellers<'a, 'r, R: DwellersRuntime> {
    pub game: &'a mut Game<'r>,
    pub runtime: &'a mut R,
}

impl<'a, 'r, R: DwellersRuntime> Dwellers<'a, 'r, R> {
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

impl<R: DwellersRuntime> Dwellers<'_, '_, R> {
    /// Dispatch the active sprite kinds owned by this final source bank.
    /// Returns false for kinds owned by an earlier/later translation bank.
    pub fn dispatch_active(&mut self, k: usize, kind: u8) -> bool {
        match kind {
            0x79 => self.sprite_79_bee(k),
            0x7a => self.sprite_7a_agahnim(k),
            0x7b => self.sprite_7b_agahnim_balls(k),
            0x7c => self.sprite_7c_green_stalfos(k),
            0x7d => self.sprite_7d_big_spike(k),
            0x7e | 0x7f => self.sprite_7e_firebar_clockwise(k),
            0x80 => self.sprite_80_firesnake(k),
            0x81 => self.sprite_81_hover(k),
            0x82 => self.sprite_82_antifairy_circle(k),
            0x83 | 0x84 => self.sprite_83_green_eyegore(k),
            0x85 => self.sprite_85_yellow_stalfos(k),
            0x86 => self.sprite_86_kodongo(k),
            0x87 => self.sprite_87_kodongo_fire(k),
            0x88 => self.sprite_88_mothula(k),
            0x89 => self.sprite_89_mothula_beam(k),
            0x8a => self.sprite_8a_spike_block(k),
            0x8b => self.sprite_8b_gibdo(k),
            0x8c => self.sprite_8c_arrghus(k),
            0x8d => self.sprite_8d_arrghi(k),
            0x8e => self.sprite_8e_terrorpin(k),
            0x8f => self.sprite_8f_blob(k),
            0x90 => self.sprite_90_wallmaster(k),
            0x91 => self.sprite_91_stalfos_knight(k),
            0x93 => self.sprite_93_bumper(k),
            0x94 => self.sprite_94_pirogusu(k),
            0x95..=0x98 => self.sprite_95_laser_eye_left(k),
            0x99 => self.sprite_99_pengator(k),
            0x9a => self.sprite_9a_kyameron(k),
            0x9b => self.sprite_9b_wizzrobe(k),
            0x9c | 0x9d => self.sprite_9c_zoro(k),
            0x9e => self.sprite_9e_haunted_grove_ostritch(k),
            0x9f => self.sprite_9f_haunted_grove_rabbit(k),
            0xa0 => self.sprite_a0_haunted_grove_bird(k),
            0xa1 => self.sprite_a1_freezor(k),
            0xa2 => self.sprite_a2_kholdstare(k),
            0xa3 => self.sprite_a3_kholdstare_shell(k),
            0xa4 => self.sprite_a4_falling_ice(k),
            0xa5 | 0xa6 => self.sprite_zazak_main(k),
            0xa7 => self.sprite_a7_stalfos(k),
            0xab => self.sprite_ab_crystal_maiden(k),
            0xac => self.sprite_ac_apple(k),
            0xad => self.sprite_ad_old_man(k),
            0xae..=0xb1 => self.sprite_ae_pipe_down(k),
            0xb2 => self.sprite_b2_player_bee(k),
            0xb3 => self.sprite_b3_pedestal_plaque(k),
            0xb4 => self.sprite_b4_purple_chest(k),
            0xb5 => self.sprite_b5_bomb_shop(k),
            0xb6 => self.sprite_b6_kiki(k),
            0xb7 => self.sprite_b7_blind_maiden(k),
            0xb8 => self.sprite_b8_dialogue_tester(k),
            0xb9 => self.sprite_b9_bully_and_pink_ball(k),
            0xba => self.sprite_ba_whirlpool(k),
            0xbb => self.sprite_bb_shopkeeper(k),
            0xbc => self.sprite_bc_drunkard(k),
            0xed | 0xef..=0xf1 => self.sprite_ed_somaria_platform(k),
            _ => return false,
        }
        true
    }

    pub fn dispatch_prep(&mut self, k: usize, kind: u8) -> bool {
        match kind {
            0x82 => self.sprite_prep_antifairy_circle(k),
            0x83 | 0x84 => self.sprite_prep_eyegore(k),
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
    fn set_sprite_x(&mut self, k: usize, value: u16) {
        let [lo, hi] = value.to_le_bytes();
        self.game.set_sprite_x_low(k, lo);
        self.game.set_sprite_x_high(k, hi);
    }
    #[inline]
    fn set_sprite_y(&mut self, k: usize, value: u16) {
        let [lo, hi] = value.to_le_bytes();
        self.game.set_sprite_y_low(k, lo);
        self.game.set_sprite_y_high(k, hi);
    }
    fn set_garnish_x(&mut self, j: usize, value: u16) {
        self.game.garnish_mut(j).set_x(value);
    }
    fn set_garnish_y(&mut self, j: usize, value: u16) {
        self.game.garnish_mut(j).set_y(value);
    }

    pub fn faerie_handle_movement(&mut self, k: usize) {
        let frame = self.game.scene().frame;
        self.game.set_sprite_graphics(k, frame >> 3 & 1);
        if self.game.scene().indoors != 0 && self.game.sprite(k).aux1_delay() == 0 {
            if self.body().sprite_check_tile_collision(k) & 3 != 0 {
                self.game.set_sprite_signed_field(
                    k,
                    SpriteField::VelocityX,
                    self.game
                        .sprite(k)
                        .signed_field(SpriteField::VelocityX)
                        .wrapping_neg(),
                );
                self.game.set_sprite_signed_field(
                    k,
                    SpriteField::ScratchD,
                    self.game
                        .sprite(k)
                        .signed_field(SpriteField::ScratchD)
                        .wrapping_neg(),
                );
                self.game.set_sprite_aux1_delay(k, 32);
            }
            if self.game.sprite(k).wall_collision() & 12 != 0 {
                self.game.set_sprite_signed_field(
                    k,
                    SpriteField::VelocityY,
                    self.game
                        .sprite(k)
                        .signed_field(SpriteField::VelocityY)
                        .wrapping_neg(),
                );
                self.game.set_sprite_signed_field(
                    k,
                    SpriteField::ScratchA,
                    self.game
                        .sprite(k)
                        .signed_field(SpriteField::ScratchA)
                        .wrapping_neg(),
                );
                self.game.set_sprite_aux1_delay(k, 32);
            }
        }
        let xv = self.game.sprite(k).signed_field(SpriteField::VelocityX);
        if xv != 0 {
            let f = self.game.sprite(k).cel_flags();
            self.game
                .set_sprite_cel_flags(k, if xv < 0 { f & !0x40 } else { f | 0x40 });
        }
        self.body().sprite_move_xy(k);
        if frame & 63 == 0 {
            let x =
                (self.game.hero().x & !0xff).wrapping_add(self.runtime.random(self.game) as u16);
            let y =
                (self.game.hero().y & !0xff).wrapping_add(self.runtime.random(self.game) as u16);
            let (yv, xv) = self.runtime.project_speed(self.game, k, x, y, 16);
            self.game
                .set_sprite_signed_field(k, SpriteField::ScratchA, yv);
            self.game
                .set_sprite_signed_field(k, SpriteField::ScratchD, xv);
        }
        if frame & 15 == 0 {
            let y = ((self.game.sprite(k).signed_field(SpriteField::ScratchA) as i16
                + self.game.sprite(k).signed_field(SpriteField::VelocityY) as i16)
                >> 1) as i8;
            let x = ((self.game.sprite(k).signed_field(SpriteField::ScratchD) as i16
                + self.game.sprite(k).signed_field(SpriteField::VelocityX) as i16)
                >> 1) as i8;
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityY, y);
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityX, x);
        }
        self.body().sprite_move_z(k);
        let dz = if self.runtime.random(self.game) & 1 != 0 {
            -1
        } else {
            1
        };
        self.game.set_sprite_signed_field(
            k,
            SpriteField::VelocityZ,
            self.game
                .sprite(k)
                .signed_field(SpriteField::VelocityZ)
                .wrapping_add(dz),
        );
        let z = self.game.sprite(k).z();
        if z < 8 {
            self.game.set_sprite_z(k, 8);
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityZ, 5);
        } else if z >= 24 {
            self.game.set_sprite_z(k, 24);
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityZ, -5);
        }
    }
}

#[cfg(test)]
mod tests;
