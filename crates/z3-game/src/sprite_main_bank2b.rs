//! Translation of the final `sprite_main.c` bank (definitions beginning on
//! canonical source lines 20001..=25878).
//!
//! Calls owned by another
//! translation unit cross the small [`SpriteMainBank2bRuntime`] seam.

#![allow(dead_code)]
#![allow(
    clippy::too_many_arguments,
    clippy::collapsible_if,
    clippy::if_same_then_else
)]

use crate::boss_state::*;
use crate::fields as at;
use crate::sprite::SpriteHitBox;
use crate::sprite_state::SpriteField;
use crate::story_state::StoryAccess;
use crate::{cel, game::Game};
use z3_engine::numbers::Amount;

pub type DrawPiece = (i8, i8, u16, u8);

pub trait SpriteMainBank2bRuntime {
    fn return_if_inactive(&mut self, _game: &mut Game<'_>, _k: usize) -> bool {
        false
    }
    fn return_if_recoiling(&mut self, _game: &mut Game<'_>, _k: usize) -> bool {
        false
    }
    fn return_if_paused(&mut self, _game: &mut Game<'_>, _k: usize) -> bool {
        false
    }
    fn move_xy(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn move_x(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn move_z(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn move_xyz(&mut self, game: &mut Game<'_>, k: usize) {
        self.move_xy(game, k);
        self.move_z(game, k);
    }
    fn check_tile_collision(&mut self, _game: &mut Game<'_>, _k: usize) -> u8 {
        0
    }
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
    fn check_damage_to_link(&mut self, _game: &mut Game<'_>, _k: usize) -> bool {
        false
    }
    fn check_damage_same_layer(&mut self, _game: &mut Game<'_>, _k: usize) -> bool {
        false
    }
    fn check_if_link_is_busy(&mut self, _game: &mut Game<'_>) -> bool {
        false
    }
    fn check_damage_ignore_layer(&mut self, _game: &mut Game<'_>, _k: usize) -> bool {
        false
    }
    fn check_damage_to_and_from_link(&mut self, _game: &mut Game<'_>, _k: usize) -> bool {
        false
    }
    fn check_damage_from_link(&mut self, _game: &mut Game<'_>, _k: usize) -> u8 {
        0
    }
    fn check_if_room_is_clear(&mut self, _game: &mut Game<'_>) -> bool {
        false
    }
    fn check_if_screen_is_clear(&mut self, _game: &mut Game<'_>) -> bool {
        false
    }
    fn player_setup_action_hit_box(&mut self, _game: &mut Game<'_>, _hb: &mut SpriteHitBox) {}
    fn hit_boxes_overlap(&mut self, _hb: &SpriteHitBox) -> bool {
        false
    }
    fn setup_sprite_hit_box(&mut self, _game: &mut Game<'_>, _k: usize, _hb: &mut SpriteHitBox) {}
    fn give_damage(&mut self, _game: &mut Game<'_>, _k: usize, _damage: u8, _hit_timer: u8) {}
    fn player_bee_hone_in_on_target(&mut self, _game: &mut Game<'_>, _target: usize, _bee: usize) {}
    fn direction_to_face_link(&mut self, _game: &mut Game<'_>, _k: usize) -> u8 {
        0
    }
    fn is_below_link(&mut self, _game: &mut Game<'_>, _k: usize) -> u8 {
        0
    }
    fn is_right_of_link(&mut self, _game: &mut Game<'_>, _k: usize) -> u8 {
        0
    }
    fn spawn_sparkle(&mut self, _game: &mut Game<'_>, _k: usize, _x: i8, _y: i8) {}
    fn spawn_bee_sparkle(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn spawn_sparkle_limited(&mut self, game: &mut Game<'_>, k: usize, x: i8, y: i8) {
        self.spawn_sparkle(game, k, x, y)
    }
    fn prep_cel(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn firebar_prep_cel(&mut self, _game: &mut Game<'_>, _k: usize) -> Option<(u16, u16, u8)> {
        None
    }
    fn prep_cel_coords(&mut self, _game: &mut Game<'_>, _k: usize) -> Option<(u16, u16, u8)> {
        None
    }
    fn spawn_poof_garnish(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn get_tile_attribute(&mut self, _game: &mut Game<'_>, _x: &mut u16, _y: u16) -> u8 {
        0
    }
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
    fn guruguru_bar_sin(&mut self, _angle: u16, _radius: u8) -> i8 {
        0
    }
    fn convert_velocity_to_angle(&mut self, _x: i8, _y: i8) -> u8 {
        0
    }
    fn arrgi_sin(&mut self, _angle: u16, _radius: u8) -> i8 {
        0
    }
    fn attempt_damage_to_link_plus_recoil(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn allocate_cel_region_b(&mut self, _game: &mut Game<'_>, _bytes: u8) {}
    fn allocate_cel_region_c(&mut self, _game: &mut Game<'_>, _bytes: u8) {}
    fn draw_large_shadow2(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn draw_shadow_custom(&mut self, _game: &mut Game<'_>, _k: usize, _y: u8) {}
    fn correct_cel_entries(&mut self, _game: &mut Game<'_>, _k: usize, _count: u8, _value: u8) {}
    fn behave_as_barrier(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn show_message(&mut self, _game: &mut Game<'_>, _message: u16) {}
    /// Shows a message without stopping what the hero is doing.
    fn show_message_quietly(&mut self, _game: &mut Game<'_>, _message: u16) {}
    fn show_solicited_message(&mut self, _game: &mut Game<'_>, _k: usize, _message: u16) -> u16 {
        0
    }
    fn show_message_on_contact(&mut self, _game: &mut Game<'_>, _k: usize, _message: u16) -> u16 {
        0
    }
    fn queue_sfx2(&mut self, _game: &mut Game<'_>, _k: usize, _sfx: u8) {}
    fn queue_sfx3(&mut self, _game: &mut Game<'_>, _k: usize, _sfx: u8) {}
    fn link_receive_item(&mut self, _game: &mut Game<'_>, _item: u8) {}
    fn rapid_terminate_receive_item(&mut self, _game: &mut Game<'_>) {}
    fn link_handle_velocity(&mut self, _game: &mut Game<'_>) {}
    fn link_handle_moving_animation(&mut self, _game: &mut Game<'_>) {}
    fn handle_indoor_camera_and_doors(&mut self, _game: &mut Game<'_>) {}
    fn spawn_superficial_bomb_blast(&mut self, _game: &mut Game<'_>, _k: usize) -> Option<usize> {
        None
    }
    fn pipe_validate_entry(&mut self, _game: &mut Game<'_>) -> bool {
        false
    }
    fn link_reset_properties_a(&mut self, _game: &mut Game<'_>) {}
    fn halt_all_movement(&mut self, _game: &mut Game<'_>) {}
    fn load_follower_graphics(&mut self, _game: &mut Game<'_>) {}
    fn become_follower(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn track_body_to_head(&mut self, _game: &mut Game<'_>, _k: usize) {}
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
    fn place_weapon_tink(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn apply_speed_towards_link(&mut self, _game: &mut Game<'_>, _k: usize, _speed: u8) {}
    fn approach_target_speed(&mut self, _game: &mut Game<'_>, _k: usize, _x: i8, _y: i8) {}
    fn project_speed_towards_link(
        &mut self,
        _game: &mut Game<'_>,
        _k: usize,
        _speed: u8,
    ) -> (i8, i8) {
        (0, 0)
    }
    fn link_cancel_dash(&mut self, _game: &mut Game<'_>) {}
    fn link_reset_swimming(&mut self, _game: &mut Game<'_>) {}
    fn agahnim_warp_shadow_filter(&mut self, _game: &mut Game<'_>, _index: usize) {}
    fn agahnim_apply_motion_blur(&mut self, _game: &mut Game<'_>, _k: usize) -> Option<usize> {
        None
    }
    fn spawn_phantom_ganon(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn bank2b_prepare_dungeon_exit_from_boss_fight(&mut self, _game: &mut Game<'_>) {}
    fn palette_filter_sp5f(&mut self, _game: &mut Game<'_>) {}
    fn bank2b_stalfos_draw(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn bank2b_zazak_draw(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn bank2b_place_rupulse_spark(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn bank2b_spawn_big_splash(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn bank2b_old_mountain_man_draw(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn bank2b_cache_camera_properties(&mut self, _game: &mut Game<'_>) {}
    fn kiki_lying_in_wait(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn draw_shadow(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn draw_big_shadow(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn draw_large_water_turbulence(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn nullify_hookshot_drag(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn repel_dash(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn kholdstare_shell_palette_filtering(&mut self, _game: &mut Game<'_>) {}
    fn freezor_draw(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn manually_set_death_flag_uw(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn get_16bit_coords(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn allocate_cel_defer_to_player(&mut self, _game: &mut Game<'_>, _k: usize) {}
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
    fn laser_beam_build_up_garnish(&mut self, _game: &mut Game<'_>, _k: usize) {}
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

pub struct SpriteMainBank2b<'a, 'r, R: SpriteMainBank2bRuntime> {
    pub game: &'a mut Game<'r>,
    pub runtime: &'a mut R,
}

impl<R: SpriteMainBank2bRuntime> SpriteMainBank2b<'_, '_, R> {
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

    // Entries above the self-contained shop/platform tail retain an explicit
    // integration seam while their callees are migrated from the adjacent bank.

    pub fn stalfos_skellington(&mut self, k: usize) {
        const ANIM: [u8; 4] = [8, 9, 10, 11];
        const CHECK_DIR: [u8; 4] = [3, 2, 1, 0];
        let near = self.game.sprite(k).state() == 9
            && self
                .game
                .get_u16(at::LINK_X_COORD)
                .wrapping_sub(self.sprite_x(k))
                .wrapping_add(40)
                < 80
            && self
                .game
                .get_u16(at::LINK_Y_COORD)
                .wrapping_sub(self.sprite_y(k))
                .wrapping_add(48)
                < 80
            && self.game.get_u8(at::PLAYER_CEL_Y_OFFSET) != 0x80
            && (self.game.sprite(k).z() | self.game.sprite(k).pause()) == 0
            && self.game.sprite(k).floor() == self.game.get_u8(at::LINK_IS_ON_LOWER_LEVEL);
        if near {
            let dir = self.runtime.direction_to_face_link(self.game, k);
            let b = self.game.get_u8(at::BUTTON_B_FRAMES);
            let jump = if self.game.get_u8(at::LINK_IS_RUNNING) == 0 {
                if b >= 0x90 {
                    true
                } else if (b.wrapping_sub(9) as i8) >= 0 {
                    false
                } else {
                    dir != CHECK_DIR[(self.game.get_u8(at::LINK_DIRECTION_FACING) >> 1) as usize]
                }
            } else {
                dir != CHECK_DIR[(self.game.get_u8(at::LINK_DIRECTION_FACING) >> 1) as usize]
            };
            if jump {
                self.game.set_sprite_scratch_d(k, dir);
                let (yv, xv) = self.runtime.project_speed_towards_link(self.game, k, 32);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityX, xv.wrapping_neg());
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityY, yv.wrapping_neg());
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityZ, 32);
                self.runtime.queue_sfx3(self.game, k, 0x13);
                self.game
                    .set_sprite_z(k, self.game.sprite(k).z().wrapping_add(1));
            }
        }
        if self.game.sprite(k).z() == 0 {
            self.sprite_zazak_main(k);
            return;
        }
        self.game
            .set_sprite_graphics(k, ANIM[self.game.sprite(k).scratch_d() as usize]);
        self.runtime.bank2b_stalfos_draw(self.game, k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        if self.game.sprite(k).scratch_f() != 0 {
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityZ, 0);
        }
        if self.runtime.return_if_recoiling(self.game, k) {
            return;
        }
        self.runtime.check_damage_to_and_from_link(self.game, k);
        let t = self.runtime.check_tile_collision(self.game, k);
        if t & 3 != 0 {
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityX, 0);
        }
        if t & 12 != 0 {
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityY, 0);
        }
        self.runtime.move_xyz(self.game, k);
        self.game.set_sprite_signed_field(
            k,
            SpriteField::VelocityZ,
            self.game
                .sprite(k)
                .signed_field(SpriteField::VelocityZ)
                .wrapping_sub(2),
        );
        if (self.game.sprite(k).z().wrapping_sub(1) as i8) < 0 {
            self.game.set_sprite_z(k, 0);
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityX, 0);
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityY, 0);
            self.runtime.queue_sfx2(self.game, k, 0x21);
            if self.game.sprite(k).subtype() != 0 {
                self.game.set_sprite_aux3_delay(k, 16);
                self.game.set_sprite_subtype2(k, 0);
            }
        }
    }

    pub fn sprite_zazak_main(&mut self, k: usize) {
        const ANIM: [u8; 8] = [6, 4, 0, 2, 7, 5, 1, 3];
        const DELAY: [u8; 4] = [16, 32, 64, 32];
        const XV: [i8; 4] = [16, -16, 0, 0];
        const YV: [i8; 4] = [0, 0, 16, -16];
        const DIR2: [u8; 8] = [2, 3, 2, 3, 0, 1, 0, 1];
        if self.game.sprite(k).scratch_b() != 0 {
            self.fire_phlegm_draw(k);
            if self.runtime.return_if_inactive(self.game, k) {
                return;
            }
            self.game
                .set_sprite_graphics(k, self.game.get_u8(at::FRAME_COUNTER) >> 1 & 1);
            self.runtime.check_damage_to_link(self.game, k);
            self.runtime.move_xy(self.game, k);
            if self.runtime.check_tile_collision(self.game, k) != 0 {
                self.game.set_sprite_state(k, 0);
                self.runtime.bank2b_place_rupulse_spark(self.game, k);
            }
            return;
        }
        let t = self.game.sprite(k).aux3_delay();
        if t != 0 {
            self.game.set_sprite_ai_state(k, 0);
            self.game.set_sprite_main_delay(k, 32);
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityX, 0);
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityY, 0);
            let d = self.runtime.direction_to_face_link(self.game, k);
            self.game.set_sprite_head_direction(k, d);
        }
        if t == 1 {
            self.stalfos_throw_bone(k);
            self.game.set_sprite_subtype2(k, 1);
        }
        let i =
            ((self.game.sprite(k).subtype2() & 1) * 4 + self.game.sprite(k).scratch_d()) as usize;
        self.game.set_sprite_graphics(k, ANIM[i]);
        if self.game.sprite(k).kind() == 0xa7 {
            self.runtime.bank2b_stalfos_draw(self.game, k);
        } else {
            self.runtime.bank2b_zazak_draw(self.game, k);
        }
        if self.runtime.return_if_inactive(self.game, k)
            || self.runtime.return_if_recoiling(self.game, k)
        {
            return;
        }
        self.runtime.check_damage_to_and_from_link(self.game, k);
        self.runtime.move_xy(self.game, k);
        self.runtime.check_tile_collision(self.game, k);
        match self.game.sprite(k).ai_state() {
            0 if self.game.sprite(k).main_delay() == 0 => {
                let r = self.runtime.random(self.game);
                self.game.set_sprite_main_delay(k, DELAY[(r & 3) as usize]);
                self.game.set_sprite_ai_state(k, 1);
                let j = self.game.sprite(k).head_direction() as usize;
                self.game.set_sprite_scratch_d(k, j as u8);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityX, XV[j]);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityY, YV[j]);
            }
            1 => {
                if self.game.sprite(k).wall_collision() != 0 {
                    self.game.set_sprite_main_delay(k, 16);
                } else if self.game.sprite(k).main_delay() != 0 {
                    let g = self.game.sprite(k).scratch_g().wrapping_sub(1);
                    self.game.set_sprite_scratch_g(k, g);
                    if (g as i8) < 0 {
                        self.game.set_sprite_scratch_g(k, 11);
                        self.game
                            .set_sprite_subtype2(k, self.game.sprite(k).subtype2().wrapping_add(1));
                    }
                    return;
                } else if self.game.sprite(k).kind() == 0xa6
                    && self.game.sprite(k).scratch_d()
                        == self.runtime.direction_to_face_link(self.game, k)
                    && self.game.sprite(k).floor() == self.game.get_u8(at::LINK_IS_ON_LOWER_LEVEL)
                {
                    self.game.set_sprite_ai_state(k, 2);
                    self.game.set_sprite_main_delay(k, 48);
                    self.game.set_sprite_aux1_delay(k, 48);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityX, 0);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityY, 0);
                    return;
                } else {
                    self.game.set_sprite_main_delay(k, 32);
                }
                let d = self.game.sprite(k).scratch_d() as usize;
                let r = self.runtime.random(self.game);
                self.game
                    .set_sprite_head_direction(k, DIR2[d * 2 + (r & 1) as usize]);
                self.game.set_sprite_ai_state(k, 0);
                let c = self.game.sprite(k).scratch_c().wrapping_add(1);
                self.game.set_sprite_scratch_c(k, c);
                if c == 4 {
                    self.game.set_sprite_scratch_c(k, 0);
                    let h = self.runtime.direction_to_face_link(self.game, k);
                    self.game.set_sprite_head_direction(k, h);
                    self.game.set_sprite_main_delay(k, 24);
                }
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityX, 0);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityY, 0);
            }
            2 => {
                let d = self.game.sprite(k).main_delay();
                if d == 0 {
                    self.game.set_sprite_ai_state(k, 0);
                } else if d == 24 {
                    self.sprite_spawn_fire_phlegm(k);
                }
            }
            _ => {}
        }
    }

    pub fn sprite_8f_blob(&mut self, k: usize) {
        if self.game.sprite(k).state() == 9 && self.game.sprite(k).scratch_e() != 0 {
            self.game.set_sprite_scratch_e(k, 0);
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityX, 1);
            let t = self.runtime.check_tile_collision(self.game, k);
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityX, 0);
            if t != 0 {
                self.game.set_sprite_state(k, 0);
                return;
            }
            self.runtime.queue_sfx2(self.game, k, 0x20);
        }
        if self.game.sprite(k).scratch_c() != 0 {
            self.game.set_sprite_object_priority(k, 0x30);
        }
        self.zol_draw(k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        if self.game.sprite(k).ai_state() >= 2 {
            self.runtime.check_damage_from_link(self.game, k);
        }
        if self.runtime.return_if_recoiling(self.game, k) {
            return;
        }
        match self.game.sprite(k).ai_state() {
            0 => {
                let bak = self.game.sprite(k).flags4();
                self.game.set_sprite_flags4(k, bak | 9);
                self.game
                    .set_sprite_flags2(k, self.game.sprite(k).flags2() | 0x80);
                let hit = self.runtime.check_damage_to_link(self.game, k);
                self.game.set_sprite_flags4(k, bak);
                if hit {
                    self.game.set_sprite_ai_state(k, 1);
                    self.game.set_sprite_main_delay(k, 127);
                    self.game
                        .set_sprite_flags2(k, self.game.sprite(k).flags2() & !0x80);
                    self.set_sprite_x(k, self.game.get_u16(at::LINK_X_COORD));
                    self.set_sprite_y(k, self.game.get_u16(at::LINK_Y_COORD).wrapping_add(8));
                    self.game.set_sprite_aux4_delay(k, 48);
                    self.game.set_sprite_ignore_projectile(k, 0);
                }
            }
            1 => {
                let d = self.game.sprite(k).main_delay();
                if d == 0 {
                    self.game.set_sprite_ai_state(k, 2);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityZ, 32);
                    self.runtime.apply_speed_towards_link(self.game, k, 16);
                    self.runtime.queue_sfx3(self.game, k, 0x30);
                } else {
                    const G: [u8; 16] = [0, 1, 7, 7, 6, 6, 5, 5, 6, 6, 5, 5, 4, 4, 4, 4];
                    self.game.set_sprite_graphics(k, G[(d >> 3) as usize]);
                }
            }
            2 => {
                let d = self.game.sprite(k).main_delay();
                if d == 0 {
                    self.runtime.check_damage_from_link(self.game, k);
                    self.runtime.move_xy(self.game, k);
                    self.runtime.check_tile_collision(self.game, k);
                    let old = self.game.sprite(k).z();
                    self.runtime.move_z(self.game, k);
                    let zv = self.game.sprite(k).signed_field(SpriteField::VelocityZ);
                    if zv >= -64 {
                        self.game.set_sprite_signed_field(
                            k,
                            SpriteField::VelocityZ,
                            zv.wrapping_sub(2),
                        );
                    }
                    let z = self.game.sprite(k).z();
                    if ((z ^ old) as i8) < 0 && (z as i8) < 0 {
                        self.game
                            .set_sprite_signed_field(k, SpriteField::VelocityZ, 0);
                        self.game.set_sprite_z(k, 0);
                        self.game.set_sprite_scratch_c(k, 0);
                        self.game.set_sprite_main_delay(k, 31);
                        self.game.set_sprite_head_direction(k, 8);
                    }
                } else if d == 1 {
                    self.game.set_sprite_main_delay(k, 32);
                    self.game.set_sprite_ai_state(k, 3);
                    self.game.set_sprite_graphics(k, 0);
                } else {
                    self.game
                        .set_sprite_graphics(k, if (d - 1) >> 4 == 0 { 0 } else { 1 });
                    self.game.set_sprite_signed_field(
                        k,
                        SpriteField::VelocityX,
                        if self.game.get_u8(at::FRAME_COUNTER) >> 1 & 1 == 0 {
                            -8
                        } else {
                            8
                        },
                    );
                    self.runtime.move_x(self.game, k);
                }
            }
            3 => {
                self.runtime.check_damage_to_link(self.game, k);
                if self.game.sprite(k).aux1_delay() == 0 {
                    self.runtime.apply_speed_towards_link(self.game, k, 48);
                    let r = self.runtime.random(self.game);
                    self.game.set_sprite_aux1_delay(k, r & 63 | 96);
                    let f = self.game.sprite(k).cel_flags() & 0x3f
                        | if self.game.sprite(k).signed_field(SpriteField::VelocityX) < 0 {
                            0x40
                        } else {
                            0
                        };
                    self.game.set_sprite_cel_flags(k, f);
                }
                if self.game.sprite(k).aux2_delay() == 0 {
                    let s = self.game.sprite(k).subtype2().wrapping_add(1);
                    self.game.set_sprite_subtype2(k, s);
                    if (s & 14) == 0 && self.game.sprite(k).wall_collision() == 0 {
                        self.runtime.move_xy(self.game, k);
                        let g = self.game.sprite(k).scratch_g().wrapping_add(1);
                        self.game.set_sprite_scratch_g(k, g);
                        if g == self.game.sprite(k).head_direction() {
                            self.game.set_sprite_scratch_g(k, 0);
                            let r = self.runtime.random(self.game);
                            self.game.set_sprite_aux2_delay(k, (r & 31) + 64);
                            let r = self.runtime.random(self.game);
                            self.game.set_sprite_head_direction(k, r & 31 | 16);
                        }
                    }
                    self.runtime.check_tile_collision(self.game, k);
                    self.game.set_sprite_graphics(k, (s & 8) >> 3);
                } else {
                    self.game.set_sprite_graphics(
                        k,
                        u8::from(self.game.sprite(k).aux2_delay() & 0x10 != 0),
                    );
                }
            }
            _ => {}
        }
    }

    pub fn sprite_91_stalfos_knight(&mut self, k: usize) {
        if self.game.sprite(k).ai_state() == 0 {
            self.runtime.prep_cel(self.game, k);
        } else {
            self.stalfos_knight_draw(k);
        }
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        if self.game.sprite(k).hit_timer() & 127 == 1 {
            self.game.set_sprite_hit_timer(k, 0);
            self.game.set_sprite_ai_state(k, 6);
            self.game.set_sprite_main_delay(k, 255);
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityX, 0);
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityY, 0);
            self.runtime.set_enemy_damage(self.game, 0x918, 2);
        }
        if self.runtime.return_if_recoiling(self.game, k) {
            return;
        }
        let ground = |this: &mut Self| {
            this.game.set_sprite_ai_state(k, 2);
            this.game.set_sprite_ignore_projectile(k, 0);
            this.game.set_sprite_z(k, 0);
            this.game
                .set_sprite_signed_field(k, SpriteField::VelocityZ, 0);
            this.game.set_sprite_main_delay(k, 63);
        };
        match self.game.sprite(k).ai_state() {
            0 => {
                self.game.set_sprite_flags4(k, 9);
                self.game.set_sprite_ignore_projectile(k, 9);
                let old = self.game.sprite(k).flags2();
                self.game.set_sprite_flags2(k, old | 128);
                let hit = self.runtime.check_damage_to_link(self.game, k);
                self.game.set_sprite_flags2(k, old);
                if hit {
                    self.game.set_sprite_z(k, 144);
                    self.game.set_sprite_ai_state(k, 1);
                    self.game.set_sprite_head_direction(k, 2);
                    self.game.set_sprite_graphics(k, 2);
                    self.runtime.queue_sfx2(self.game, k, 0x20);
                }
            }
            1 => {
                let old = self.game.sprite(k).z();
                self.runtime.move_z(self.game, k);
                let zv = self.game.sprite(k).signed_field(SpriteField::VelocityZ);
                if zv >= -64 {
                    self.game.set_sprite_signed_field(
                        k,
                        SpriteField::VelocityZ,
                        zv.wrapping_sub(3),
                    );
                }
                let z = self.game.sprite(k).z();
                if ((old ^ z) as i8) < 0 && (z as i8) < 0 {
                    self.game.set_sprite_ai_state(k, 2);
                    self.game.set_sprite_ignore_projectile(k, 0);
                    self.game.set_sprite_z(k, 0);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityZ, 0);
                    self.game.set_sprite_main_delay(k, 63);
                }
            }
            2 => {
                self.runtime.set_enemy_damage(self.game, 0x918, 0);
                self.runtime.check_damage_to_and_from_link(self.game, k);
                let d = self.game.sprite(k).main_delay();
                if d == 0 {
                    self.game.set_sprite_ai_state(k, 3);
                    let r = self.runtime.random(self.game);
                    self.game.set_sprite_scratch_b(k, r & 63);
                    self.game.set_sprite_main_delay(k, 127);
                } else {
                    self.game
                        .set_sprite_scratch_c(k, if d >> 5 == 0 { 0 } else { 1 });
                    self.game
                        .set_sprite_graphics(k, if d >> 5 == 0 { 0 } else { 1 });
                    self.game.set_sprite_head_direction(k, 2);
                }
            }
            3 => {
                self.runtime.check_damage_to_and_from_link(self.game, k);
                let d = self.game.sprite(k).main_delay();
                if d == self.game.sprite(k).scratch_b() {
                    let h = self.runtime.is_right_of_link(self.game, k);
                    self.game.set_sprite_head_direction(k, h);
                    self.game.set_sprite_ai_state(k, 4);
                    self.game.set_sprite_main_delay(k, 32);
                } else {
                    const DIR: [u8; 16] = [0, 0, 0, 2, 1, 1, 1, 2, 0, 0, 0, 2, 1, 1, 1, 2];
                    self.game
                        .set_sprite_head_direction(k, DIR[(d >> 3) as usize]);
                    self.game.set_sprite_scratch_c(k, 0);
                    self.game.set_sprite_graphics(k, 0);
                }
            }
            4 => {
                self.runtime.check_damage_to_and_from_link(self.game, k);
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 5);
                    self.game.set_sprite_main_delay(k, 255);
                    self.game.set_sprite_aux1_delay(k, 32);
                }
                self.game.set_sprite_scratch_c(k, 1);
                self.game.set_sprite_graphics(k, 1);
            }
            5 => {
                self.runtime.check_damage_to_and_from_link(self.game, k);
                if self.game.sprite(k).aux1_delay() == 0 {
                    self.runtime.move_xyz(self.game, k);
                    self.runtime.check_tile_collision(self.game, k);
                    let zv = self.game.sprite(k).signed_field(SpriteField::VelocityZ);
                    if zv >= -64 {
                        self.game.set_sprite_signed_field(
                            k,
                            SpriteField::VelocityZ,
                            zv.wrapping_sub(2),
                        );
                    }
                    if (self.game.sprite(k).z().wrapping_sub(1) as i8) < 0 {
                        self.game.set_sprite_z(k, 0);
                        self.game
                            .set_sprite_signed_field(k, SpriteField::VelocityZ, 0);
                        if self.game.sprite(k).main_delay() == 0 {
                            ground(self);
                            return;
                        }
                        self.game.set_sprite_aux1_delay(k, 16);
                    }
                    self.game.set_sprite_graphics(
                        k,
                        if self.game.sprite(k).signed_field(SpriteField::VelocityZ) < 24 {
                            2
                        } else {
                            0
                        },
                    );
                } else {
                    if self.game.sprite(k).aux1_delay() == 1 {
                        self.game
                            .set_sprite_signed_field(k, SpriteField::VelocityZ, 48);
                        self.runtime.apply_speed_towards_link(self.game, k, 16);
                        let h = self.runtime.is_right_of_link(self.game, k);
                        self.game.set_sprite_head_direction(k, h);
                        self.runtime.queue_sfx3(self.game, k, 0x13);
                    }
                    self.game.set_sprite_scratch_c(k, 1);
                    self.game.set_sprite_graphics(k, 1);
                }
            }
            6 => {
                self.runtime.move_xyz(self.game, k);
                self.runtime.check_tile_collision(self.game, k);
                let zv = self.game.sprite(k).signed_field(SpriteField::VelocityZ);
                if zv >= -64 {
                    self.game.set_sprite_signed_field(
                        k,
                        SpriteField::VelocityZ,
                        zv.wrapping_sub(2),
                    );
                }
                if (self.game.sprite(k).z().wrapping_sub(1) as i8) < 0 {
                    self.game.set_sprite_z(k, 0);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityZ, 0);
                }
                let j = self.game.sprite(k).main_delay();
                if j == 0 {
                    if self.runtime.random(self.game) & 1 != 0 {
                        ground(self);
                    } else {
                        self.game.set_sprite_ai_state(k, 7);
                        self.game.set_sprite_main_delay(k, 80);
                    }
                } else {
                    if j >= 224 && j & 3 == 0 {
                        self.runtime.queue_sfx3(self.game, k, 0x14);
                    }
                    const C: [u8; 32] = [
                        0, 4, 8, 12, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14,
                        14, 14, 14, 14, 14, 14, 14, 15, 14, 12, 8, 4, 0,
                    ];
                    self.game.set_sprite_scratch_c(k, C[(j >> 3) as usize]);
                    self.game.set_sprite_graphics(k, 3);
                    self.game.set_sprite_head_direction(k, 2);
                }
            }
            7 => {
                let d = self.game.sprite(k).main_delay();
                if d == 0 {
                    ground(self);
                } else {
                    self.game
                        .set_sprite_graphics(k, if d >> 2 & 1 == 0 { 1 } else { 4 });
                }
            }
            _ => {}
        }
    }
    pub fn sprite_8c_arrghus(&mut self, k: usize) {
        const GFX: [u8; 9] = [1, 1, 1, 2, 2, 1, 1, 0, 0];
        self.game
            .set_sprite_object_priority(k, self.game.sprite(k).object_priority() | 0x30);
        self.arrghus_draw(k);
        if (self.game.sprite(k).state() != 9 || self.game.sprite(k).z() < 96)
            && self.runtime.return_if_inactive(self.game, k)
        {
            return;
        }
        self.arrghus_handle_puffs(k);
        self.game.set_boss_orbit_speed(1);
        if self.game.sprite(k).hit_timer() & 127 == 2 {
            self.game.set_sprite_ai_state(k, 3);
            self.runtime.queue_sfx3(self.game, k, 0x32);
            self.game.set_sprite_subtype2(k, 0);
            self.game.set_sprite_flags3(k, 64);
        }
        if self.runtime.return_if_recoiling(self.game, k) {
            return;
        }
        self.runtime.check_damage_to_link(self.game, k);
        let s = self.game.sprite(k).subtype2();
        self.game.set_sprite_subtype2(k, s.wrapping_add(1));
        if s & 3 == 0 {
            let mut g = self.game.sprite(k).scratch_g().wrapping_add(1);
            if g == 9 {
                g = 0;
            }
            self.game.set_sprite_scratch_g(k, g);
            self.game.set_sprite_graphics(k, GFX[g as usize]);
        }
        let collision = self.runtime.check_tile_collision(self.game, k);
        if collision != 0 {
            if self.game.sprite(k).ai_state() == 5 {
                if collision & 3 != 0 {
                    self.game.set_sprite_signed_field(
                        k,
                        SpriteField::VelocityX,
                        self.game
                            .sprite(k)
                            .signed_field(SpriteField::VelocityX)
                            .wrapping_neg(),
                    );
                } else {
                    self.game.set_sprite_signed_field(
                        k,
                        SpriteField::VelocityY,
                        self.game
                            .sprite(k)
                            .signed_field(SpriteField::VelocityY)
                            .wrapping_neg(),
                    );
                }
            } else {
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityX, 0);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityY, 0);
            }
        }
        match self.game.sprite(k).ai_state() {
            0 => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 1);
                    self.game.set_sprite_main_delay(k, 48);
                }
                self.runtime.move_xy(self.game, k);
                self.runtime.approach_target_speed(
                    self.game,
                    k,
                    self.game.sprite(k).signed_field(SpriteField::HeadDirection),
                    self.game.sprite(k).signed_field(SpriteField::ScratchD),
                );
            }
            1 => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 0);
                    if !self.runtime.check_if_screen_is_clear(self.game) {
                        let n = self.game.boss_orbit_count().wrapping_add(1);
                        self.game.set_boss_orbit_count(n);
                        if n == 4 {
                            self.game.set_boss_orbit_count(0);
                            self.game.set_sprite_ai_state(k, 2);
                            self.game.set_sprite_main_delay(k, 176);
                        } else {
                            let r = self.runtime.random(self.game);
                            self.game.set_sprite_main_delay(k, (r & 63) + 48);
                            let speed = (self.game.sprite(k).main_delay() & 3) + 8;
                            let (yv, xv) =
                                self.runtime.project_speed_towards_link(self.game, k, speed);
                            self.game
                                .set_sprite_signed_field(k, SpriteField::HeadDirection, xv);
                            self.game
                                .set_sprite_signed_field(k, SpriteField::ScratchD, yv);
                        }
                    } else {
                        self.game.set_sprite_ai_state(k, 3);
                        self.runtime.queue_sfx3(self.game, k, 0x32);
                        self.game.set_sprite_subtype2(k, 0);
                    }
                } else {
                    self.runtime.move_xy(self.game, k);
                    self.runtime.approach_target_speed(self.game, k, 0, 0);
                }
            }
            2 => {
                self.game.set_boss_orbit_speed(8);
                let d = self.game.sprite(k).main_delay();
                if d < 32 {
                    let n = self.game.boss_orbit_radius().wrapping_sub(1);
                    self.game.set_boss_orbit_radius(n);
                    if (n as i8) < 0 {
                        self.game.set_boss_orbit_radius(0);
                        self.game.set_sprite_ai_state(k, 1);
                        self.game.set_sprite_main_delay(k, 112);
                    }
                } else if d < 96 {
                    self.game
                        .set_boss_orbit_radius(self.game.boss_orbit_radius().wrapping_add(1));
                } else if d == 96 {
                    self.runtime.queue_sfx3(self.game, k, 0x26);
                } else if d & 15 == 0 {
                    self.runtime.queue_sfx3(self.game, k, 6);
                }
            }
            3 => {
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityZ, 120);
                self.runtime.move_z(self.game, k);
                if self.game.sprite(k).z() >= 224 {
                    self.game.set_sprite_main_delay(k, 64);
                    self.game.set_sprite_ai_state(k, 4);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityZ, 0);
                    self.game
                        .set_sprite_x_low(k, self.game.get_u8(at::LINK_X_COORD));
                    self.game
                        .set_sprite_y_low(k, self.game.get_u8(at::LINK_Y_COORD));
                }
            }
            4 => {
                let mut a = self.game.sprite(k).main_delay();
                if a == 0 {
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityZ, -112);
                    let old = self.game.sprite(k).z();
                    self.runtime.move_z(self.game, k);
                    a = old ^ self.game.sprite(k).z();
                    if (a as i8) < 0 && self.game.sprite(k).signed_field(SpriteField::Z) < 0 {
                        self.game.set_sprite_z(k, 0);
                        self.runtime.bank2b_spawn_big_splash(self.game, k);
                        self.game.set_sprite_ai_state(k, 5);
                        self.game.set_sprite_main_delay(k, 32);
                        self.runtime.queue_sfx3(self.game, k, 3);
                        self.game
                            .set_sprite_signed_field(k, SpriteField::VelocityX, 32);
                        self.game
                            .set_sprite_signed_field(k, SpriteField::VelocityY, 32);
                    }
                }
                if a == 1 {
                    self.runtime.queue_sfx2(self.game, k, 0x20);
                }
            }
            5 if self.game.sprite(k).main_delay() == 0 => {
                self.game.set_sprite_flags3(k, 0);
                self.runtime.move_xy(self.game, k);
                self.runtime.check_damage_from_link(self.game, k);
                if self.game.get_u8(at::FRAME_COUNTER) & 7 == 0 {
                    self.runtime.queue_sfx2(self.game, k, 0x28);
                    let limit = if self.game.sprite(k).signed_field(SpriteField::VelocityY) < 0 {
                        29
                    } else {
                        14
                    };
                    if let Some(j) = self.runtime.garnish_alloc_with_limit(self.game, limit) {
                        self.game.set_garnish_kind(j, 21);
                        self.game.set_garnish_active_marker(21);
                        self.game.set_garnish_x_low(j, self.game.sprite(k).x_low());
                        self.game
                            .set_garnish_x_high(j, self.game.sprite(k).x_high());
                        self.game
                            .set_garnish_y_low(j, self.game.sprite(k).y_low().wrapping_add(24));
                        self.game
                            .set_garnish_y_high(j, self.game.sprite(k).y_high());
                        self.game.set_garnish_countdown(j, 15);
                    }
                }
            }
            _ => {}
        }
    }
    pub fn sprite_85_yellow_stalfos(&mut self, k: usize) {
        const PRIO: [u8; 6] = [0x30, 0, 0, 0, 0x30, 0];
        const GFX: [u8; 32] = [
            8, 5, 1, 1, 8, 5, 1, 1, 8, 5, 1, 1, 7, 4, 2, 2, 7, 4, 2, 2, 7, 4, 2, 2, 7, 4, 2, 2, 7,
            4, 2, 2,
        ];
        const HX: [i8; 32] = [
            -128, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128, 0, 0, 0, 0, 0,
            0, 0, 0, -1, 0, 1, 0, -1, 0, 1, 0, 0, 0, 0, 0,
        ];
        const HY: [u8; 32] = [
            13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 12, 11, 10, 10, 10,
            10, 10, 10, 10, 10, 10, 10, 10, 10, 10,
        ];
        const NGFX: [u8; 16] = [1, 1, 1, 9, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 9];
        const NHY: [u8; 16] = [10, 10, 10, 7, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 7];
        if self.game.sprite(k).scratch_a() == 0 {
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityX, 1);
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityY, 1);
            if self.runtime.check_tile_collision(self.game, k) != 0 {
                self.game.set_sprite_state(k, 0);
                return;
            }
            self.game.set_sprite_scratch_a(k, 1);
            self.game.set_sprite_scratch_c(k, 10);
            self.game
                .set_sprite_flags3(k, self.game.sprite(k).flags3() | 64);
            self.runtime.queue_sfx2(self.game, k, 0x20);
        }
        let ai = self.game.sprite(k).ai_state() as usize;
        self.game
            .set_sprite_object_priority(k, self.game.sprite(k).object_priority() | PRIO[ai]);
        self.yellow_stalfos_draw(k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        if self.game.get_u8(at::LINK_SWORD_TYPE) >= 3 {
            if self.runtime.return_if_recoiling(self.game, k) {
                return;
            }
        } else if ai != 5 && self.game.sprite(k).hit_timer() != 0 {
            self.game.set_sprite_hit_timer(k, 0);
            self.game.set_sprite_ai_state(k, 5);
            self.game.set_sprite_main_delay(k, 255);
        }
        self.game.set_sprite_ignore_projectile(k, 1);
        match self.game.sprite(k).ai_state() {
            0 => {
                self.game.set_sprite_head_direction(k, 2);
                let old = self.game.sprite(k).z();
                self.runtime.move_z(self.game, k);
                let zv = self.game.sprite(k).signed_field(SpriteField::VelocityZ);
                if zv >= -64 {
                    self.game.set_sprite_signed_field(
                        k,
                        SpriteField::VelocityZ,
                        zv.wrapping_sub(3),
                    );
                }
                if old as i8 >= 0 && self.game.sprite(k).signed_field(SpriteField::Z) < 0 {
                    self.game.set_sprite_ai_state(k, 1);
                    self.game.set_sprite_z(k, 0);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityZ, 0);
                    self.game.set_sprite_main_delay(k, 64);
                    self.yellow_stalfos_animate(k);
                }
            }
            1 => {
                self.game.set_sprite_ignore_projectile(k, 0);
                self.runtime.check_damage_to_and_from_link(self.game, k);
                let d = self.runtime.direction_to_face_link(self.game, k);
                self.game.set_sprite_head_direction(k, d);
                self.game.set_sprite_scratch_d(k, d);
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 2);
                    self.game.set_sprite_main_delay(k, 127);
                }
                self.game
                    .set_sprite_flags3(k, self.game.sprite(k).flags3() & !0x40);
            }
            2 => {
                self.game.set_sprite_ignore_projectile(k, 0);
                self.runtime.check_damage_to_and_from_link(self.game, k);
                let j = self.game.sprite(k).main_delay();
                if j == 0 {
                    self.game.set_sprite_ai_state(k, 3);
                    self.game.set_sprite_main_delay(k, 64);
                    return;
                }
                if j == 48 {
                    self.yellow_stalfos_emancipate_head(k);
                }
                self.game.set_sprite_graphics(
                    k,
                    GFX[((j >> 2 & !3) | self.game.sprite(k).scratch_d()) as usize],
                );
                let q = (j >> 2) as usize;
                self.game
                    .set_sprite_signed_field(k, SpriteField::ScratchB, HX[q]);
                self.game.set_sprite_scratch_c(k, HY[q]);
                self.game
                    .set_sprite_flags3(k, self.game.sprite(k).flags3() & !0x40);
            }
            3 => {
                self.game.set_sprite_ignore_projectile(k, 0);
                self.runtime.check_damage_to_and_from_link(self.game, k);
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 4);
                }
                self.yellow_stalfos_animate(k);
            }
            4 => {
                self.game.set_sprite_graphics(k, 0);
                self.game.set_sprite_head_direction(k, 2);
                let old = self.game.sprite(k).z();
                self.runtime.move_z(self.game, k);
                let zv = self.game.sprite(k).signed_field(SpriteField::VelocityZ);
                if zv < 64 {
                    self.game.set_sprite_signed_field(
                        k,
                        SpriteField::VelocityZ,
                        zv.wrapping_add(2),
                    );
                }
                if (old as i8) < 0 && self.game.sprite(k).signed_field(SpriteField::Z) >= 0 {
                    self.game.set_sprite_state(k, 0);
                }
            }
            5 => {
                self.game.set_sprite_ignore_projectile(k, 0);
                self.runtime.check_damage_from_link(self.game, k);
                let j = self.game.sprite(k).main_delay();
                if j == 0 {
                    self.game.set_sprite_ai_state(k, 4);
                }
                self.game.set_sprite_graphics(k, NGFX[(j >> 4) as usize]);
                self.game.set_sprite_scratch_c(k, NHY[(j >> 4) as usize]);
            }
            _ => {}
        }
    }
    pub fn sprite_7a_agahnim(&mut self, k: usize) {
        const START: [u8; 2] = [1, 6];
        const G0: [u8; 5] = [12, 13, 14, 15, 16];
        const TAB5: [i8; 2] = [32, -32];
        const TAB6: [u8; 2] = [9, 11];
        const DIR: [u8; 25] = [
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 5, 5, 0, 1, 1, 4, 4, 0, 2, 2, 4, 4, 3, 2, 2,
        ];
        const G1: [u8; 6] = [2, 10, 8, 0, 4, 6];
        const T0: [u8; 16] = [0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 0, 0];
        const T1: [u8; 16] = [0, 0, 0, 0, 0, 0, 0, 6, 5, 4, 3, 2, 1, 0, 0, 0];
        const T2: [u8; 6] = [30, 24, 12, 0, 6, 18];
        const G2: [u8; 5] = [16, 15, 14, 13, 12];
        const T3: [u8; 16] = [
            0x38, 0x38, 0x38, 0x58, 0x78, 0x98, 0xb8, 0xb8, 0xb8, 0x98, 0x58, 0x58, 0x60, 0x90,
            0x98, 0x78,
        ];
        const T4: [u8; 16] = [
            0xb8, 0x78, 0x58, 0x48, 0x48, 0x48, 0x58, 0x78, 0xb8, 0xb8, 0xb8, 0x90, 0x70, 0x70,
            0x90, 0xa0,
        ];
        const G3: [u8; 7] = [0, 8, 10, 2, 2, 6, 4];
        self.agahnim_draw(k);
        if self.game.sprite(k).pause() != 0 {
            self.game.set_sprite_main_delay(k, 32);
            self.game.set_sprite_graphics(k, 0);
            self.game.set_sprite_scratch_d(k, 3);
        }
        if self.runtime.return_if_inactive(self.game, k)
            || self.runtime.return_if_recoiling(self.game, k)
        {
            return;
        }
        self.game.set_sprite_ignore_projectile(k, 1);
        match self.game.sprite(k).ai_state() {
            0 => self.game.set_sprite_ai_state(
                k,
                START[usize::from(self.game.get_u8(at::IS_IN_DARK_WORLD) != 0)],
            ),
            1 => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.runtime.show_message_quietly(self.game, 0x13f);
                    self.game.set_sprite_ai_state(k, 3);
                    self.game.set_sprite_main_delay(k, 32);
                }
            }
            2 => {
                self.game.set_u8(at::GARNISH_OVERWRITE_CURSOR, 0);
                let d = self.game.sprite(k).main_delay();
                if d == 0 {
                    self.game.set_sprite_ai_state(k, 3);
                    self.game.set_sprite_main_delay(k, 255);
                } else {
                    self.game.set_sprite_graphics(k, G0[(d >> 3) as usize]);
                }
            }
            3 => {
                let d = self.game.sprite(k).main_delay();
                if d == 192 {
                    self.runtime.queue_sfx3(self.game, k, 0x27);
                }
                if !(16..239).contains(&d) {
                    let index = if self.game.get_u8(at::IS_IN_DARK_WORLD) != 0 {
                        k
                    } else {
                        2
                    };
                    self.runtime.agahnim_warp_shadow_filter(self.game, index);
                } else if k == 0 {
                    self.runtime.check_damage_to_and_from_link(self.game, k);
                    self.game.set_sprite_ignore_projectile(k, 0);
                }
                if d == 0 {
                    self.game.set_sprite_ai_state(k, 4);
                    self.game.set_sprite_main_delay(k, 39);
                    return;
                }
                if d >= 128 {
                    self.runtime.apply_speed_towards_link(self.game, k, 2);
                    let ix = ((self.game.sprite(k).signed_field(SpriteField::VelocityY) as isize
                        + 2)
                        * 5
                        + 2
                        + self.game.sprite(k).signed_field(SpriteField::VelocityX) as isize)
                        as usize;
                    self.game.set_sprite_scratch_d(k, DIR[ix]);
                    self.runtime.apply_speed_towards_link(self.game, k, 32);
                    if self.game.sprite(k).subtype() == 4 {
                        self.game.set_sprite_scratch_d(k, 3);
                    }
                } else if d == 112 {
                    self.agahnim_perform_attack(k);
                }
                let j = (d >> 4) as usize;
                self.game.set_sprite_scratch_a(k, T0[j]);
                let t = T1[j];
                self.game.set_sprite_head_direction(
                    k,
                    if t == 0 {
                        0
                    } else {
                        t + T2[self.game.sprite(k).scratch_d() as usize]
                    },
                );
                self.game
                    .set_sprite_graphics(k, G1[self.game.sprite(k).scratch_d() as usize] + T0[j]);
            }
            4 => {
                let d = self.game.sprite(k).main_delay();
                self.game.set_sprite_ignore_projectile(k, d);
                if d == 0 {
                    self.game.set_sprite_ai_state(k, 5);
                    let j = if self.game.sprite(k).subtype() == 4 {
                        4
                    } else {
                        (self.runtime.random(self.game) & 15) as usize
                    };
                    self.game.set_sprite_scratch_c(k, T3[j]);
                    self.game.set_sprite_scratch_e(k, T4[j]);
                    self.game.set_sprite_scratch_g(k, 8);
                } else {
                    self.game.set_sprite_graphics(k, G2[(d >> 3) as usize]);
                }
            }
            5 => {
                let tx = self.game.sprite(k).scratch_c();
                let ty = self.game.sprite(k).scratch_e();
                if self.game.sprite(k).x_low().wrapping_sub(tx).wrapping_add(7) < 14
                    && self.game.sprite(k).y_low().wrapping_sub(ty).wrapping_add(7) < 14
                {
                    self.game.set_sprite_x_low(k, tx);
                    self.game.set_sprite_y_low(k, ty);
                    self.game.set_sprite_ai_state(k, 2);
                    self.game.set_sprite_main_delay(k, 39);
                    return;
                }
                let x = (u16::from(self.game.sprite(k).x_high()) << 8) | u16::from(tx);
                let y = (u16::from(self.game.sprite(k).y_high()) << 8) | u16::from(ty);
                let (yv, xv) =
                    self.runtime
                        .project_speed(self.game, k, x, y, self.game.sprite(k).scratch_g());
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityY, yv);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityX, xv);
                if self.game.sprite(k).scratch_g() < 64 {
                    self.game
                        .set_sprite_scratch_g(k, self.game.sprite(k).scratch_g() + 1);
                }
                self.runtime.move_xy(self.game, k);
            }
            6 => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.runtime.show_message_quietly(self.game, 0x141);
                    self.game.set_sprite_ai_state(k, 7);
                    self.game.set_sprite_main_delay(k, 80);
                }
            }
            7 => {
                let d = self.game.sprite(k).main_delay();
                if self.game.sprite(k).animation_clock() != 0 {
                    if d == 0 {
                        self.game.set_sprite_ai_state(k, 3);
                        self.game.set_sprite_main_delay(k, 32);
                    } else {
                        self.game
                            .set_sprite_signed_field(k, SpriteField::VelocityX, TAB5[k - 1]);
                        self.game.set_sprite_signed_field(
                            k,
                            SpriteField::VelocityY,
                            self.game
                                .sprite(k)
                                .signed_field(SpriteField::VelocityY)
                                .wrapping_add(2),
                        );
                        self.runtime.move_xy(self.game, k);
                        if let Some(j) = self.runtime.agahnim_apply_motion_blur(self.game, k) {
                            self.game.set_sprite_cel_flags(j, 4);
                        }
                    }
                } else if d == 0 {
                    self.game.set_sprite_ai_state(k, 3);
                    self.game.set_sprite_main_delay(k, 32);
                } else if d == 64 {
                    self.game.set_u8(at::SOUND_EFFECT_2, 0x28);
                    self.game.set_u8(at::TMP_COUNTER, 1);
                    for n in (0..2).rev() {
                        if let Some((j, x, y, z)) =
                            self.runtime.spawn_dynamic_ex(self.game, k, 0x7a, 2)
                        {
                            self.set_sprite_x(j, x);
                            self.set_sprite_y(j, y);
                            self.game.set_sprite_z(j, z);
                            self.game.set_sprite_flags3(j, TAB6[n]);
                            self.game.set_sprite_animation_clock(j, TAB6[n] & 15);
                            self.game.set_sprite_cel_flags(j, TAB6[n] & 15);
                            self.game
                                .set_sprite_ai_state(j, self.game.sprite(k).ai_state());
                            self.game.set_sprite_main_delay(j, 32);
                        }
                        self.game.set_u8(
                            at::TMP_COUNTER,
                            self.game.get_u8(at::TMP_COUNTER).wrapping_sub(1),
                        );
                    }
                }
            }
            8 => {
                self.game.set_u8(at::FLAG_BLOCK_LINK_MENU, 2);
                self.game.set_sprite_head_direction(k, 0);
                let d = self.game.sprite(k).main_delay();
                if d >= 64 {
                    self.game
                        .set_sprite_hit_timer(k, self.game.sprite(k).hit_timer() | 0xe0);
                } else {
                    if d == 1 {
                        self.runtime.spawn_phantom_ganon(self.game, k);
                        self.game.set_u8(at::MUSIC_CONTROL, 0x1d);
                    }
                    self.game.set_sprite_hit_timer(k, 0);
                    self.game.set_sprite_graphics(k, 17);
                }
            }
            9 => {
                self.game.set_sprite_head_direction(k, 0);
                let x = self.sprite_x(0);
                let y = self.sprite_y(0);
                if self.sprite_x(k).wrapping_sub(x).wrapping_add(4) < 8
                    && self.sprite_y(k).wrapping_sub(y).wrapping_add(4) < 8
                {
                    self.game.set_sprite_state(k, 0);
                }
                let (yv, xv) = self.runtime.project_speed(self.game, k, x, y, 32);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityY, yv);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityX, xv);
                self.runtime.move_xy(self.game, k);
                self.runtime.agahnim_apply_motion_blur(self.game, k);
            }
            10 => {
                let d = self.game.sprite(k).main_delay();
                if d == 0 {
                    self.game.set_sprite_state(k, 0);
                    self.runtime
                        .bank2b_prepare_dungeon_exit_from_boss_fight(self.game);
                }
                if d < 16 {
                    self.game.set_u8(at::BLEND_MODE, 0x7f);
                    self.game.set_u8(at::VISIBLE_LAYERS, 6);
                    self.game.set_u8(at::BLEND_LAYERS, 0x10);
                    self.runtime.palette_filter_sp5f(self.game);
                }
                let mut z = self.game.sprite(k).velocity_z();
                if z != 0xff {
                    z = z.wrapping_add(1);
                    self.game.set_sprite_velocity_z(k, z);
                }
                let j = u16::from(self.game.sprite(k).subpixel_z()) + u16::from(z);
                self.game.set_sprite_subpixel_z(k, j as u8);
                if j & 0x100 != 0 {
                    let s = self.game.sprite(k).subtype2().wrapping_add(1);
                    self.game.set_sprite_subtype2(k, s);
                    if s == 7 {
                        self.game.set_sprite_subtype2(k, 0);
                        self.runtime.queue_sfx2(self.game, k, 4);
                    }
                }
                self.game
                    .set_sprite_graphics(k, G3[self.game.sprite(k).subtype2() as usize]);
            }
            _ => {}
        }
    }
    pub fn agahnim_draw(&mut self, k: usize) {
        let Some((x, y, base_flags)) = self.runtime.prep_cel_coords(self.game, k) else {
            return;
        };
        const X0: [i8; 72] = [
            -8, 8, -8, 8, -8, 8, -8, 8, -8, 8, -8, 8, -8, 8, -8, 8, -8, 8, -8, 8, -8, 8, -8, 8, -8,
            8, -8, 8, -8, 8, -8, 8, -8, 8, -8, 8, -8, 8, -8, 8, -8, 8, -8, 8, -8, 8, -8, 8, -8, 8,
            -8, 8, -6, 6, -6, 6, -8, 8, -8, 8, -6, 6, -6, 6, 0, 8, 0, 8, -8, 8, -8, 8,
        ];
        const Y0: [i8; 72] = [
            -8, -8, 8, 8, -8, -8, 8, 8, -8, -8, 8, 8, -8, -8, 8, 8, -8, -8, 8, 8, -8, -8, 8, 8, -8,
            -8, 8, 8, -8, -8, 8, 8, -8, -8, 8, 8, -8, -8, 8, 8, -8, -8, 8, 8, -8, -8, 8, 8, -8, -8,
            8, 8, -6, -6, 6, 6, -8, -8, 8, 8, -6, -6, 6, 6, 0, 0, 8, 8, 8, 8, 8, 8,
        ];
        const CH: [u8; 72] = [
            0x82, 0x82, 0xa2, 0xa2, 0x80, 0x80, 0xa0, 0xa0, 0x84, 0x84, 0xa4, 0xa4, 0x86, 0x86,
            0xa6, 0xa6, 0x88, 0x8a, 0xa8, 0xaa, 0x8c, 0x8e, 0xac, 0xae, 0xc4, 0xc2, 0xe4, 0xe6,
            0xc0, 0xc2, 0xe0, 0xe2, 0x8a, 0x88, 0xaa, 0xa8, 0x8e, 0x8c, 0xae, 0xac, 0xc2, 0xc4,
            0xe6, 0xe4, 0xc2, 0xc0, 0xe2, 0xe0, 0xec, 0xec, 0xec, 0xec, 0xec, 0xec, 0xec, 0xec,
            0xee, 0xee, 0xee, 0xee, 0xee, 0xee, 0xee, 0xee, 0xdf, 0xdf, 0xdf, 0xdf, 0x40, 0x42,
            0x40, 0x42,
        ];
        const FL: [u8; 72] = [
            0, 0x40, 0, 0x40, 0, 0x40, 0, 0x40, 0, 0x40, 0, 0x40, 0, 0x40, 0, 0x40, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40,
            0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0, 0x40, 0x80, 0xc0, 0, 0x40, 0x80, 0xc0, 0,
            0x40, 0x80, 0xc0, 0, 0x40, 0x80, 0xc0, 0, 0x40, 0x80, 0xc0, 0, 0, 0, 0,
        ];
        let g = self.game.sprite(k).graphics() as usize;
        let first = cel::current_index(self.game);
        for (entry, i) in (0..4).rev().enumerate() {
            let j = g * 4 + i;
            cel::set_plain(
                self.game,
                first + entry,
                x.wrapping_add_signed(i16::from(X0[j])) as u8,
                y.wrapping_add_signed(i16::from(Y0[j])) as u8,
                CH[j],
                base_flags | FL[j],
                if (0x40..0x44).contains(&j) { 0 } else { 2 },
            );
        }
        if g < 12 {
            self.runtime.draw_shadow_custom(self.game, k, 18);
        }
        if self.game.get_u8(at::SUBMODULE_INDEX) != 0 {
            self.runtime.correct_cel_entries(self.game, k, 3, 0xff);
        }
        let Some((x, y, _)) = self.runtime.prep_cel_coords(self.game, k) else {
            return;
        };
        if self.game.sprite(k).scratch_d() != 0 {
            self.runtime.allocate_cel_region_c(self.game, 8);
        } else {
            self.runtime.allocate_cel_region_b(self.game, 8);
        }
        let h = self.game.sprite(k).head_direction();
        if h == 0 {
            return;
        }
        let q = (h - 1) as usize;
        const X1: [i8; 72] = [
            -7, 15, -11, 11, -11, 11, -8, 8, -4, 4, 0, 0, -10, -1, -14, -5, -14, -5, -12, -7, -10,
            -7, -10, -10, 16, 8, 12, 4, 12, 4, 10, 6, 9, 7, 8, 8, -6, -6, -10, -10, -10, -10, -10,
            -10, -10, -10, -10, -10, 14, 14, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, -7, 15, -11,
            11, -11, 11, -8, 8, -4, 4, 0, 0,
        ];
        const Y1: [i8; 72] = [
            -5, -5, -9, -9, -9, -9, -9, -9, -9, -9, -9, -9, -3, 9, -7, 5, -7, 5, -5, 3, -3, 3, -2,
            -2, -3, 9, -7, 5, -7, 5, -5, 3, -3, 3, -2, -2, -3, 9, -7, 5, -7, 5, -5, 3, -3, 3, -2,
            -2, -3, 9, -7, 5, -7, 5, -5, 3, -3, 3, -2, -2, -5, -5, -9, -9, -9, -9, -9, -9, -9, -9,
            -9, -9,
        ];
        const C1: [u8; 36] = [
            0xce, 0xcc, 0xc6, 0xc6, 0xc6, 0xc6, 0xce, 0xcc, 0xc6, 0xc6, 0xc6, 0xc6, 0xce, 0xcc,
            0xc6, 0xc6, 0xc6, 0xc6, 0xce, 0xcc, 0xc6, 0xc6, 0xc6, 0xc6, 0xce, 0xcc, 0xc6, 0xc6,
            0xc6, 0xc6, 0xce, 0xcc, 0xc6, 0xc6, 0xc6, 0xc6,
        ];
        const BIG: [u8; 36] = [
            0, 2, 2, 2, 2, 2, 0, 2, 2, 2, 2, 2, 0, 2, 2, 2, 2, 2, 0, 2, 2, 2, 2, 2, 0, 2, 2, 2, 2,
            2, 0, 2, 2, 2, 2, 2,
        ];
        let flags = ((((self.game.get_u8(at::FRAME_COUNTER) >> 1) & 2) + 2) + 0x31) as u16;
        let first = crate::cel::current_index(self.game);
        for (entry, i) in (0..2).rev().enumerate() {
            let j = q * 2 + i;
            cel::set_plain(
                self.game,
                first + entry,
                x.wrapping_add_signed(i16::from(X1[j])) as u8,
                y.wrapping_add_signed(i16::from(Y1[j])) as u8,
                C1[q],
                flags as u8,
                BIG[q],
            );
        }
    }
    pub fn sprite_7b_agahnim_balls(&mut self, k: usize) {
        let seeker = self.game.sprite(k).scratch_b() != 0;
        if seeker {
            if self.game.sprite(k).main_delay() != 0 {
                self.runtime.apply_speed_towards_link(self.game, k, 32);
            }
            self.game.set_sprite_cel_flags(k, 5);
        } else {
            self.game
                .set_sprite_cel_flags(k, (self.game.get_u8(at::FRAME_COUNTER) >> 1 & 2) + 3);
        }
        if self.game.sprite(k).ai_state() != 0 {
            const GFX: [u8; 16] = [2, 2, 2, 2, 2, 2, 2, 1, 1, 1, 1, 1, 0, 0, 0, 0];
            if self.game.sprite(k).graphics() != 2 {
                self.runtime.draw_single_large(self.game, k);
            } else {
                self.runtime.draw_single_small(self.game, k);
            }
            if self.runtime.return_if_inactive(self.game, k) {
                return;
            }
            let d = self.game.sprite(k).main_delay();
            self.game.set_sprite_ignore_projectile(k, d);
            if d == 0 {
                self.game.set_sprite_state(k, 0);
            } else if d == 6 {
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityX, 64);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityY, 64);
                self.runtime.move_xy(self.game, k);
            }
            self.game.set_sprite_graphics(k, GFX[d as usize]);
            return;
        }
        if seeker {
            self.seeker_energy_ball_draw(k);
        } else {
            self.runtime.draw_single_large(self.game, k);
        }
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        self.game
            .set_sprite_subtype2(k, self.game.sprite(k).subtype2().wrapping_add(1));
        self.runtime.move_xy(self.game, k);
        if self.runtime.check_tile_collision(self.game, k) != 0 {
            self.game.set_sprite_state(k, 0);
            if seeker {
                self.runtime.queue_sfx3(self.game, k, 0x36);
                self.create_six_blue_balls(k);
                return;
            }
        }
        if self.game.sprite(k).scratch_a() != 0 && self.game.sprite(0).ignore_projectile() == 0 {
            let mut hb = SpriteHitBox {
                r0_xlo: self.game.sprite(k).x_low(),
                r8_xhi: self.game.sprite(k).x_high(),
                r1_ylo: self.game.sprite(k).y_low(),
                r9_yhi: self.game.sprite(k).y_high(),
                r2: 15,
                r3: 15,
                ..Default::default()
            };
            self.runtime.setup_sprite_hit_box(self.game, 0, &mut hb);
            if self.runtime.hit_boxes_overlap(&hb) {
                self.runtime.give_damage(self.game, 0, 16, 0xa0);
                self.game.set_sprite_state(k, 0);
                self.game.set_sprite_signed_field(
                    0,
                    SpriteField::RecoilX,
                    self.game.sprite(k).signed_field(SpriteField::VelocityX),
                );
                self.game.set_sprite_signed_field(
                    0,
                    SpriteField::RecoilY,
                    self.game.sprite(k).signed_field(SpriteField::VelocityY),
                );
            }
        } else {
            self.runtime.check_damage_to_link(self.game, k);
            if self.runtime.check_damage_from_link(self.game, k) & 1 != 0 {
                if seeker {
                    self.game.set_sprite_state(k, 0);
                    self.runtime.queue_sfx3(self.game, k, 0x36);
                    self.create_six_blue_balls(k);
                    return;
                }
                self.runtime.queue_sfx2(self.game, k, 5);
                self.runtime.queue_sfx3(self.game, k, 0x29);
                self.runtime.apply_speed_towards_link(self.game, k, 0x30);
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
                    SpriteField::VelocityY,
                    self.game
                        .sprite(k)
                        .signed_field(SpriteField::VelocityY)
                        .wrapping_neg(),
                );
                self.game
                    .set_sprite_scratch_a(k, self.game.sprite(k).scratch_a().wrapping_add(1));
            }
        }
        if ((k as u8 ^ self.game.get_u8(at::FRAME_COUNTER)) & 3) != 0 || seeker {
            return;
        }
        if let Some((j, x, y, z)) = self.runtime.spawn_dynamic(self.game, k, 0x7b) {
            self.set_sprite_x(j, x);
            self.set_sprite_y(j, y);
            self.game.set_sprite_z(j, z);
            self.game.set_sprite_main_delay(j, 15);
            self.game.set_sprite_ai_state(j, 15);
            self.game
                .set_sprite_scratch_b(j, self.game.sprite(k).scratch_b());
        }
    }
    pub fn sprite_ad_old_man(&mut self, k: usize) {
        const MSG: [u16; 3] = [0x9e, 0x9f, 0xa0];
        self.runtime.bank2b_old_mountain_man_draw(self.game, k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        match self.game.sprite(k).subtype2() {
            0 => match self.game.sprite(k).ai_state() {
                0 => {
                    self.runtime.track_body_to_head(self.game, k);
                    let h = self.runtime.direction_to_face_link(self.game, k) ^ 3;
                    self.game.set_sprite_head_direction(k, h);
                    let j = self.runtime.show_message_on_contact(self.game, k, 0x9c);
                    if j & 0x100 != 0 {
                        self.game.set_sprite_scratch_d(k, j as u8);
                        self.game.set_sprite_head_direction(k, j as u8);
                        self.game.set_sprite_ai_state(k, 1);
                    }
                }
                1 => {
                    self.game.set_u8(at::FOLLOWER_INDICATOR, 4);
                    self.runtime.become_follower(self.game, k);
                    self.game.world_state_mut().starting_point = 5;
                    self.game.set_sprite_state(k, 0);
                    self.runtime.bank2b_cache_camera_properties(self.game);
                }
                _ => {}
            },
            1 => {
                self.runtime.move_xy(self.game, k);
                match self.game.sprite(k).ai_state() {
                    0 => {
                        self.game.set_sprite_ai_state(k, 1);
                        self.game.set_u8(at::ITEM_RECEIPT_METHOD, 0);
                        self.runtime.link_receive_item(self.game, 0x1a);
                        self.game.world_state_mut().starting_point = 1;
                        self.old_man_enable_cutscene();
                        self.game.set_sprite_main_delay(k, 48);
                        self.game
                            .set_sprite_signed_field(k, SpriteField::VelocityX, 8);
                        self.game
                            .set_sprite_signed_field(k, SpriteField::VelocityY, 4);
                        self.game.set_sprite_scratch_d(k, 3);
                        self.game.set_sprite_head_direction(k, 3);
                    }
                    1 => {
                        self.old_man_enable_cutscene();
                        if self.game.sprite(k).main_delay() == 0 {
                            self.game.set_sprite_ai_state(k, 2);
                        }
                        self.game.set_sprite_graphics(
                            k,
                            ((k as u8 ^ self.game.get_u8(at::FRAME_COUNTER)) >> 3) & 1,
                        );
                    }
                    2 => {
                        self.game.set_sprite_head_direction(k, 0);
                        self.game.set_sprite_scratch_d(k, 0);
                        let j = self.game.get_u8(at::CHARACTER_SET_STATE) as usize;
                        let x = u16::from_le_bytes([
                            self.game.controller_x_low(j),
                            self.game.controller_x_high(j),
                        ]);
                        let y = u16::from_le_bytes([
                            self.game.controller_y_low(j),
                            self.game.controller_y_high(j),
                        ]);
                        if y >= self.sprite_y(k) {
                            self.game.set_sprite_ai_state(k, 3);
                            self.game
                                .set_sprite_signed_field(k, SpriteField::VelocityX, 0);
                            self.game
                                .set_sprite_signed_field(k, SpriteField::VelocityY, 0);
                        } else {
                            let (yv, xv) = self.runtime.project_speed(self.game, k, x, y, 8);
                            self.game
                                .set_sprite_signed_field(k, SpriteField::VelocityY, yv);
                            self.game
                                .set_sprite_signed_field(k, SpriteField::VelocityX, xv);
                            self.game.set_sprite_graphics(
                                k,
                                ((k as u8 ^ self.game.get_u8(at::FRAME_COUNTER)) >> 3) & 1,
                            );
                            self.old_man_enable_cutscene();
                        }
                    }
                    3 => {
                        self.game.set_sprite_state(k, 0);
                        self.game.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, 0);
                        self.game.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 0);
                    }
                    _ => {}
                }
            }
            2 => {
                self.runtime.behave_as_barrier(self.game, k);
                if self.game.sprite(k).ai_state() != 0 {
                    self.game.set_amount(Amount::HealthRefill, 160);
                    self.game.set_sprite_ai_state(k, 0);
                }
                let j = if self.game.story().progress >= 3 {
                    2
                } else {
                    self.game.get_u8(at::LINK_ITEM_MOON_PEARL) as usize
                };
                if self.runtime.show_solicited_message(self.game, k, MSG[j]) & 0x100 != 0 {
                    self.game
                        .set_sprite_ai_state(k, self.game.sprite(k).ai_state().wrapping_add(1));
                }
            }
            _ => {}
        }
    }

    pub fn pengator_draw(&mut self, k: usize) {
        const BODY: [DrawPiece; 40] = [
            (-1, -8, 0x0082, 2),
            (0, 0, 0x0088, 2),
            (-1, -7, 0x0082, 2),
            (0, 0, 0x008a, 2),
            (-3, -6, 0x0082, 2),
            (0, 0, 0x0088, 2),
            (-6, -4, 0x0082, 2),
            (0, 0, 0x008a, 2),
            (-4, 0, 0x00a2, 2),
            (4, 0, 0x00a3, 2),
            (1, -8, 0x4082, 2),
            (0, 0, 0x4088, 2),
            (1, -7, 0x4082, 2),
            (0, 0, 0x408a, 2),
            (3, -6, 0x4082, 2),
            (0, 0, 0x4088, 2),
            (6, -4, 0x4082, 2),
            (0, 0, 0x408a, 2),
            (4, 0, 0x40a2, 2),
            (-4, 0, 0x40a3, 2),
            (0, -7, 0x0080, 2),
            (0, 0, 0x0086, 2),
            (0, -7, 0x4080, 2),
            (0, 0, 0x4086, 2),
            (0, -4, 0x0080, 2),
            (0, 0, 0x0086, 2),
            (0, -1, 0x0080, 2),
            (0, 0, 0x0086, 2),
            (-8, 0, 0x008e, 2),
            (8, 0, 0x408e, 2),
            (0, -8, 0x0084, 2),
            (0, 0, 0x008c, 2),
            (0, -8, 0x4084, 2),
            (0, 0, 0x408c, 2),
            (0, -7, 0x0084, 2),
            (0, 0, 0x008c, 2),
            (0, 0, 0x408c, 2),
            (0, -6, 0x4084, 2),
            (-8, 0, 0x00a0, 2),
            (8, 0, 0x40a0, 2),
        ];
        const FEET: [DrawPiece; 4] = [
            (0, 16, 0x00b5, 0),
            (8, 16, 0x40b5, 0),
            (0, -8, 0x00a5, 0),
            (8, -8, 0x40a5, 0),
        ];
        let gfx = self.game.sprite(k).graphics() as usize;
        self.runtime
            .draw_multiple(self.game, k, &BODY[gfx * 2..gfx * 2 + 2]);
        if gfx == 14 || gfx == 19 {
            self.game.set_u16(
                at::CEL_CUR_PTR,
                self.game.get_u16(at::CEL_CUR_PTR).wrapping_add(8),
            );
            self.game.set_u16(
                at::CEL_EXT_CUR_PTR,
                self.game.get_u16(at::CEL_EXT_CUR_PTR).wrapping_add(2),
            );
            let i = if gfx == 14 { 0 } else { 2 };
            self.runtime.draw_multiple(self.game, k, &FEET[i..i + 2]);
        }
        self.runtime.draw_shadow(self.game, k);
    }

    pub fn yellow_stalfos_draw(&mut self, k: usize) {
        const D: [DrawPiece; 22] = [
            (0, 0, 0x000a, 2),
            (0, 0, 0x000a, 2),
            (0, 0, 0x000c, 2),
            (0, 0, 0x000c, 2),
            (0, 0, 0x002c, 2),
            (0, 0, 0x002c, 2),
            (5, 5, 0x002e, 0),
            (0, 0, 0x0024, 2),
            (4, 1, 0x003e, 0),
            (0, 0, 0x0024, 2),
            (0, 0, 0x000e, 2),
            (0, 0, 0x000e, 2),
            (3, 5, 0x402e, 0),
            (0, 0, 0x4024, 2),
            (4, 1, 0x403e, 0),
            (0, 0, 0x4024, 2),
            (0, 0, 0x400e, 2),
            (0, 0, 0x400e, 2),
            (0, 0, 0x002a, 2),
            (0, 0, 0x002a, 2),
            (0, 0, 0x002a, 2),
            (0, 0, 0x002a, 2),
        ];
        let i = self.game.sprite(k).graphics() as usize * 2;
        let cel = self.game.get_u16(at::CEL_CUR_PTR);
        self.game.set_u16(at::CEL_CUR_PTR, cel.wrapping_add(4));
        self.runtime.draw_multiple(self.game, k, &D[i..i + 2]);
        self.game.set_u16(at::CEL_CUR_PTR, cel);
        if self.game.sprite(k).pause() == 0 {
            self.yellow_stalfos_draw_head(k);
            self.runtime.draw_shadow(self.game, k);
        }
    }
    pub fn yellow_stalfos_draw_head(&mut self, k: usize) {
        if self.game.sprite(k).graphics() == 10 || self.game.sprite(k).scratch_b() == 0x80 {
            return;
        }
        let j = self.game.sprite(k).head_direction() as usize;
        let sideways = self.game.sprite(k).signed_field(SpriteField::ScratchB);
        let height = u16::from(self.game.sprite(k).scratch_c());
        let Some((x, y, flags)) = self.runtime.prep_cel_coords(self.game, k) else {
            return;
        };
        cel::set_helper0(
            self.game,
            cel::current_index(self.game),
            x.wrapping_add_signed(i16::from(sideways)),
            y.wrapping_sub(height),
            [2, 2, 0, 4][j],
            [0x40, 0, 0, 0][j] | flags,
            2,
        );
    }

    pub fn arrghus_draw(&mut self, k: usize) {
        let add = self.game.sprite(k).graphics().wrapping_mul(2);
        const D: [DrawPiece; 5] = [
            (-8, -4, 0x0080, 2),
            (8, -4, 0x4080, 2),
            (-8, 12, 0x00a0, 2),
            (8, 12, 0x40a0, 2),
            (0, 24, 0x00a8, 2),
        ];
        let turbulent = self.game.sprite(k).ai_state() == 5;
        let cel = crate::cel::current_entry(self.game);
        self.runtime.draw_multiple(self.game, k, &D);
        // Out of sight nothing is drawn, but what is there changes all the same.
        for piece in 0..4 {
            let picture = cel + piece * 4 + 2;
            let changed = self.game.get_u8(picture).wrapping_add(add);
            self.game.set_u8(picture, changed);
        }
        if turbulent {
            self.game.set_u8(cel + 4 * 4 + 1, 0xf0);
        }
        if self.game.sprite(k).subtype2() & 8 != 0 {
            self.game
                .set_u8(cel + 4 * 4 + 3, self.game.get_u8(cel + 4 * 4 + 3) | 0x40);
        }
        if !turbulent {
            self.game.set_u16(
                at::CEL_CUR_PTR,
                self.game.get_u16(at::CEL_CUR_PTR).wrapping_add(4),
            );
            self.game.set_u16(
                at::CEL_EXT_CUR_PTR,
                self.game.get_u16(at::CEL_EXT_CUR_PTR).wrapping_add(1),
            );
            if self.game.sprite(k).z() < 0xa0 {
                let f = self.game.sprite(k).cel_flags();
                self.game.set_sprite_cel_flags(k, f & !1);
                self.runtime.draw_big_shadow(self.game, k);
                self.game.set_sprite_cel_flags(k, f);
            }
        } else {
            self.runtime.draw_large_water_turbulence(self.game, k);
        }
    }

    pub fn sprite_a3_kholdstare_shell(&mut self, k: usize) {
        if self.runtime.return_if_paused(self.game, k) {
            return;
        }
        self.runtime.direction_to_face_link(self.game, k);
        let dx = self
            .game
            .get_u8(at::LINK_X_COORD)
            .wrapping_sub(self.game.sprite(k).x_low());
        let dy = self
            .game
            .get_u8(at::LINK_Y_COORD)
            .wrapping_add(8)
            .wrapping_add(self.game.sprite(k).z())
            .wrapping_sub(self.game.sprite(k).y_low());
        if dx.wrapping_add(32) < 64 && dy.wrapping_add(32) < 64 {
            self.runtime.nullify_hookshot_drag(self.game, k);
            self.runtime.repel_dash(self.game, k);
        }
        self.runtime.check_damage_from_link(self.game, k);
        if self.game.sprite(k).ai_state() == 0 {
            if self.game.sprite(k).state() == 6 {
                self.game.set_sprite_flags3(k, 0xc0);
                self.game.set_sprite_ai_state(k, 1);
                self.game.set_sprite_state(k, 9);
            } else if self.game.sprite(k).hit_timer() != 0 {
                let x = if self.game.sprite(k).hit_timer() & 2 != 0 {
                    u16::MAX
                } else {
                    1
                };
                self.game.set_u16(at::DUNG_FLOOR_X_OFFS, x);
                self.game.set_u8(at::DUNG_HDR_COLLISION_2_MIRROR, 1);
            } else {
                self.game.set_u8(at::DUNG_HDR_COLLISION_2_MIRROR, 0);
            }
        } else {
            let old = self.game.sprite(k).ai_state();
            self.game.set_sprite_ai_state(k, old.wrapping_add(1));
            if old != 18 {
                self.runtime.kholdstare_shell_palette_filtering(self.game);
            } else {
                self.game.set_sprite_state(k, 0);
                self.game.set_sprite_ai_state(2, 2);
                self.game.set_sprite_main_delay(2, 128);
            }
        }
    }

    pub fn sprite_draw_stalfos_knight_head(&mut self, k: usize) {
        if self.game.sprite(k).graphics() == 2 {
            return;
        }
        let i = self.game.sprite(k).head_direction() as usize;
        let height = u16::from(self.game.sprite(k).scratch_c());
        let Some((x, y, flags)) = self.runtime.prep_cel_coords(self.game, k) else {
            return;
        };
        cel::set_helper0(
            self.game,
            cel::current_index(self.game),
            x,
            y.wrapping_add(height).wrapping_sub(12),
            [0x66, 0x66, 0x46, 0x46][i],
            flags | [0x40, 0, 0, 0][i],
            2,
        );
    }
    pub fn stalfos_knight_draw(&mut self, k: usize) {
        const D: [DrawPiece; 35] = [
            (-4, -8, 0x0064, 0),
            (-4, 0, 0x0061, 2),
            (4, 0, 0x0062, 2),
            (-3, 16, 0x0074, 0),
            (11, 16, 0x4074, 0),
            (-4, -7, 0x0064, 0),
            (-4, 1, 0x0061, 2),
            (4, 1, 0x0062, 2),
            (-3, 16, 0x0065, 0),
            (11, 16, 0x4065, 0),
            (-4, -8, 0x0048, 2),
            (4, -8, 0x0049, 2),
            (-4, 8, 0x004b, 2),
            (4, 8, 0x004c, 2),
            (4, 8, 0x004c, 2),
            (-4, 8, 0x0068, 2),
            (4, 8, 0x0069, 2),
            (4, 8, 0x0069, 2),
            (4, 8, 0x0069, 2),
            (4, 8, 0x0069, 2),
            (12, -7, 0x4064, 0),
            (-4, 1, 0x4062, 2),
            (4, 1, 0x4061, 2),
            (-3, 16, 0x0065, 0),
            (11, 16, 0x4065, 0),
            (12, -8, 0x4064, 0),
            (-4, 0, 0x4062, 2),
            (4, 0, 0x4061, 2),
            (-3, 16, 0x0074, 0),
            (11, 16, 0x4074, 0),
            (-4, -8, 0x4049, 2),
            (4, -8, 0x4048, 2),
            (-4, 8, 0x404c, 2),
            (4, 8, 0x404b, 2),
            (4, 8, 0x404b, 2),
        ];
        self.sprite_draw_stalfos_knight_head(k);
        let i = self.game.sprite(k).graphics() as usize * 5;
        self.game.set_u16(
            at::CEL_CUR_PTR,
            self.game.get_u16(at::CEL_CUR_PTR).wrapping_add(4),
        );
        self.game.set_u16(
            at::CEL_EXT_CUR_PTR,
            self.game.get_u16(at::CEL_EXT_CUR_PTR).wrapping_add(1),
        );
        self.runtime.draw_multiple(self.game, k, &D[i..i + 5]);
        self.game.set_u16(
            at::CEL_CUR_PTR,
            self.game.get_u16(at::CEL_CUR_PTR).wrapping_sub(4),
        );
        self.game.set_u16(
            at::CEL_EXT_CUR_PTR,
            self.game.get_u16(at::CEL_EXT_CUR_PTR).wrapping_sub(1),
        );
        self.runtime.draw_shadow_custom(self.game, k, 18);
    }

    pub fn flute_boy_ostrich_draw(&mut self, k: usize) {
        const D: [DrawPiece; 16] = [
            (-4, -8, 0x0080, 2),
            (4, -8, 0x0081, 2),
            (-4, 8, 0x00a3, 2),
            (4, 8, 0x00a4, 2),
            (-4, -8, 0x0080, 2),
            (4, -8, 0x0081, 2),
            (-4, 8, 0x00a0, 2),
            (4, 8, 0x00a1, 2),
            (-4, -8, 0x0080, 2),
            (4, -8, 0x0081, 2),
            (-4, 8, 0x0083, 2),
            (4, 8, 0x0084, 2),
            (-4, -7, 0x0080, 2),
            (4, -7, 0x0081, 2),
            (-4, 9, 0x00a3, 2),
            (4, 9, 0x00a4, 2),
        ];
        let i = self.game.sprite(k).graphics() as usize * 4;
        self.runtime.draw_multiple(self.game, k, &D[i..i + 4]);
        self.runtime.draw_shadow_custom(self.game, k, 18);
    }

    pub fn haunted_grove_bird_blink(&mut self, k: usize) {
        const X: [i8; 2] = [8, 0];
        let d = self.game.sprite(k).scratch_d() as usize;
        let flags = if d == 0 { 0x40 } else { 0 };
        let Some((x, y, base_flags)) = self.runtime.prep_cel_coords(self.game, k) else {
            return;
        };
        cel::write(
            self.game,
            cel::current_index(self.game),
            z3_core::c_types::CelEnt {
                x: (x as u8).wrapping_add_signed(X[d]),
                y: y as u8,
                charnum: 0xae,
                flags: base_flags | flags,
            },
        );
        self.runtime.correct_cel_entries(self.game, k, 0, 0);
    }

    pub fn sprite_a1_freezor(&mut self, k: usize) {
        self.runtime.freezor_draw(self.game, k);
        if self.game.sprite(k).state() != 9 {
            self.game.set_sprite_ai_state(k, 3);
            self.game.set_sprite_main_delay(k, 31);
            self.game.set_sprite_ignore_projectile(k, 31);
            self.game.set_sprite_state(k, 9);
            self.game.set_sprite_hit_timer(k, 0);
        }
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        if self.game.sprite(k).ai_state() != 3 && self.runtime.return_if_recoiling(self.game, k) {
            return;
        }
        match self.game.sprite(k).ai_state() {
            0 => {
                self.game.set_sprite_ignore_projectile(
                    k,
                    self.game.sprite(k).ignore_projectile().wrapping_add(1),
                );
                let dx = self
                    .game
                    .get_u8(at::LINK_X_COORD)
                    .wrapping_sub(self.game.sprite(k).x_low());
                if dx.wrapping_add(16) < 32 {
                    self.game.set_sprite_ai_state(k, 1);
                    self.game.set_sprite_main_delay(k, 32);
                }
            }
            1 => {
                let t = self.game.sprite(k).main_delay();
                self.game.set_sprite_ignore_projectile(k, t);
                if t == 0 {
                    self.game.set_sprite_ai_state(k, 2);
                    self.runtime.update_common_tile(
                        self.game,
                        self.sprite_x(k).wrapping_sub(5),
                        self.sprite_y(k),
                        8,
                    );
                    self.game.set_sprite_aux1_delay(k, 96);
                    self.game.set_sprite_scratch_d(k, 2);
                    self.game.set_sprite_main_delay(k, 80);
                } else {
                    self.game.set_sprite_signed_field(
                        k,
                        SpriteField::VelocityX,
                        if t & 1 != 0 { -16 } else { 16 },
                    );
                    self.runtime.move_x(self.game, k);
                }
            }
            2 => {
                const X: [i8; 4] = [8, -8, 0, 0];
                const Y: [i8; 4] = [0, 0, 18, -18];
                const G: [u8; 4] = [1, 2, 1, 3];
                const SX: [i8; 8] = [-4, -2, 0, 2, 4, 6, 8, 10];
                self.runtime.check_damage_to_link(self.game, k);
                if self.runtime.check_damage_from_link(self.game, k) != 0 {
                    self.game.set_sprite_hit_timer(k, 0);
                }
                if self.game.sprite(k).aux1_delay() != 0
                    && ((k as u8) ^ self.game.get_u8(at::FRAME_COUNTER)) & 7 == 0
                {
                    let i = self.runtime.random(self.game) as usize & 7;
                    self.runtime.spawn_sparkle(self.game, k, SX[i], -4);
                }
                if self.game.sprite(k).main_delay() == 0 {
                    let d = self.runtime.direction_to_face_link(self.game, k);
                    self.game.set_sprite_scratch_d(k, d);
                }
                let d = self.game.sprite(k).scratch_d() as usize;
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityX, X[d]);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityY, Y[d]);
                if self.game.sprite(k).wall_collision() & 15 == 0 {
                    self.runtime.move_xy(self.game, k);
                }
                self.runtime.check_tile_collision(self.game, k);
                self.game.set_sprite_graphics(
                    k,
                    G[(((k as u8) ^ self.game.get_u8(at::FRAME_COUNTER)) >> 2 & 3) as usize],
                );
            }
            3 => {
                let t = self.game.sprite(k).main_delay();
                if t == 0 {
                    self.runtime.manually_set_death_flag_uw(self.game, k);
                    self.game.set_sprite_state(k, 0);
                }
                self.game
                    .set_sprite_graphics(k, [6, 5, 4, 7][(t >> 3) as usize]);
            }
            _ => {}
        }
    }
    pub fn sprite_a0_haunted_grove_bird(&mut self, k: usize) {
        if self.game.sprite(k).graphics() == 3 {
            self.haunted_grove_bird_blink(k);
        }
        const FLAGS: [u8; 4] = [0x40, 0, 0, 0];
        const XV: [i8; 4] = [16, -16, 0, 0];
        let d = self.game.sprite(k).scratch_d() as usize;
        let f = self.game.sprite(k).cel_flags() & !0x40 | FLAGS[d];
        self.game.set_sprite_cel_flags(k, f);
        // The bird reserves a cel entry even when its separate blink sprite
        // is not emitted, so the following large sprite lands in the next slot.
        self.game.set_u16(
            at::CEL_CUR_PTR,
            self.game.get_u16(at::CEL_CUR_PTR).wrapping_add(4),
        );
        self.game.set_u16(
            at::CEL_EXT_CUR_PTR,
            self.game.get_u16(at::CEL_EXT_CUR_PTR).wrapping_add(1),
        );
        self.game
            .set_sprite_flags2(k, self.game.sprite(k).flags2().wrapping_sub(1));
        self.runtime.draw_single_large(self.game, k);
        self.game
            .set_sprite_flags2(k, self.game.sprite(k).flags2().wrapping_add(1));
        self.runtime.move_xyz(self.game, k);
        match self.game.sprite(k).ai_state() {
            0 => {
                self.game.set_sprite_graphics(
                    k,
                    if self.game.get_u8(at::FRAME_COUNTER) & 0x18 != 0 {
                        0
                    } else {
                        3
                    },
                );
                if self.game.get_u8(at::ANIMALS_LEAVING) != 0 {
                    self.game.set_sprite_ai_state(k, 1);
                    self.game.set_sprite_scratch_d(k, (d as u8) ^ 1);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityX, XV[d ^ 1]);
                    self.game.set_sprite_main_delay(k, 32);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityZ, 16);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityY, -8);
                }
            }
            1 => {
                if self.game.sprite(k).main_delay() == 0 {
                    let z = self
                        .game
                        .sprite(k)
                        .signed_field(SpriteField::VelocityZ)
                        .wrapping_add(2);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityZ, z);
                    if z >= 16 {
                        self.game.set_sprite_ai_state(k, 2);
                    }
                }
                let s = self.game.sprite(k).subtype2().wrapping_add(1);
                self.game.set_sprite_subtype2(k, s);
                self.game.set_sprite_graphics(k, (s >> 1 & 1) + 1);
            }
            2 => {
                self.game.set_sprite_graphics(k, 1);
                let z = self
                    .game
                    .sprite(k)
                    .signed_field(SpriteField::VelocityZ)
                    .wrapping_sub(1);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityZ, z);
                if z < -15 {
                    self.game.set_sprite_ai_state(k, 1);
                }
            }
            _ => {}
        }
    }

    pub fn gold_bee_spawn_self(&mut self, k: usize) {
        const VEL: [i8; 8] = [15, 5, -5, -15, 20, 10, -10, -20];
        if let Some((j, x, y, z)) = self.runtime.spawn_dynamic(self.game, k, 0x79) {
            self.set_sprite_x(j, x);
            self.set_sprite_y(j, y);
            self.game.set_sprite_z(j, z);
            self.game.set_sprite_ai_state(j, 1);
            self.game.set_sprite_main_delay(j, 64);
            self.game.set_sprite_scratch_a(j, 64);
            self.game.set_sprite_aux4_delay(j, 96);
            self.game.set_sprite_head_direction(j, 1);
            let a = self.runtime.random(self.game) as usize & 7;
            let b = self.runtime.random(self.game) as usize & 7;
            self.game
                .set_sprite_signed_field(j, SpriteField::VelocityX, VEL[a]);
            self.game
                .set_sprite_signed_field(j, SpriteField::VelocityY, VEL[b]);
        }
    }

    pub fn mothula_handle_spikes(&mut self, k: usize) {
        const X: [u8; 30] = [
            0x38, 0x48, 0x58, 0x68, 0x88, 0x98, 0xa8, 0xb8, 0xc8, 0xc8, 0xc8, 0xc8, 0xc8, 0xc8,
            0xc8, 0xb8, 0xa8, 0x98, 0x78, 0x68, 0x58, 0x48, 0x38, 0x28, 0x28, 0x28, 0x28, 0x28,
            0x28, 0x28,
        ];
        const Y: [u8; 30] = [
            0x38, 0x38, 0x38, 0x38, 0x38, 0x38, 0x38, 0x38, 0x48, 0x58, 0x68, 0x78, 0x98, 0xa8,
            0xb8, 0xc8, 0xc8, 0xc8, 0xc8, 0xc8, 0xc8, 0xc8, 0xc8, 0xb8, 0xa8, 0x98, 0x78, 0x68,
            0x58, 0x48,
        ];
        const DIR: [u8; 30] = [
            2, 2, 2, 2, 2, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 3, 3, 3, 3, 3, 3, 3, 3, 0, 0, 0, 0, 0, 0,
            0,
        ];
        let timer = self.game.sprite(k).head_direction().wrapping_sub(1);
        self.game.set_sprite_head_direction(k, timer);
        if timer != 0 {
            return;
        }
        self.game.set_sprite_head_direction(k, 0x40);
        let Some((j, _, _, _)) = self.runtime.spawn_dynamic(self.game, k, 0x8a) else {
            return;
        };
        let mut i = self.runtime.random(self.game) as usize & 0x1f;
        if i >= 30 {
            i -= 30;
        }
        self.game.set_sprite_scratch_a(j, X[i]);
        self.game.set_sprite_x_low(j, X[i]);
        self.game.set_sprite_scratch_b(j, Y[i].wrapping_sub(1));
        self.game.set_sprite_y_low(j, Y[i].wrapping_sub(1));
        self.game.set_sprite_scratch_d(j, DIR[i]);
        self.game.set_sprite_scratch_e(j, 1);
        self.game
            .set_sprite_x_high(j, self.game.get_u8(at::ROOM_ORIGIN_X_HIGH).wrapping_add(1));
        self.game
            .set_sprite_y_high(j, self.game.get_u8(at::ROOM_ORIGIN_Y_HIGH).wrapping_add(1));
        self.game
            .set_sprite_signed_field(j, SpriteField::VelocityX, 1);
        self.runtime.get_16bit_coords(self.game, j);
        self.runtime.check_tile_collision(self.game, j);
        self.game
            .set_sprite_signed_field(j, SpriteField::VelocityX, 0);
        self.game.set_sprite_x_low(j, X[i]);
        self.game.set_sprite_y_low(j, Y[i].wrapping_sub(1));
        if self.game.sprite(j).wall_collision() == 0 {
            self.game.set_sprite_state(j, 0);
            self.game.set_sprite_head_direction(k, 1);
        }
    }

    pub fn pink_ball_distress(&mut self, k: usize) {
        self.runtime.draw_distress(self.game, k);
    }

    pub fn sprite_pink_ball(&mut self, k: usize) {
        self.runtime.allocate_cel_defer_to_player(self.game, k);
        self.runtime.draw_single_large(self.game, k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        self.pink_ball_handle_message(k);
        self.game.set_sprite_cel_flags(
            k,
            self.game.sprite(k).cel_flags() & !0x80 | self.game.sprite(k).head_direction(),
        );
        self.runtime.move_xyz(self.game, k);
        let t = self.runtime.check_tile_collision(self.game, k);
        if t != 0 {
            let mut sound = false;
            if t & 3 == 0 {
                self.game.set_sprite_signed_field(
                    k,
                    SpriteField::VelocityY,
                    self.game
                        .sprite(k)
                        .signed_field(SpriteField::VelocityY)
                        .wrapping_neg(),
                );
                sound = self.game.sprite(k).scratch_e() != 0;
            }
            // C jumps straight to play_sound after a vertical bounce when E
            // is set, leaving x velocity untouched.
            if !sound {
                self.game.set_sprite_signed_field(
                    k,
                    SpriteField::VelocityX,
                    self.game
                        .sprite(k)
                        .signed_field(SpriteField::VelocityX)
                        .wrapping_neg(),
                );
            }
            if self.game.sprite(k).scratch_e() != 0 {
                sound = true;
            }
            if sound {
                self.ball_guy_play_bounce_noise(k);
            }
        }
        let zv = self
            .game
            .sprite(k)
            .signed_field(SpriteField::VelocityZ)
            .wrapping_sub(1);
        self.game
            .set_sprite_signed_field(k, SpriteField::VelocityZ, zv);
        if self.game.sprite(k).signed_field(SpriteField::Z) < 0 {
            self.game.set_sprite_z(k, 0);
            let z = (zv.wrapping_neg() as u8) >> 2;
            self.game.set_sprite_velocity_z(k, z);
            if z & 0xfc != 0 {
                self.ball_guy_play_bounce_noise(k);
            }
            self.pink_ball_handle_deceleration(k);
        }
        let f = (k as u8) ^ self.game.get_u8(at::FRAME_COUNTER);
        if self.game.sprite(k).scratch_e() == 0 {
            if self.game.sprite(k).head_direction() == 0 {
                self.pink_ball_distress(k);
                self.game.set_sprite_graphics(k, f >> 3 & 1);
                if f & 0x3f == 0 {
                    let x = (self.game.get_u16(at::LINK_X_COORD) & 0xff00)
                        | self.runtime.random(self.game) as u16;
                    let y = (self.game.get_u16(at::LINK_Y_COORD) & 0xff00)
                        | self.runtime.random(self.game) as u16;
                    let (yv, xv) = self.runtime.project_speed(self.game, k, x, y, 8);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::ScratchB, xv);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::ScratchA, yv);
                    if yv != 0 {
                        let q = (self.game.sprite(k).cel_flags() | 64)
                            ^ (self.game.sprite(k).velocity_x() >> 1 & 64);
                        self.game.set_sprite_cel_flags(k, q);
                    }
                }
                self.game
                    .set_sprite_velocity_x(k, self.game.sprite(k).scratch_b());
                self.game
                    .set_sprite_velocity_y(k, self.game.sprite(k).scratch_a());
            } else {
                self.pink_ball_distress(k);
                if f != 0 {
                    self.game.set_sprite_graphics(k, f >> 2 & 1);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityX, 0);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityY, 0);
                } else {
                    self.game.set_sprite_head_direction(k, 0);
                }
            }
        } else if self.game.sprite(k).velocity_x() | self.game.sprite(k).velocity_y() == 0 {
            self.game.set_sprite_scratch_e(k, 0);
        } else {
            self.game.set_sprite_graphics(k, f >> 2 & 1);
            self.game.set_sprite_head_direction(k, f << 2 & 128);
        }
    }

    pub fn bully_draw(&mut self, k: usize) {
        const D: [DrawPiece; 8] = [
            (0, -7, 0x46e0, 2),
            (0, 0, 0x46e2, 2),
            (0, -7, 0x46e0, 2),
            (0, 0, 0x46c4, 2),
            (0, -7, 0x06e0, 2),
            (0, 0, 0x06e2, 2),
            (0, -7, 0x06e0, 2),
            (0, 0, 0x06c4, 2),
        ];
        let i = self.game.sprite(k).scratch_d() as usize * 4
            + self.game.sprite(k).graphics() as usize * 2;
        self.runtime.allocate_cel_defer_to_player(self.game, k);
        self.runtime.draw_multiple(self.game, k, &D[i..i + 2]);
        self.runtime.draw_shadow(self.game, k);
    }

    pub fn sprite_bully(&mut self, k: usize) {
        self.bully_draw(k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        self.bully_handle_message(k);
        self.runtime.move_xyz(self.game, k);
        let t = self.runtime.check_tile_collision(self.game, k);
        if t != 0 {
            if t & 3 == 0 {
                self.game.set_sprite_signed_field(
                    k,
                    SpriteField::VelocityY,
                    self.game
                        .sprite(k)
                        .signed_field(SpriteField::VelocityY)
                        .wrapping_neg(),
                );
            } else {
                self.game.set_sprite_signed_field(
                    k,
                    SpriteField::VelocityX,
                    self.game
                        .sprite(k)
                        .signed_field(SpriteField::VelocityX)
                        .wrapping_neg(),
                );
            }
        }
        match self.game.sprite(k).ai_state() {
            0 => {
                self.game.set_sprite_graphics(
                    k,
                    ((k as u8) ^ self.game.get_u8(at::FRAME_COUNTER)) >> 3 & 1,
                );
                let j = self.game.sprite(k).head_direction() as usize;
                if ((k as u8) ^ self.game.get_u8(at::FRAME_COUNTER)) & 0x1f == 0 {
                    let (y, x) = self.runtime.project_speed(
                        self.game,
                        k,
                        self.sprite_x(j),
                        self.sprite_y(j),
                        14,
                    );
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityY, y);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityX, x);
                    if x != 0 {
                        self.game.set_sprite_scratch_d(k, (x as u8) >> 7);
                    }
                }
                if self.game.sprite(j).z() == 0
                    && self
                        .game
                        .sprite(k)
                        .x_low()
                        .wrapping_sub(self.game.sprite(j).x_low())
                        .wrapping_add(8)
                        < 16
                    && self
                        .game
                        .sprite(k)
                        .y_low()
                        .wrapping_sub(self.game.sprite(j).y_low())
                        .wrapping_add(8)
                        < 16
                {
                    self.game.set_sprite_ai_state(k, 1);
                    self.ball_guy_play_bounce_noise(k);
                }
            }
            1 => {
                self.game.set_sprite_ai_state(k, 2);
                let j = self.game.sprite(k).head_direction() as usize;
                self.game.set_sprite_signed_field(
                    j,
                    SpriteField::VelocityX,
                    self.game
                        .sprite(k)
                        .signed_field(SpriteField::VelocityX)
                        .wrapping_mul(2),
                );
                self.game.set_sprite_signed_field(
                    j,
                    SpriteField::VelocityY,
                    self.game
                        .sprite(k)
                        .signed_field(SpriteField::VelocityY)
                        .wrapping_mul(2),
                );
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityX, 0);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityY, 0);
                let z = self.runtime.random(self.game) & 31;
                self.game.set_sprite_velocity_z(j, z);
                self.game.set_sprite_main_delay(k, 96);
                self.game.set_sprite_graphics(k, 1);
                self.game.set_sprite_scratch_e(j, 1);
            }
            2 if self.game.sprite(k).main_delay() == 0 => {
                self.game.set_sprite_ai_state(k, 0);
            }
            _ => {}
        }
    }

    pub fn bomb_shop_entity_draw(&mut self, k: usize) {
        const D: [DrawPiece; 6] = [
            (0, 0, 0x0a48, 2),
            (0, 0, 0x0a4c, 2),
            (0, 0, 0x04c2, 2),
            (0, 0, 0x04c2, 2),
            (0, 0, 0x084e, 2),
            (0, 0, 0x084e, 2),
        ];
        let i =
            self.game.sprite(k).subtype2() as usize * 2 + self.game.sprite(k).graphics() as usize;
        self.runtime
            .draw_multiple_player_deferred_with_shadow(self.game, k, &D[i..i + 1]);
    }
    pub fn kiki_draw(&mut self, k: usize) -> bool {
        const TRANSFER: [u8; 32] = [
            0x20, 0xc0, 0x20, 0xc0, 0, 0xa0, 0, 0xa0, 0x40, 0x80, 0x40, 0x60, 0x40, 0x80, 0x40,
            0x60, 0, 0, 0xfa, 0xff, 0x20, 0, 0, 2, 0, 0, 0, 0, 0x22, 0, 0, 2,
        ];
        const A: [DrawPiece; 32] = [
            (0, -6, 0x0020, 2),
            (0, 0, 0x0022, 2),
            (0, -6, 0x0020, 2),
            (0, 0, 0x4022, 2),
            (0, -6, 0x0020, 2),
            (0, 0, 0x0022, 2),
            (0, -6, 0x0020, 2),
            (0, 0, 0x4022, 2),
            (-1, -6, 0x0020, 2),
            (0, 0, 0x0022, 2),
            (-1, -6, 0x0020, 2),
            (0, 0, 0x0022, 2),
            (1, -6, 0x4020, 2),
            (0, 0, 0x4022, 2),
            (1, -6, 0x4020, 2),
            (0, 0, 0x4022, 2),
            (0, -6, 0x01ce, 2),
            (0, 0, 0x01ee, 2),
            (0, -6, 0x01ce, 2),
            (0, 0, 0x01ee, 2),
            (0, -6, 0x41ce, 2),
            (0, 0, 0x41ee, 2),
            (0, -6, 0x41ce, 2),
            (0, 0, 0x41ee, 2),
            (-1, -6, 0x01ce, 2),
            (0, 0, 0x01ec, 2),
            (-1, -6, 0x41ce, 2),
            (0, 0, 0x01ec, 2),
            (1, -6, 0x41ce, 2),
            (0, 0, 0x41ec, 2),
            (1, -6, 0x01ce, 2),
            (0, 0, 0x41ec, 2),
        ];
        const B: [DrawPiece; 12] = [
            (0, -6, 0x01ca, 0),
            (8, -6, 0x41ca, 0),
            (0, 2, 0x01da, 0),
            (8, 2, 0x41da, 0),
            (0, 10, 0x01cb, 0),
            (8, 10, 0x41cb, 0),
            (0, -6, 0x01db, 0),
            (8, -6, 0x41db, 0),
            (0, 2, 0x01cc, 0),
            (8, 2, 0x41cc, 0),
            (0, 10, 0x01dc, 0),
            (8, 10, 0x41dd, 0),
        ];
        let d = self.game.sprite(k).scratch_d();
        if d < 8 {
            let j = d as usize * 2 + self.game.sprite(k).graphics() as usize;
            self.game.set_u8(at::TRANSFER_VAR6, TRANSFER[j * 2]);
            self.game.set_u8(at::TRANSFER_VAR7, TRANSFER[j * 2 + 1]);
            self.runtime
                .draw_multiple(self.game, k, &A[j * 2..j * 2 + 2]);
        } else {
            let i = self.game.sprite(k).graphics() as usize * 6;
            // Off the picture it can be in a pose that it does not have.
            let pose = B.get(i..i + 6).unwrap_or_default();
            self.runtime.draw_multiple(self.game, k, pose);
        }
        if self.game.sprite(k).pause() == 0 {
            self.runtime.draw_shadow(self.game, k);
        }
        let x = self
            .game
            .get_u16(at::CUR_SPRITE_X)
            .wrapping_sub(self.game.get_u16(at::BACK_SCROLL_X));
        let y = self
            .game
            .get_u16(at::CUR_SPRITE_Y)
            .wrapping_sub(self.game.get_u16(at::BACK_SCROLL_Y))
            .wrapping_sub(u16::from(self.game.sprite(k).z()));
        (x | y) & 0xff00 != 0
    }

    pub fn kiki_flee(&mut self, k: usize) {
        let mut flag = self.kiki_draw(k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        if self.game.sprite(k).z() == 0
            && self.game.get_u16(at::CUR_SPRITE_X).wrapping_sub(0xc98) < 0xd0
            && self.game.get_u16(at::CUR_SPRITE_Y).wrapping_sub(0x6a5) < 0xd0
        {
            flag = true;
        }
        if flag {
            self.game.set_sprite_state(k, 0);
        }
        self.game.set_sprite_signed_field(
            k,
            SpriteField::VelocityZ,
            self.game
                .sprite(k)
                .signed_field(SpriteField::VelocityZ)
                .wrapping_sub(2),
        );
        self.runtime.move_xyz(self.game, k);
        if self.game.sprite(k).signed_field(SpriteField::Z) < 0 {
            self.game.set_sprite_z(k, 0);
            let z = self.runtime.random(self.game) & 15 | 16;
            self.game.set_sprite_velocity_z(k, z);
        }
        let (yv, xv) = self.runtime.project_speed(self.game, k, 0xcf5, 0x6fe, 16);
        let xx = xv.wrapping_mul(2);
        let yy = yv.wrapping_mul(2);
        self.game
            .set_sprite_signed_field(k, SpriteField::VelocityX, xx);
        self.game
            .set_sprite_signed_field(k, SpriteField::VelocityY, yy);
        self.game.set_u8(
            at::FOLLOWER_EVENT_FLAGS,
            self.game.get_u8(at::FOLLOWER_EVENT_FLAGS) & !3,
        );
        let ax = xv.unsigned_abs();
        let ay = yv.unsigned_abs();
        self.game.set_sprite_scratch_d(
            k,
            if ax >= ay {
                ((xx as u8) >> 7) ^ 3
            } else {
                ((yy as u8) >> 7) ^ 1
            },
        );
        self.game
            .set_sprite_graphics(k, self.game.get_u8(at::FRAME_COUNTER) >> 3 & 1);
    }

    pub fn kiki_offer_initial_service(&mut self, k: usize) {
        if self.game.sprite(k).ai_state().wrapping_sub(2) < 0x80 {
            self.kiki_draw(k);
        }
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        self.runtime.move_xyz(self.game, k);
        self.game.set_sprite_signed_field(
            k,
            SpriteField::VelocityZ,
            self.game
                .sprite(k)
                .signed_field(SpriteField::VelocityZ)
                .wrapping_sub(1),
        );
        if self.game.sprite(k).signed_field(SpriteField::Z) < 0 {
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityZ, 0);
            self.game.set_sprite_z(k, 0);
        }
        self.game
            .set_sprite_graphics(k, self.game.get_u8(at::FRAME_COUNTER) >> 3 & 1);
        match self.game.sprite(k).ai_state() {
            0 => {
                self.runtime.show_message(self.game, 0x11e);
                self.game.set_sprite_ai_state(k, 1);
            }
            1 => {
                if self.game.get_u8(at::CHOICE_IN_MULTISELECT_BOX) == 0
                    && self.shop_item_handle_cost(10)
                {
                    self.runtime.show_message(self.game, 0x11f);
                    self.game.set_u8(
                        at::FOLLOWER_EVENT_FLAGS,
                        self.game.get_u8(at::FOLLOWER_EVENT_FLAGS) | 3,
                    );
                    self.game.set_sprite_state(k, 0);
                } else {
                    self.runtime.show_message(self.game, 0x120);
                    self.game.set_u8(
                        at::FOLLOWER_EVENT_FLAGS,
                        self.game.get_u8(at::FOLLOWER_EVENT_FLAGS) & !3,
                    );
                    self.game.set_u8(at::FOLLOWER_INDICATOR, 0);
                    self.game.set_sprite_ai_state(k, 2);
                    self.game.set_u8(
                        at::FLAG_IS_LINK_IMMOBILIZED,
                        self.game
                            .get_u8(at::FLAG_IS_LINK_IMMOBILIZED)
                            .wrapping_add(1),
                    );
                }
            }
            2 => {
                self.game.set_sprite_ai_state(k, 3);
                let (y, x) = self.runtime.project_speed(self.game, k, 0xc45, 0x6fe, 9);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityY, y);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityX, x);
                self.game.set_sprite_scratch_d(k, ((x as u8) >> 7) ^ 3);
                self.game.set_sprite_main_delay(k, 32);
            }
            3 => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 4);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityZ, 16);
                    self.game.set_sprite_main_delay(k, 16);
                }
            }
            4 if self.game.sprite(k).main_delay() == 0 && self.game.sprite(k).z() == 0 => {
                self.game.set_sprite_state(k, 0);
                self.game.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, 0);
            }
            _ => {}
        }
    }

    pub fn kiki_offer_entrance_service(&mut self, k: usize) {
        self.kiki_draw(k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        self.runtime.move_xyz(self.game, k);
        self.game.set_sprite_signed_field(
            k,
            SpriteField::VelocityZ,
            self.game
                .sprite(k)
                .signed_field(SpriteField::VelocityZ)
                .wrapping_sub(1),
        );
        if self.game.sprite(k).signed_field(SpriteField::Z) < 0 {
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityZ, 0);
            self.game.set_sprite_z(k, 0);
        }
        let state = self.game.sprite(k).ai_state();
        match state {
            0 => {
                self.runtime.show_message(self.game, 0x11b);
                self.game.set_sprite_ai_state(k, 1);
            }
            1 => {
                if self.game.get_u8(at::CHOICE_IN_MULTISELECT_BOX) != 0
                    || !self.shop_item_handle_cost(100)
                {
                    self.runtime.show_message(self.game, 0x11c);
                    self.game.set_sprite_subtype2(k, 3);
                } else {
                    self.runtime.show_message(self.game, 0x11d);
                    self.game.set_u8(
                        at::FLAG_IS_LINK_IMMOBILIZED,
                        self.game
                            .get_u8(at::FLAG_IS_LINK_IMMOBILIZED)
                            .wrapping_add(1),
                    );
                    self.game.set_sprite_ai_state(k, 2);
                    self.game.set_sprite_scratch_d(k, 0);
                }
            }
            2 | 4 | 6 => {
                const X: [u16; 3] = [0xf4f, 0xf70, 0xf5d];
                const Y: [u16; 3] = [0x661, 0x64c, 0x624];
                self.game
                    .set_sprite_graphics(k, self.game.get_u8(at::FRAME_COUNTER) >> 3 & 1);
                let j = (state as usize / 2) - 1;
                if (X[j]
                    .wrapping_sub(self.game.sprite(k).x_low() as u16)
                    .wrapping_add(2) as u8)
                    < 4
                    && (Y[j]
                        .wrapping_sub(self.game.sprite(k).y_low() as u16)
                        .wrapping_add(2) as u8)
                        < 4
                {
                    self.game.set_sprite_ai_state(k, state + 1);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityX, 0);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityY, 0);
                    self.game.set_sprite_aux1_delay(k, 32);
                    self.runtime.queue_sfx2(self.game, k, 0x21);
                } else {
                    let (y, x) = self.runtime.project_speed(self.game, k, X[j], Y[j], 9);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityX, x);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityY, y);
                }
            }
            3 | 5 => {
                if self.game.sprite(k).aux1_delay() == 0 {
                    let z = [32, 28][((state >> 1) & 1) as usize];
                    self.game.set_sprite_velocity_z(k, z);
                    self.game.set_sprite_ai_state(k, state + 1);
                    self.runtime.queue_sfx2(self.game, k, 0x20);
                    self.game
                        .set_sprite_scratch_d(k, ((state + 1) >> 1 & 1) | 4);
                } else {
                    self.game.set_sprite_scratch_d(k, (state >> 1 & 1) | 6);
                    self.game
                        .set_sprite_graphics(k, self.game.get_u8(at::FRAME_COUNTER) >> 3 & 1);
                }
            }
            7 => {
                self.game
                    .set_sprite_graphics(k, self.game.get_u8(at::FRAME_COUNTER) >> 3 & 1);
                if self.game.sprite(k).z() != 0 || self.game.sprite(k).main_delay() != 0 {
                    return;
                }
                let j = self.game.sprite(k).scratch_a() as usize;
                self.game.set_sprite_scratch_a(k, (j as u8).wrapping_add(1));
                let t = [2u8, 1, 0xff][j];
                if t as i8 >= 0 {
                    self.game.set_sprite_scratch_d(k, t);
                    self.game.set_sprite_main_delay(k, [82, 0][j]);
                    self.game.set_sprite_signed_field(
                        k,
                        SpriteField::VelocityX,
                        [0, 0, -9, 9][t as usize],
                    );
                    self.game.set_sprite_signed_field(
                        k,
                        SpriteField::VelocityY,
                        [-9, 9, 0, 0][t as usize],
                    );
                } else {
                    self.game.set_sprite_ai_state(k, 8);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityX, 0);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityY, 0);
                    self.game.set_u8(at::TRIGGER_SPECIAL_ENTRANCE, 1);
                    self.game.set_u8(at::SUBSUBMODULE_INDEX, 0);
                    self.game.set_u8(at::SEQUENCE_COUNTER, 0);
                    self.game.set_sprite_scratch_d(k, 0);
                    self.game.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, 0);
                }
            }
            8 => {
                self.game.set_sprite_scratch_d(k, 8);
                self.game.set_sprite_graphics(k, 0);
                let z = (self.runtime.random(self.game) & 15) + 16;
                self.game.set_sprite_velocity_z(k, z);
                self.game.set_sprite_ai_state(k, 9);
            }
            9 if self.game.sprite(k).signed_field(SpriteField::VelocityZ) < 0
                && self.game.sprite(k).z() == 0 =>
            {
                self.game.set_sprite_ai_state(k, 10);
                self.runtime.queue_sfx3(self.game, k, 0x25);
            }
            _ => {}
        }
    }

    pub fn agahnim_perform_attack(&mut self, k: usize) {
        const X: [i8; 6] = [0, 10, 8, 0, -10, -10];
        const Y: [i8; 6] = [-9, -2, -2, -9, -2, -2];
        if k == 0 {
            let s = self.game.sprite(k).subtype().wrapping_add(1);
            self.game.set_sprite_subtype(
                k,
                if self.game.get_u8(at::IS_IN_DARK_WORLD) != 0 {
                    s & 3
                } else {
                    s
                },
            );
        }
        if self.game.sprite(k).subtype() == 5 {
            self.game.set_sprite_subtype(k, 0);
            self.runtime.queue_sfx3(self.game, k, 0x26);
            for _ in 0..4 {
                self.runtime.spawn_lightning(self.game, k);
            }
        } else if let Some((j, x, y, _)) = self.runtime.spawn_dynamic(self.game, k, 0x7b) {
            self.runtime.queue_sfx3(self.game, k, 0x29);
            let i = self.game.sprite(k).scratch_d() as usize;
            self.set_sprite_x(j, x.wrapping_add_signed(X[i] as i16));
            self.set_sprite_y(j, y.wrapping_add_signed(Y[i] as i16));
            self.game
                .set_sprite_ignore_projectile(j, self.game.sprite(j).y_high());
            self.game
                .set_sprite_velocity_x(j, self.game.sprite(k).velocity_x());
            self.game
                .set_sprite_velocity_y(j, self.game.sprite(k).velocity_y());
            if self.game.sprite(k).subtype() >= 2 && self.runtime.random(self.game) & 1 == 0 {
                self.game.set_sprite_scratch_b(j, 1);
                self.game.set_sprite_main_delay(j, 32);
            }
        }
    }
    pub fn create_six_blue_balls(&mut self, k: usize) {
        const XV: [i8; 6] = [0, 24, 24, 0, -24, -24];
        const YV: [i8; 6] = [-32, -16, 16, 32, 16, -16];
        self.runtime.queue_sfx3(self.game, k, 0x36);
        self.game.set_u8(at::TMP_COUNTER, 5);
        loop {
            let i = self.game.get_u8(at::TMP_COUNTER) as usize;
            if let Some((j, x, y, _)) = self.runtime.spawn_dynamic(self.game, k, 0x55) {
                self.set_sprite_x(j, x.wrapping_add(4));
                self.set_sprite_y(j, y.wrapping_add(4));
                self.game
                    .set_sprite_flags3(j, self.game.sprite(j).flags3() & !1 | 0x40);
                self.game.set_sprite_cel_flags(j, 4);
                self.game.set_sprite_aux1_delay(j, 4);
                self.game.set_sprite_flags4(j, 20);
                self.game.set_sprite_scratch_c(j, 20);
                self.game.set_sprite_scratch_e(j, 20);
                self.game
                    .set_sprite_signed_field(j, SpriteField::VelocityX, XV[i]);
                self.game
                    .set_sprite_signed_field(j, SpriteField::VelocityY, YV[i]);
            }
            let n = self.game.get_u8(at::TMP_COUNTER).wrapping_sub(1);
            self.game.set_u8(at::TMP_COUNTER, n);
            if (n as i8) < 0 {
                break;
            }
        }
        self.game.set_u8(at::TMP_COUNTER, 0);
    }

    pub fn sprite_7d_big_spike(&mut self, k: usize) {
        const XV: [i8; 4] = [32, -32, 0, 0];
        const YV: [i8; 4] = [0, 0, 32, -32];
        const RX: [i8; 4] = [-16, 16, 0, 0];
        const RY: [i8; 4] = [0, 0, -16, 16];
        const DELAY: [u8; 4] = [0x40, 0x40, 0x38, 0x38];
        self.runtime.spike_trap_draw(self.game, k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        self.runtime.check_damage_to_and_from_link(self.game, k);
        match self.game.sprite(k).ai_state() {
            0 => {
                let d = self.runtime.direction_to_face_link(self.game, k) as usize;
                self.game.set_sprite_scratch_d(k, d as u8);
                let dx = self
                    .game
                    .get_u8(at::LINK_X_COORD)
                    .wrapping_sub(self.game.sprite(k).x_low());
                let dy = self
                    .game
                    .get_u8(at::LINK_Y_COORD)
                    .wrapping_add(8)
                    .wrapping_add(self.game.sprite(k).z())
                    .wrapping_sub(self.game.sprite(k).y_low());
                if dx.wrapping_add(16) < 32 || dy.wrapping_add(16) < 32 {
                    self.game.set_sprite_main_delay(k, DELAY[d]);
                    self.game.set_sprite_ai_state(k, 1);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityX, XV[d]);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityY, YV[d]);
                }
            }
            1 => {
                let collided = self.runtime.check_tile_collision(self.game, k) != 0;
                if collided || self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 2);
                    self.game.set_sprite_main_delay(k, 96);
                }
                self.runtime.move_xy(self.game, k);
            }
            _ => {
                if self.game.sprite(k).main_delay() == 0 {
                    let d = self.game.sprite(k).scratch_d() as usize;
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityX, RX[d]);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityY, RY[d]);
                    self.runtime.move_xy(self.game, k);
                    if self.game.sprite(k).x_low() == self.game.sprite(k).scratch_a()
                        && self.game.sprite(k).y_low() == self.game.sprite(k).scratch_c()
                    {
                        self.game.set_sprite_ai_state(k, 0);
                    }
                }
            }
        }
    }

    pub fn old_man_revert_to_sprite(&mut self, k: usize) {
        let Some((j, _, _, _)) = self.runtime.spawn_dynamic(self.game, k, 0xad) else {
            return;
        };
        let d = self.game.get_u8(at::FOLLOWER_LAYERBITS + k) & 3;
        self.game.set_sprite_scratch_d(j, d);
        self.game.set_sprite_head_direction(j, d);
        let y = u16::from_le_bytes([
            self.game.get_u8(at::FOLLOWER_Y_LO + k),
            self.game.get_u8(at::FOLLOWER_Y_HI + k),
        ])
        .wrapping_add(2);
        let x = u16::from_le_bytes([
            self.game.get_u8(at::FOLLOWER_X_LO + k),
            self.game.get_u8(at::FOLLOWER_X_HI + k),
        ])
        .wrapping_add(2);
        self.set_sprite_y(j, y);
        self.set_sprite_x(j, x);
        self.game
            .set_sprite_floor(j, self.game.get_u8(at::LINK_IS_ON_LOWER_LEVEL));
        self.game.set_sprite_ignore_projectile(j, 1);
        self.game.set_sprite_subtype2(j, 1);
        self.game.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, 1);
        self.game.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 1);
        self.game.set_u8(at::FOLLOWER_INDICATOR, 0);
        self.game.set_u8(at::LINK_SPEED_SETTING, 0);
    }

    pub fn sprite_bomb_shop_clerk(&mut self, k: usize) {
        const GFX: [u8; 8] = [0, 1, 0, 1, 0, 1, 0, 1];
        const DELAY: [u8; 8] = [255, 32, 255, 24, 15, 24, 255, 15];
        self.bomb_shop_entity_draw(k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        if self.game.sprite(k).main_delay() == 0 {
            let j = self.game.sprite(k).scratch_e() as usize;
            self.game
                .set_sprite_scratch_e(k, (j as u8).wrapping_add(1) & 7);
            self.game.set_sprite_main_delay(k, DELAY[j]);
            self.game.set_sprite_graphics(k, GFX[j]);
            if GFX[j] == 0 {
                self.runtime.queue_sfx3(self.game, k, 0x11);
                self.bomb_shop_clerk_exhalation(k);
            } else {
                self.runtime.queue_sfx3(self.game, k, 0x12);
            }
        }
        let flag = self.game.get_u8(at::LINK_HAS_CRYSTALS) & 5 == 5
            && self.game.story().side_events & 32 != 0;
        self.runtime
            .show_solicited_message(self.game, k, if flag { 0x118 } else { 0x117 });
        self.runtime.behave_as_barrier(self.game, k);
    }

    pub fn shopkeeper_standard_clerk(&mut self, k: usize) {
        let dark = self.game.get_u8(at::IS_IN_DARK_WORLD) != 0;
        if dark {
            self.runtime.allocate_cel_defer_to_player(self.game, k);
            self.runtime.draw_single_large(self.game, k);
            if self.runtime.return_if_inactive(self.game, k) {
                return;
            }
            let f = self.game.sprite(k).cel_flags() & 63
                | (self.game.get_u8(at::FRAME_COUNTER) << 3 & 64);
            self.game.set_sprite_cel_flags(k, f);
        } else {
            self.game.set_sprite_cel_flags(k, 7);
            self.runtime.shopkeeper_draw(self.game, k);
            if self.runtime.return_if_inactive(self.game, k) {
                return;
            }
            self.game
                .set_sprite_graphics(k, self.game.get_u8(at::FRAME_COUNTER) >> 4 & 1);
        }
        self.runtime.behave_as_barrier(self.game, k);
        let msg = if dark { 0x15f } else { 0x165 };
        self.runtime.show_solicited_message(self.game, k, msg);
        if self.game.sprite(k).ai_state() == 0
            && self.game.get_u16(at::CUR_SPRITE_Y).wrapping_add(0x60)
                >= self.game.get_u16(at::LINK_Y_COORD)
        {
            self.runtime.show_message(self.game, msg);
            self.game.set_sprite_ai_state(k, 1);
        }
    }

    pub fn nice_thief_with_gift(&mut self, k: usize) {
        self.nice_thief_animate(k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        self.runtime.behave_as_barrier(self.game, k);
        match self.game.sprite(k).ai_state() {
            0 => {
                if self.runtime.show_solicited_message(self.game, k, 0x176) & 0x100 != 0 {
                    self.game.set_sprite_ai_state(k, 1);
                }
            }
            1 => {
                let bits = self.game.get_u16(at::DUNG_SAVEGAME_STATE_BITS);
                if bits & 0x4000 == 0 {
                    self.game
                        .set_u16(at::DUNG_SAVEGAME_STATE_BITS, bits | 0x4000);
                    self.game.set_sprite_ai_state(k, 2);
                    self.shop_item_handle_receipt(k, 0x46);
                } else {
                    self.game.set_sprite_ai_state(k, 0);
                }
            }
            2 => self.game.set_sprite_ai_state(k, 0),
            _ => {}
        }
    }

    fn chest_game_logic(&mut self, k: usize, prompt: u16, cost: u16, credits: u8) {
        match self.game.sprite(k).ai_state() {
            0 => {
                if self.game.get_u8(at::MINIGAME_CREDITS).wrapping_sub(1) >= 2
                    && self.runtime.show_solicited_message(self.game, k, prompt) & 0x100 != 0
                {
                    self.game.set_sprite_ai_state(k, 1);
                }
            }
            1 => {
                if self.game.get_u8(at::CHOICE_IN_MULTISELECT_BOX) == 0
                    && self.shop_item_handle_cost(cost)
                {
                    self.game.set_u8(at::MINIGAME_CREDITS, credits);
                    self.runtime.show_message(self.game, 0x17f);
                    self.game.set_sprite_ai_state(k, 2);
                } else {
                    self.runtime.show_message(self.game, 0x180);
                    self.game.set_sprite_ai_state(k, 0);
                }
            }
            2 => {
                let m = if self.game.get_u8(at::MINIGAME_CREDITS) == 0 {
                    0x163
                } else {
                    0x17f
                };
                self.runtime.show_solicited_message(self.game, k, m);
            }
            _ => {}
        }
    }
    pub fn chest_game_guy(&mut self, k: usize) {
        self.runtime.allocate_cel_defer_to_player(self.game, k);
        self.runtime.draw_single_large(self.game, k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        self.runtime.behave_as_barrier(self.game, k);
        let f =
            self.game.sprite(k).cel_flags() & 63 | (self.game.get_u8(at::FRAME_COUNTER) << 3 & 64);
        self.game.set_sprite_cel_flags(k, f);
        match self.game.sprite(k).ai_state() {
            0 => {
                if self.game.get_u8(at::MINIGAME_CREDITS).wrapping_sub(1) >= 2
                    && self.runtime.show_solicited_message(self.game, k, 0x160) & 0x100 != 0
                {
                    self.game.set_sprite_ai_state(k, 1);
                }
            }
            1 => {
                if self.game.get_u8(at::CHOICE_IN_MULTISELECT_BOX) == 0
                    && self.shop_item_handle_cost(30)
                {
                    self.game.set_u8(at::MINIGAME_CREDITS, 2);
                    self.runtime.show_message(self.game, 0x164);
                    self.game.set_sprite_ai_state(k, 2);
                } else {
                    self.runtime.show_message(self.game, 0x161);
                    self.game.set_sprite_ai_state(k, 0);
                }
            }
            2 => {
                let m = if self.game.get_u8(at::MINIGAME_CREDITS) == 0 {
                    0x163
                } else {
                    0x17f
                };
                self.runtime.show_solicited_message(self.game, k, m);
            }
            _ => {}
        }
    }
    pub fn mini_chest_game_guy(&mut self, k: usize) {
        let d = self.runtime.direction_to_face_link(self.game, k) ^ 3;
        self.game.set_sprite_scratch_d(k, d);
        self.game.set_sprite_graphics(k, 0);
        self.runtime.maze_game_guy_draw(self.game, k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        self.runtime.behave_as_barrier(self.game, k);
        self.chest_game_logic(k, 0x17e, 20, 1);
    }
    pub fn lost_woods_chest_game_guy(&mut self, k: usize) {
        self.nice_thief_animate(k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        self.runtime.behave_as_barrier(self.game, k);
        self.chest_game_logic(k, 0x181, 100, 1);
    }

    pub fn zoro(&mut self, k: usize) {
        if self.game.sprite(k).scratch_c() == 0 {
            self.game.set_sprite_scratch_c(k, 1);
            if self.runtime.is_below_link(self.game, k) != 0 {
                self.game.set_sprite_state(k, 0);
                return;
            }
        }
        self.runtime.draw_single_small(self.game, k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        self.runtime.check_damage_to_and_from_link(self.game, k);
        let s = self.game.sprite(k).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(k, s);
        self.game.set_sprite_graphics(k, s >> 1 & 1);
        self.game.set_sprite_signed_field(
            k,
            SpriteField::VelocityX,
            [16, -16][(s >> 2 & 1) as usize],
        );
        self.runtime.move_xy(self.game, k);
        if self.game.sprite(k).main_delay() == 0
            && self.runtime.check_tile_collision(self.game, k) != 0
        {
            self.game.set_sprite_state(k, 0);
        }
        if s & 3 != 0 {
            return;
        }
        let Some(j) = self.runtime.garnish_alloc(self.game) else {
            return;
        };
        self.game.set_garnish_kind(j, 6);
        self.game.set_garnish_active_marker(6);
        self.set_garnish_x(j, self.sprite_x(k));
        self.set_garnish_y(j, self.sprite_y(k).wrapping_add(16));
        self.game.set_garnish_countdown(j, 10);
        self.game.set_garnish_source_sprite(j, k as u8);
        self.game.set_garnish_floor(j, self.game.sprite(k).floor());
    }

    pub fn babasu(&mut self, k: usize) {
        const G: [u8; 6] = [5, 4, 3, 2, 1, 0];
        const DG: [u8; 4] = [6, 6, 0, 0];
        const V: [i8; 6] = [32, -32, 0, 0, 32, -32];
        self.runtime.babusu_draw(self.game, k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        match self.game.sprite(k).ai_state() {
            0 => {
                self.game.set_sprite_ai_state(k, 1);
                self.game.set_sprite_main_delay(k, 128);
                self.game.set_sprite_graphics(k, 255);
            }
            1 => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 2);
                    self.game.set_sprite_main_delay(k, 55);
                }
            }
            2 => {
                let j = self.game.sprite(k).main_delay();
                let i = self.game.sprite(k).scratch_d() as usize;
                if j == 0 {
                    self.game.set_sprite_ai_state(k, 3);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityX, V[i]);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityY, V[i + 2]);
                    self.game.set_sprite_main_delay(k, 32);
                }
                self.game.set_sprite_graphics(
                    k,
                    if j >= 32 {
                        G[((j - 32) >> 2) as usize] + DG[i]
                    } else {
                        255
                    },
                );
            }
            3 => {
                self.runtime.check_damage_to_and_from_link(self.game, k);
                self.runtime.move_xy(self.game, k);
                let d = self.game.sprite(k).scratch_d();
                self.game.set_sprite_graphics(
                    k,
                    (self.game.get_u8(at::FRAME_COUNTER) >> 1 & 1) + [18, 14, 12, 16][d as usize],
                );
                if self.game.sprite(k).main_delay() == 0
                    && self.runtime.check_tile_collision(self.game, k) != 0
                {
                    self.game.set_sprite_scratch_d(k, d ^ 1);
                    self.game.set_sprite_ai_state(k, 0);
                }
            }
            _ => {}
        }
    }

    pub fn sprite_prep_antifairy_circle(&mut self, k: usize) {
        const X: [i8; 3] = [10, 20, 10];
        const Y: [i8; 3] = [-10, 0, 10];
        const XV: [i8; 3] = [18, 0, -18];
        const YV: [i8; 3] = [0, 18, 0];
        const A: [u8; 3] = [1, 1, 0];
        const B: [u8; 3] = [0, 1, 1];
        self.set_sprite_x(k, self.sprite_x(k).wrapping_sub(10));
        self.game
            .set_sprite_signed_field(k, SpriteField::VelocityY, -18);
        self.game
            .set_sprite_signed_field(k, SpriteField::VelocityX, 0);
        self.game.set_sprite_scratch_a(k, 0);
        self.game.set_sprite_scratch_b(k, 0);
        self.game.set_u8(at::TMP_COUNTER, 2);
        loop {
            let i = self.game.get_u8(at::TMP_COUNTER) as usize;
            if let Some((j, x, y, _)) = self.runtime.spawn_dynamic(self.game, k, 0x82) {
                self.set_sprite_x(j, x.wrapping_add_signed(X[i] as i16));
                self.set_sprite_y(j, y.wrapping_add_signed(Y[i] as i16));
                self.game
                    .set_sprite_signed_field(j, SpriteField::VelocityX, XV[i]);
                self.game
                    .set_sprite_signed_field(j, SpriteField::VelocityY, YV[i]);
                self.game.set_sprite_scratch_a(j, A[i]);
                self.game.set_sprite_scratch_b(j, B[i]);
            }
            let n = self.game.get_u8(at::TMP_COUNTER).wrapping_sub(1);
            self.game.set_u8(at::TMP_COUNTER, n);
            if (n as i8) < 0 {
                break;
            }
        }
    }

    pub fn sprite_82_antifairy_circle(&mut self, k: usize) {
        const STEP: [i8; 2] = [1, -1];
        const TARGET: [u8; 2] = [18, (-18i8) as u8];
        self.runtime.draw_antifairy(self.game, k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        let a = (self.game.sprite(k).scratch_a() & 1) as usize;
        let xv = self
            .game
            .sprite(k)
            .signed_field(SpriteField::VelocityX)
            .wrapping_add(STEP[a]);
        self.game
            .set_sprite_signed_field(k, SpriteField::VelocityX, xv);
        if xv as u8 == TARGET[a] {
            self.game
                .set_sprite_scratch_a(k, self.game.sprite(k).scratch_a().wrapping_add(1));
        }
        let b = (self.game.sprite(k).scratch_b() & 1) as usize;
        let yv = self
            .game
            .sprite(k)
            .signed_field(SpriteField::VelocityY)
            .wrapping_add(STEP[b]);
        self.game
            .set_sprite_signed_field(k, SpriteField::VelocityY, yv);
        if yv as u8 == TARGET[b] {
            self.game
                .set_sprite_scratch_b(k, self.game.sprite(k).scratch_b().wrapping_add(1));
        }
        self.runtime.move_xy(self.game, k);
        if xv != 0 && yv != 0 && self.runtime.check_if_room_is_clear(self.game) {
            self.game.set_sprite_kind(k, 0x15);
            self.game.set_sprite_signed_field(
                k,
                SpriteField::VelocityX,
                if xv < 0 { -16 } else { 16 },
            );
            self.game.set_sprite_signed_field(
                k,
                SpriteField::VelocityY,
                if yv < 0 { -16 } else { 16 },
            );
        }
        self.runtime.check_damage_to_link(self.game, k);
    }

    pub fn sprite_81_hover(&mut self, k: usize) {
        const FLAGS: [u8; 4] = [0x40, 0, 0x40, 0];
        self.game
            .set_sprite_object_priority(k, self.game.sprite(k).object_priority() | 48);
        self.runtime.draw_single_large(self.game, k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        if self.game.sprite(k).scratch_f() != 0 {
            self.game.set_sprite_ai_state(k, 0);
        }
        if self.runtime.return_if_recoiling(self.game, k) {
            return;
        }
        self.runtime.check_damage_to_and_from_link(self.game, k);
        if self.game.sprite(k).wall_collision() == 0 {
            self.runtime.move_xy(self.game, k);
        }
        self.runtime.check_tile_collision(self.game, k);
        let clock = self.game.sprite(k).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(k, clock);
        self.game.set_sprite_graphics(k, clock >> 3 & 2);
        if self.game.sprite(k).ai_state() == 0 {
            if self.game.sprite(k).main_delay() == 0 {
                self.game.set_sprite_ai_state(k, 1);
                let d = self.runtime.is_right_of_link(self.game, k)
                    + self.runtime.is_below_link(self.game, k) * 2;
                self.game.set_sprite_scratch_d(k, d);
                let f = self.game.sprite(k).cel_flags();
                self.game
                    .set_sprite_cel_flags(k, f & !0x40 | FLAGS[d as usize]);
                let delay = (self.runtime.random(self.game) & 15) + 12;
                self.game.set_sprite_main_delay(k, delay);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityX, 0);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityY, 0);
            }
        } else if self.game.sprite(k).ai_state() == 1 {
            const AX0: [i8; 4] = [1, -1, 1, -1];
            const AY0: [i8; 4] = [1, 1, -1, -1];
            const AX1: [i8; 4] = [-1, 1, -1, 1];
            const AY1: [i8; 4] = [-1, -1, 1, 1];
            let d = self.game.sprite(k).scratch_d() as usize;
            if self.game.sprite(k).main_delay() != 0 {
                self.game.set_sprite_signed_field(
                    k,
                    SpriteField::VelocityX,
                    self.game
                        .sprite(k)
                        .signed_field(SpriteField::VelocityX)
                        .wrapping_add(AX0[d]),
                );
                self.game.set_sprite_signed_field(
                    k,
                    SpriteField::VelocityY,
                    self.game
                        .sprite(k)
                        .signed_field(SpriteField::VelocityY)
                        .wrapping_add(AY0[d]),
                );
                self.game.set_sprite_graphics(k, clock >> 3 & 1);
            } else {
                let xv = self
                    .game
                    .sprite(k)
                    .signed_field(SpriteField::VelocityX)
                    .wrapping_add(AX1[d]);
                let yv = self
                    .game
                    .sprite(k)
                    .signed_field(SpriteField::VelocityY)
                    .wrapping_add(AY1[d]);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityX, xv);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityY, yv);
                if yv == 0 {
                    self.game.set_sprite_ai_state(k, 0);
                    self.game.set_sprite_main_delay(k, 64);
                }
            }
        }
    }

    pub fn crystal_maiden_run_cutscene(&mut self, k: usize) {
        self.game
            .set_sprite_scratch_e(k, self.game.sprite(k).scratch_e().wrapping_add(1));
        self.game
            .set_u8(at::POLY_B, self.game.get_u8(at::POLY_B).wrapping_add(6));
        if self.game.get_u8(at::SUBMODULE_INDEX) != 0 {
            return;
        }
        match self.game.sprite(k).ai_state() {
            0 => {
                self.game.set_u8(at::BLEND_LAYERS, 0);
                self.game.set_sprite_ai_state(k, 1);
            }
            1 => {
                self.game.set_u8(at::BLEND_LAYERS, 1);
                self.game.set_sprite_ai_state(k, 2);
            }
            2 => {
                let p = self.game.get_u8(at::POLY_CONFIG1);
                if p < 6 {
                    self.game.set_u8(at::POLY_CONFIG1, 0);
                    self.game.set_sprite_ai_state(k, 3);
                } else {
                    let p = p.wrapping_sub(3);
                    self.game.set_u8(at::POLY_CONFIG1, p);
                    if p >= 64 {
                        let ancilla_source = self.game.sprite(k).scratch_a() as usize;
                        self.runtime
                            .add_sword_charge_sparkle(self.game, ancilla_source);
                    }
                }
            }
            3 | 4 => {
                if self.game.sprite(k).ai_state() == 3 {
                    self.game.set_sprite_ai_state(k, 4);
                }
                if self.game.sprite(k).scratch_e() & 1 == 0 {
                    self.runtime.palette_filter_sp5f(self.game);
                    if self.game.get_u8(at::PALETTE_FILTER_COUNTDOWN) == 0 {
                        self.game.set_sprite_ai_state(k, 5);
                        self.game.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, 1);
                        self.game.set_u8(at::LINK_RECEIVEITEM_INDEX, 0);
                        self.game.set_u8(at::LINK_POSE_FOR_ITEM, 0);
                        self.game.set_u8(at::LINK_ANIMATION_STEPS, 0);
                        self.game.set_u8(at::LINK_DIRECTION_FACING, 0);
                    }
                }
            }
            5 => {
                const MSG: [u16; 9] = [
                    0x133, 0x132, 0x137, 0x134, 0x136, 0x132, 0x135, 0x138, 0x13c,
                ];
                let mut j = self.game.get_u8(at::CUR_PALACE_INDEX_X2).wrapping_sub(10);
                if j == 2 && self.game.story().map_marker < 7 {
                    self.game.story_mut().map_marker = 7;
                }
                if j == 14 && self.game.get_u8(at::LINK_HAS_CRYSTALS) & 0x7f != 0x7f {
                    j = 16;
                }
                self.runtime.show_message(self.game, MSG[(j >> 1) as usize]);
                self.game.set_sprite_ai_state(k, 6);
                if self.game.get_u8(at::LINK_HAS_CRYSTALS) & 0x7f == 0x7f {
                    self.game.story_mut().map_marker = 8;
                }
            }
            6 => {
                self.runtime.show_message(self.game, 0x13a);
                self.game.set_sprite_ai_state(k, 7);
            }
            7 => {
                if self.game.get_u8(at::CHOICE_IN_MULTISELECT_BOX) != 0 {
                    self.game.set_sprite_ai_state(k, 5);
                } else {
                    self.runtime.show_message(self.game, 0x139);
                    self.game.set_sprite_ai_state(k, 8);
                }
            }
            8 => {
                self.game.set_u8(at::BLEND_LAYERS, 0);
                self.runtime
                    .bank2b_prepare_dungeon_exit_from_boss_fight(self.game);
                self.game.set_sprite_state(k, 0);
            }
            _ => {}
        }
    }

    pub fn zirro_drop_bomb(&mut self, k: usize) {
        const X: [i8; 4] = [14, -6, 4, 4];
        const Y: [i8; 4] = [7, 7, 12, -4];
        const XV: [i8; 4] = [16, -16, 0, 0];
        const YV: [i8; 4] = [0, 0, 16, -16];
        if let Some((j, x, y, z)) = self.runtime.spawn_dynamic(self.game, k, 0xa8) {
            self.runtime.queue_sfx2(self.game, k, 0x20);
            self.game.set_sprite_z(j, z);
            let d = self.game.sprite(j).scratch_d() as usize;
            self.set_sprite_x(j, x.wrapping_add_signed(X[d] as i16));
            self.set_sprite_y(j, y.wrapping_add_signed(Y[d] as i16));
            self.game
                .set_sprite_signed_field(j, SpriteField::VelocityX, XV[d]);
            self.game
                .set_sprite_signed_field(j, SpriteField::VelocityY, YV[d]);
            self.game.set_sprite_scratch_a(j, 1);
            self.game.set_sprite_ignore_projectile(j, 1);
            self.game.set_sprite_flags4(j, 9);
            self.game.set_sprite_flags3(j, 0x33);
            self.game.set_sprite_cel_flags(j, 3);
        }
    }

    pub fn stalfos_bone_draw(&mut self, k: usize) {
        const D: [DrawPiece; 8] = [
            (-4, -2, 0x802f, 0),
            (4, 2, 0x402f, 0),
            (-4, 2, 0x002f, 0),
            (4, -2, 0xc02f, 0),
            (2, -4, 0x403f, 0),
            (-2, 4, 0x803f, 0),
            (-2, -4, 0x003f, 0),
            (2, 4, 0xc03f, 0),
        ];
        let i = ((self.game.sprite(k).subtype2() >> 2 & 3) * 2) as usize;
        self.runtime.draw_multiple(self.game, k, &D[i..i + 2]);
    }

    pub fn sprite_stalfos_bone(&mut self, k: usize) {
        self.stalfos_bone_draw(k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        self.runtime.check_damage_to_link(self.game, k);
        self.game
            .set_sprite_subtype2(k, self.game.sprite(k).subtype2().wrapping_add(1));
        self.runtime.move_xy(self.game, k);
        if self.game.sprite(k).main_delay() == 0
            && self.runtime.check_tile_collision(self.game, k) != 0
        {
            self.game.set_sprite_state(k, 0);
            self.runtime.place_weapon_tink(self.game, k);
        }
    }

    pub fn fire_phlegm_draw(&mut self, k: usize) {
        const D: [DrawPiece; 16] = [
            (0, 0, 0x00c3, 0),
            (-8, 0, 0x00c2, 0),
            (0, 0, 0x80c3, 0),
            (-8, 0, 0x80c2, 0),
            (0, 0, 0x40c3, 0),
            (8, 0, 0x40c2, 0),
            (0, 0, 0xc0c3, 0),
            (8, 0, 0xc0c2, 0),
            (0, 0, 0x00d4, 0),
            (0, -8, 0x00d3, 0),
            (0, 0, 0x40d4, 0),
            (0, -8, 0x40d3, 0),
            (0, 0, 0x80d4, 0),
            (0, 8, 0x80d3, 0),
            (0, 0, 0xc0d4, 0),
            (0, 8, 0xc0d3, 0),
        ];
        let i = (self.game.sprite(k).scratch_d() * 4 + self.game.sprite(k).graphics() * 2) as usize;
        self.runtime.draw_multiple(self.game, k, &D[i..i + 2]);
    }

    pub fn sprite_spawn_fire_phlegm(&mut self, k: usize) -> i32 {
        const X: [i8; 4] = [16, -8, 4, 4];
        const Y: [i8; 4] = [-2, -2, 8, -20];
        const XV: [i8; 4] = [48, -48, 0, 0];
        const YV: [i8; 4] = [0, 0, 48, -48];
        let Some((j, x, y, z)) = self.runtime.spawn_dynamic(self.game, k, 0xa5) else {
            return -1;
        };
        self.runtime.queue_sfx3(self.game, k, 5);
        let d = self.game.sprite(k).scratch_d() as usize;
        self.set_sprite_x(j, x.wrapping_add_signed(X[d] as i16));
        self.set_sprite_y(j, y.wrapping_add_signed(Y[d] as i16));
        self.game.set_sprite_z(j, z);
        self.game
            .set_sprite_signed_field(j, SpriteField::VelocityX, XV[d]);
        self.game
            .set_sprite_signed_field(j, SpriteField::VelocityY, YV[d]);
        self.game
            .set_sprite_flags3(j, self.game.sprite(j).flags3() | 0x40);
        self.game.set_sprite_deflection_bits(j, 0x40);
        self.game.set_sprite_flags2(j, 0x21);
        self.game.set_sprite_scratch_b(j, 0x21);
        self.game.set_sprite_cel_flags(j, 2);
        self.game.set_sprite_flags4(j, 0x14);
        self.game.set_sprite_ignore_projectile(j, 20);
        self.game.set_sprite_bump_damage(j, 37);
        if self.game.get_u8(at::LINK_SHIELD_TYPE) >= 3 {
            self.game.set_sprite_flags5(j, 0x20);
        }
        j as i32
    }

    pub fn stalfos_throw_bone(&mut self, k: usize) {
        if let Some((j, x, y, z)) = self.runtime.spawn_dynamic(self.game, k, 0xa7) {
            self.game.set_sprite_scratch_a(j, 1);
            self.set_sprite_x(j, x);
            self.set_sprite_y(j, y);
            self.game.set_sprite_z(j, z);
            self.runtime.apply_speed_towards_link(self.game, j, 32);
            self.game.set_sprite_flags2(j, 0x21);
            self.game.set_sprite_ignore_projectile(j, 33);
            self.game
                .set_sprite_flags3(j, self.game.sprite(j).flags3() | 0x40);
            self.game.set_sprite_deflection_bits(j, 0x48);
            self.game.set_sprite_main_delay(j, 16);
            self.game.set_sprite_flags4(j, 0x14);
            self.game.set_sprite_cel_flags(j, 7);
            self.game.set_sprite_bump_damage(j, 32);
            self.runtime.queue_sfx2(self.game, k, 2);
        }
    }

    pub fn generate_iceball(&mut self, k: usize) {
        let s = self.game.sprite(k).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(k, s);
        if s & 127 != 0 || self.game.sprite(k).aux1_delay() != 0 {
            return;
        }
        if let Some((j, _, _, _)) = self.runtime.spawn_dynamic(self.game, k, 0xa4) {
            self.set_sprite_x(j, self.game.get_u16(at::LINK_X_COORD));
            self.set_sprite_y(j, self.game.get_u16(at::LINK_Y_COORD));
            self.game.set_sprite_z(j, 0xe0);
            self.game.set_sprite_scratch_c(j, 0xe0);
            self.runtime.queue_sfx2(self.game, j, 0x20);
        }
    }

    pub fn sprite_9e_haunted_grove_ostritch(&mut self, k: usize) {
        const GFX: [u8; 4] = [0, 1, 0, 2];
        self.runtime.flute_boy_ostrich_draw(self.game, k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        match self.game.sprite(k).ai_state() {
            0 => {
                self.game.set_sprite_graphics(
                    k,
                    if self.game.get_u8(at::FRAME_COUNTER) & 0x18 != 0 {
                        3
                    } else {
                        0
                    },
                );
                if self.game.get_u8(at::ANIMALS_LEAVING) != 0 {
                    self.game.set_sprite_ai_state(k, 1);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityY, -8);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityX, -16);
                }
            }
            1 => {
                self.runtime.move_xyz(self.game, k);
                self.game.set_sprite_signed_field(
                    k,
                    SpriteField::VelocityZ,
                    self.game
                        .sprite(k)
                        .signed_field(SpriteField::VelocityZ)
                        .wrapping_sub(2),
                );
                if self.game.sprite(k).signed_field(SpriteField::Z) < 0 {
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityZ, 32);
                    self.game.set_sprite_z(k, 0);
                    self.game.set_sprite_subtype2(k, 0);
                    self.game.set_sprite_scratch_a(k, 0);
                }
                let s = self.game.sprite(k).subtype2().wrapping_add(1);
                self.game.set_sprite_subtype2(k, s);
                let a = self.game.sprite(k).scratch_a();
                if s & 7 == 0 && a != 3 {
                    self.game.set_sprite_scratch_a(k, a + 1);
                }
                self.game
                    .set_sprite_graphics(k, GFX[self.game.sprite(k).scratch_a() as usize]);
            }
            _ => {}
        }
    }

    pub fn sprite_9f_haunted_grove_rabbit(&mut self, k: usize) {
        const FLAGS: [u8; 2] = [0x40, 0];
        const XV: [i8; 4] = [16, -16, 0, 0];
        const GFX: [u8; 3] = [0, 1, 2];
        let d = self.game.sprite(k).scratch_d() as usize;
        self.game
            .set_sprite_cel_flags(k, self.game.sprite(k).cel_flags() & !0x40 | FLAGS[d]);
        self.runtime.draw_single_large(self.game, k);
        match self.game.sprite(k).ai_state() {
            0 => {
                self.game.set_sprite_graphics(k, 3);
                if self.game.get_u8(at::ANIMALS_LEAVING) != 0 {
                    self.game.set_sprite_ai_state(k, 1);
                    let nd = self.game.sprite(k).scratch_d() ^ 1;
                    self.game.set_sprite_scratch_d(k, nd);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityX, XV[nd as usize]);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityY, -8);
                }
            }
            1 => {
                self.runtime.move_xyz(self.game, k);
                self.game.set_sprite_signed_field(
                    k,
                    SpriteField::VelocityZ,
                    self.game
                        .sprite(k)
                        .signed_field(SpriteField::VelocityZ)
                        .wrapping_sub(3),
                );
                if self.game.sprite(k).signed_field(SpriteField::Z) < 0 {
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityZ, 24);
                    self.game.set_sprite_z(k, 0);
                    self.game.set_sprite_subtype2(k, 0);
                    self.game.set_sprite_scratch_a(k, 0);
                }
                let s = self.game.sprite(k).subtype2().wrapping_add(1);
                self.game.set_sprite_subtype2(k, s);
                let a = self.game.sprite(k).scratch_a();
                if s & 3 == 0 && a != 2 {
                    self.game.set_sprite_scratch_a(k, a + 1);
                }
                self.game
                    .set_sprite_graphics(k, GFX[self.game.sprite(k).scratch_a() as usize]);
            }
            _ => {}
        }
    }

    pub fn wizzrobe_fire_beam(&mut self, k: usize) {
        const V: [i8; 6] = [32, -32, 0, 0, 32, -32];
        if let Some((j, x, y, _)) = self.runtime.spawn_dynamic(self.game, k, 0x9b) {
            self.runtime.queue_sfx3(self.game, k, 0x36);
            self.game.set_sprite_scratch_c(j, 1);
            self.game.set_sprite_ignore_projectile(j, 1);
            self.set_sprite_x(j, x.wrapping_add(4));
            self.set_sprite_y(j, y);
            let d = self.game.sprite(k).scratch_d() as usize;
            self.game
                .set_sprite_signed_field(j, SpriteField::VelocityX, V[d]);
            self.game
                .set_sprite_signed_field(j, SpriteField::VelocityY, V[d + 2]);
            self.game.set_sprite_deflection_bits(j, 0x48);
            self.game.set_sprite_cel_flags(j, 2);
            self.game.set_sprite_flags5(
                j,
                if self.game.get_u8(at::LINK_SHIELD_TYPE) == 3 {
                    0x20
                } else {
                    0
                },
            );
            self.game.set_sprite_flags4(j, 0x14);
        }
    }

    pub fn sprite_9b_wizzrobe(&mut self, k: usize) {
        const CLOAK_GFX: [u8; 4] = [4, 2, 0, 6];
        const ATTACK_GFX: [u8; 8] = [0, 1, 1, 1, 1, 1, 1, 0];
        if self.game.sprite(k).scratch_c() != 0 {
            self.runtime.wizzbeam(self.game, k);
            return;
        }
        let state = self.game.sprite(k).ai_state();
        let delay = self.game.sprite(k).main_delay();
        if state == 0 || state & 1 != 0 && delay & 1 != 0 {
            self.runtime.prep_cel(self.game, k);
        } else {
            self.runtime.wizzrobe_draw(self.game, k);
        }
        if self.runtime.return_if_inactive(self.game, k)
            || self.runtime.return_if_recoiling(self.game, k)
        {
            return;
        }
        self.game.set_sprite_ignore_projectile(k, 1);
        match state {
            0 if delay == 0 => {
                self.game.set_sprite_velocity_x(k, 1);
                self.game.set_sprite_velocity_y(k, 1);
                if self.runtime.check_tile_collision(self.game, k) == 0 {
                    let d = self.runtime.direction_to_face_link(self.game, k);
                    self.game.set_sprite_ai_state(k, 1);
                    self.game.set_sprite_main_delay(k, 63);
                    self.game.set_sprite_scratch_d(k, d);
                    self.game.set_sprite_graphics(k, CLOAK_GFX[d as usize]);
                } else {
                    self.game.set_sprite_state(k, 0);
                }
            }
            1 if delay == 0 => {
                self.game.set_sprite_ai_state(k, 2);
                self.game.set_sprite_main_delay(k, 63);
            }
            2 => {
                self.game.set_sprite_ignore_projectile(k, 0);
                self.runtime.check_damage_to_and_from_link(self.game, k);
                if delay == 0 {
                    self.game.set_sprite_ai_state(k, 3);
                    self.game.set_sprite_main_delay(k, 63);
                    return;
                }
                if delay == 32 {
                    self.wizzrobe_fire_beam(k);
                }
                let d = self.game.sprite(k).scratch_d() as usize;
                self.game
                    .set_sprite_graphics(k, ATTACK_GFX[(delay >> 3) as usize] + CLOAK_GFX[d]);
            }
            3 if delay == 0 => {
                if self.game.sprite(k).scratch_b() != 0 {
                    self.game.set_sprite_state(k, 0);
                }
                self.game.set_sprite_ai_state(k, 0);
                let d = (self.runtime.random(self.game) & 31) + 32;
                self.game.set_sprite_main_delay(k, d);
            }
            _ => {}
        }
    }

    pub fn sprite_laser_beam(&mut self, k: usize) {
        self.runtime.draw_single_small(self.game, k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        self.runtime.laser_beam_build_up_garnish(self.game, k);
        self.runtime.move_xy(self.game, k);
        self.runtime.check_damage_same_layer(self.game, k);
        if self.game.sprite(k).main_delay() == 0
            && self.runtime.check_tile_collision(self.game, k) != 0
        {
            self.game.set_sprite_state(k, 0);
            self.runtime.queue_sfx3(self.game, k, 0x26);
        }
    }

    pub fn laser_eye_fire_beam(&mut self, k: usize) {
        const XY: [i8; 6] = [12, -4, 4, 4, 12, -4];
        const V: [i8; 6] = [112, -112, 0, 0, 112, -112];
        if let Some((j, x, y, _)) = self.runtime.spawn_dynamic(self.game, k, 0x95) {
            let d = self.game.sprite(k).scratch_d() as usize;
            self.game.set_sprite_graphics(j, (d as u8 & 2) >> 1);
            self.set_sprite_x(j, x.wrapping_add_signed(XY[d] as i16));
            self.set_sprite_y(j, y.wrapping_add_signed(XY[d + 2] as i16));
            self.game
                .set_sprite_signed_field(j, SpriteField::VelocityX, V[d]);
            self.game
                .set_sprite_signed_field(j, SpriteField::VelocityY, V[d + 2]);
            self.game.set_sprite_flags2(j, 0x20);
            self.game.set_sprite_scratch_a(j, 0x20);
            self.game.set_sprite_cel_flags(j, 5);
            self.game.set_sprite_deflection_bits(j, 0x48);
            self.game.set_sprite_ignore_projectile(j, 0x48);
            self.game.set_sprite_main_delay(j, 5);
            if self.game.get_u8(at::LINK_SHIELD_TYPE) == 3 {
                self.game.set_sprite_flags5(j, 32);
            }
            self.runtime.queue_sfx3(self.game, k, 0x19);
        }
    }
    pub fn sprite_95_laser_eye_left(&mut self, k: usize) {
        const DIRS: [u8; 4] = [2, 3, 0, 1];
        if self.game.sprite(k).scratch_a() != 0 {
            self.sprite_laser_beam(k);
            return;
        }
        self.laser_eye_draw(k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        match self.game.sprite(k).ai_state() {
            0 => {
                let d = self.game.sprite(k).scratch_d();
                if self.game.sprite(k).head_direction() == 0
                    && d != DIRS[(self.game.get_u8(at::LINK_DIRECTION_FACING) >> 1) as usize]
                {
                    self.game.set_sprite_graphics(k, 0)
                } else {
                    let delta = if d < 2 {
                        self.game
                            .get_u16(at::LINK_Y_COORD)
                            .wrapping_sub(self.game.get_u16(at::CUR_SPRITE_Y))
                    } else {
                        self.game
                            .get_u16(at::LINK_X_COORD)
                            .wrapping_sub(self.game.get_u16(at::CUR_SPRITE_X))
                    };
                    if delta.wrapping_add(16) < 32 {
                        self.game.set_sprite_main_delay(k, 32);
                        self.game.set_sprite_ai_state(k, 1)
                    } else {
                        self.game.set_sprite_graphics(k, 0)
                    }
                }
            }
            1 => {
                self.game.set_sprite_graphics(k, 1);
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 0);
                    self.laser_eye_fire_beam(k);
                    self.game.set_sprite_aux4_delay(k, 12)
                }
            }
            _ => {}
        }
    }

    pub fn laser_eye_draw(&mut self, k: usize) {
        const D: [DrawPiece; 24] = [
            (8, -4, 0x40c8, 0),
            (8, 4, 0x40d8, 0),
            (8, 12, 0xc0c8, 0),
            (8, -4, 0x40c9, 0),
            (8, 4, 0x40d9, 0),
            (8, 12, 0xc0c9, 0),
            (0, -4, 0x00c8, 0),
            (0, 4, 0x00d8, 0),
            (0, 12, 0x80c8, 0),
            (0, -4, 0x00c9, 0),
            (0, 4, 0x00d9, 0),
            (0, 12, 0x80c9, 0),
            (-4, 8, 0x00d6, 0),
            (4, 8, 0x00d7, 0),
            (12, 8, 0x40d6, 0),
            (-4, 8, 0x00c6, 0),
            (4, 8, 0x00c7, 0),
            (12, 8, 0x40c6, 0),
            (-4, 0, 0x80d6, 0),
            (4, 0, 0x80d7, 0),
            (12, 0, 0xc0d6, 0),
            (-4, 0, 0x80c6, 0),
            (4, 0, 0x80c7, 0),
            (12, 0, 0xc0c6, 0),
        ];
        if self.game.sprite(k).head_direction() != 0 {
            self.game
                .set_sprite_graphics(k, u8::from(self.game.sprite(k).aux4_delay() == 0));
        }
        self.game.set_sprite_object_priority(k, 0x30);
        let i =
            ((self.game.sprite(k).graphics() + self.game.sprite(k).scratch_d() * 2) * 3) as usize;
        self.runtime.draw_multiple(self.game, k, &D[i..i + 3]);
    }

    pub fn bumper_draw(&mut self, k: usize) {
        const D: [DrawPiece; 8] = [
            (-8, -8, 0x00ec, 2),
            (8, -8, 0x40ec, 2),
            (-8, 8, 0x80ec, 2),
            (8, 8, 0xc0ec, 2),
            (-7, -7, 0x00ec, 2),
            (7, -7, 0x40ec, 2),
            (-7, 7, 0x80ec, 2),
            (7, 7, 0xc0ec, 2),
        ];
        let i = ((self.game.sprite(k).main_delay() >> 1 & 1) * 4) as usize;
        self.runtime.draw_multiple(self.game, k, &D[i..i + 4]);
    }

    pub fn sprite_90_wallmaster(&mut self, k: usize) {
        self.game
            .set_sprite_object_priority(k, self.game.sprite(k).object_priority() | 0x30);
        self.wall_master_draw(k);
        if self.game.sprite(k).state() != 9 {
            self.game.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, 0);
            self.game.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 0);
        }
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        if self.game.sprite(k).scratch_a() != 0 {
            let y = self
                .sprite_y(k)
                .wrapping_sub(self.game.sprite(k).z() as u16)
                .wrapping_add(3);
            self.game.set_u16(at::LINK_X_COORD, self.sprite_x(k));
            self.game.set_u16(at::LINK_Y_COORD, y);
            self.game.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, 1);
            self.game.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 1);
            self.game.set_u8(at::LINK_INCAPACITATED_TIMER, 0);
            self.game.set_u8(at::LINK_ACTUAL_VEL_X, 0);
            self.game.set_u8(at::LINK_ACTUAL_VEL_Y, 0);
            self.game.set_u8(at::LINK_Y_VEL, 0);
            self.game.set_u8(at::LINK_X_VEL, 0);
            if y.wrapping_sub(self.game.get_u16(at::BACK_SCROLL_Y))
                .wrapping_sub(16)
                >= 0x100
            {
                self.game.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, 0);
                self.game.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 0);
                self.runtime
                    .wallmaster_send_player_to_last_entrance(self.game);
                self.runtime.link_initialize(self.game);
                return;
            }
        } else {
            self.runtime.check_damage_from_link(self.game, k);
        }
        match self.game.sprite(k).ai_state() {
            0 => {
                let old = self.game.sprite(k).z();
                self.runtime.move_z(self.game, k);
                let zv = self.game.sprite(k).signed_field(SpriteField::VelocityZ);
                if zv >= -64 {
                    self.game.set_sprite_signed_field(
                        k,
                        SpriteField::VelocityZ,
                        zv.wrapping_sub(3),
                    );
                }
                let z = self.game.sprite(k).z();
                if ((old ^ z) as i8) < 0 && (z as i8) < 0 {
                    self.game.set_sprite_ai_state(k, 1);
                    self.game.set_sprite_z(k, 0);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityZ, 0);
                    self.game.set_sprite_main_delay(k, 63);
                }
            }
            1 => {
                let t = self.game.sprite(k).main_delay();
                if t == 0 {
                    self.game.set_sprite_ai_state(k, 2);
                }
                self.game
                    .set_sprite_graphics(k, if t & 0x20 != 0 { 0 } else { 1 });
                if self.runtime.check_damage_to_link(self.game, k) {
                    self.game.set_sprite_scratch_a(k, 1);
                    self.game.set_sprite_flags3(k, 64);
                    self.runtime.queue_sfx3(self.game, k, 0x2a);
                }
            }
            2 => {
                let old = self.game.sprite(k).z();
                self.runtime.move_z(self.game, k);
                let zv = self.game.sprite(k).signed_field(SpriteField::VelocityZ);
                if zv < 64 {
                    self.game.set_sprite_signed_field(
                        k,
                        SpriteField::VelocityZ,
                        zv.wrapping_add(2),
                    );
                }
                let z = self.game.sprite(k).z();
                if ((old ^ z) as i8) < 0 && (z as i8) >= 0 {
                    self.game.set_sprite_state(k, 0);
                }
            }
            _ => {}
        }
    }
    pub fn wall_master_draw(&mut self, k: usize) {
        const D: [DrawPiece; 8] = [
            (-4, 0, 0x01a6, 2),
            (12, 0, 0x01aa, 0),
            (-4, 16, 0x01ba, 0),
            (4, 8, 0x01a8, 2),
            (-4, 0, 0x01ab, 2),
            (12, 0, 0x01af, 0),
            (-4, 16, 0x01bf, 0),
            (4, 8, 0x01ad, 2),
        ];
        let i = self.game.sprite(k).graphics() as usize * 4;
        self.runtime.draw_multiple(self.game, k, &D[i..i + 4]);
        self.runtime.draw_large_shadow2(self.game, k);
    }

    pub fn zol_draw(&mut self, k: usize) {
        if self.game.sprite(k).cel_flags() & 1 == 0
            && self.game.get_u8(at::LOADED_PICTURE_THEME) >= 3
        {
            return;
        }
        if self.game.sprite(k).aux4_delay() != 0 {
            self.runtime.allocate_cel_region_b(self.game, 8);
        }
        if self.game.sprite(k).ai_state() == 0 {
            self.runtime.prep_cel(self.game, k);
            return;
        }
        let gfx = self.game.sprite(k).graphics();
        if gfx < 4 {
            const FLAGS: [u8; 4] = [0, 0, 0x40, 0x40];
            let old = self.game.sprite(k).cel_flags();
            let flags = old ^ FLAGS[gfx as usize];
            self.game.set_sprite_cel_flags(k, flags);
            self.game
                .set_sprite_graphics(k, gfx + (((flags & 1) ^ 1) << 2));
            self.runtime.draw_single_large(self.game, k);
            self.game.set_sprite_graphics(k, gfx);
            self.game.set_sprite_cel_flags(k, old);
        } else {
            const D: [DrawPiece; 8] = [
                (0, 8, 0x036c, 0),
                (8, 8, 0x036d, 0),
                (0, 8, 0x0060, 0),
                (8, 8, 0x0070, 0),
                (0, 8, 0x4070, 0),
                (8, 8, 0x4060, 0),
                (0, 0, 0x0040, 2),
                (0, 0, 0x0040, 2),
            ];
            let i = (gfx as usize - 4) * 2;
            self.runtime.draw_multiple(self.game, k, &D[i..i + 2]);
        }
    }

    pub fn terrorpin_set_up_hammer_hit_box(&self, k: usize, hit_box: &mut SpriteHitBox) {
        let x = self.sprite_x(k).wrapping_sub(16);
        let y = self.sprite_y(k).wrapping_sub(16);
        let [xlo, xhi] = x.to_le_bytes();
        let [ylo, yhi] = y.to_le_bytes();
        hit_box.r4_spr_xlo = xlo;
        hit_box.r10_spr_xhi = xhi;
        hit_box.r5_spr_ylo = ylo;
        hit_box.r11_spr_yhi = yhi;
        hit_box.r6_spr_xsize = 48;
        hit_box.r7_spr_ysize = 48;
    }

    pub fn sprite_8e_terrorpin(&mut self, k: usize) {
        const X: [i8; 8] = [8, -8, 0, 0, 12, -12, 0, 0];
        const Y: [i8; 8] = [0, 0, 8, -8, 0, 0, 12, -12];
        self.runtime.draw_single_large(self.game, k);
        self.runtime.check_tile_collision(self.game, k);
        if self.runtime.return_if_inactive(self.game, k)
            || self.runtime.return_if_recoiling(self.game, k)
        {
            return;
        }
        if self.game.sprite(k).aux2_delay() == 0 {
            self.runtime.check_damage_from_link(self.game, k);
        }
        self.terrorpin_check_for_hammer(k);
        self.runtime.move_xyz(self.game, k);
        if self.game.sprite(k).scratch_b() == 0 {
            if self.game.sprite(k).aux4_delay() == 0 {
                let t = (self.runtime.random(self.game) & 31) + 32;
                self.game.set_sprite_aux4_delay(k, t);
                let d = self.runtime.direction_to_face_link(self.game, k);
                self.game.set_sprite_scratch_d(k, d);
            }
            let j = (self.game.sprite(k).scratch_d() + self.game.sprite(k).scratch_g()) as usize;
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityX, X[j]);
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityY, Y[j]);
            let z = self
                .game
                .sprite(k)
                .signed_field(SpriteField::VelocityZ)
                .wrapping_sub(2);
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityZ, z);
            if self.game.sprite(k).signed_field(SpriteField::Z) < 0 {
                self.game.set_sprite_z(k, 0);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityZ, 0);
            }
            let shift = if self.game.sprite(k).scratch_g() != 0 {
                2
            } else {
                3
            };
            self.game
                .set_sprite_graphics(k, self.game.get_u8(at::FRAME_COUNTER) >> shift & 1);
            self.game
                .set_sprite_flags3(k, self.game.sprite(k).flags3() | 64);
            self.game.set_sprite_deflection_bits(k, 4);
            self.runtime.check_damage_to_link(self.game, k);
        } else if self.game.sprite(k).scratch_b() == 1 {
            self.game
                .set_sprite_flags3(k, self.game.sprite(k).flags3() & 191);
            self.game.set_sprite_deflection_bits(k, 0);
            let t = self.game.sprite(k).aux4_delay();
            if t == 0 {
                self.game.set_sprite_scratch_b(k, 0);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityZ, 32);
                self.game.set_sprite_aux4_delay(k, 64);
                return;
            }
            let zv = self
                .game
                .sprite(k)
                .signed_field(SpriteField::VelocityZ)
                .wrapping_sub(2);
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityZ, zv);
            if self.game.sprite(k).signed_field(SpriteField::Z) < 0 {
                self.game.set_sprite_z(k, 0);
                let q = (zv.wrapping_neg() as u8) >> 1;
                self.game
                    .set_sprite_velocity_z(k, if q < 9 { 0 } else { q });
                let x = self.game.sprite(k).signed_field(SpriteField::VelocityX) >> 1;
                let y = self.game.sprite(k).signed_field(SpriteField::VelocityY) >> 1;
                self.game.set_sprite_signed_field(
                    k,
                    SpriteField::VelocityX,
                    if x == -1 { 0 } else { x },
                );
                self.game.set_sprite_signed_field(
                    k,
                    SpriteField::VelocityY,
                    if y == -1 { 0 } else { y },
                );
            }
            if t < 64 {
                self.game.set_sprite_signed_field(
                    k,
                    SpriteField::VelocityX,
                    [8, -8][(t >> 1 & 1) as usize],
                );
                self.game
                    .set_sprite_subtype2(k, self.game.sprite(k).subtype2().wrapping_add(1));
            }
            self.game.set_sprite_graphics(k, 2);
            let s = self.game.sprite(k).subtype2().wrapping_add(1);
            self.game.set_sprite_subtype2(k, s);
            self.game.set_sprite_cel_flags(
                k,
                self.game.sprite(k).cel_flags() & !0x40 | [0, 0x40][(s >> 3 & 1) as usize],
            );
        }
    }
    pub fn terrorpin_check_for_hammer(&mut self, k: usize) {
        if self.game.sprite(k).z() == 0
            && self.game.sprite(k).aux2_delay() == 0
            && self.game.sprite(k).floor() == self.game.get_u8(at::LINK_IS_ON_LOWER_LEVEL)
            && self.game.get_u8(at::PLAYER_CEL_Y_OFFSET) != 0x80
            && self.game.get_u8(at::LINK_ITEM_IN_HAND) & 0xa != 0
        {
            let mut hb = SpriteHitBox::default();
            self.runtime.player_setup_action_hit_box(self.game, &mut hb);
            self.terrorpin_set_up_hammer_hit_box(k, &mut hb);
            if self.runtime.hit_boxes_overlap(&hb) {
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
                    SpriteField::VelocityY,
                    self.game
                        .sprite(k)
                        .signed_field(SpriteField::VelocityY)
                        .wrapping_neg(),
                );
                self.game.set_sprite_aux2_delay(k, 32);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityZ, 32);
                self.game.set_sprite_scratch_g(k, 4);
                let b = self.game.sprite(k).scratch_b() ^ 1;
                self.game.set_sprite_scratch_b(k, b);
                self.game
                    .set_sprite_aux4_delay(k, if b != 0 { 0xff } else { 0x40 });
            }
        }
        self.game.set_sprite_head_direction(k, 0);
    }

    pub fn arrghus_handle_puffs(&mut self, k: usize) {
        const T0: [u16; 13] = [
            0, 0x40, 0x80, 0xc0, 0x100, 0x140, 0x180, 0x1c0, 0, 0x66, 0xcc, 0x132, 0x198,
        ];
        const T1: [u16; 13] = [0, 0, 0, 0, 0, 0, 0, 0, 0x1ff, 0x1ff, 0x1ff, 0x1ff, 0x1ff];
        const T2: [u8; 13] = [
            0x14, 0x14, 0x14, 0x14, 0x14, 0x14, 0x14, 0x14, 0xc, 0xc, 0xc, 0xc, 0xc,
        ];
        const T3: [i8; 52] = [
            0, -1, -2, -3, -4, -5, -6, -6, -5, -4, -3, -2, -1, 0, -1, -2, -3, -4, -5, -6, -6, -5,
            -4, -3, -2, -1, 0, -1, -2, -3, -4, -5, -6, -6, -5, -4, -3, -2, -1, 0, -1, -2, -3, -4,
            -5, -6, -6, -5, -4, -3, -2, -1,
        ];
        let angle = self
            .game
            .boss_orbit_phase()
            .wrapping_add(u16::from(self.game.boss_orbit_speed()));
        self.game.set_boss_orbit_phase(angle);
        if self.game.get_u8(at::FRAME_COUNTER) & 3 == 0 {
            let a = self.game.sprite(k).scratch_a().wrapping_add(1);
            self.game
                .set_sprite_scratch_a(k, if a == 13 { 0 } else { a });
        }
        if self.game.get_u8(at::FRAME_COUNTER) & 7 == 0 {
            let b = self.game.sprite(k).scratch_b().wrapping_add(1);
            self.game
                .set_sprite_scratch_b(k, if b == 13 { 0 } else { b });
        }
        for i in 0..13 {
            let r = (angle.wrapping_add(T0[i])) ^ T1[i];
            let radius = self.game.boss_orbit_radius().wrapping_add(T2[i]);
            let sv = self.runtime.arrgi_sin(
                r,
                radius.wrapping_add_signed(T3[self.game.sprite(k).scratch_a() as usize + i]),
            );
            let cv = self.runtime.arrgi_sin(
                r.wrapping_add(0x80),
                radius.wrapping_add_signed(T3[self.game.sprite(k).scratch_b() as usize + i]),
            );
            let x = self.sprite_x(k).wrapping_add_signed(sv as i16);
            let y = self
                .sprite_y(k)
                .wrapping_add_signed(cv as i16)
                .wrapping_sub(16);
            let [xl, xh] = x.to_le_bytes();
            let [yl, yh] = y.to_le_bytes();
            self.game.set_boss_orbit_x_low(i, xl);
            self.game.set_boss_orbit_x_high(i, xh);
            self.game.set_boss_orbit_y_low(i, yl);
            self.game.set_boss_orbit_y_high(i, yh);
        }
        self.game.set_u8(at::TMP_COUNTER, 13);
    }
    pub fn sprite_8d_arrghi(&mut self, k: usize) {
        const G: [u8; 8] = [0, 1, 2, 2, 2, 2, 2, 1];
        self.game
            .set_sprite_object_priority(k, self.game.sprite(k).object_priority() | 0x30);
        self.runtime.draw_single_large(self.game, k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        let s = self.game.sprite(k).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(k, s);
        self.game.set_sprite_graphics(k, G[(s >> 3 & 7) as usize]);
        let b = self.game.sprite(k).scratch_b();
        if b != 0 {
            let j = (b - 1) as usize;
            if self.game.get_u8(at::ANCILLA_TYPE + j) != 0 {
                self.game
                    .set_sprite_x_low(k, self.game.get_u8(at::ANCILLA_X_LO + j));
                self.game
                    .set_sprite_x_high(k, self.game.get_u8(at::ANCILLA_X_HI + j));
                self.game
                    .set_sprite_y_low(k, self.game.get_u8(at::ANCILLA_Y_LO + j));
                self.game
                    .set_sprite_y_high(k, self.game.get_u8(at::ANCILLA_Y_HI + j));
                self.game.set_sprite_cel_flags(k, 5);
                self.game
                    .set_sprite_flags3(k, self.game.sprite(k).flags3() & !0x40);
                return;
            }
            self.game.set_sprite_ai_state(k, 1);
            self.game.set_sprite_scratch_b(k, 0);
            self.game.set_sprite_main_delay(k, 32);
        }
        if self.game.sprite(k).main_delay() == 0 {
            self.runtime.check_damage_to_link(self.game, k);
        }
        let i = k + 7;
        if self.game.sprite(k).ai_state() == 0 {
            self.game
                .set_sprite_x_low(k, self.game.boss_arrghi_x_low(i));
            self.game
                .set_sprite_x_high(k, self.game.boss_arrghi_x_high(i));
            self.game
                .set_sprite_y_low(k, self.game.boss_arrghi_y_low(i));
            self.game
                .set_sprite_y_high(k, self.game.boss_arrghi_y_high(i));
            return;
        }
        self.runtime.check_damage_from_link(self.game, k);
        if ((k as u8) ^ self.game.get_u8(at::FRAME_COUNTER)) & 3 == 0 {
            let x = u16::from_le_bytes([
                self.game.boss_arrghi_x_low(i),
                self.game.boss_arrghi_x_high(i),
            ]);
            let y = u16::from_le_bytes([
                self.game.boss_arrghi_y_low(i),
                self.game.boss_arrghi_y_high(i),
            ]);
            let (yv, xv) = self.runtime.project_speed(self.game, k, x, y, 4);
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityY, yv);
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityX, xv);
            if self
                .game
                .sprite(k)
                .x_low()
                .wrapping_sub(self.game.boss_arrghi_x_low(i))
                .wrapping_add(8)
                < 16
                && self
                    .game
                    .sprite(k)
                    .y_low()
                    .wrapping_sub(self.game.boss_arrghi_y_low(i))
                    .wrapping_add(8)
                    < 16
            {
                self.game.set_sprite_ai_state(k, 0);
                self.game.set_sprite_cel_flags(k, 0xd);
                self.game
                    .set_sprite_flags3(k, self.game.sprite(k).flags3() | 0x40);
            }
        }
        self.runtime.move_xy(self.game, k);
    }
    pub fn sprite_8b_gibdo(&mut self, k: usize) {
        self.gibdo_draw(k);
        if self.runtime.return_if_inactive(self.game, k)
            || self.runtime.return_if_recoiling(self.game, k)
        {
            return;
        }
        self.runtime.check_damage_to_and_from_link(self.game, k);
        match self.game.sprite(k).ai_state() {
            0 => {
                const T: [u8; 4] = [2, 6, 4, 0];
                const G: [u8; 8] = [4, 8, 11, 10, 0, 6, 3, 7];
                let d = self.game.sprite(k).scratch_d();
                self.game.set_sprite_graphics(k, G[d as usize]);
                if self.game.get_u8(at::FRAME_COUNTER) & 7 == 0 {
                    let target = T[self.game.sprite(k).scratch_a() as usize];
                    if d != target {
                        self.game.set_sprite_scratch_d(
                            k,
                            d.wrapping_add(if (d.wrapping_sub(target) as i8) < 0 {
                                1
                            } else {
                                u8::MAX
                            }),
                        );
                    } else {
                        let t = (self.runtime.random(self.game) & 31) + 48;
                        self.game.set_sprite_main_delay(k, t);
                        self.game.set_sprite_ai_state(k, 1);
                    }
                }
            }
            1 => {
                const V: [i8; 10] = [-16, 0, 0, 0, 16, 0, 0, 0, -16, 0];
                const G: [u8; 8] = [9, 2, 0, 4, 11, 3, 1, 5];
                let d = self.game.sprite(k).scratch_d() as usize;
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityX, V[d + 2]);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityY, V[d]);
                self.runtime.move_xy(self.game, k);
                self.runtime.check_tile_collision(self.game, k);
                let must_retarget = self.game.sprite(k).main_delay() == 0
                    || self.game.sprite(k).wall_collision() != 0;
                let face = must_retarget.then(|| self.runtime.direction_to_face_link(self.game, k));
                if face.is_some_and(|face| face != self.game.sprite(k).scratch_a()) {
                    let face = face.unwrap();
                    self.game.set_sprite_scratch_a(k, face);
                    self.game.set_sprite_ai_state(k, 0);
                } else {
                    let b = self.game.sprite(k).scratch_b().wrapping_sub(1);
                    self.game.set_sprite_scratch_b(k, b);
                    if (b as i8) < 0 {
                        self.game.set_sprite_scratch_b(k, 14);
                        self.game
                            .set_sprite_subtype2(k, self.game.sprite(k).subtype2().wrapping_add(1));
                    }
                    let i = ((self.game.sprite(k).subtype2() & 1) << 2
                        | self.game.sprite(k).scratch_a()) as usize;
                    self.game.set_sprite_graphics(k, G[i]);
                }
            }
            _ => {}
        }
    }
    pub fn gibdo_draw(&mut self, k: usize) {
        const D: [DrawPiece; 24] = [
            (0, -9, 0x0080, 2),
            (0, 0, 0x008a, 2),
            (0, -8, 0x0080, 2),
            (0, 1, 0x408a, 2),
            (0, -9, 0x0082, 2),
            (0, 0, 0x008c, 2),
            (0, -8, 0x0082, 2),
            (0, 0, 0x008e, 2),
            (0, -9, 0x0084, 2),
            (0, 0, 0x00a0, 2),
            (0, -8, 0x0084, 2),
            (0, 1, 0x40a0, 2),
            (0, -9, 0x0086, 2),
            (0, 0, 0x00a2, 2),
            (0, -9, 0x0088, 2),
            (0, 0, 0x00a4, 2),
            (0, -9, 0x4088, 2),
            (0, 0, 0x40a4, 2),
            (0, -9, 0x4082, 2),
            (0, 0, 0x408c, 2),
            (0, -9, 0x4086, 2),
            (0, 0, 0x40a2, 2),
            (0, -8, 0x4082, 2),
            (0, 1, 0x408e, 2),
        ];
        let i = self.game.sprite(k).graphics() as usize * 2;
        self.runtime.draw_multiple(self.game, k, &D[i..i + 2]);
        if self.game.sprite(k).pause() == 0 {
            self.runtime.draw_shadow(self.game, k);
        }
    }

    pub fn flying_tile_draw(&mut self, k: usize) {
        const D: [DrawPiece; 8] = [
            (0, 0, 0x00d3, 0),
            (8, 0, 0x40d3, 0),
            (0, 8, 0x80d3, 0),
            (8, 8, 0xc0d3, 0),
            (0, 0, 0x00c3, 0),
            (8, 0, 0x40c3, 0),
            (0, 8, 0x80c3, 0),
            (8, 8, 0xc0c3, 0),
        ];
        let i = self.game.sprite(k).graphics() as usize * 4;
        self.runtime.draw_multiple(self.game, k, &D[i..i + 4]);
        self.runtime.draw_shadow(self.game, k);
    }

    pub fn flame_draw(&mut self, k: usize) {
        const D: [DrawPiece; 12] = [
            (0, 0, 0x018e, 2),
            (0, 0, 0x018e, 2),
            (0, 0, 0x01a0, 2),
            (0, 0, 0x01a0, 2),
            (0, 0, 0x418e, 2),
            (0, 0, 0x418e, 2),
            (0, 0, 0x41a0, 2),
            (0, 0, 0x41a0, 2),
            (0, 0, 0x01a2, 2),
            (0, 0, 0x01a2, 2),
            (0, -6, 0x01a4, 0),
            (8, -6, 0x01a5, 0),
        ];
        let i = self.game.sprite(k).graphics() as usize * 2;
        self.runtime.draw_multiple(self.game, k, &D[i..i + 2]);
    }

    pub fn spike_trap_draw(&mut self, k: usize) {
        const D: [DrawPiece; 4] = [
            (-8, -8, 0x00c4, 2),
            (8, -8, 0x40c4, 2),
            (-8, 8, 0x80c4, 2),
            (8, 8, 0xc0c4, 2),
        ];
        self.runtime.draw_multiple(self.game, k, &D);
    }

    pub fn sprite_86_kodongo(&mut self, k: usize) {
        const X: [i8; 4] = [1, -1, 0, 0];
        const Y: [i8; 4] = [0, 0, 1, -1];
        const G: [u8; 8] = [2, 2, 0, 5, 3, 3, 0, 5];
        const F: [u8; 8] = [0x40, 0, 0, 0, 0x40, 0, 0x40, 0x40];
        const FG: [u8; 8] = [2, 2, 0, 5, 4, 4, 1, 6];
        self.runtime.draw_single_large(self.game, k);
        if self.runtime.return_if_inactive(self.game, k)
            || self.runtime.return_if_recoiling(self.game, k)
        {
            return;
        }
        self.runtime.check_damage_to_and_from_link(self.game, k);
        self.game.set_sprite_flags(k, 0);
        match self.game.sprite(k).ai_state() {
            0 => {
                self.game.set_sprite_ai_state(k, 1);
                let d = self.runtime.random(self.game) & 3;
                self.game.set_sprite_scratch_d(k, d);
                self.game.set_sprite_flags(k, 176);
                loop {
                    let j = self.game.sprite(k).scratch_d() as usize;
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityX, X[j]);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityY, Y[j]);
                    if self.runtime.check_tile_collision(self.game, k) == 0 {
                        break;
                    }
                    self.game.set_sprite_scratch_d(k, (j as u8 + 1) & 3);
                }
                self.kodongo_set_direction(k);
            }
            1 => {
                self.runtime.move_xy(self.game, k);
                if self.runtime.check_tile_collision(self.game, k) != 0 {
                    self.game
                        .set_sprite_scratch_d(k, self.game.sprite(k).scratch_d() ^ 1);
                    self.kodongo_set_direction(k);
                }
                if self.game.sprite(k).x_low() & 0x1f == 4
                    && self.game.sprite(k).y_low() & 0x1f == 0x1b
                    && self.runtime.random(self.game) & 3 == 0
                {
                    self.game.set_sprite_main_delay(k, 111);
                    self.game.set_sprite_ai_state(k, 2);
                    self.game.set_sprite_scratch_a(k, 0);
                }
                let s = self.game.sprite(k).subtype2().wrapping_add(1);
                self.game.set_sprite_subtype2(k, s);
                let j = ((s & 4) | self.game.sprite(k).scratch_d()) as usize;
                self.game.set_sprite_graphics(k, G[j]);
                self.game
                    .set_sprite_cel_flags(k, self.game.sprite(k).cel_flags() & !0x40 | F[j]);
            }
            2 => {
                let t = self.game.sprite(k).main_delay();
                if t == 0 {
                    self.game.set_sprite_ai_state(k, 0);
                }
                let j = t.wrapping_sub(0x20) < 0x30;
                if j && t & 0xf == 0 {
                    self.kodongo_spawn_fire(k);
                }
                self.game.set_sprite_graphics(
                    k,
                    FG[(j as usize) * 4 + self.game.sprite(k).scratch_d() as usize],
                );
            }
            _ => {}
        }
    }
    pub fn kodongo_set_direction(&mut self, k: usize) {
        const X: [i8; 4] = [16, -16, 0, 0];
        const Y: [i8; 4] = [0, 0, 16, -16];
        let d = self.game.sprite(k).scratch_d() as usize;
        self.game
            .set_sprite_signed_field(k, SpriteField::VelocityX, X[d]);
        self.game
            .set_sprite_signed_field(k, SpriteField::VelocityY, Y[d]);
    }
    pub fn yellow_stalfos_animate(&mut self, k: usize) {
        const G: [u8; 4] = [6, 3, 1, 1];
        let d = self.game.sprite(k).scratch_d() as usize;
        self.game.set_sprite_graphics(k, G[d]);
        self.game
            .set_sprite_flags3(k, self.game.sprite(k).flags3() & !0x40);
    }
    pub fn initialize_spawned_bee(&mut self, k: usize) {
        const DELAY: [u8; 4] = [64, 64, 255, 255];
        const V: [i8; 8] = [15, 5, -5, -15, 20, 10, -10, -20];
        self.game.set_sprite_ai_state(k, 1);
        let d = DELAY[k & 3];
        self.game.set_sprite_scratch_a(k, d);
        self.game.set_sprite_main_delay(k, d);
        self.game.set_sprite_aux4_delay(k, 96);
        let rx = (self.runtime.random(self.game) & 7) as usize;
        let ry = (self.runtime.random(self.game) & 7) as usize;
        self.game
            .set_sprite_signed_field(k, SpriteField::VelocityX, V[rx]);
        self.game
            .set_sprite_signed_field(k, SpriteField::VelocityY, V[ry]);
    }

    pub fn release_bee_from_bottle(&mut self, x_value: usize) -> i32 {
        const V: [i8; 8] = [8, 2, -2, -8, 10, 5, -5, -10];
        let Some((j, _, _, _)) = self.runtime.spawn_dynamic(self.game, x_value, 0xb2) else {
            return -1;
        };
        self.game
            .set_sprite_floor(j, self.game.get_u8(at::LINK_IS_ON_LOWER_LEVEL));
        self.set_sprite_x(j, self.game.get_u16(at::LINK_X_COORD).wrapping_add(8));
        self.set_sprite_y(j, self.game.get_u16(at::LINK_Y_COORD).wrapping_add(16));
        let bottle = self.game.get_u8(at::LINK_ITEM_BOTTLE_INDEX).wrapping_sub(1) as usize;
        if self.game.get_u8(at::LINK_BOTTLE_INFO + bottle) == 8 {
            self.game.set_sprite_head_direction(j, 1);
        }
        self.initialize_spawned_bee(j);
        let a = self.runtime.random(self.game) as usize & 7;
        let b = self.runtime.random(self.game) as usize & 7;
        self.game
            .set_sprite_signed_field(j, SpriteField::VelocityX, V[a]);
        self.game
            .set_sprite_signed_field(j, SpriteField::VelocityY, V[b]);
        self.game.set_sprite_main_delay(j, 64);
        self.game.set_sprite_scratch_a(j, 64);
        j as i32
    }
    pub fn player_bee_find_target(&mut self, k: usize) -> Option<(u16, u16)> {
        let mut n = 16;
        let mut j = (k * 4) & 0xf;
        loop {
            let valid =
                if j == k || self.game.sprite(j).state() < 9 || self.game.sprite(j).pause() != 0 {
                    false
                } else if self.game.sprite(j).flags2() & 0x80 == 0 {
                    self.game.sprite(k).floor() == self.game.sprite(j).floor()
                        && self.game.sprite(j).flags4() & 0x40 == 0
                        && self.game.sprite(j).ignore_projectile() == 0
                } else {
                    self.game.sprite(k).head_direction() != 0
                        && self.game.sprite(j).bump_damage() & 0x40 != 0
                };
            if valid {
                self.runtime.player_bee_hone_in_on_target(self.game, j, k);
                let x = self
                    .sprite_x(j)
                    .wrapping_add((self.runtime.random(self.game) & 3) as u16 * 5);
                let y = self
                    .sprite_y(j)
                    .wrapping_add((self.runtime.random(self.game) & 3) as u16 * 5);
                return Some((x, y));
            }
            j = j.wrapping_sub(1) & 0xf;
            n -= 1;
            if n == 0 {
                return None;
            }
        }
    }
    pub fn bee_main(&mut self, k: usize) {
        self.bee_handle_z(k);
        self.runtime.draw_single_small(self.game, k);
        self.bee_handle_interactions(k);
        if self.runtime.return_if_inactive(self.game, k)
            || self.runtime.return_if_recoiling(self.game, k)
        {
            return;
        }
        if self.game.sprite(k).head_direction() != 0 {
            self.runtime.spawn_bee_sparkle(self.game, k);
        }
        self.bee_bzzt(k);
        self.runtime.move_xy(self.game, k);
        let f = (k as u8) ^ self.game.get_u8(at::FRAME_COUNTER);
        self.game.set_sprite_graphics(k, f >> 1 & 1);
        if self.game.sprite(k).aux4_delay() == 0 {
            self.runtime.check_damage_to_link(self.game, k);
            if self.runtime.check_damage_from_link(self.game, k) & 2 != 0 {
                self.runtime.show_message(self.game, 0xc8);
                self.game.set_sprite_ai_state(k, 2);
                return;
            }
        }
        if self.game.get_u8(at::FRAME_COUNTER) == 0 && self.game.sprite(k).scratch_a() != 16 {
            self.game
                .set_sprite_scratch_a(k, self.game.sprite(k).scratch_a().wrapping_sub(8));
        }
        if self.game.sprite(k).main_delay() == 0 {
            let x = self
                .game
                .get_u16(at::LINK_X_COORD)
                .wrapping_add((self.runtime.random(self.game) & 3) as u16 * 5);
            let y = self
                .game
                .get_u16(at::LINK_Y_COORD)
                .wrapping_add((self.runtime.random(self.game) & 3) as u16 * 5);
            let (yv, xv) = self.runtime.project_speed(self.game, k, x, y, 20);
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityY, yv);
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityX, xv);
            self.game.set_sprite_cel_flags(
                k,
                self.game.sprite(k).cel_flags() & !0x40 | if xv < 0 { 0 } else { 0x40 },
            );
            self.game
                .set_sprite_main_delay(k, (k as u8).wrapping_add(self.game.sprite(k).scratch_a()));
        }
    }
    pub fn sprite_b2_player_bee(&mut self, k: usize) {
        match self.game.sprite(k).ai_state() {
            0 => {
                if self.game.sprite(k).scratch_e() == 0 {
                    self.game.set_sprite_state(k, 0);
                    let mut b = 0;
                    for i in 0..4 {
                        b |= self.game.get_u8(at::LINK_BOTTLE_INFO + i);
                    }
                    if b & 8 == 0 {
                        self.gold_bee_spawn_self(k);
                    }
                }
            }
            1 => {
                self.game.set_sprite_ignore_projectile(k, 1);
                self.bee_handle_z(k);
                self.runtime.draw_single_small(self.game, k);
                self.bee_handle_interactions(k);
                if self.runtime.return_if_inactive(self.game, k) {
                    return;
                }
                self.bee_bzzt(k);
                self.runtime.move_xy(self.game, k);
                let f = (k as u8) ^ self.game.get_u8(at::FRAME_COUNTER);
                self.game.set_sprite_graphics(k, f >> 1 & 1);
                if self.game.sprite(k).head_direction() != 0 {
                    self.runtime.spawn_bee_sparkle(self.game, k);
                }
                if self.game.sprite(k).scratch_b()
                    >= [10, 20][self.game.sprite(k).head_direction() as usize]
                {
                    self.game.set_sprite_deflection_bits(k, 64);
                    return;
                }
                if self.game.sprite(k).aux4_delay() != 0 {
                    return;
                }
                if self.runtime.check_damage_from_link(self.game, k) & 2 != 0 {
                    self.runtime.show_message(self.game, 0xc8);
                    self.game.set_sprite_ai_state(k, 2);
                    return;
                }
                if f & 3 != 0 {
                    return;
                }
                let (x, y) = self.player_bee_find_target(k).unwrap_or_else(|| {
                    let x = self
                        .game
                        .get_u16(at::LINK_X_COORD)
                        .wrapping_add((self.runtime.random(self.game) & 3) as u16 * 5);
                    let y = self
                        .game
                        .get_u16(at::LINK_Y_COORD)
                        .wrapping_add((self.runtime.random(self.game) & 3) as u16 * 5);
                    (x, y)
                });
                if f & 7 != 0 {
                    return;
                }
                let (yv, xv) = self.runtime.project_speed(self.game, k, x, y, 32);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityX, xv);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityY, yv);
                self.game.set_sprite_cel_flags(
                    k,
                    self.game.sprite(k).cel_flags() & !0x40 | if xv < 0 { 0 } else { 0x40 },
                );
            }
            2 => self.runtime.bee_put_in_bottle(self.game, k),
            _ => {}
        }
    }
    pub fn sprite_b3_pedestal_plaque(&mut self, k: usize) {
        self.runtime.prep_cel(self.game, k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        if self.game.get_u8(at::FLAG_IS_LINK_IMMOBILIZED) == 0
            && self.runtime.check_if_link_is_busy(self.game)
        {
            return;
        }
        self.game.set_u8(
            at::LINK_POSITION_MODE,
            self.game.get_u8(at::LINK_POSITION_MODE) & !0x20,
        );
        let desert = self.game.get_u8(at::OVERWORLD_SCREEN_INDEX) == 48;
        if self.game.get_u8(at::LINK_DIRECTION_FACING) != 0
            || !self.runtime.check_damage_same_layer(self.game, k)
        {
            return;
        }
        let book = self.game.get_u8(at::HUD_CUR_ITEM) == 15
            && self.game.get_u8(at::BUTTONS_PRESSED) & 0x40 != 0;
        if !book {
            if self.game.get_u8(at::BUTTONS_PRESSED_2) & 0x80 == 0 {
                return;
            }
            self.runtime
                .show_message(self.game, if desert { 0xbc } else { 0xb6 });
        } else {
            self.game.set_u8(at::PLAYER_HANDLER_TIMER, 0);
            self.game.set_u8(at::LINK_POSITION_MODE, 32);
            self.game.set_u8(at::SOUND_EFFECT_1, 0);
            if desert {
                self.game.set_u8(at::BUTTON_B_FRAMES, 1);
                self.game.set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, 0);
                self.game.set_u8(at::LINK_PLAYER_HANDLER_STATE, 27);
            }
            self.runtime
                .show_message(self.game, if desert { 0xbd } else { 0xb7 });
        }
    }
    pub fn spawn_bee_from_hive(&mut self, k: usize) {
        if let Some((j, x, y, z)) = self.runtime.spawn_dynamic(self.game, k, 0x79) {
            self.set_sprite_x(j, x);
            self.set_sprite_y(j, y);
            self.game.set_sprite_z(j, z);
            self.initialize_spawned_bee(j);
        }
    }
    pub fn bee_dormant_hive(&mut self, k: usize) {
        if self.game.sprite(k).scratch_e() != 0 {
            return;
        }
        self.game.set_sprite_state(k, 0);
        for _ in 0..12 {
            self.spawn_bee_from_hive(k);
        }
    }
    pub fn bee_handle_interactions(&mut self, k: usize) {
        if self.game.get_u8(at::SUBMODULE_INDEX) == 2
            && matches!(self.game.get_u16(at::DIALOGUE_MESSAGE_INDEX), 0xc8 | 0xca)
        {
            self.game.set_sprite_aux4_delay(k, 40);
        }
    }
    pub fn sprite_b5_bomb_shop(&mut self, k: usize) {
        match self.game.sprite(k).subtype2() {
            0 => self.sprite_bomb_shop_clerk(k),
            1 => self.sprite_bomb_shop_bomb(k),
            2 => self.sprite_bomb_shop_super_bomb(k),
            3 => self.sprite_bomb_shop_huff(k),
            _ => {}
        }
    }
    pub fn sprite_b6_kiki(&mut self, k: usize) {
        match self.game.sprite(k).subtype2() {
            0 => self.runtime.kiki_lying_in_wait(self.game, k),
            1 => self.kiki_offer_entrance_service(k),
            2 => self.kiki_offer_initial_service(k),
            3 => self.kiki_flee(k),
            _ => {}
        }
    }
    pub fn old_man_enable_cutscene(&mut self) {
        self.game.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, 1);
        self.game.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 1);
    }
    pub fn sprite_b8_dialogue_tester(&self, _k: usize) {
        panic!("Sprite_B8_DialogueTester: canonical C assertion")
    }
    pub fn sprite_b9_bully_and_pink_ball(&mut self, k: usize) {
        match self.game.sprite(k).subtype2() {
            0 => self.sprite_pink_ball(k),
            1 => self.pink_ball_distress(k),
            2 => self.sprite_bully(k),
            _ => {}
        }
    }
    pub fn spawn_bully(&mut self, k: usize) {
        if let Some((j, x, y, z)) = self.runtime.spawn_dynamic(self.game, k, 0xb9) {
            self.set_sprite_x(j, x);
            self.set_sprite_y(j, y);
            self.game.set_sprite_z(j, z);
            self.game.set_sprite_subtype2(j, 2);
            self.game.set_sprite_head_direction(j, k as u8);
            self.game.set_sprite_ignore_projectile(j, 1);
        }
    }
    fn ball_message(&mut self, k: usize, normal: u16, pearl: u16, bounce: bool) {
        if self.game.sprite(k).aux4_delay() != 0 {
            return;
        }
        let msg = if self.game.get_u8(at::LINK_ITEM_MOON_PEARL) & 1 != 0 {
            pearl
        } else {
            normal
        };
        if self.runtime.show_message_on_contact(self.game, k, msg) & 0x100 != 0 {
            self.game
                .set_sprite_velocity_x(k, self.game.sprite(k).velocity_x() ^ 255);
            self.game
                .set_sprite_velocity_y(k, self.game.sprite(k).velocity_y() ^ 255);
            if bounce && self.game.sprite(k).scratch_e() != 0 {
                self.ball_guy_play_bounce_noise(k)
            }
            self.game.set_sprite_aux4_delay(k, 64);
        }
    }
    pub fn pink_ball_handle_message(&mut self, k: usize) {
        self.ball_message(k, 0x15b, 0x15c, true)
    }
    pub fn bully_handle_message(&mut self, k: usize) {
        self.ball_message(k, 0x15d, 0x15e, false)
    }
    pub fn sprite_9c_zoro(&mut self, k: usize) {
        if self.game.sprite(k).scratch_e() != 0 {
            self.zoro(k)
        } else {
            self.babasu(k)
        }
    }
    pub fn mothula_main(&mut self, k: usize) {
        self.runtime.mothula_draw(self.game, k);
        if self.game.sprite(k).state() == 11 {
            self.game.set_sprite_ai_state(k, 0);
        }
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        self.game.set_sprite_flags3(
            k,
            if self.game.sprite(k).aux3_delay() != 0 {
                64
            } else {
                0
            },
        );
        if self.game.sprite(k).scratch_f() & 127 == 6 {
            self.game.set_sprite_scratch_f(k, 0);
            self.game.set_sprite_aux3_delay(k, 32);
            self.game.set_sprite_ai_state(k, 2);
            self.game.set_sprite_main_delay(k, 0);
            self.game.set_sprite_scratch_g(k, 64);
        }
        if self.runtime.return_if_recoiling(self.game, k) {
            return;
        }
        match self.game.sprite(k).ai_state() {
            0 => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 1);
                }
            }
            1 => {
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityZ, 8);
                self.runtime.move_z(self.game, k);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityZ, 0);
                if self.game.sprite(k).z() >= 24 {
                    self.game.set_sprite_scratch_g(k, 128);
                    self.game.set_sprite_ai_state(k, 2);
                    self.game.set_sprite_ignore_projectile(k, 0);
                    self.game.set_sprite_main_delay(k, 64);
                }
                self.mothula_flap_wings(k);
            }
            2 => {
                let g = self.game.sprite(k).scratch_g();
                if g == 0 {
                    self.game.set_sprite_main_delay(k, 63);
                    self.game.set_sprite_ai_state(k, 3);
                    return;
                }
                self.game.set_sprite_scratch_g(k, g - 1);
                self.mothula_flap_wings(k);
                let a = (self.game.sprite(k).scratch_a() & 1) as usize;
                let z = self
                    .game
                    .sprite(k)
                    .signed_field(SpriteField::VelocityZ)
                    .wrapping_add(if a != 0 { -1 } else { 1 });
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityZ, z);
                if z == [16, -16][a] {
                    self.game
                        .set_sprite_scratch_a(k, self.game.sprite(k).scratch_a().wrapping_add(1));
                }
                if self.game.sprite(k).main_delay() == 0 {
                    let c = self.game.sprite(k).scratch_c().wrapping_add(1);
                    self.game.set_sprite_scratch_c(k, c);
                    if c == 7 {
                        self.game.set_sprite_scratch_c(k, 0);
                        self.runtime.apply_speed_towards_link(self.game, k, 32);
                        self.game.set_sprite_main_delay(k, 128);
                    } else {
                        const V: [i8; 10] = [-16, -12, 0, 12, 16, 12, 0, -12, -16, -12];
                        let j = self.runtime.random(self.game) as usize & 7;
                        self.game
                            .set_sprite_signed_field(k, SpriteField::VelocityX, V[j + 2]);
                        self.game
                            .set_sprite_signed_field(k, SpriteField::VelocityY, V[j]);
                        let t = (self.runtime.random(self.game) & 31) + 64;
                        self.game.set_sprite_main_delay(k, t);
                    }
                }
                if self.game.sprite(k).wall_collision() == 0 {
                    self.runtime.move_xy(self.game, k);
                }
                self.runtime.move_z(self.game, k);
                if self.runtime.check_tile_collision(self.game, k) != 0 {
                    self.game.set_sprite_main_delay(k, 0);
                }
                self.runtime.check_damage_to_and_from_link(self.game, k);
                self.game
                    .set_sprite_subtype2(k, self.game.sprite(k).subtype2().wrapping_add(2));
            }
            3 => {
                self.runtime.check_damage_to_and_from_link(self.game, k);
                let t = self.game.sprite(k).main_delay();
                if t == 0 {
                    self.game.set_sprite_ai_state(k, 2);
                    let duration = self.runtime.random(self.game) & 31 | 64;
                    self.game.set_sprite_scratch_g(k, duration);
                } else {
                    if t == 0x20 {
                        self.mothula_spawn_beams(k);
                    }
                    self.mothula_flap_wings(k);
                }
            }
            _ => {}
        }
    }
    pub fn mothula_flap_wings(&mut self, k: usize) {
        const G: [u8; 4] = [0, 1, 2, 1];
        let s = self.game.sprite(k).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(k, s);
        let j = (s >> 2 & 3) as usize;
        if j == 0 {
            self.runtime.queue_sfx3(self.game, k, 2);
        }
        self.game.set_sprite_graphics(k, G[j]);
    }
    pub fn nice_thief_animate(&mut self, k: usize) {
        if self.game.get_u8(at::FRAME_COUNTER) & 3 == 0 {
            self.game.set_sprite_graphics(k, 2);
            let d = self.runtime.direction_to_face_link(self.game, k);
            self.game
                .set_sprite_head_direction(k, if d == 3 { 2 } else { d });
        }
        self.runtime.allocate_cel_defer_to_player(self.game, k);
        self.runtime.thief_draw(self.game, k);
    }
    pub fn nice_thief_under_rock(&mut self, k: usize) {
        self.nice_thief_animate(k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        self.runtime.behave_as_barrier(self.game, k);
        let message = if self.game.sprite(k).subtype2() == 5 {
            0x177
        } else {
            0x178
        };
        self.runtime.show_solicited_message(self.game, k, message);
    }
    pub fn sprite_bc_drunkard(&mut self, k: usize) {
        self.runtime.drinking_guy_draw(self.game, k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        self.runtime.behave_as_barrier(self.game, k);
        if self.runtime.random(self.game) == 0 {
            self.game.set_sprite_main_delay(k, 32);
        }
        self.game
            .set_sprite_graphics(k, u8::from(self.game.sprite(k).main_delay() != 0));
        if self.runtime.show_solicited_message(self.game, k, 0x175) & 0x100 != 0 {
            self.game.set_sprite_graphics(k, 0);
        }
    }
    pub fn mothula_spawn_beams(&mut self, k: usize) {
        const X: [i8; 3] = [-16, 0, 16];
        const Y: [i8; 3] = [24, 32, 24];
        self.runtime.queue_sfx3(self.game, k, 0x36);
        for i in (0..3).rev() {
            if let Some((j, x, y, z)) = self.runtime.spawn_dynamic(self.game, k, 0x89) {
                self.set_sprite_x(j, x.wrapping_add_signed(X[i] as i16));
                self.set_sprite_y(j, y.wrapping_sub(z as u16).wrapping_add(3));
                self.game.set_sprite_main_delay(j, 16);
                self.game.set_sprite_ignore_projectile(j, 16);
                self.game
                    .set_sprite_signed_field(j, SpriteField::VelocityX, X[i]);
                self.game
                    .set_sprite_signed_field(j, SpriteField::VelocityY, Y[i]);
                self.game.set_sprite_z(j, 0);
            }
        }
        self.game.set_u8(at::TMP_COUNTER, 0xff);
    }
    pub fn yellow_stalfos_emancipate_head(&mut self, k: usize) {
        if let Some((j, x, y, _)) = self.runtime.spawn_dynamic(self.game, k, 2) {
            self.set_sprite_x(j, x);
            self.set_sprite_y(j, y);
            self.game.set_sprite_z(j, 13);
            self.runtime.apply_speed_towards_link(self.game, j, 16);
            self.game.set_sprite_main_delay(j, 255);
            self.game.set_sprite_aux1_delay(j, 32);
        }
    }
    pub fn sprite_prep_eyegore(&mut self, k: usize) {
        if matches!(
            self.game.get_u8(at::DUNGEON_ROOM_INDEX2),
            12 | 27 | 75 | 107
        ) {
            self.game
                .set_sprite_scratch_b(k, self.game.sprite(k).scratch_b().wrapping_add(1));
            if self.game.sprite(k).kind() == 0x83 {
                self.game.set_sprite_deflection_bits(k, 0);
            }
        }
    }
    pub fn sprite_83_green_eyegore(&mut self, k: usize) {
        const XV: [i8; 32] = [
            0, 16, -16, 0, 0, 13, -13, 0, 0, 13, -13, 0, 0, 0, 0, 0, 0, -24, 24, 0, 0, -16, 16, 0,
            0, -16, 16, 0, 0, 0, 0, 0,
        ];
        const YV: [i8; 32] = [
            0, 0, 0, 0, -16, -5, -5, 0, 16, 13, 13, 0, 0, 0, 0, 0, 0, 0, 0, 0, -24, -16, -16, 0,
            24, 16, 16, 0, 0, 0, 0, 0,
        ];
        const DIR: [u8; 32] = [
            0, 0, 1, 0, 3, 3, 3, 0, 2, 2, 2, 0, 0, 0, 0, 0, 0, 1, 0, 0, 3, 3, 3, 0, 2, 2, 2, 0, 0,
            0, 0, 0,
        ];
        const GFX: [u8; 16] = [8, 6, 0, 3, 9, 7, 1, 4, 8, 6, 0, 3, 9, 7, 2, 5];
        if self.game.sprite(k).scratch_b() == 0 {
            self.eyegore_main(k);
            return;
        }
        self.runtime.goriya_draw(self.game, k);
        if self.runtime.return_if_inactive(self.game, k)
            || self.runtime.return_if_recoiling(self.game, k)
        {
            return;
        }
        if self.game.sprite(k).aux1_delay() == 8 {
            self.sprite_spawn_fire_phlegm(k);
        }
        if self.game.get_u8(at::BITMASK_OF_DRAGSTATE) != 0
            || self.game.get_u8(at::BUTTONS_HELD) & 0xf == 0
        {
            self.game.set_sprite_scratch_a(k, 0);
            self.runtime.check_damage_to_and_from_link(self.game, k);
            self.runtime.check_tile_collision(self.game, k);
            return;
        }
        let j = (self.game.get_u8(at::BUTTONS_HELD) & 0xf) as usize
            + if self.game.sprite(k).kind() == 0x84 {
                16
            } else {
                0
            };
        self.game.set_sprite_scratch_d(k, DIR[j]);
        self.game
            .set_sprite_signed_field(k, SpriteField::VelocityX, XV[j]);
        self.game
            .set_sprite_signed_field(k, SpriteField::VelocityY, YV[j]);
        if self.game.sprite(k).wall_collision() == 0 {
            self.runtime.move_xy(self.game, k);
        }
        self.runtime.check_damage_to_and_from_link(self.game, k);
        self.runtime.check_tile_collision(self.game, k);
        let s = self.game.sprite(k).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(k, s);
        self.game.set_sprite_graphics(
            k,
            GFX[((s & 12) | self.game.sprite(k).scratch_d()) as usize],
        );
        if self.game.sprite(k).kind() == 0x84 {
            let dir = self.runtime.direction_to_face_link(self.game, k);
            let dx = self
                .game
                .get_u8(at::LINK_X_COORD)
                .wrapping_sub(self.game.sprite(k).x_low());
            let dy = self
                .game
                .get_u8(at::LINK_Y_COORD)
                .wrapping_add(8)
                .wrapping_add(self.game.sprite(k).z())
                .wrapping_sub(self.game.sprite(k).y_low());
            if (dx.wrapping_add(8) < 16 || dy.wrapping_add(8) < 16)
                && self.game.sprite(k).scratch_d() == dir
            {
                if self.game.sprite(k).scratch_a() & 0x1f == 0 {
                    self.game.set_sprite_aux1_delay(k, 16);
                }
                self.game
                    .set_sprite_scratch_a(k, self.game.sprite(k).scratch_a().wrapping_add(1));
                return;
            }
        }
        self.game.set_sprite_scratch_a(k, 0);
    }
    pub fn eyegore_main(&mut self, k: usize) {
        const CLOSE: [u8; 8] = [0, 0, 1, 1, 2, 2, 2, 2];
        const OPEN: [u8; 8] = [2, 2, 2, 2, 1, 1, 0, 0];
        const CHASE: [u8; 16] = [7, 5, 2, 9, 8, 6, 3, 10, 7, 5, 2, 9, 8, 6, 4, 11];
        const DELAY: [u8; 4] = [0x60, 0x80, 0xa0, 0x80];
        const XV: [i8; 4] = [16, -16, 0, 0];
        const YV: [i8; 4] = [0, 0, 16, -16];
        self.eyegore_draw(k);
        if self.runtime.return_if_inactive(self.game, k)
            || self.runtime.return_if_recoiling(self.game, k)
        {
            return;
        }
        self.runtime.check_damage_to_and_from_link(self.game, k);
        self.game
            .set_sprite_flags3(k, self.game.sprite(k).flags3() | 64);
        self.game
            .set_sprite_deflection_bits(k, self.game.sprite(k).deflection_bits() | 4);
        match self.game.sprite(k).ai_state() {
            0 => {
                if self.game.sprite(k).main_delay() == 0 {
                    // C calls Sprite_DirectionToFaceLink even when the range
                    // check fails; it also supplies the Z-adjusted Y delta.
                    self.runtime.direction_to_face_link(self.game, k);
                    let dx = self
                        .game
                        .get_u8(at::LINK_X_COORD)
                        .wrapping_sub(self.game.sprite(k).x_low());
                    let dy = self
                        .game
                        .get_u8(at::LINK_Y_COORD)
                        .wrapping_add(8)
                        .wrapping_add(self.game.sprite(k).z())
                        .wrapping_sub(self.game.sprite(k).y_low());
                    if dx.wrapping_add(48) < 96 && dy.wrapping_add(48) < 96 {
                        self.game.set_sprite_ai_state(k, 1);
                        self.game.set_sprite_main_delay(k, 63);
                    }
                }
            }
            1 => {
                if self.game.sprite(k).main_delay() == 0 {
                    let d = self.runtime.direction_to_face_link(self.game, k);
                    self.game.set_sprite_scratch_d(k, d);
                    self.game.set_sprite_ai_state(k, 2);
                    let i = self.runtime.random(self.game) as usize & 3;
                    self.game.set_sprite_main_delay(k, DELAY[i]);
                } else {
                    self.game.set_sprite_graphics(
                        k,
                        OPEN[(self.game.sprite(k).main_delay() >> 3) as usize],
                    );
                }
            }
            2 => {
                self.game
                    .set_sprite_flags3(k, self.game.sprite(k).flags3() & !0x40);
                if self.game.sprite(k).kind() != 0x84 {
                    self.game
                        .set_sprite_deflection_bits(k, self.game.sprite(k).deflection_bits() & !4);
                }
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_main_delay(k, 63);
                    self.game.set_sprite_ai_state(k, 3);
                    self.game.set_sprite_graphics(k, 0);
                } else {
                    if ((k as u8) ^ self.game.get_u8(at::FRAME_COUNTER)) & 31 == 0 {
                        let d = self.runtime.direction_to_face_link(self.game, k);
                        self.game.set_sprite_scratch_d(k, d);
                    }
                    let d = self.game.sprite(k).scratch_d() as usize;
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityX, XV[d]);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityY, YV[d]);
                    if self.game.sprite(k).wall_collision() == 0 {
                        self.runtime.move_xy(self.game, k);
                    }
                    self.runtime.check_tile_collision(self.game, k);
                    let s = self.game.sprite(k).subtype2().wrapping_add(1);
                    self.game.set_sprite_subtype2(k, s);
                    self.game
                        .set_sprite_graphics(k, CHASE[((s & 12) | d as u8) as usize]);
                }
            }
            3 => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 0);
                    self.game.set_sprite_main_delay(k, 96);
                } else {
                    self.game.set_sprite_graphics(
                        k,
                        CLOSE[(self.game.sprite(k).main_delay() >> 3) as usize],
                    );
                }
            }
            _ => {}
        }
    }
    pub fn eyegore_draw(&mut self, k: usize) {
        const D: [DrawPiece; 48] = [
            (-4, -4, 0x00a2, 2),
            (4, -4, 0x40a2, 2),
            (-4, 4, 0x009c, 2),
            (4, 4, 0x409c, 2),
            (-4, -4, 0x00a4, 2),
            (4, -4, 0x40a4, 2),
            (-4, 4, 0x009c, 2),
            (4, 4, 0x409c, 2),
            (-4, -4, 0x008c, 2),
            (4, -4, 0x408c, 2),
            (-4, 4, 0x009c, 2),
            (4, 4, 0x409c, 2),
            (-4, -3, 0x008c, 2),
            (12, -3, 0x408c, 0),
            (-4, 13, 0x00bc, 0),
            (4, 5, 0x408a, 2),
            (-4, -3, 0x008c, 0),
            (4, -3, 0x408c, 2),
            (-4, 5, 0x008a, 2),
            (12, 13, 0x40bc, 0),
            (0, -4, 0x00aa, 2),
            (0, 4, 0x00a6, 2),
            (0, -4, 0x00aa, 2),
            (0, 4, 0x00a6, 2),
            (0, -3, 0x00aa, 2),
            (0, 4, 0x00a8, 2),
            (0, -3, 0x00aa, 2),
            (0, 4, 0x00a8, 2),
            (0, -4, 0x40aa, 2),
            (0, 4, 0x40a6, 2),
            (0, -4, 0x40aa, 2),
            (0, 4, 0x40a6, 2),
            (0, -3, 0x40aa, 2),
            (0, 4, 0x40a8, 2),
            (0, -3, 0x40aa, 2),
            (0, 4, 0x40a8, 2),
            (-4, -4, 0x008e, 2),
            (4, -4, 0x408e, 2),
            (-4, 4, 0x009e, 2),
            (4, 4, 0x409e, 2),
            (-4, -3, 0x008e, 2),
            (12, -3, 0x408e, 0),
            (-4, 13, 0x00bd, 0),
            (4, 5, 0x40a0, 2),
            (-4, -3, 0x008e, 0),
            (4, -3, 0x408e, 2),
            (-4, 5, 0x00a0, 2),
            (12, 13, 0x40bd, 0),
        ];
        let i = self.game.sprite(k).graphics() as usize * 4;
        self.runtime.draw_multiple(self.game, k, &D[i..i + 4]);
        if self.game.sprite(k).pause() == 0 {
            self.runtime.draw_shadow_custom(self.game, k, 14);
        }
    }
    pub fn seeker_energy_ball_draw(&mut self, k: usize) {
        const D: [DrawPiece; 8] = [
            (4, -3, 0x00ce, 0),
            (11, 4, 0x00ce, 0),
            (4, 11, 0x00ce, 0),
            (-3, 4, 0x00ce, 0),
            (-1, -1, 0x00ce, 0),
            (9, -1, 0x00ce, 0),
            (-1, 9, 0x00ce, 0),
            (9, 9, 0x00ce, 0),
        ];
        let i = ((self.game.sprite(k).subtype2() >> 2 & 1) * 4) as usize;
        self.runtime.draw_multiple(self.game, k, &D[i..i + 4]);
    }
    pub fn sprite_79_bee(&mut self, k: usize) {
        match self.game.sprite(k).ai_state() {
            0 => self.bee_dormant_hive(k),
            1 => self.bee_main(k),
            2 => self.runtime.bee_put_in_bottle(self.game, k),
            _ => {}
        }
    }
    pub fn sprite_7e_firebar_clockwise(&mut self, k: usize) {
        const INC: [i16; 4] = [-2, 2, -1, 1];
        self.firebar_main(k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        self.game
            .set_sprite_subtype2(k, self.game.sprite(k).subtype2().wrapping_add(1));
        let j = (self.game.sprite(k).kind() - 0x7e) as usize
            + usize::from(self.game.get_u8(at::CUR_PALACE_INDEX_X2) == 18) * 2;
        let angle = (self.game.sprite(k).scratch_a() as i16
            | (self.game.sprite(k).scratch_b() as i16) << 8)
            .wrapping_add(INC[j])
            & 0x1ff;
        self.game.set_sprite_scratch_a(k, angle as u8);
        self.game.set_sprite_scratch_b(k, (angle >> 8) as u8);
    }
    pub fn firebar_main(&mut self, k: usize) {
        let Some((x, y, base_flags)) = self.runtime.firebar_prep_cel(self.game, k) else {
            return;
        };
        self.game.set_u8(at::CHARACTER_TEMP, base_flags);
        let angle =
            self.game.sprite(k).scratch_a() as u16 | (self.game.sprite(k).scratch_b() as u16) << 8;
        let s = self.runtime.guruguru_bar_sin(angle, 0x40);
        let c = self.runtime.guruguru_bar_sin((angle + 0x80) & 0x1ff, 0x40);
        let flags = (self.game.sprite(k).subtype2() << 4 & 0xc0) | base_flags;
        let first = crate::cel::current_index(self.game);
        for (offset, i) in (0..4).rev().enumerate() {
            let n = (i + 1) as i16;
            cel::set_plain(
                self.game,
                first + offset,
                x.wrapping_add_signed(s as i16 * n / 4) as u8,
                y.wrapping_add_signed(c as i16 * n / 4) as u8,
                0x28,
                flags,
                2,
            );
        }
        self.runtime.correct_cel_entries(self.game, k, 3, 0xff);
        if ((k as u8) ^ self.game.get_u8(at::FRAME_COUNTER)) & 3 == 0
            && self.game.get_u8(at::SUBMODULE_INDEX) == 0
            && self.game.get_u8(at::FLAG_UNK1) == 0
        {
            let lx = self.game.get_u16(at::LINK_X_COORD);
            let ly = self.game.get_u16(at::LINK_Y_COORD);
            for index in first..first + 4 {
                let piece = cel::read(self.game, index);
                if self.game.get_u8(at::BYTEWISE_EXTENDED_CEL + index) & 1 == 0
                    && (u16::from(piece.x)
                        .wrapping_add(self.game.get_u16(at::BACK_SCROLL_X))
                        .wrapping_sub(lx)
                        .wrapping_add(12) as u8)
                        < 24
                    && piece.y < 0xf0
                    && (u16::from(piece.y)
                        .wrapping_add(self.game.get_u16(at::BACK_SCROLL_Y))
                        .wrapping_sub(ly)
                        .wrapping_add(4) as u8)
                        < 16
                {
                    self.runtime
                        .attempt_damage_to_link_plus_recoil(self.game, k);
                }
            }
        }
    }
    pub fn shop_item_red_potion150(&mut self, k: usize) {
        self.sprite_draw_shop_item(k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        self.runtime.behave_as_barrier(self.game, k);
        if self.shop_item_check_for_a_press(k) {
            if self.sprite_find_empty_bottle() < 0 {
                self.reject_purchase(k, 0x16d);
            } else if self.shop_item_handle_cost(150) {
                self.game.set_sprite_state(k, 0);
                self.shop_item_handle_receipt(k, 0x2e);
            } else {
                self.reject_purchase(k, 0x17c);
            }
        }
    }
    pub fn sprite_b4_purple_chest(&mut self, k: usize) {
        self.runtime.draw_single_large(self.game, k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        if self.game.sprite(k).ai_state() == 0 {
            if self.runtime.show_message_on_contact(self.game, k, 0x116) & 0x100 != 0
                && self.game.get_u8(at::FOLLOWER_INDICATOR) == 0
            {
                self.game.set_sprite_ai_state(k, 1)
            }
        } else {
            self.game.set_sprite_state(k, 0);
            self.game.set_u8(at::FOLLOWER_INDICATOR, 12);
            self.runtime.load_follower_graphics(self.game);
            self.runtime.become_follower(self.game, k)
        }
    }
    pub fn sprite_b7_blind_maiden(&mut self, k: usize) {
        self.runtime.crystal_maiden_draw(self.game, k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        self.runtime.track_body_to_head(self.game, k);
        let d = self.runtime.direction_to_face_link(self.game, k) ^ 3;
        self.game.set_sprite_head_direction(k, d);
        if self.game.sprite(k).ai_state() == 0 {
            if self.runtime.show_message_on_contact(self.game, k, 0x122) & 0x100 != 0 {
                self.game.set_sprite_ai_state(k, 1)
            }
        } else {
            self.game.set_sprite_state(k, 0);
            self.game.set_u8(at::FOLLOWER_INDICATOR, 6);
            self.runtime.load_follower_graphics(self.game);
            self.runtime.become_follower(self.game, k)
        }
    }

    pub fn shop_item_handle_cost(&mut self, amount: u16) -> bool {
        self.game.pay(amount)
    }

    pub fn sprite_find_empty_bottle(&self) -> i32 {
        (0..4)
            .find(|&i| self.game.get_u8(at::LINK_BOTTLE_INFO + i) == 2)
            .map_or(-1, |i| i as i32)
    }

    pub fn bee_handle_z(&mut self, k: usize) {
        self.game.set_sprite_z(k, 16);
        if self.game.sprite(k).head_direction() != 0 {
            let flags = self.game.sprite(k).cel_flags() & 0xf1;
            let palette = (((self.game.get_u8(at::FRAME_COUNTER) >> 4) & 3) + 1) << 1;
            self.game.set_sprite_cel_flags(k, flags | palette);
        }
    }

    pub fn bee_bzzt(&mut self, k: usize) {
        if (k ^ self.game.get_u8(at::FRAME_COUNTER) as usize) & 31 == 0 {
            self.runtime.queue_sfx3(self.game, k, 0x2c);
        }
    }

    pub fn pink_ball_handle_deceleration(&mut self, k: usize) {
        let x = self.game.sprite(k).signed_field(SpriteField::VelocityX);
        if x != 0 {
            self.game.set_sprite_signed_field(
                k,
                SpriteField::VelocityX,
                x.wrapping_add(if x < 0 { 2 } else { -2 }),
            );
        }
        let y = self.game.sprite(k).signed_field(SpriteField::VelocityY);
        if y != 0 {
            self.game.set_sprite_signed_field(
                k,
                SpriteField::VelocityY,
                y.wrapping_add(if y < 0 { 2 } else { -2 }),
            );
        }
    }

    pub fn ball_guy_play_bounce_noise(&mut self, k: usize) {
        self.runtime.queue_sfx3(self.game, k, 0x32);
    }

    pub fn sprite_bomb_shop_huff(&mut self, k: usize) {
        const FLAGS: [u8; 4] = [4, 0x44, 0xc4, 0x84];
        self.runtime.allocate_cel_region_c(self.game, 4);
        self.runtime.draw_single_small(self.game, k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        let flags = self.game.sprite(k).cel_flags() & 0x30
            | FLAGS[(self.game.get_u8(at::FRAME_COUNTER) >> 2 & 3) as usize];
        self.game.set_sprite_cel_flags(k, flags);
        self.game
            .set_sprite_velocity_z(k, self.game.sprite(k).velocity_z().wrapping_add(1));
        self.runtime.move_z(self.game, k);
        let delay = self.game.sprite(k).main_delay();
        if delay == 0 {
            self.game.set_sprite_state(k, 0);
        }
        self.game.set_sprite_graphics(k, delay >> 3 & 3);
    }
    pub fn bomb_shop_clerk_exhalation(&mut self, k: usize) {
        if let Some((j, x, y, _)) = self.runtime.spawn_dynamic(self.game, k, 0xb5) {
            self.set_sprite_x(j, x.wrapping_add(4));
            self.set_sprite_y(j, y.wrapping_add(16));
            self.game.set_sprite_subtype2(j, 3);
            self.game.set_sprite_ignore_projectile(j, 3);
            self.game.set_sprite_z(j, 4);
            self.game
                .set_sprite_signed_field(j, SpriteField::VelocityZ, -12);
            self.game.set_sprite_main_delay(j, 23);
            self.game
                .set_sprite_flags3(j, self.game.sprite(j).flags3() & !0x11);
        }
    }
    pub fn shop_keeper_spawn_shop_item(&mut self, k: usize, pos: usize, what: u8) {
        const X: [i8; 3] = [-44, 8, 60];
        let Some((j, x, y, _)) = self.runtime.spawn_dynamic(self.game, k, 0xbb) else {
            panic!("Sprite_SpawnDynamicallyEx invariant")
        };
        self.game.set_sprite_ignore_projectile(j, what);
        self.game.set_sprite_subtype2(j, what);
        self.set_sprite_x(j, x.wrapping_add_signed(X[pos] as i16));
        self.set_sprite_y(j, y.wrapping_add(0x27));
        self.game
            .set_sprite_flags2(j, self.game.sprite(j).flags2() | 4);
    }
    pub fn sprite_a2_kholdstare(&mut self, k: usize) {
        self.runtime.kholdstare_draw(self.game, k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        if self.game.sprite(k).ai_state() < 2 {
            self.kholdstare_spawn_puff_cloud_garnish(k);
            if self.game.get_u8(at::FRAME_COUNTER) & 7 == 0 {
                self.game.set_u8(at::SOUND_EFFECT_1, 2);
            }
        }
        if self.runtime.return_if_recoiling(self.game, k) {
            return;
        }
        let s = self.game.sprite(k).subtype2().wrapping_sub(1);
        self.game.set_sprite_subtype2(k, s);
        if (s as i8) < 0 {
            self.game.set_sprite_subtype2(k, 10);
            self.game
                .set_sprite_graphics(k, (self.game.sprite(k).graphics() + 1) & 3);
        }
        if self.game.get_u8(at::FRAME_COUNTER) & 3 == 0 {
            let (y, x) = self.runtime.project_speed_towards_link(self.game, k, 31);
            self.game
                .set_sprite_scratch_a(k, self.runtime.convert_velocity_to_angle(x, y));
        }
        self.runtime.move_xy(self.game, k);
        let state = self.game.sprite(k).ai_state();
        if state < 2 {
            self.runtime.check_damage_to_and_from_link(self.game, k);
        }
        match state {
            0 => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 1);
                    let d = (self.runtime.random(self.game) & 63) + 32;
                    self.game.set_sprite_main_delay(k, d);
                    return;
                }
                let tx = self.game.sprite(k).signed_field(SpriteField::VelocityZ);
                let ty = self.game.sprite(k).signed_field(SpriteField::SubpixelZ);
                let x = self.game.sprite(k).signed_field(SpriteField::VelocityX);
                let y = self.game.sprite(k).signed_field(SpriteField::VelocityY);
                if x != tx {
                    self.game.set_sprite_signed_field(
                        k,
                        SpriteField::VelocityX,
                        x.wrapping_add(if x.wrapping_sub(tx) < 0 { 1 } else { -1 }),
                    );
                }
                if y != ty {
                    self.game.set_sprite_signed_field(
                        k,
                        SpriteField::VelocityY,
                        y.wrapping_add(if y.wrapping_sub(ty) < 0 { 1 } else { -1 }),
                    );
                }
                self.kholdstare_check_collision(k);
            }
            1 => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 0);
                    let d = (self.runtime.random(self.game) & 63) + 96;
                    self.game.set_sprite_main_delay(k, d);
                    let r = self.runtime.random(self.game);
                    if r & 0x1c == 0 {
                        let (y, x) = self.runtime.project_speed_towards_link(self.game, k, 24);
                        self.game
                            .set_sprite_signed_field(k, SpriteField::VelocityZ, x);
                        self.game
                            .set_sprite_signed_field(k, SpriteField::SubpixelZ, y);
                    } else {
                        self.game.set_sprite_signed_field(
                            k,
                            SpriteField::VelocityZ,
                            [16, 16, -16, -16][(r & 3) as usize],
                        );
                        self.game.set_sprite_signed_field(
                            k,
                            SpriteField::SubpixelZ,
                            [-16, 16, 16, -16][(r & 3) as usize],
                        );
                    }
                } else {
                    let x = self.game.sprite(k).signed_field(SpriteField::VelocityX);
                    let y = self.game.sprite(k).signed_field(SpriteField::VelocityY);
                    if x != 0 {
                        self.game.set_sprite_signed_field(
                            k,
                            SpriteField::VelocityX,
                            x.wrapping_add(if x < 0 { 1 } else { -1 }),
                        );
                    }
                    if y != 0 {
                        self.game.set_sprite_signed_field(
                            k,
                            SpriteField::VelocityY,
                            y.wrapping_add(if y < 0 { 1 } else { -1 }),
                        );
                    }
                    self.kholdstare_check_collision(k);
                }
            }
            2 => {
                if self.game.sprite(k).main_delay() == 1 {
                    self.game.set_sprite_state(k, 0);
                    self.game.set_sprite_state(k + 1, 0);
                    self.game.set_sprite_state(k + 2, 0);
                    for i in (0..3).rev() {
                        if let Some((j, x, y, z)) =
                            self.runtime.spawn_dynamic_ex(self.game, k, 0xa2, 4)
                        {
                            self.set_sprite_x(j, x);
                            self.set_sprite_y(j, y);
                            self.game.set_sprite_z(j, z);
                            self.game.set_sprite_signed_field(
                                j,
                                SpriteField::VelocityZ,
                                [32, -32, 0][i],
                            );
                            self.game.set_sprite_signed_field(
                                j,
                                SpriteField::SubpixelZ,
                                [-32, -32, 48][i],
                            );
                            self.game.set_sprite_main_delay(j, 32);
                        }
                    }
                    self.game.set_u8(at::TMP_COUNTER, 0xff);
                } else {
                    self.game
                        .set_sprite_hit_timer(k, self.game.sprite(k).hit_timer() | 0xe0);
                }
            }
            _ => {}
        }
    }
    fn kholdstare_check_collision(&mut self, k: usize) {
        let c = self.runtime.check_tile_collision(self.game, k);
        if c & 3 != 0 {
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
                SpriteField::VelocityZ,
                self.game
                    .sprite(k)
                    .signed_field(SpriteField::VelocityZ)
                    .wrapping_neg(),
            );
        }
        if c & 12 != 0 {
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
                SpriteField::SubpixelZ,
                self.game
                    .sprite(k)
                    .signed_field(SpriteField::SubpixelZ)
                    .wrapping_neg(),
            );
        }
    }
    pub fn kholdstare_spawn_puff_cloud_garnish(&mut self, k: usize) {
        const O: [i8; 8] = [-8, -6, -4, -2, 0, 2, 4, 6];
        if (k ^ self.game.get_u8(at::FRAME_COUNTER) as usize) & 3 != 0 {
            return;
        }
        let Some(j) = self.runtime.garnish_alloc_low(self.game) else {
            return;
        };
        self.game.set_garnish_kind(j, 7);
        self.game.set_garnish_active_marker(7);
        self.game.set_garnish_countdown(j, 31);
        let ox = O[(self.runtime.random(self.game) & 7) as usize];
        let oy = O[(self.runtime.random(self.game) & 7) as usize];
        self.set_garnish_x(j, self.sprite_x(k).wrapping_add_signed(ox as i16));
        self.set_garnish_y(
            j,
            self.sprite_y(k)
                .wrapping_add_signed(oy as i16)
                .wrapping_add(16),
        );
        self.game.set_garnish_floor(j, 0);
    }
    pub fn laser_beam_build_up_garnish(&mut self, k: usize) {
        let j = self.runtime.garnish_alloc_overwrite_old(self.game);
        self.game.set_garnish_kind(j, 4);
        self.game.set_garnish_active_marker(4);
        self.set_garnish_x(j, self.sprite_x(k));
        self.set_garnish_y(j, self.sprite_y(k).wrapping_add(16));
        self.game.set_garnish_countdown(j, 16);
        self.game
            .set_garnish_cel_flags(j, self.game.sprite(k).graphics());
        self.game.set_garnish_source_sprite(j, k as u8);
        self.game.set_garnish_floor(j, self.game.sprite(k).floor());
    }
    pub fn sprite_94_pirogusu(&mut self, k: usize) {
        const A0: [u8; 4] = [2, 3, 0, 1];
        const A1: [u8; 8] = [9, 11, 5, 7, 5, 11, 7, 9];
        const A2: [u8; 8] = [16, 17, 18, 19, 12, 13, 14, 15];
        const V: [i8; 6] = [0, 0, 4, -4, 0, 0];
        const V2: [i8; 6] = [2, -2, 0, 0, 2, -2];
        const V3: [i8; 6] = [24, -24, 0, 0, 24, -24];
        if self.game.sprite(k).scratch_e() != 0 {
            self.runtime.sprite_94_tile(self.game, k);
            return;
        }
        self.game
            .set_sprite_object_priority(k, self.game.sprite(k).object_priority() | 0x30);
        self.pirogusu_draw(k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        let d = self.game.sprite(k).scratch_d() as usize;
        match self.game.sprite(k).ai_state() {
            0 => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 1);
                    self.game.set_sprite_main_delay(k, 31);
                }
                self.game
                    .set_sprite_ignore_projectile(k, self.game.sprite(k).main_delay());
                self.game.set_sprite_scratch_a(k, A0[d]);
            }
            1 => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 2);
                    self.game.set_sprite_main_delay(k, 32);
                    self.game.set_sprite_ignore_projectile(k, 0);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityX, 0);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityY, 0);
                } else {
                    let i = ((self.game.sprite(k).main_delay() >> 3 & 1) | (d as u8) << 1) as usize;
                    self.game.set_sprite_scratch_a(k, A1[i]);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityX, V[d + 2]);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityY, V[d]);
                    self.runtime.move_xy(self.game, k);
                }
            }
            2 => {
                self.runtime.check_damage_to_and_from_link(self.game, k);
                self.runtime.move_xy(self.game, k);
                self.game.set_sprite_signed_field(
                    k,
                    SpriteField::VelocityX,
                    self.game
                        .sprite(k)
                        .signed_field(SpriteField::VelocityX)
                        .wrapping_add(V2[d]),
                );
                self.game.set_sprite_signed_field(
                    k,
                    SpriteField::VelocityY,
                    self.game
                        .sprite(k)
                        .signed_field(SpriteField::VelocityY)
                        .wrapping_add(V2[d + 2]),
                );
                if self.game.sprite(k).main_delay() == 0 {
                    self.runtime.spawn_small_splash(self.game, k);
                    self.game.set_sprite_aux1_delay(k, 16);
                    self.game.set_sprite_ai_state(k, 3);
                }
                let i = ((self.game.get_u8(at::FRAME_COUNTER) >> 2 & 1) | (d as u8) << 1) as usize;
                self.game.set_sprite_scratch_a(k, A2[i]);
            }
            3 => {
                if self.runtime.return_if_recoiling(self.game, k) {
                    return;
                }
                self.runtime.check_damage_to_and_from_link(self.game, k);
                let i = ((self.game.get_u8(at::FRAME_COUNTER) >> 2 & 1) | (d as u8) << 1) as usize;
                self.game.set_sprite_scratch_a(k, A2[i] + 8);
                if self.game.sprite(k).aux1_delay() == 0 {
                    self.pirogusu_spawn_splash(k);
                    self.runtime.move_xy(self.game, k);
                    if self.runtime.check_tile_collision(self.game, k) & 15 != 0 {
                        let q = [2, 3, 2, 3, 0, 1, 0, 1]
                            [d * 2 + (self.runtime.random(self.game) & 1) as usize];
                        self.game.set_sprite_scratch_d(k, q);
                    }
                    let q = self.game.sprite(k).scratch_d() as usize;
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityX, V3[q]);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityY, V3[q + 2]);
                }
            }
            _ => {}
        }
    }
    pub fn pirogusu_spawn_splash(&mut self, k: usize) {
        const T: [u8; 4] = [3, 4, 5, 4];
        if (k ^ self.game.get_u8(at::FRAME_COUNTER) as usize) & 3 != 0 {
            return;
        }
        let x = T[(self.runtime.random(self.game) & 3) as usize];
        let y = T[(self.runtime.random(self.game) & 3) as usize];
        if let Some(j) = self.runtime.garnish_alloc_low(self.game) {
            self.game.set_garnish_kind(j, 11);
            self.game.set_garnish_active_marker(11);
            self.set_garnish_x(j, self.sprite_x(k).wrapping_add(x as u16));
            self.set_garnish_y(j, self.sprite_y(k).wrapping_add(y as u16).wrapping_add(16));
            self.game.set_garnish_countdown(j, 15);
        }
    }

    pub fn pirogusu_draw(&mut self, k: usize) {
        const FLAGS: [u8; 28] = [
            0, 0x80, 0x40, 0, 0, 0, 0, 0x80, 0x80, 0xc0, 0x40, 0x40, 0, 0x40, 0x80, 0xc0, 0x40,
            0xc0, 0, 0x80, 0, 0x40, 0x80, 0xc0, 0x40, 0xc0, 0, 0x80,
        ];
        const G: [u8; 28] = [
            0, 0, 1, 1, 2, 3, 4, 3, 2, 3, 4, 3, 5, 5, 5, 5, 7, 7, 7, 7, 6, 6, 6, 6, 8, 8, 8, 8,
        ];
        let j = self.game.sprite(k).scratch_a() as usize;
        self.game
            .set_sprite_cel_flags(k, self.game.sprite(k).cel_flags() & 0x3f | FLAGS[j]);
        self.game.set_sprite_graphics(k, G[j]);
        if j < 4 {
            self.game.set_u16(
                at::CUR_SPRITE_X,
                self.game.get_u16(at::CUR_SPRITE_X).wrapping_add(4),
            );
            self.game.set_u16(
                at::CUR_SPRITE_Y,
                self.game.get_u16(at::CUR_SPRITE_Y).wrapping_add(4),
            );
            self.runtime.draw_single_small(self.game, k);
        } else {
            self.runtime.draw_single_large(self.game, k);
        }
    }
    pub fn sprite_89_mothula_beam(&mut self, k: usize) {
        self.runtime.draw_single_large(self.game, k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        self.runtime.check_damage_to_link(self.game, k);
        if self.game.get_u8(at::FRAME_COUNTER) & 1 == 0 {
            self.game
                .set_sprite_cel_flags(k, self.game.sprite(k).cel_flags() ^ 0x80);
        }
        self.runtime.move_xy(self.game, k);
        if self.game.sprite(k).main_delay() == 0
            && self.runtime.check_tile_collision(self.game, k) != 0
        {
            self.game.set_sprite_state(k, 0);
        }
        if (k ^ self.game.get_u8(at::FRAME_COUNTER) as usize) & 3 != 0 {
            return;
        }
        for j in (0..15).rev() {
            if self.game.garnish_kind(j) == 0 {
                self.game.set_garnish_kind(j, 2);
                self.game.set_garnish_active_marker(2);
                self.set_garnish_x(j, self.sprite_x(k));
                self.set_garnish_y(j, self.sprite_y(k));
                self.game.set_garnish_countdown(j, 16);
                self.game.set_garnish_source_sprite(j, k as u8);
                self.game.set_garnish_floor(j, self.game.sprite(k).floor());
                break;
            }
        }
    }
    pub fn sprite_94_tile(&mut self, k: usize) {
        self.game.set_sprite_object_priority(k, 0x30);
        self.flying_tile_draw(k);
        if self.runtime.return_if_paused(self.game, k) {
            return;
        }
        let mut shatter = self.game.sprite(k).hit_timer() != 0;
        if !shatter {
            self.game.set_sprite_ignore_projectile(k, 1);
            match self.game.sprite(k).ai_state() {
                0 => {
                    let y = (self.game.sprite(k).y_low().wrapping_add(8) as u16)
                        | (self.game.sprite(k).y_high() as u16) << 8;
                    self.runtime
                        .update_common_tile(self.game, self.sprite_x(k), y, 6);
                    self.game.set_sprite_ai_state(k, 1);
                    self.game.set_sprite_main_delay(k, 128)
                }
                1 => {
                    let delay = self.game.sprite(k).main_delay();
                    if delay == 0 {
                        self.game.set_sprite_ai_state(k, 2);
                        self.game.set_sprite_main_delay(k, 16);
                        self.runtime.apply_speed_towards_link(self.game, k, 32)
                    } else {
                        if delay >= 0x40 {
                            self.game
                                .set_sprite_signed_field(k, SpriteField::VelocityZ, 4);
                            self.runtime.move_z(self.game, k)
                        }
                        self.flying_tile_animate(k)
                    }
                }
                2 => {
                    self.game.set_sprite_ignore_projectile(k, 0);
                    let delay = self.game.sprite(k).main_delay();
                    if delay != 0 && delay & 3 == 0 {
                        self.runtime.apply_speed_towards_link(self.game, k, 32)
                    }
                    if !self.runtime.check_damage_to_and_from_link(self.game, k) {
                        self.runtime.move_xy(self.game, k);
                        self.game.set_u16(
                            at::CUR_SPRITE_Y,
                            self.game
                                .get_u16(at::CUR_SPRITE_Y)
                                .wrapping_sub(self.game.sprite(k).z() as u16),
                        );
                        if self.runtime.check_tile_collision(self.game, k) == 0 {
                            self.flying_tile_animate(k);
                            return;
                        }
                    }
                    shatter = true
                }
                _ => {}
            }
        }
        if shatter {
            self.runtime.queue_sfx2(self.game, k, 0x1f);
            self.game.set_sprite_state(k, 6);
            self.game.set_sprite_main_delay(k, 31);
            self.game.set_sprite_kind(k, 0xec);
            self.game.set_sprite_hit_timer(k, 0);
            self.game.set_sprite_scratch_c(k, 0x80)
        }
    }
    fn flying_tile_animate(&mut self, k: usize) {
        let s = self.game.sprite(k).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(k, s);
        self.game.set_sprite_graphics(k, s >> 2 & 1);
        if (k ^ self.game.get_u8(at::FRAME_COUNTER) as usize) & 7 == 0 {
            self.runtime.queue_sfx2(self.game, k, 7)
        }
    }
    pub fn sprite_88_mothula(&mut self, k: usize) {
        if self.game.get_u32(at::ENHANCED_FEATURES) & 4096 != 0 {
            self.runtime.set_enemy_damage(self.game, 0x884, 1);
            self.runtime.set_enemy_damage(self.game, 0x885, 1)
        }
        self.mothula_main(k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        self.mothula_handle_spikes(k);
    }

    pub fn sprite_a4_falling_ice(&mut self, k: usize) {
        if self.game.sprite(k).scratch_c() == 0 {
            if self.runtime.return_if_inactive(self.game, k) {
                return;
            }
            if self.game.sprite(2).state() < 9
                && self.game.sprite(3).state() < 9
                && self.game.sprite(4).state() < 9
            {
                self.game.set_sprite_state(k, 0);
            }
            self.generate_iceball(k);
            return;
        }
        self.game.set_sprite_ignore_projectile(k, 1);
        self.game.set_sprite_object_priority(k, 0x30);
        self.runtime.draw_single_large(self.game, k);
        if self.game.sprite(k).ai_state() == 0 {
            self.game
                .set_sprite_flags3(k, self.game.sprite(k).flags3() ^ 16);
        }
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        let delay = self.game.sprite(k).main_delay();
        if delay != 0 {
            if delay == 1 {
                self.game.set_sprite_state(k, 0);
            }
            self.game.set_sprite_graphics(k, (delay >> 3) + 2);
            return;
        }
        self.runtime.move_xy(self.game, k);
        let ai = self.game.sprite(k).ai_state();
        let continue_fall = if ai == 0 {
            true
        } else {
            self.runtime.check_damage_to_link(self.game, k);
            self.runtime.check_tile_collision(self.game, k) == 0
        };
        if continue_fall {
            let old = self.game.sprite(k).z();
            self.runtime.move_z(self.game, k);
            let zv = self.game.sprite(k).signed_field(SpriteField::VelocityZ);
            if zv >= -64 {
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityZ, zv.wrapping_sub(3));
            }
            let z = self.game.sprite(k).z();
            if !(((old ^ z) as i8) < 0 && (z as i8) < 0) {
                return;
            }
            self.game.set_sprite_z(k, 0);
            if ai == 0 {
                self.game.set_sprite_state(k, 0);
                self.ice_ball_split(k);
                return;
            }
        }
        self.game.set_sprite_main_delay(k, 15);
        self.game.set_sprite_cel_flags(k, 4);
        if self.game.get_u8(at::SOUND_EFFECT_1) == 0 {
            self.runtime.queue_sfx2(self.game, k, 0x1e);
            self.game.set_sprite_graphics(k, 3);
        }
    }
    pub fn ice_ball_split(&mut self, k: usize) {
        const X: [i8; 8] = [0, 32, 0, -32, 24, 24, -24, -24];
        const Y: [i8; 8] = [-32, 0, 32, 0, -24, 24, -24, 24];
        self.runtime.queue_sfx2(self.game, k, 0x1f);
        let b = (self.runtime.random(self.game) & 4) as usize;
        for i in (0..4).rev() {
            if let Some((j, x, y, z)) = self.runtime.spawn_dynamic(self.game, k, 0xa4) {
                self.set_sprite_x(j, x);
                self.set_sprite_y(j, y);
                self.game.set_sprite_z(j, z);
                self.game.set_sprite_ai_state(j, 1);
                self.game.set_sprite_graphics(j, 1);
                self.game.set_sprite_scratch_c(j, 1);
                self.game
                    .set_sprite_signed_field(j, SpriteField::VelocityZ, 32);
                self.game
                    .set_sprite_signed_field(j, SpriteField::VelocityX, X[i + b]);
                self.game
                    .set_sprite_signed_field(j, SpriteField::VelocityY, Y[i + b]);
                self.game.set_sprite_flags4(j, 0x1c);
            }
        }
        self.game.set_u8(at::TMP_COUNTER, 0xff);
    }
    pub fn sprite_bomb_shop_bomb(&mut self, k: usize) {
        self.bomb_shop_entity_draw(k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        self.runtime.behave_as_barrier(self.game, k);
        if !self.shop_item_check_for_a_press(k) {
            return;
        }
        if self.game.amount(Amount::Bombs) != self.game.bomb_limit() {
            if !self.shop_item_handle_cost(100) {
                self.reject_purchase(k, 0x17c)
            } else {
                self.game.set_amount(Amount::BombRefill, 27);
                self.game.set_sprite_state(k, 0);
                self.runtime.show_message(self.game, 0x119);
                self.shop_item_handle_receipt(k, 0x28)
            }
        } else {
            self.reject_purchase(k, 0x16e)
        }
    }
    pub fn sprite_bomb_shop_super_bomb(&mut self, k: usize) {
        self.bomb_shop_entity_draw(k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        self.runtime.behave_as_barrier(self.game, k);
        if self.shop_item_check_for_a_press(k) {
            if !self.shop_item_handle_cost(100) {
                self.reject_purchase(k, 0x17c)
            } else {
                self.game.set_u8(at::FOLLOWER_INDICATOR, 13);
                self.runtime.load_follower_graphics(self.game);
                self.runtime.become_follower(self.game, k);
                self.game.set_sprite_state(k, 0);
                self.runtime.show_message(self.game, 0x11a)
            }
        }
    }

    pub fn firesnake_spawn_fireball(&mut self, j: usize) {
        if (j ^ self.game.get_u8(at::FRAME_COUNTER) as usize) & 7 != 0 {
            return;
        }
        let Some(k) = self.runtime.garnish_alloc(self.game) else {
            return;
        };
        self.game.set_garnish_kind(k, 1);
        self.game.set_garnish_active_marker(1);
        self.set_garnish_x(k, self.sprite_x(j));
        self.set_garnish_y(k, self.sprite_y(j).wrapping_add(16));
        self.game.set_garnish_countdown(k, 32);
        self.game.set_garnish_source_sprite(k, j as u8);
        self.game.set_garnish_floor(k, self.game.sprite(j).floor());
    }
    pub fn sprite_80_firesnake(&mut self, k: usize) {
        const FLAGS: [u8; 4] = [0, 0x40, 0x80, 0xc0];
        const X: [i8; 4] = [24, -24, 0, 0];
        const Y: [i8; 4] = [0, 0, 24, -24];
        const DIR: [u8; 8] = [2, 3, 2, 3, 0, 1, 0, 1];
        self.runtime.draw_single_large(self.game, k);
        if self.runtime.return_if_inactive(self.game, k)
            || self.runtime.return_if_recoiling(self.game, k)
        {
            return;
        }
        self.game.set_sprite_cel_flags(
            k,
            self.game.sprite(k).cel_flags() & 0x3f
                | FLAGS[(self.game.get_u8(at::FRAME_COUNTER) >> 2 & 3) as usize],
        );
        if self.game.sprite(k).scratch_a() != 0 {
            let d = self.game.sprite(k).main_delay();
            self.game.set_sprite_ignore_projectile(k, d);
            if d == 0 {
                self.game.set_sprite_state(k, 0)
            }
            return;
        }
        self.runtime.check_damage_to_and_from_link(self.game, k);
        self.firesnake_spawn_fireball(k);
        if self.game.sprite(k).wall_collision() == 0 {
            self.runtime.move_xy(self.game, k)
        }
        if self.runtime.check_tile_collision(self.game, k) != 0 {
            let d = self.game.sprite(k).scratch_d() as usize;
            let random_bit = (self.runtime.random(self.game) & 1) as usize;
            self.game.set_sprite_scratch_d(k, DIR[d * 2 + random_bit])
        }
        let d = self.game.sprite(k).scratch_d() as usize;
        self.game
            .set_sprite_signed_field(k, SpriteField::VelocityX, X[d]);
        self.game
            .set_sprite_signed_field(k, SpriteField::VelocityY, Y[d]);
    }

    pub fn sprite_93_bumper(&mut self, k: usize) {
        const V: [i8; 4] = [0, 2, -2, 0];
        self.bumper_draw(k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        self.runtime.check_tile_collision(self.game, k);
        if self.game.get_u8(at::LINK_CAPE_MODE) == 0
            && self.runtime.check_damage_same_layer(self.game, k)
        {
            self.runtime.link_cancel_dash(self.game);
            self.game.set_sprite_main_delay(k, 32);
            let (y, x) = self.runtime.project_speed_towards_link(self.game, k, 0x30);
            let joy = self.game.get_u8(at::BUTTONS_HELD);
            self.game.set_i8(
                at::LINK_ACTUAL_VEL_Y,
                y.wrapping_add(V[(joy >> 2 & 3) as usize]),
            );
            self.game
                .set_i8(at::LINK_ACTUAL_VEL_X, x.wrapping_add(V[(joy & 3) as usize]));
            self.game.set_u8(at::LINK_INCAPACITATED_TIMER, 20);
            self.runtime.link_reset_swimming(self.game);
            self.runtime.queue_sfx3(self.game, k, 0x32)
        }
        for j in (0..16).rev() {
            if (j ^ self.game.get_u8(at::FRAME_COUNTER) as usize) & 3 != 0
                || self.game.sprite(j).z() != 0
                || self.game.sprite(j).state() < 9
                || (self.game.sprite(j).flags3() | self.game.sprite(j).flags4()) & 0x40 != 0
            {
                continue;
            }
            let x = self.sprite_x(j);
            let y = self.sprite_y(j);
            if self
                .game
                .get_u16(at::CUR_SPRITE_X)
                .wrapping_sub(x)
                .wrapping_add(16)
                < 32
                && self
                    .game
                    .get_u16(at::CUR_SPRITE_Y)
                    .wrapping_sub(y)
                    .wrapping_add(16)
                    < 32
            {
                self.game.set_sprite_scratch_f(j, 15);
                let (ry, rx) = self.runtime.project_speed(self.game, k, x, y, 0x40);
                self.game
                    .set_sprite_signed_field(j, SpriteField::RecoilY, ry);
                self.game
                    .set_sprite_signed_field(j, SpriteField::RecoilX, rx);
                self.game.set_sprite_main_delay(k, 32);
                self.runtime.queue_sfx3(self.game, k, 0x32)
            }
        }
    }

    pub fn spike_block_check_statue_collision(&self, k: usize) -> bool {
        for j in (0..16).rev() {
            if (j ^ self.game.get_u8(at::FRAME_COUNTER) as usize) & 1 == 0
                && self.game.sprite(j).state() != 0
                && self.game.sprite(j).kind() == 0x1c
                && self
                    .sprite_x(k)
                    .wrapping_sub(self.sprite_x(j))
                    .wrapping_add(16)
                    < 32
                && self
                    .sprite_y(k)
                    .wrapping_sub(self.sprite_y(j))
                    .wrapping_add(16)
                    < 32
            {
                return false;
            }
        }
        true
    }
    pub fn sprite_8a_spike_block(&mut self, k: usize) {
        if self.game.sprite(k).scratch_e() == 0 {
            self.runtime.draw_single_large(self.game, k);
            if self.runtime.return_if_inactive(self.game, k) {
                return;
            }
            self.runtime.check_damage_to_and_from_link(self.game, k);
            self.runtime.move_xy(self.game, k);
            self.runtime.check_tile_collision(self.game, k);
            if self.game.sprite(k).main_delay() == 0
                && (!self.spike_block_check_statue_collision(k)
                    || self.game.sprite(k).wall_collision() & 15 != 0)
            {
                self.game.set_sprite_main_delay(k, 4);
                self.game.set_sprite_signed_field(
                    k,
                    SpriteField::VelocityX,
                    self.game
                        .sprite(k)
                        .signed_field(SpriteField::VelocityX)
                        .wrapping_neg(),
                );
                self.runtime.queue_sfx2(self.game, k, 5)
            }
            return;
        }
        self.runtime.allocate_cel_region_b(self.game, 4);
        self.runtime.draw_single_large(self.game, k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        self.runtime.check_damage_to_and_from_link(self.game, k);
        let state = self.game.sprite(k).ai_state();
        let delay = self.game.sprite(k).main_delay();
        if state == 0 {
            self.runtime
                .update_common_tile(self.game, self.sprite_x(k), self.sprite_y(k), 0);
            self.game.set_sprite_ai_state(k, 1);
            self.game.set_sprite_main_delay(k, 64);
            self.game.set_sprite_aux1_delay(k, 105)
        } else if delay != 0 {
            if delay == 1 {
                self.game
                    .set_sprite_x_low(k, self.game.sprite(k).scratch_a());
                self.game
                    .set_sprite_y_low(k, self.game.sprite(k).scratch_b())
            } else {
                self.game.set_sprite_signed_field(
                    k,
                    SpriteField::VelocityX,
                    if delay >> 1 & 1 != 0 { -8 } else { 8 },
                );
                self.runtime.move_x(self.game, k);
                self.game.set_sprite_velocity_x(k, 0)
            }
        } else if state == 1 {
            const XT: [i8; 4] = [32, -32, 0, 0];
            const YT: [i8; 4] = [0, 0, 32, -32];
            const XD: [i8; 4] = [1, -1, 0, 0];
            const YD: [i8; 4] = [0, 0, 1, -1];
            let d = self.game.sprite(k).scratch_d() as usize;
            let x = self.game.sprite(k).signed_field(SpriteField::VelocityX);
            if x != XT[d] {
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityX, x.wrapping_add(XD[d]))
            }
            let y = self.game.sprite(k).signed_field(SpriteField::VelocityY);
            if y != YT[d] {
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityY, y.wrapping_add(YD[d]))
            }
            self.runtime.move_xy(self.game, k);
            if self.game.sprite(k).aux1_delay() == 0 {
                self.runtime.get_16bit_coords(self.game, k);
                if self.runtime.check_tile_collision(self.game, k) != 0 {
                    self.game.set_sprite_ai_state(k, 2);
                    self.game.set_sprite_aux1_delay(k, 64)
                }
            }
        } else if self.game.sprite(k).aux1_delay() == 0 {
            const X: [i8; 4] = [-16, 16, 0, 0];
            const Y: [i8; 4] = [0, 0, -16, 16];
            let d = self.game.sprite(k).scratch_d() as usize;
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityX, X[d]);
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityY, Y[d]);
            self.runtime.move_xy(self.game, k);
            if self.game.sprite(k).x_low() == self.game.sprite(k).scratch_a()
                && self.game.sprite(k).y_low() == self.game.sprite(k).scratch_b()
            {
                self.game.set_sprite_state(k, 0);
                self.runtime
                    .update_common_tile(self.game, self.sprite_x(k), self.sprite_y(k), 2)
            }
        }
    }

    pub fn sprite_7c_green_stalfos(&mut self, k: usize) {
        const FACE: [u8; 4] = [4, 6, 0, 2];
        const FLAGS: [u8; 4] = [0x40, 0, 0, 0];
        const GFX: [u8; 4] = [0, 0, 1, 2];
        let mut d = self.game.sprite(k).scratch_d() as usize;
        self.game
            .set_sprite_cel_flags(k, self.game.sprite(k).cel_flags() & !0x40 | FLAGS[d]);
        self.game.set_sprite_graphics(k, GFX[d]);
        self.runtime.draw_single_large(self.game, k);
        if self.runtime.return_if_inactive(self.game, k)
            || self.runtime.return_if_recoiling(self.game, k)
        {
            return;
        }
        self.runtime.check_damage_to_and_from_link(self.game, k);
        d = self.runtime.direction_to_face_link(self.game, k) as usize;
        if FACE[d] != self.game.get_u8(at::LINK_DIRECTION_FACING) {
            self.game.set_sprite_scratch_a(k, 0);
            if (k ^ self.game.get_u8(at::FRAME_COUNTER) as usize) & 7 == 0 {
                let v = self.game.sprite(k).scratch_b();
                if v != 4 {
                    self.game.set_sprite_scratch_b(k, v + 1)
                }
                self.runtime.apply_speed_towards_link(self.game, k, v);
                let right = u8::from(
                    self.game
                        .get_u16(at::LINK_X_COORD)
                        .wrapping_sub(self.sprite_x(k))
                        & 0x8000
                        != 0,
                );
                self.game.set_sprite_scratch_d(k, right)
            }
        } else {
            self.game.set_sprite_scratch_a(k, 1);
            if (k ^ self.game.get_u8(at::FRAME_COUNTER) as usize) & 15 == 0 {
                let v = self.game.sprite(k).scratch_b();
                if v != 0 {
                    self.game.set_sprite_scratch_b(k, v - 1)
                }
                self.runtime.apply_speed_towards_link(self.game, k, v);
                let right = u8::from(
                    self.game
                        .get_u16(at::LINK_X_COORD)
                        .wrapping_sub(self.sprite_x(k))
                        & 0x8000
                        != 0,
                );
                self.game.set_sprite_scratch_d(k, right)
            }
        }
        self.runtime.move_xy(self.game, k);
    }

    pub fn kodongo_spawn_fire(&mut self, k: usize) {
        const X: [i8; 4] = [8, -8, 0, 0];
        const Y: [i8; 4] = [0, 0, 8, -8];
        const XV: [i8; 4] = [24, -24, 0, 0];
        const YV: [i8; 4] = [0, 0, 24, -24];
        if let Some((j, x, y, _)) = self.runtime.spawn_dynamic_ex(self.game, k, 0x87, 13) {
            let d = self.game.sprite(k).scratch_d() as usize;
            self.set_sprite_x(j, x.wrapping_add_signed(X[d] as i16));
            self.set_sprite_y(j, y.wrapping_add_signed(Y[d] as i16));
            self.game
                .set_sprite_signed_field(j, SpriteField::VelocityX, XV[d]);
            self.game
                .set_sprite_signed_field(j, SpriteField::VelocityY, YV[d]);
            self.game.set_sprite_ignore_projectile(j, 1)
        }
    }

    pub fn sprite_87_kodongo_fire(&mut self, k: usize) {
        const FLAGS: [u8; 4] = [0, 0x40, 0xc0, 0x80];
        const G: [u8; 32] = [
            5, 4, 3, 1, 2, 0, 3, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1,
            2, 3, 0,
        ];
        let mut delay = self.game.sprite(k).main_delay();
        if delay == 0 {
            self.runtime.draw_single_large(self.game, k);
            if self.runtime.return_if_inactive(self.game, k) {
                return;
            }
            self.game.set_sprite_cel_flags(
                k,
                self.game.sprite(k).cel_flags() & 0x3f
                    | FLAGS[(self.game.get_u8(at::FRAME_COUNTER) >> 2 & 3) as usize],
            );
            if !self.runtime.check_damage_to_link(self.game, k) {
                self.runtime.move_xy(self.game, k);
                if self.runtime.check_tile_collision(self.game, k) == 0 {
                    return;
                }
            }
            self.game.set_sprite_main_delay(k, 127);
            self.game
                .set_sprite_cel_flags(k, self.game.sprite(k).cel_flags() & 63);
            self.runtime.queue_sfx2(self.game, k, 0x2a)
        } else {
            if self.runtime.check_damage_from_link(self.game, k) & 1 != 0 {
                delay = delay.wrapping_sub(1);
                self.game.set_sprite_main_delay(k, delay);
                if delay == 0 {
                    self.game.set_sprite_state(k, 0)
                }
            }
            if self.game.sprite(k).main_delay() == 1 {
                self.game.set_sprite_state(k, 0)
            }
            self.game
                .set_sprite_graphics(k, G[(self.game.sprite(k).main_delay() >> 3) as usize]);
            self.flame_draw(k);
            self.runtime.check_damage_to_link(self.game, k);
        }
    }

    pub fn sprite_a7_stalfos(&mut self, k: usize) {
        if self.game.sprite(k).scratch_a() != 0 {
            self.sprite_stalfos_bone(k);
            return;
        }
        if self.game.sprite(k).scratch_e() == 0 {
            self.stalfos_skellington(k);
            return;
        }
        if self.game.sprite(k).main_delay() == 0 {
            self.game.set_sprite_velocity_x(k, 1);
            self.game.set_sprite_velocity_y(k, 1);
            if self.runtime.check_tile_collision(self.game, k) != 0 {
                self.game.set_sprite_state(k, 0);
                return;
            }
            self.game.set_sprite_scratch_e(k, 0);
            self.runtime.queue_sfx2(self.game, k, 0x15);
            self.runtime.spawn_poof_garnish(self.game, k);
            self.game.set_sprite_aux2_delay(k, 8);
            self.game.set_sprite_main_delay(k, 64);
            self.game.set_sprite_velocity_y(k, 0);
            self.game.set_sprite_velocity_x(k, 0)
        }
        self.runtime.prep_cel(self.game, k);
    }

    pub fn kyameron_draw(&mut self, k: usize) {
        const FLAGS: [u8; 12] = [0x40, 0, 0, 0, 0, 0, 0, 0, 0, 0x40, 0xc0, 0x80];
        const D: [DrawPiece; 28] = [
            (1, 8, 0x00b4, 0),
            (7, 8, 0x00b5, 0),
            (4, -3, 0x0086, 0),
            (0, -13, 0x80a2, 2),
            (2, 8, 0x00b4, 0),
            (6, 8, 0x00b5, 0),
            (4, -6, 0x0096, 0),
            (0, -20, 0x00a2, 2),
            (4, -1, 0x0096, 0),
            (0, -27, 0x00a2, 2),
            (0, -27, 0x00a2, 2),
            (0, -27, 0x00a2, 2),
            (-6, -6, 0x01df, 0),
            (14, -6, 0x41df, 0),
            (-6, 14, 0x81df, 0),
            (14, 14, 0xc1df, 0),
            (-6, -6, 0x0096, 0),
            (14, -6, 0x4096, 0),
            (-6, 14, 0x8096, 0),
            (14, 14, 0xc096, 0),
            (-4, -4, 0x018d, 0),
            (12, -4, 0x418d, 0),
            (-4, 12, 0x818d, 0),
            (12, 12, 0xc18d, 0),
            (0, 0, 0x018d, 0),
            (8, 0, 0x418d, 0),
            (0, 8, 0x818d, 0),
            (8, 8, 0xc18d, 0),
        ];
        let j = self.game.sprite(k).graphics() as usize;
        if j < 12 {
            let old = self.game.sprite(k).cel_flags();
            self.game.set_sprite_cel_flags(k, old & 0x3f | FLAGS[j]);
            self.runtime.draw_single_large(self.game, k);
            self.game.set_sprite_cel_flags(k, old)
        } else {
            let i = (j - 12) * 4;
            self.runtime.draw_multiple(self.game, k, &D[i..i + 4])
        }
    }

    pub fn sprite_9a_kyameron(&mut self, k: usize) {
        if self.game.sprite(k).ai_state() == 0 {
            self.runtime.prep_cel(self.game, k)
        } else {
            self.kyameron_draw(k)
        }
        if self.runtime.return_if_inactive(self.game, k)
            || self.runtime.return_if_recoiling(self.game, k)
        {
            return;
        }
        self.game.set_sprite_ignore_projectile(k, 1);
        let state = self.game.sprite(k).ai_state();
        let delay = self.game.sprite(k).main_delay();
        match state {
            0 => {
                if delay == 0 {
                    self.game.set_sprite_ai_state(k, 1);
                    let delay = (self.runtime.random(self.game) & 63) + 96;
                    self.game.set_sprite_main_delay(k, delay);
                    self.game
                        .set_sprite_x_low(k, self.game.sprite(k).scratch_a());
                    self.game
                        .set_sprite_x_high(k, self.game.sprite(k).scratch_b());
                    self.game
                        .set_sprite_y_low(k, self.game.sprite(k).scratch_c());
                    self.game
                        .set_sprite_y_high(k, self.game.sprite(k).head_direction());
                    self.game.set_sprite_subtype2(k, 5);
                    self.game.set_sprite_graphics(k, 8)
                }
            }
            1 => {
                if delay == 0 {
                    self.game.set_sprite_main_delay(k, 31);
                    self.game.set_sprite_ai_state(k, 2)
                }
                let s = self.game.sprite(k).subtype2().wrapping_sub(1);
                self.game.set_sprite_subtype2(k, s);
                if (s as i8) < 0 {
                    self.game.set_sprite_subtype2(k, 5);
                    self.game.set_sprite_graphics(
                        k,
                        self.game.sprite(k).graphics().wrapping_add(1) & 3 | 8,
                    )
                }
            }
            2 => {
                const G: [i8; 8] = [4, 7, 14, 13, 12, 6, 6, 5];
                const X: [i8; 4] = [32, -32, 32, -32];
                const Y: [i8; 4] = [32, 32, -32, -32];
                if delay == 0 {
                    self.game.set_sprite_ai_state(k, 3);
                    let j = (self.runtime.is_below_link(self.game, k) * 2
                        + self.runtime.is_right_of_link(self.game, k))
                        as usize;
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityX, X[j]);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityY, Y[j])
                } else {
                    if delay == 7 {
                        self.set_sprite_y(k, self.sprite_y(k).wrapping_sub(29))
                    }
                    self.game.set_sprite_signed_field(
                        k,
                        SpriteField::Graphics,
                        G[(delay >> 2) as usize],
                    )
                }
            }
            3 => {
                const G: [u8; 4] = [3, 2, 1, 0];
                self.game.set_sprite_ignore_projectile(k, 0);
                let mut disperse = self.runtime.check_damage_to_and_from_link(self.game, k);
                if !disperse {
                    self.runtime.move_xy(self.game, k);
                    let c = self.runtime.check_tile_collision(self.game, k);
                    if c & 3 != 0 {
                        self.game.set_sprite_signed_field(
                            k,
                            SpriteField::VelocityX,
                            self.game
                                .sprite(k)
                                .signed_field(SpriteField::VelocityX)
                                .wrapping_neg(),
                        );
                        self.game.set_sprite_animation_clock(
                            k,
                            self.game.sprite(k).animation_clock().wrapping_add(1),
                        )
                    }
                    if c & 12 != 0 {
                        self.game.set_sprite_signed_field(
                            k,
                            SpriteField::VelocityY,
                            self.game
                                .sprite(k)
                                .signed_field(SpriteField::VelocityY)
                                .wrapping_neg(),
                        );
                        self.game.set_sprite_animation_clock(
                            k,
                            self.game.sprite(k).animation_clock().wrapping_add(1),
                        )
                    }
                    disperse = self.game.sprite(k).animation_clock() >= 3
                }
                if disperse {
                    self.game.set_sprite_ai_state(k, 4);
                    self.game.set_sprite_main_delay(k, 15);
                    self.runtime.queue_sfx2(self.game, k, 0x28)
                }
                let s = self.game.sprite(k).subtype2().wrapping_add(1);
                self.game.set_sprite_subtype2(k, s);
                self.game.set_sprite_graphics(k, G[(s >> 3 & 3) as usize]);
                if (k ^ self.game.get_u8(at::FRAME_COUNTER) as usize) & 7 == 0 {
                    let x = (self.runtime.random(self.game) & 15).wrapping_sub(4) as i8;
                    let y = (self.runtime.random(self.game) & 15).wrapping_sub(4) as i8;
                    self.runtime.spawn_sparkle(self.game, k, x, y)
                }
            }
            4 => {
                if delay == 0 {
                    self.game.set_sprite_animation_clock(k, 0);
                    self.game.set_sprite_ai_state(k, 0);
                    self.game.set_sprite_z(k, 0);
                    self.game.set_sprite_main_delay(k, 64)
                } else {
                    self.game.set_sprite_graphics(k, (delay >> 2) + 15)
                }
            }
            _ => {}
        }
    }

    pub fn sprite_99_pengator(&mut self, k: usize) {
        const BASE: [u8; 4] = [5, 0, 10, 15];
        let d = self.game.sprite(k).scratch_d() as usize;
        self.game
            .set_sprite_graphics(k, self.game.sprite(k).scratch_a() + BASE[d]);
        self.pengator_draw(k);
        if self.game.sprite(k).scratch_f() != 0 || self.game.sprite(k).wall_collision() & 15 != 0 {
            self.game.set_sprite_ai_state(k, 0);
            self.game.set_sprite_velocity_x(k, 0);
            self.game.set_sprite_velocity_y(k, 0)
        }
        if self.runtime.return_if_inactive(self.game, k)
            || self.runtime.return_if_recoiling(self.game, k)
        {
            return;
        }
        self.runtime.check_damage_to_and_from_link(self.game, k);
        self.runtime.move_xyz(self.game, k);
        self.game.set_sprite_signed_field(
            k,
            SpriteField::VelocityZ,
            self.game
                .sprite(k)
                .signed_field(SpriteField::VelocityZ)
                .wrapping_sub(2),
        );
        if self.game.sprite(k).signed_field(SpriteField::Z) < 0 {
            self.game.set_sprite_velocity_z(k, 0);
            self.game.set_sprite_z(k, 0)
        }
        self.runtime.check_tile_collision(self.game, k);
        match self.game.sprite(k).ai_state() {
            0 => {
                let d = self.runtime.direction_to_face_link(self.game, k);
                self.game.set_sprite_scratch_d(k, d);
                self.game.set_sprite_ai_state(k, 1)
            }
            1 => {
                if (k ^ self.game.get_u8(at::FRAME_COUNTER) as usize) & 3 == 0 {
                    const V: [i8; 6] = [1, -1, 0, 0, 1, -1];
                    const XT: [i8; 4] = [16, -16, 0, 0];
                    const YT: [i8; 4] = [0, 0, 16, -16];
                    let d = self.game.sprite(k).scratch_d() as usize;
                    let mut changed = false;
                    let x = self.game.sprite(k).signed_field(SpriteField::VelocityX);
                    if x != XT[d] {
                        self.game.set_sprite_signed_field(
                            k,
                            SpriteField::VelocityX,
                            x.wrapping_add(V[d]),
                        );
                        changed = true
                    }
                    let y = self.game.sprite(k).signed_field(SpriteField::VelocityY);
                    if y != YT[d] {
                        self.game.set_sprite_signed_field(
                            k,
                            SpriteField::VelocityY,
                            y.wrapping_add(V[d + 2]),
                        );
                        changed = true
                    }
                    if !changed {
                        self.game.set_sprite_main_delay(k, 15);
                        self.game.set_sprite_ai_state(k, 2)
                    }
                }
                self.game
                    .set_sprite_scratch_a(k, (self.game.get_u8(at::FRAME_COUNTER) & 4) >> 2)
            }
            2 => {
                const J: [u8; 4] = [4, 4, 3, 2];
                let delay = self.game.sprite(k).main_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(k, 3)
                } else if delay == 5 {
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityZ, 24)
                }
                self.game.set_sprite_scratch_a(k, J[(delay >> 2) as usize])
            }
            3 if (k ^ self.game.get_u8(at::FRAME_COUNTER) as usize) & 7 == 0
                && self.game.sprite(k).z() == 0 =>
            {
                const GX: [i8; 8] = [4, 4, 4, 4, 0, 4, 8, 12];
                const GY: [i8; 8] = [8, 10, 12, 14, 12, 12, 12, 12];
                let d = self.game.sprite(k).scratch_d();
                let ix = (self.runtime.random(self.game) & 3) as usize + usize::from(d >= 2) * 4;
                let iy = (self.runtime.random(self.game) & 3) as usize + usize::from(d >= 2) * 4;
                self.runtime
                    .spawn_sparkle_limited(self.game, k, GX[ix], GY[iy])
            }
            _ => {}
        }
    }

    pub fn sprite_ab_crystal_maiden(&mut self, k: usize) {
        self.game.set_u16(
            at::CUR_SPRITE_X,
            self.game
                .get_u16(at::CUR_SPRITE_X)
                .wrapping_sub(self.game.get_u16(at::DUNG_FLOOR_X_OFFS)),
        );
        self.game.set_u16(
            at::CUR_SPRITE_Y,
            self.game
                .get_u16(at::CUR_SPRITE_Y)
                .wrapping_sub(self.game.get_u16(at::DUNG_FLOOR_Y_OFFS)),
        );
        if self.game.sprite(k).ai_state() >= 3 {
            self.runtime.crystal_maiden_draw(self.game, k)
        }
        self.game.set_u8(at::POLYHEDRAL_ACTIVE, 1);
        if self.game.get_u8(at::INTRO_DID_RUN_STEP) == 0 {
            self.crystal_maiden_run_cutscene(k);
            self.game.set_u8(at::INTRO_DID_RUN_STEP, 1)
        }
    }

    pub fn sprite_ba_whirlpool(&mut self, k: usize) {
        const FLAGS: [u8; 4] = [0, 0x40, 0xc0, 0x80];
        let screen = self.game.get_u8(at::OVERWORLD_SCREEN_INDEX);
        if screen == 0x1b {
            self.runtime.prep_cel(self.game, k);
            if self.runtime.return_if_inactive(self.game, k) {
                return;
            }
            let x = self
                .game
                .get_u16(at::CUR_SPRITE_X)
                .wrapping_sub(self.game.get_u16(at::LINK_X_COORD))
                .wrapping_add(0x40);
            let y = self
                .game
                .get_u16(at::CUR_SPRITE_Y)
                .wrapping_sub(self.game.get_u16(at::LINK_Y_COORD))
                .wrapping_add(0xf);
            if x < 0x51 && y < 0x12 {
                self.game.set_u8(at::SUBMODULE_INDEX, 35);
                self.game.set_u8(at::LINK_TRIGGERED_BY_WHIRLPOOL_SPRITE, 1);
                self.game.set_u8(at::SUBSUBMODULE_INDEX, 0);
                self.game.set_u8(at::LINK_ACTUAL_VEL_Y, 0);
                self.game.set_u8(at::LINK_ACTUAL_VEL_X, 0);
                self.game.set_u8(at::LINK_PLAYER_HANDLER_STATE, 20);
                self.game.set_u8(
                    at::LAST_LIGHT_VS_DARK_WORLD,
                    self.game.get_u8(at::OVERWORLD_SCREEN_INDEX) & 0x40,
                )
            }
        } else {
            self.game.set_sprite_cel_flags(
                k,
                self.game.sprite(k).cel_flags() & 0x3f
                    | FLAGS[(self.game.get_u8(at::FRAME_COUNTER) >> 3 & 3) as usize],
            );
            self.runtime.allocate_cel_region_b(self.game, 4);
            self.game.set_u16(
                at::CUR_SPRITE_X,
                self.game.get_u16(at::CUR_SPRITE_X).wrapping_sub(5),
            );
            self.runtime.draw_single_large(self.game, k);
            if self.runtime.return_if_inactive(self.game, k) {
                return;
            }
            if self.runtime.check_damage_same_layer(self.game, k) {
                if self.game.sprite(k).scratch_a() == 0 {
                    self.game.set_u8(at::SUBMODULE_INDEX, 46);
                    self.game.set_u8(at::SUBSUBMODULE_INDEX, 0)
                }
            } else {
                self.game.set_sprite_scratch_a(k, 0)
            }
        }
    }

    pub fn sprite_ac_apple(&mut self, k: usize) {
        if self.game.sprite(k).ai_state() != 0 {
            self.sprite_apple(k);
        } else if self.game.sprite(k).scratch_e() == 0 {
            self.game.set_sprite_state(k, 0);
            // The dynamic spawn itself is owned by the shared sprite allocator.
            // C executes `(random & 3) + 2`, then a do/while, hence 3..=6 calls.
            let mut n = (self.runtime.random(self.game) & 3) + 3;
            while n != 0 {
                self.spawn_apple(k);
                n -= 1;
            }
        }
    }

    pub fn spawn_apple(&mut self, k: usize) {
        let Some((j, x, y, _)) = self.runtime.spawn_dynamic(self.game, k, 0xac) else {
            return;
        };
        self.set_sprite_x(j, x);
        self.set_sprite_y(j, y);
        self.game.set_sprite_ai_state(j, 1);
        self.game.set_sprite_scratch_a(j, 255);
        self.game.set_sprite_z(j, 8);
        self.game
            .set_sprite_signed_field(j, SpriteField::VelocityZ, 22);
        let target_x = (x & !0xff) | self.runtime.random(self.game) as u16;
        let target_y = (y & !0xff) | self.runtime.random(self.game) as u16;
        let (yv, xv) = self
            .runtime
            .project_speed(self.game, k, target_x, target_y, 10);
        self.game
            .set_sprite_signed_field(j, SpriteField::VelocityX, xv);
        self.game
            .set_sprite_signed_field(j, SpriteField::VelocityY, yv);
    }

    pub fn sprite_apple(&mut self, k: usize) {
        let a = self.game.sprite(k).scratch_a();
        if a >= 16 || self.game.get_u8(at::FRAME_COUNTER) & 2 != 0 {
            self.runtime.draw_single_large(self.game, k);
        }
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        if a == 0 {
            self.game.set_sprite_state(k, 0);
            return;
        }
        self.runtime.move_xyz(self.game, k);
        if self.runtime.check_damage_to_link(self.game, k) {
            self.runtime.queue_sfx3(self.game, k, 0x0b);
            self.game.add_amount(Amount::HealthRefill, 8);
            self.game.set_sprite_state(k, 0);
            return;
        }
        if self.game.get_u8(at::FRAME_COUNTER) & 1 == 0 {
            self.game.set_sprite_scratch_a(k, a.wrapping_sub(1));
        }
        if self.game.sprite(k).z().wrapping_sub(1) as i8 >= 0 {
            self.game
                .set_sprite_velocity_z(k, self.game.sprite(k).velocity_z().wrapping_sub(1));
            return;
        }
        self.game.set_sprite_z(k, 0);
        let zv = self.game.sprite(k).signed_field(SpriteField::VelocityZ);
        let rebound = if zv < 0 {
            (zv.wrapping_neg() as u8) >> 1
        } else {
            0
        };
        self.game.set_sprite_velocity_z(k, rebound);
        self.game.sprite_mut(k).approach_velocity(0, 0);
    }

    pub fn shop_item_check_for_a_press(&mut self, k: usize) -> bool {
        self.game.get_u8(at::BUTTONS_PRESSED_2) & 0x80 != 0
            && self.runtime.check_damage_same_layer(self.game, k)
    }

    pub fn shop_item_play_beep(&mut self, k: usize) {
        self.runtime.queue_sfx2(self.game, k, 0x3c);
    }

    pub fn shop_item_handle_receipt(&mut self, k: usize, item: u8) {
        const MESSAGES: [u16; 7] = [0x168, 0x167, 0x167, 0x16c, 0x169, 0x16a, 0x16b];
        self.runtime.link_receive_item(self.game, item);
        let j = self.game.sprite(k).subtype2();
        if j >= 7 {
            self.runtime
                .show_message(self.game, MESSAGES[(j - 7) as usize]);
            self.runtime.rapid_terminate_receive_item(self.game);
        }
    }

    pub fn sprite_bb_shopkeeper(&mut self, k: usize) {
        match self.game.sprite(k).subtype2() {
            0 => self.shopkeeper_standard_clerk(k),
            1 => self.chest_game_guy(k),
            2 => self.nice_thief_with_gift(k),
            3 => self.mini_chest_game_guy(k),
            4 => self.lost_woods_chest_game_guy(k),
            5 | 6 => self.nice_thief_under_rock(k),
            7 => self.shop_item_red_potion150(k),
            8 => self.shop_item_fighter_shield(k),
            9 => self.shop_item_fire_shield(k),
            10 => self.shop_item_heart(k),
            11 => self.shop_item_arrows(k),
            12 => self.shop_item_bombs(k),
            13 => self.shop_item_bee(k),
            _ => {}
        }
    }

    pub fn shop_item_make_shields_deflect(&mut self, k: usize) {
        self.game.set_sprite_ignore_projectile(k, 0);
        self.game.set_sprite_flags(k, 8);
        self.game.set_sprite_deflection_bits(k, 4);
        self.game.set_sprite_flags4(k, 0x1c);
        self.runtime.check_damage_from_link(self.game, k);
        self.game.set_sprite_flags4(k, 0x0a);
    }

    pub fn sprite_draw_shop_item(&mut self, k: usize) {
        const D: [DrawPiece; 35] = [
            (-4, 16, 0x0231, 0),
            (4, 16, 0x0213, 0),
            (12, 16, 0x0230, 0),
            (0, 0, 0x02c0, 2),
            (0, 11, 0x036c, 2),
            (0, 16, 0x0213, 0),
            (0, 16, 0x0213, 0),
            (8, 16, 0x0230, 0),
            (0, 0, 0x04ce, 2),
            (4, 12, 0x0338, 0),
            (-4, 16, 0x0213, 0),
            (4, 16, 0x0230, 0),
            (12, 16, 0x0230, 0),
            (0, 0, 0x08cc, 2),
            (4, 12, 0x0338, 0),
            (0, 16, 0x0231, 0),
            (0, 16, 0x0231, 0),
            (8, 16, 0x0230, 0),
            (4, 8, 0x0329, 0),
            (4, 11, 0x0338, 0),
            (-4, 16, 0x0203, 0),
            (-4, 16, 0x0203, 0),
            (4, 16, 0x0230, 0),
            (0, 0, 0x04c4, 2),
            (0, 11, 0x0338, 0),
            (0, 16, 0x0213, 0),
            (0, 16, 0x0213, 0),
            (8, 16, 0x0230, 0),
            (0, 0, 0x04e8, 2),
            (0, 11, 0x036c, 2),
            (0, 16, 0x0231, 0),
            (0, 16, 0x0231, 0),
            (8, 16, 0x0230, 0),
            (4, 8, 0x0ff4, 0),
            (4, 11, 0x0338, 0),
        ];
        let i = self.game.sprite(k).subtype2().wrapping_sub(7) as usize * 5;
        self.runtime.allocate_cel_defer_to_player(self.game, k);
        self.runtime.draw_multiple(self.game, k, &D[i..i + 5]);
    }

    fn reject_purchase(&mut self, k: usize, message: u16) {
        self.runtime.show_message(self.game, message);
        self.shop_item_play_beep(k);
    }

    pub fn shop_item_fighter_shield(&mut self, k: usize) {
        self.sprite_draw_shop_item(k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        self.runtime.behave_as_barrier(self.game, k);
        self.shop_item_make_shields_deflect(k);
        if self.shop_item_check_for_a_press(k) {
            if self.game.get_u8(at::LINK_SHIELD_TYPE) != 0 {
                self.reject_purchase(k, 0x166);
                return;
            }
            if !self.shop_item_handle_cost(50) {
                self.reject_purchase(k, 0x17c);
                return;
            }
            self.game.set_sprite_state(k, 0);
            self.shop_item_handle_receipt(k, 4);
        }
        self.game.set_sprite_flags4(k, 0x1c);
    }

    pub fn shop_item_fire_shield(&mut self, k: usize) {
        self.sprite_draw_shop_item(k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        self.runtime.behave_as_barrier(self.game, k);
        self.shop_item_make_shields_deflect(k);
        if self.shop_item_check_for_a_press(k) {
            if self.game.get_u8(at::LINK_SHIELD_TYPE) >= 2 {
                self.reject_purchase(k, 0x166);
                return;
            }
            if !self.shop_item_handle_cost(500) {
                self.reject_purchase(k, 0x17c);
                return;
            }
            self.game.set_sprite_state(k, 0);
            self.shop_item_handle_receipt(k, 5);
        }
        self.game.set_sprite_flags4(k, 0x1c);
    }

    pub fn shop_item_heart(&mut self, k: usize) {
        self.sprite_draw_shop_item(k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        self.runtime.behave_as_barrier(self.game, k);
        if self.shop_item_check_for_a_press(k) {
            if self.game.amount(Amount::Health) == self.game.amount(Amount::MaxHealth) {
                self.shop_item_play_beep(k);
            } else if self.shop_item_handle_cost(10) {
                self.game.set_sprite_state(k, 0);
                self.shop_item_handle_receipt(k, 0x42);
            } else {
                self.reject_purchase(k, 0x17c);
            }
        }
    }

    pub fn shop_item_arrows(&mut self, k: usize) {
        self.sprite_draw_shop_item(k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        self.runtime.behave_as_barrier(self.game, k);
        if self.shop_item_check_for_a_press(k) {
            if self.game.amount(Amount::Arrows) == self.game.arrow_limit() {
                self.runtime.show_solicited_message(self.game, k, 0x16e);
                self.shop_item_play_beep(k);
            } else if self.shop_item_handle_cost(30) {
                self.game.set_sprite_state(k, 0);
                self.shop_item_handle_receipt(k, 0x44);
            } else {
                self.reject_purchase(k, 0x17c);
            }
        }
    }

    pub fn shop_item_bombs(&mut self, k: usize) {
        self.sprite_draw_shop_item(k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        self.runtime.behave_as_barrier(self.game, k);
        if self.shop_item_check_for_a_press(k) {
            if self.game.amount(Amount::Bombs) == self.game.bomb_limit() {
                self.runtime.show_solicited_message(self.game, k, 0x16e);
                self.shop_item_play_beep(k);
            } else if self.shop_item_handle_cost(50) {
                self.game.set_sprite_state(k, 0);
                self.shop_item_handle_receipt(k, 0x31);
            } else {
                self.reject_purchase(k, 0x17c);
            }
        }
    }

    pub fn shop_item_bee(&mut self, k: usize) {
        self.sprite_draw_shop_item(k);
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        self.runtime.behave_as_barrier(self.game, k);
        if self.shop_item_check_for_a_press(k) {
            if self.sprite_find_empty_bottle() < 0 {
                self.runtime.show_solicited_message(self.game, k, 0x16d);
                self.shop_item_play_beep(k);
            } else if self.shop_item_handle_cost(10) {
                self.game.set_sprite_state(k, 0);
                self.shop_item_handle_receipt(k, 0x0e);
            } else {
                self.reject_purchase(k, 0x17c);
            }
        }
    }

    pub fn somaria_platform_locate_path(&mut self, k: usize) {
        loop {
            let tile = self.somaria_platform_and_pipe_check_tile(k);
            self.game.set_sprite_scratch_e(k, tile);
            if (0xb0..0xbf).contains(&tile) {
                break;
            }
            self.set_sprite_x(k, self.sprite_x(k).wrapping_add(8));
            self.set_sprite_y(k, self.sprite_y(k).wrapping_add(8));
        }
        self.game
            .set_sprite_x_low(k, (self.game.sprite(k).x_low() & !7).wrapping_add(4));
        self.game
            .set_sprite_y_low(k, (self.game.sprite(k).y_low() & !7).wrapping_add(4));
        self.game
            .set_sprite_head_direction(k, self.game.sprite(k).scratch_d());
        self.somaria_platform_and_pipe_handle_movement(k);
        self.game.set_sprite_ignore_projectile(
            k,
            self.game.sprite(k).ignore_projectile().wrapping_add(1),
        );
        self.game.set_u8(at::PLAYER_ON_SOMARIA_PLATFORM, 0);
        self.game.set_sprite_aux4_delay(k, 14);
        self.game
            .set_sprite_graphics(k, self.game.sprite(k).graphics().wrapping_add(1));
    }

    pub fn sprite_ed_somaria_platform(&mut self, k: usize) {
        match self.game.sprite(k).graphics() {
            0 => {
                self.somaria_platform_locate_path(k);
                if let Some(j) = self.runtime.spawn_superficial_bomb_blast(self.game, k) {
                    self.set_sprite_x(j, self.sprite_x(j).wrapping_sub(8));
                    self.set_sprite_y(j, self.sprite_y(j).wrapping_sub(8));
                }
            }
            1 => {
                const DX: [i8; 8] = [0, 0, -1, 1, -1, 1, 1, -1];
                const DY: [i8; 8] = [-1, 1, 0, 0, -1, 1, -1, 1];
                self.somaria_platform_draw(k);
                if self.runtime.return_if_inactive(self.game, k) {
                    return;
                }
                let no_drag = self.game.get_u16(at::DRAG_PLAYER_X) == 0
                    && self.game.get_u16(at::DRAG_PLAYER_Y) == 0;
                if no_drag
                    && (self.game.get_u8(at::PLAYER_NEAR_PIT_STATE).wrapping_sub(2) as i8) < 0
                    && self.runtime.check_damage_ignore_layer(self.game, k)
                {
                    self.game.set_sprite_scratch_c(k, 1);
                    self.runtime.link_cancel_dash(self.game);
                    let state = self.game.get_u8(at::LINK_PLAYER_HANDLER_STATE);
                    if state != 19 && state != 3 {
                        if self.game.sprite(k).ai_state() != 0 {
                            self.somaria_platform_and_pipe_handle_movement(k);
                            return;
                        }
                        self.game.set_sprite_scratch_a(
                            k,
                            self.game.sprite(k).scratch_a().wrapping_add(1),
                        );
                        self.game.set_u8(at::PLAYER_ON_SOMARIA_PLATFORM, 2);
                        if self.game.sprite(k).scratch_a() & 7 == 0 {
                            let tile = self.somaria_platform_and_pipe_check_tile(k);
                            if tile != self.game.sprite(k).scratch_e() {
                                self.game.set_sprite_scratch_e(k, tile);
                                self.game
                                    .set_sprite_head_direction(k, self.game.sprite(k).scratch_d());
                                self.somaria_platform_and_pipe_handle_movement(k);
                                self.somaria_platform_handle_drag(k);
                            }
                        }
                        if self.game.get_u8(at::DUNGEON_ROOM_INDEX) != 36 {
                            let d = self.game.sprite(k).scratch_d() as usize;
                            self.game.set_u16(
                                at::DRAG_PLAYER_X,
                                self.game
                                    .get_u16(at::DRAG_PLAYER_X)
                                    .wrapping_add_signed(DX[d] as i16),
                            );
                            self.game.set_u16(
                                at::DRAG_PLAYER_Y,
                                self.game
                                    .get_u16(at::DRAG_PLAYER_Y)
                                    .wrapping_add_signed(DY[d] as i16),
                            );
                            self.runtime.move_xy(self.game, k);
                            self.somaria_platform_drag_link(k);
                        } else {
                            self.game.set_u8(at::PLAYER_ON_SOMARIA_PLATFORM, 1);
                        }
                        return;
                    }
                }
                if self.game.sprite(k).scratch_c() != 0 {
                    self.game.set_u8(at::PLAYER_ON_SOMARIA_PLATFORM, 0);
                    self.game.set_sprite_scratch_c(k, 0);
                }
            }
            _ => {}
        }
    }

    pub fn somaria_platform_and_pipe_handle_movement(&mut self, k: usize) {
        const XV: [i8; 8] = [0, 0, -16, 16, -16, 16, 16, -16];
        const YV: [i8; 8] = [-16, 16, 0, 0, -16, 16, -16, 16];
        self.somaria_platform_handle_junctions(k);
        let d = self.game.sprite(k).scratch_d() as usize;
        self.game
            .set_sprite_signed_field(k, SpriteField::VelocityX, XV[d]);
        self.game
            .set_sprite_signed_field(k, SpriteField::VelocityY, YV[d]);
    }

    pub fn somaria_platform_and_pipe_check_tile(&mut self, k: usize) -> u8 {
        let mut x = self.sprite_x(k);
        let y = self.sprite_y(k);
        self.runtime.get_tile_attribute(self.game, &mut x, y)
    }

    pub fn somaria_platform_draw(&mut self, k: usize) {
        const D: [DrawPiece; 16] = [
            (-16, -16, 0x00ac, 2),
            (0, -16, 0x40ac, 2),
            (-16, 0, 0x80ac, 2),
            (0, 0, 0xc0ac, 2),
            (-13, -13, 0x00ac, 2),
            (-3, -13, 0x40ac, 2),
            (-13, -3, 0x80ac, 2),
            (-3, -3, 0xc0ac, 2),
            (-10, -10, 0x00ac, 2),
            (-6, -10, 0x40ac, 2),
            (-10, -6, 0x80ac, 2),
            (-6, -6, 0xc0ac, 2),
            (-8, -8, 0x00ac, 2),
            (-8, -8, 0x40ac, 2),
            (-8, -8, 0x80ac, 2),
            (-8, -8, 0xc0ac, 2),
        ];
        self.runtime.allocate_cel_region_b(self.game, 0x10);
        let i = (self.game.sprite(k).aux4_delay() & 12) as usize;
        self.runtime.draw_multiple(self.game, k, &D[i..i + 4]);
    }

    pub fn somaria_platform_handle_junctions(&mut self, k: usize) {
        let e = self.game.sprite(k).scratch_e();
        let mut d = self.game.sprite(k).scratch_d();
        let keys = self.game.get_u8(at::BUTTONS_HELD);
        let mut ai = 0;
        match e {
            0xb2 | 0xb5 => d ^= 3,
            0xb3 | 0xb4 => d ^= 2,
            0xb6 => {
                const MASK: [u8; 4] = [4, 8, 1, 2];
                ai = 1;
                if keys & MASK[d as usize] != 0 {
                    ai = 0;
                    d ^= 1;
                }
                self.game.set_u8(at::LINK_VISIBILITY_STATUS, 0);
                self.game.set_u8(at::PLAYER_ON_SOMARIA_PLATFORM, 1);
            }
            0xb7..=0xbb => {
                const MASKS: [[u8; 4]; 5] = [
                    [3, 7, 6, 5],
                    [11, 3, 10, 9],
                    [9, 5, 12, 13],
                    [10, 6, 14, 12],
                    [11, 7, 14, 13],
                ];
                let t = keys & MASKS[(e - 0xb7) as usize][d as usize];
                if t & 8 != 0 {
                    d = 0
                } else if t & 4 != 0 {
                    d = 1
                } else if t & 2 != 0 {
                    d = 2
                } else if t & 1 != 0 {
                    d = 3
                } else if e == 0xb7 && d == 0 {
                    d = 2
                } else if e == 0xb8 && d == 1 {
                    d = 2
                } else if e == 0xb9 && d == 2 {
                    d = 0
                } else if e == 0xba && d == 3 {
                    d = 0
                }
            }
            0xbc => {
                const MASK: [u8; 4] = [12, 12, 3, 3];
                ai = 1;
                let t = keys & MASK[d as usize];
                if t != 0 {
                    d = if t & 8 != 0 {
                        0
                    } else if t & 4 != 0 {
                        1
                    } else if t & 2 != 0 {
                        2
                    } else {
                        3
                    };
                    ai = 0;
                }
                self.game.set_u8(at::PLAYER_ON_SOMARIA_PLATFORM, 1);
            }
            0xbe => {
                d ^= 1;
                self.game.set_u8(at::LINK_VISIBILITY_STATUS, 0);
                self.game.set_u8(at::PLAYER_ON_SOMARIA_PLATFORM, 1);
            }
            _ => return,
        }
        self.game.set_sprite_scratch_d(k, d);
        self.game.set_sprite_ai_state(k, ai);
    }

    pub fn somaria_platform_handle_drag_x(&mut self, k: usize) {
        if (self.game.sprite(k).scratch_d() ^ self.game.sprite(k).head_direction()) & 2 != 0 {
            let old = self.game.sprite(k).x_low();
            let x = (old & !7).wrapping_add(4);
            let t = x.wrapping_sub(old);
            if t != 0 {
                self.game
                    .set_u16(at::DRAG_PLAYER_X, (t as i8 as i16) as u16);
                self.game.set_sprite_x_low(k, x);
            }
        }
    }
    pub fn somaria_platform_handle_drag_y(&mut self, k: usize) {
        if (self.game.sprite(k).scratch_d() ^ self.game.sprite(k).head_direction()) & 2 != 0 {
            let old = self.game.sprite(k).y_low();
            let y = (old & !7).wrapping_add(4);
            let t = y.wrapping_sub(old);
            if t != 0 {
                self.game
                    .set_u16(at::DRAG_PLAYER_Y, (t as i8 as i16) as u16);
                self.game.set_sprite_y_low(k, y);
            }
        }
    }
    pub fn somaria_platform_handle_drag(&mut self, k: usize) {
        self.somaria_platform_handle_drag_x(k);
        self.somaria_platform_handle_drag_y(k);
    }

    pub fn somaria_platform_drag_link(&mut self, _k: usize) {
        let x = self
            .game
            .get_u16(at::CUR_SPRITE_X)
            .wrapping_sub(8)
            .wrapping_sub(self.game.get_u16(at::LINK_X_COORD));
        if x != 0 {
            let d = if x & 0x8000 != 0 { -1 } else { 1 };
            self.game.set_u16(
                at::DRAG_PLAYER_X,
                self.game
                    .get_u16(at::DRAG_PLAYER_X)
                    .wrapping_add_signed(d as i16),
            );
        }
        let y = self
            .game
            .get_u16(at::CUR_SPRITE_Y)
            .wrapping_sub(16)
            .wrapping_sub(self.game.get_u16(at::LINK_Y_COORD));
        if y != 0 {
            let d = if y & 0x8000 != 0 { -1 } else { 1 };
            self.game.set_u16(
                at::DRAG_PLAYER_Y,
                self.game
                    .get_u16(at::DRAG_PLAYER_Y)
                    .wrapping_add_signed(d as i16),
            );
        }
    }

    pub fn sprite_ae_pipe_down(&mut self, k: usize) {
        const DIRS: [u8; 4] = [8, 4, 2, 1];
        if self.runtime.return_if_inactive(self.game, k) {
            return;
        }
        match self.game.sprite(k).graphics() {
            0 => {
                self.game.set_u8(at::ALT_SPRITE_SPAWNED_FLAG, 0xff);
                self.game
                    .set_sprite_scratch_d(k, self.game.sprite(k).kind().wrapping_sub(0xae));
                self.somaria_platform_locate_path(k);
            }
            1 => {
                let mut tile = self.somaria_platform_and_pipe_check_tile(k);
                if tile == 0xbe {
                    self.game
                        .set_sprite_graphics(k, self.game.sprite(k).graphics().wrapping_add(1));
                    tile = self.game.sprite(k).scratch_d() ^ 1;
                    self.game.set_sprite_scratch_d(k, tile);
                }
                self.game.set_sprite_scratch_e(k, tile);
                self.game
                    .set_sprite_head_direction(k, self.game.sprite(k).scratch_d());
                self.somaria_platform_and_pipe_handle_movement(k);
                self.runtime.move_xy(self.game, k);
            }
            2 => {
                if self.game.get_u8(at::ALT_SPRITE_SPAWNED_FLAG) == 0xff
                    && self.runtime.check_damage_ignore_layer(self.game, k)
                {
                    if !self.runtime.pipe_validate_entry(self.game) {
                        self.game
                            .set_sprite_graphics(k, self.game.sprite(k).graphics().wrapping_add(1));
                        self.game.set_sprite_aux1_delay(k, 4);
                        self.runtime.link_reset_properties_a(self.game);
                        self.game.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, 1);
                        self.game.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 1);
                        self.game.set_u8(at::ALT_SPRITE_SPAWNED_FLAG, k as u8);
                    } else {
                        self.runtime.halt_all_movement(self.game);
                    }
                }
            }
            3 => {
                if self.game.sprite(k).aux1_delay() == 0 {
                    self.game
                        .set_sprite_graphics(k, self.game.sprite(k).graphics().wrapping_add(1));
                    self.game.set_u8(at::LINK_VISIBILITY_STATUS, 12);
                } else {
                    self.game.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, 1);
                    self.game.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 1);
                    let d = self.game.sprite(k).scratch_d() as usize;
                    self.pipe_handle_player_movement(DIRS[d]);
                }
            }
            4 => {
                self.game.set_sprite_subtype2(k, 3);
                let lx = self.game.get_u16(at::LINK_X_COORD);
                let ly = self.game.get_u16(at::LINK_Y_COORD);
                let [xl, xh] = lx.to_le_bytes();
                let [yl, yh] = ly.to_le_bytes();
                self.game.set_u8(at::LINK_X_COORD_SAFE_RETURN_LO, xl);
                self.game.set_u8(at::LINK_X_COORD_SAFE_RETURN_HI, xh);
                self.game.set_u8(at::LINK_Y_COORD_SAFE_RETURN_LO, yl);
                self.game.set_u8(at::LINK_Y_COORD_SAFE_RETURN_HI, yh);
                loop {
                    self.game
                        .set_sprite_scratch_a(k, self.game.sprite(k).scratch_a().wrapping_add(1));
                    if self.game.sprite(k).scratch_a() & 7 == 0 {
                        let tile = self.somaria_platform_and_pipe_check_tile(k);
                        if (0xb2..0xb6).contains(&tile) {
                            self.runtime.queue_sfx2(self.game, k, 0x0b);
                        }
                        if tile != self.game.sprite(k).scratch_e() {
                            self.game.set_sprite_scratch_e(k, tile);
                            if tile == 0xbe {
                                self.game.set_sprite_graphics(
                                    k,
                                    self.game.sprite(k).graphics().wrapping_add(1),
                                );
                                self.game.set_sprite_aux1_delay(k, 24);
                            }
                            self.game
                                .set_sprite_head_direction(k, self.game.sprite(k).scratch_d());
                            self.somaria_platform_and_pipe_handle_movement(k);
                            self.somaria_platform_handle_drag(k);
                        }
                    }
                    self.runtime.move_xy(self.game, k);
                    let x = self.sprite_x(k).wrapping_sub(8);
                    let y = self.sprite_y(k).wrapping_sub(14);
                    let lx = self.game.get_u16(at::LINK_X_COORD);
                    let ly = self.game.get_u16(at::LINK_Y_COORD);
                    if x != lx {
                        self.game.set_u16(
                            at::LINK_X_COORD,
                            lx.wrapping_add(if x < lx { u16::MAX } else { 1 }),
                        );
                    }
                    if y != ly {
                        self.game.set_u16(
                            at::LINK_Y_COORD,
                            ly.wrapping_add(if y < ly { u16::MAX } else { 1 }),
                        );
                    }
                    let n = self.game.sprite(k).subtype2().wrapping_sub(1);
                    self.game.set_sprite_subtype2(k, n);
                    if n == 0 {
                        break;
                    }
                }
                self.game.set_u8(
                    at::LINK_X_VEL,
                    self.game
                        .get_u8(at::LINK_X_COORD)
                        .wrapping_sub(self.game.get_u8(at::LINK_X_COORD_SAFE_RETURN_LO)),
                );
                self.game.set_u8(
                    at::LINK_Y_VEL,
                    self.game
                        .get_u8(at::LINK_Y_COORD)
                        .wrapping_sub(self.game.get_u8(at::LINK_Y_COORD_SAFE_RETURN_LO)),
                );
                let d = self.game.sprite(k).scratch_d() as usize;
                self.game.set_u8(at::LINK_DIRECTION_LAST, DIRS[d]);
                self.runtime.link_handle_moving_animation(self.game);
                self.runtime.handle_indoor_camera_and_doors(self.game);
                self.runtime.link_cancel_dash(self.game);
            }
            5 => {
                if self.game.sprite(k).aux1_delay() == 0 {
                    self.game.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, 0);
                    self.game.set_u8(at::PLAYER_ON_SOMARIA_PLATFORM, 0);
                    self.game.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 0);
                    self.game.set_u8(at::LINK_VISIBILITY_STATUS, 0);
                    self.game.set_u8(at::LINK_X_VEL, 0);
                    self.game.set_u8(at::LINK_Y_VEL, 0);
                    self.game.set_u8(at::ALT_SPRITE_SPAWNED_FLAG, 0xff);
                    self.game.set_sprite_graphics(k, 2);
                } else {
                    let d = (self.game.sprite(k).scratch_d() ^ 1) as usize;
                    self.pipe_handle_player_movement(DIRS[d]);
                }
            }
            _ => {}
        }
    }

    pub fn pipe_handle_player_movement(&mut self, direction: u8) {
        self.game.set_u8(at::LINK_DIRECTION_LAST, direction);
        self.game.set_u8(at::LINK_DIRECTION, direction);
        self.runtime.link_handle_velocity(self.game);
        self.runtime.link_handle_moving_animation(self.game);
        self.runtime.handle_indoor_camera_and_doors(self.game);
    }

    pub fn faerie_handle_movement(&mut self, k: usize) {
        let frame = self.game.get_u8(at::FRAME_COUNTER);
        self.game.set_sprite_graphics(k, frame >> 3 & 1);
        if self.game.get_u8(at::PLAYER_IS_INDOORS) != 0 && self.game.sprite(k).aux1_delay() == 0 {
            if self.runtime.check_tile_collision(self.game, k) & 3 != 0 {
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
        self.runtime.move_xy(self.game, k);
        if frame & 63 == 0 {
            let x = (self.game.get_u16(at::LINK_X_COORD) & !0xff)
                .wrapping_add(self.runtime.random(self.game) as u16);
            let y = (self.game.get_u16(at::LINK_Y_COORD) & !0xff)
                .wrapping_add(self.runtime.random(self.game) as u16);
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
        self.runtime.move_z(self.game, k);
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
mod tests {
    use super::*;

    struct Rt;
    impl SpriteMainBank2bRuntime for Rt {}
    fn with_bank(f: impl FnOnce(&mut SpriteMainBank2b<'_, '_, Rt>)) {
        let mut bytes = crate::new_memory();
        let mut game = Game::new(&mut bytes);
        let mut rt = Rt;
        let mut bank = SpriteMainBank2b {
            game: &mut game,
            runtime: &mut rt,
        };
        f(&mut bank);
    }
    #[test]
    fn arrghus_phase_adds_only_low_byte_of_step() {
        with_bank(|b| {
            b.game.set_boss_orbit_phase(0x0800);
            b.game.set_boss_orbit_speed(0xa0);
            b.game.set_controller_x_low(5, 0xe0);
            b.arrghus_handle_puffs(0);
            assert_eq!(b.game.boss_orbit_phase(), 0x08a0);
        });
    }
    #[test]
    fn shop_cost_is_atomic_and_16_bit() {
        with_bank(|b| {
            b.game.set_u16(at::LINK_RUPEES_GOAL, 149);
            assert!(!b.shop_item_handle_cost(150));
            assert_eq!(b.game.get_u16(at::LINK_RUPEES_GOAL), 149);
            b.game.set_u16(at::LINK_RUPEES_GOAL, 150);
            assert!(b.shop_item_handle_cost(150));
            assert_eq!(b.game.get_u16(at::LINK_RUPEES_GOAL), 0);
        });
    }
    #[test]
    fn somaria_corner_preserves_c_xor_rules() {
        with_bank(|b| {
            b.game.set_sprite_scratch_d(0, 1);
            b.game.set_sprite_scratch_e(0, 0xb2);
            b.somaria_platform_and_pipe_handle_movement(0);
            assert_eq!(b.game.sprite(0).scratch_d(), 2);
            assert_eq!(b.game.sprite(0).signed_field(SpriteField::VelocityX), -16);
            assert_eq!(b.game.sprite(0).signed_field(SpriteField::VelocityY), 0);
        });
    }
    #[test]
    fn drag_alignment_uses_wrapping_byte_delta() {
        with_bank(|b| {
            b.game.set_sprite_scratch_d(0, 2);
            b.game.set_sprite_head_direction(0, 0);
            b.game.set_sprite_x_low(0, 7);
            b.somaria_platform_handle_drag_x(0);
            assert_eq!(b.game.sprite(0).x_low(), 4);
            assert_eq!(b.game.get_i8(at::DRAG_PLAYER_X), -3);
        });
    }
    #[test]
    fn old_man_entering_home_grants_mirror_and_starts_cutscene() {
        with_bank(|b| {
            b.game.set_sprite_subtype2(0, 1);
            b.sprite_ad_old_man(0);
            assert_eq!(b.game.sprite(0).ai_state(), 1);
            assert_eq!(b.game.world_state().starting_point, 1);
            assert_eq!(b.game.get_u8(at::FLAG_IS_LINK_IMMOBILIZED), 1);
            assert_eq!(b.game.sprite(0).signed_field(SpriteField::VelocityX), 8);
            assert_eq!(b.game.sprite(0).signed_field(SpriteField::VelocityY), 4);
        });
    }
    #[test]
    fn yellow_stalfos_first_tick_preserves_c_initialization() {
        with_bank(|b| {
            b.sprite_85_yellow_stalfos(0);
            assert_eq!(b.game.sprite(0).scratch_a(), 1);
            assert_eq!(b.game.sprite(0).scratch_c(), 10);
            assert_eq!(b.game.sprite(0).flags3(), 0x40);
            assert_eq!(b.game.sprite(0).head_direction(), 2);
        });
    }
    #[test]
    fn agahnim_direction_table_uses_signed_velocity_components() {
        with_bank(|b| {
            b.game.set_sprite_ai_state(0, 3);
            b.game.set_sprite_main_delay(0, 128);
            b.game
                .set_sprite_signed_field(0, SpriteField::VelocityX, -2);
            b.game
                .set_sprite_signed_field(0, SpriteField::VelocityY, -2);
            b.sprite_7a_agahnim(0);
            assert_eq!(b.game.sprite(0).scratch_d(), 0);
        });
    }
}
