//! How each kind of character starts out.

use super::*;

impl<R: CreaturesRuntime> Creatures<'_, '_, R> {
    pub fn sprite_prep_throwable_scenery(&mut self, _k: usize) {}

    pub fn sprite_prep_mantle(&mut self, k: usize) {
        self.game
            .set_sprite_y_low(k, self.game.sprite(k).y_low().wrapping_add(3));
        self.game
            .set_sprite_x_low(k, self.game.sprite(k).x_low().wrapping_add(8));
    }

    pub fn sprite_prep_switch(&mut self, k: usize) {
        if matches!(self.game.room().shown.to_le_bytes()[0], 0xce | 4 | 0x3f) {
            self.game.set_sprite_cel_flags(k, 0xd);
        }
    }
    pub fn sprite_prep_switch_facing_up(&mut self, _k: usize) {}
    pub fn sprite_prep_do_nothing_a(&mut self, _k: usize) {}

    pub(super) fn prep_dark_world_stats(
        &mut self,
        k: usize,
        damage: [u8; 2],
        health: [u8; 2],
        flags: Option<[u8; 2]>,
    ) {
        let i = usize::from(self.game.cast().in_second_world != 0);
        self.game.set_sprite_bump_damage(k, damage[i]);
        self.game.set_sprite_health(k, health[i]);
        if let Some(flags) = flags {
            self.game.set_sprite_flags5(k, flags[i]);
        }
    }
    pub fn sprite_prep_rat(&mut self, k: usize) {
        self.prep_dark_world_stats(k, [0, 5], [2, 8], None);
    }
    pub fn sprite_prep_keese(&mut self, k: usize) {
        self.prep_dark_world_stats(k, [0x80, 0x85], [1, 4], Some([0, 7]));
    }
    pub fn sprite_prep_rope(&mut self, k: usize) {
        self.prep_dark_world_stats(k, [1, 5], [4, 8], Some([1, 7]));
    }

    pub fn sprite_prep_pokey(&mut self, k: usize) {
        const XV: [i8; 4] = [16, -16, 16, -16];
        const YV: [i8; 4] = [16, 16, -16, -16];
        self.game.set_sprite_scratch_a(k, 3);
        self.game.set_sprite_scratch_b(k, 8);
        let i = usize::from(self.runtime.random_number(self.game) & 3);
        self.game.set_sprite_velocity_x(k, XV[i] as u8);
        self.game.set_sprite_velocity_y(k, YV[i] as u8);
    }
    pub fn sprite_prep_gibo(&mut self, k: usize) {
        self.game.set_sprite_z(k, 16);
        self.game.set_sprite_scratch_g(k, 8);
    }
    pub fn sprite_prep_octoballoon(&mut self, k: usize) {
        const D: [u8; 4] = [192, 208, 224, 240];
        self.game.set_sprite_main_delay(k, D[k & 3]);
    }
    pub fn sprite_prep_raven(&mut self, k: usize) {
        self.prep_dark_world_stats(k, [0x81, 0x88], [4, 8], Some([6, 2]));
        self.sprite_prep_vulture(k);
    }
    pub fn sprite_prep_vulture(&mut self, k: usize) {
        self.game.set_sprite_z(k, 0);
        self.game
            .set_sprite_scratch_a(k, (self.game.sprite(k).x_low() & 16) >> 4);
        self.game.set_sprite_subtype(k, 254);
    }
    pub fn sprite_prep_poe(&mut self, k: usize) {
        self.game.set_sprite_z(k, 12);
        self.game.set_sprite_subtype(k, 254);
    }
    pub fn sprite_prep_do_nothing_c(&mut self, _k: usize) {}
    pub fn sprite_prep_bomber(&mut self, k: usize) {
        self.game.set_sprite_z(k, 16);
        self.game.set_sprite_subtype(k, 254);
    }
    pub fn sprite_prep_zoro(&mut self, k: usize) {
        self.game
            .set_sprite_scratch_d(k, self.game.sprite(k).kind().wrapping_sub(0x9c) << 1);
        self.game
            .set_sprite_graphics(k, self.game.sprite(k).graphics().wrapping_sub(1));
    }
    pub fn sprite_prep_popo(&mut self, k: usize) {
        self.game.set_sprite_scratch_b(k, 7);
    }
    pub fn sprite_prep_popo2(&mut self, k: usize) {
        self.game.set_sprite_scratch_b(k, 15);
    }
    pub fn sprite_prep_statue(&mut self, k: usize) {
        self.game
            .set_sprite_y_low(k, self.game.sprite(k).y_low().wrapping_add(7));
    }
    pub fn sprite_prep_green_stalfos(&mut self, k: usize) {
        self.game.set_sprite_z(k, 9);
    }
    pub fn sprite_prep_water_lever(&mut self, k: usize) {
        self.game
            .set_sprite_y_low(k, self.game.sprite(k).y_low().wrapping_add(5));
    }
    pub fn sprite_prep_weak_guard(&mut self, k: usize) {
        let d = self.runtime.random_number(self.game) & 3;
        self.game.set_sprite_scratch_d(k, d);
        self.game.set_sprite_head_direction(k, d);
        self.game.set_sprite_main_delay(k, 16);
    }
    pub fn sprite_prep_wall_cannon(&mut self, k: usize) {
        let d = self.game.sprite(k).kind().wrapping_sub(0x66);
        self.game.set_sprite_scratch_d(k, d);
        self.game.set_sprite_scratch_a(k, d & 2);
    }
    pub fn sprite_prep_ignore_projectiles(&mut self, k: usize) {
        self.game.set_sprite_ignore_projectile(
            k,
            self.game.sprite(k).ignore_projectile().wrapping_add(1),
        );
    }
    pub fn sprite_prep_haunted_grove_ostrich(&mut self, k: usize) {
        if self.game.pack().flute >= 2 {
            self.game.set_sprite_state(k, 0);
        }
        self.sprite_prep_ignore_projectiles(k);
    }
    pub fn sprite_prep_digging_game_guy_bounce(&mut self, k: usize) {
        let y = u16::from_le_bytes([self.game.sprite(k).y_low(), self.game.sprite(k).y_high()]);
        if self.game.hero().y < y {
            self.game.set_sprite_ai_state(k, 5);
            self.game
                .set_sprite_x_low(k, self.game.sprite(k).x_low().wrapping_sub(9));
            self.game.set_sprite_graphics(k, 1);
        }
        self.sprite_prep_ignore_projectiles(k);
    }
    pub fn sprite_prep_rupee_pull(&mut self, k: usize) {
        self.sprite_prep_ignore_projectiles(k);
        let x = u16::from_le_bytes([self.game.sprite(k).x_low(), self.game.sprite(k).x_high()])
            .wrapping_sub(8);
        let [lo, hi] = x.to_le_bytes();
        self.game.set_sprite_x_low(k, lo);
        self.game.set_sprite_x_high(k, hi);
    }

    pub fn sprite_prep_whirlpool(&mut self, k: usize) {
        self.game.set_sprite_ignore_projectile(
            k,
            self.game.sprite(k).ignore_projectile().wrapping_add(1),
        );
        self.game.set_sprite_scratch_a(k, 1);
    }

    pub fn sprite_prep_sage(&mut self, k: usize) {
        self.game.set_sprite_ignore_projectile(
            k,
            self.game.sprite(k).ignore_projectile().wrapping_add(1),
        );
        if self.game.room().number.to_le_bytes()[0] == 10 {
            self.game
                .set_sprite_subtype2(k, self.game.sprite(k).subtype2().wrapping_add(1));
            self.game.set_sprite_cel_flags(k, 11);
        }
    }

    pub fn sprite_prep_kiki(&mut self, k: usize) {
        self.sprite_prep_ignore_projectiles(k);
        let screen = usize::from(self.game.area().number.to_le_bytes()[0]);
        if self.game.history().has_changed(screen) {
            self.game.set_sprite_state(k, 0);
        }
    }

    pub fn sprite_prep_sick_kid(&mut self, k: usize) {
        if self.game.pack().net != 0 {
            self.game.set_sprite_ai_state(k, 3);
        }
        self.sprite_prep_ignore_projectiles(k);
    }

    pub fn sprite_prep_magic_bat(&mut self, k: usize) {
        self.game
            .set_sprite_x_low(k, self.game.sprite(k).x_low().wrapping_add(8));
        self.sprite_prep_ignore_projectiles(k);
    }

    pub fn sprite_prep_master_sword(&mut self, k: usize) {
        self.game
            .set_sprite_x_low(k, self.game.sprite(k).x_low().wrapping_add(6));
        self.game
            .set_sprite_y_low(k, self.game.sprite(k).y_low().wrapping_add(6));
    }

    pub(super) fn sprite_prep_roller(&mut self, k: usize, vertical: bool, d: u8) {
        let coordinate = if vertical {
            self.game.sprite(k).y_low()
        } else {
            self.game.sprite(k).x_low()
        };
        let state = if vertical {
            (coordinate & 16) >> 4
        } else {
            (!coordinate & 16) >> 4
        };
        self.game.set_sprite_ai_state(k, state);
        if state != 0 {
            self.game
                .set_sprite_flags4(k, self.game.sprite(k).flags4().wrapping_add(1));
        }
        self.game.set_sprite_scratch_d(k, d);
    }

    pub fn sprite_prep_roller_horizontal_right_first(&mut self, k: usize) {
        self.sprite_prep_roller(k, false, 0);
    }
    pub fn sprite_prep_roller_left_right(&mut self, k: usize) {
        self.sprite_prep_roller(k, false, 1);
    }
    pub fn sprite_prep_roller_vertical_down_first(&mut self, k: usize) {
        self.sprite_prep_roller(k, true, 2);
    }
    pub fn sprite_prep_roller_up_down(&mut self, k: usize) {
        self.sprite_prep_roller(k, true, 3);
    }

    pub fn sprite_prep_spark(&mut self, k: usize) {
        self.game
            .set_sprite_subtype(k, self.game.sprite(k).subtype().wrapping_sub(1));
    }

    pub fn sprite_prep_antifairy(&mut self, k: usize) {
        const X_VELOCITY: [i8; 2] = [16, -16];
        let j = usize::from((self.game.sprite(k).x_low() >> 4) & 1);
        self.game.set_sprite_velocity_x(k, X_VELOCITY[j] as u8);
        self.game.set_sprite_velocity_y(k, (-16i8) as u8);
    }

    pub fn sprite_prep_king_zora(&mut self, k: usize) {
        if self.game.pack().flippers != 0 {
            self.game.set_sprite_state(k, 0);
        } else {
            self.sprite_prep_ignore_projectiles(k);
        }
    }

    pub fn sprite_prep_do_nothing_d(&mut self, _k: usize) {}

    pub fn sprite_prep_octorok(&mut self, k: usize) {
        const BUMP_DAMAGE: [u8; 2] = [3, 5];
        const HEALTH: [u8; 2] = [2, 4];
        let j = usize::from(self.game.cast().in_second_world != 0);
        self.game.set_sprite_health(k, HEALTH[j]);
        self.game.set_sprite_bump_damage(k, BUMP_DAMAGE[j]);
        let delay = self.runtime.random_number(self.game) & 127;
        self.game.set_sprite_main_delay(k, delay);
    }

    pub fn sprite_prep_walking_zora(&mut self, k: usize) {
        self.game.set_sprite_main_delay(k, 96);
    }

    pub fn sprite_prep_move_down_8px(&mut self, k: usize) {
        self.game
            .set_sprite_y_low(k, self.game.sprite(k).y_low().wrapping_add(8));
    }

    pub fn sprite_prep_zazakku(&mut self, _k: usize) {}

    pub fn sprite_prep_stalfos(&mut self, k: usize) {
        let subtype = self.game.sprite(k).x_low() & 16;
        self.game.set_sprite_subtype(k, subtype);
        if subtype != 0 {
            self.game.set_sprite_cel_flags(k, 7);
        }
    }

    pub fn sprite_prep_move_down_8px_right_8px(&mut self, k: usize) {
        self.game
            .set_sprite_x_low(k, self.game.sprite(k).x_low().wrapping_add(8));
        self.sprite_prep_move_down_8px(k);
    }

    pub fn sprite_prep_mini_helmasaur(&mut self, k: usize) {
        self.game.set_sprite_scratch_a(k, 16);
        self.game.set_sprite_ai_state(k, 1);
    }

    pub fn sprite_prep_absorbable(&mut self, k: usize) {
        if self.game.scene().indoors == 0 {
            self.game
                .set_sprite_scratch_e(k, self.game.sprite(k).scratch_e().wrapping_add(1));
            self.sprite_prep_ignore_projectiles(k);
        }
    }

    pub fn sprite_prep_overworld_bonk_item(&mut self, k: usize) {
        self.game
            .set_sprite_scratch_e(k, self.game.sprite(k).scratch_e().wrapping_add(1));
        self.sprite_prep_ignore_projectiles(k);
    }

    pub fn sprite_prep_shield_pickup(&mut self, _k: usize) {}

    pub fn sprite_prep_fairy(&mut self, k: usize) {
        let a = self.runtime.random_number(self.game) & 1;
        self.game.set_sprite_scratch_a(k, a);
        self.game.set_sprite_scratch_d(k, a ^ 1);
        self.sprite_prep_absorbable(k);
    }

    pub fn sprite_prep_nice_bee(&mut self, k: usize) {
        let bottles = self.game.pack().bottles[0]
            | self.game.pack().bottles[0x1]
            | self.game.pack().bottles[0x2]
            | self.game.pack().bottles[0x3];
        if bottles & 8 != 0 {
            self.game.set_sprite_state(k, 0);
        }
        self.sprite_prep_overworld_bonk_item(k);
    }

    pub fn sprite_prep_do_nothing_g(&mut self, _k: usize) {}

    pub fn sprite_prep_fire_bar(&mut self, k: usize) {
        self.game
            .set_sprite_scratch_b(k, self.game.sprite(k).scratch_b().wrapping_add(1));
        self.sprite_prep_ignore_projectiles(k);
    }

    pub fn sprite_prep_spike(&mut self, k: usize) {
        self.game.set_sprite_velocity_x(k, 32);
        self.game.set_sprite_velocity_y(k, (-16i8) as u8);
        self.body().sprite_move_y(k);
        self.game.set_sprite_velocity_y(k, 0);
    }

    pub fn sprite_prep_rock_stal(&mut self, k: usize) {
        self.game.set_sprite_velocity_y(k, (-16i8) as u8);
        self.body().sprite_move_y(k);
        self.game.set_sprite_velocity_y(k, 0);
    }

    pub fn sprite_prep_blob(&mut self, k: usize) {
        self.game.set_sprite_graphics(k, 4);
        self.sprite_prep_ignore_projectiles(k);
    }

    pub fn sprite_prep_do_nothing_h(&mut self, _k: usize) {}

    pub fn sprite_prep_big_key(&mut self, k: usize) {
        self.game
            .set_sprite_x_low(k, self.game.sprite(k).x_low().wrapping_add(8));
        self.game.set_sprite_subtype(k, 0xff);
        self.sprite_prep_big_key_load_graphics(k);
    }

    pub fn sprite_prep_big_key_load_graphics(&mut self, k: usize) {
        self.runtime.decode_animated_sprite_tile(self.game, 0x22);
        self.sprite_prep_key_set_item_drop(k);
    }

    pub fn sprite_prep_small_key(&mut self, k: usize) {
        self.game.set_sprite_subtype(k, 0xff);
        let die_action = self.game.room().item_number;
        self.game.set_sprite_death_action(k, die_action);
        self.game.room_mut().item_number = die_action.wrapping_add(1);
    }

    pub fn sprite_prep_key_set_item_drop(&mut self, k: usize) {
        let die_action = self.game.room().item_number;
        self.game.set_sprite_death_action(k, die_action);
        self.game.room_mut().item_number = die_action.wrapping_add(1);
    }

    pub fn sprite_return_if_boss_finished(&mut self, k: usize) -> bool {
        if self.game.room().progress & 0x8000 != 0 {
            self.game.set_sprite_state(k, 0);
            return true;
        }
        for j in (0..16).rev() {
            let kind = self.game.sprite(j).kind();
            if self.runtime.sprite_init_bump_damage(kind) & 0x10 == 0 {
                self.game.set_sprite_state(j, 0);
            }
        }
        false
    }

    pub fn sprite_prep_agahnims_barrier(&mut self, k: usize) {
        let screen = usize::from(self.game.area().number.to_le_bytes()[0]);
        if self.game.history().prize_is_taken(screen) {
            self.game.set_sprite_graphics(k, 4);
        }
        self.sprite_prep_move_down_8px_right_8px(k);
        self.game
            .set_sprite_y_low(k, self.game.sprite(k).y_low().wrapping_sub(12));
        self.sprite_prep_ignore_projectiles(k);
    }

    pub fn sprite_prep_catfish(&mut self, k: usize) {
        self.sprite_prep_move_down_8px_right_8px(k);
        self.game
            .set_sprite_y_low(k, self.game.sprite(k).y_low().wrapping_sub(12));
        self.sprite_prep_ignore_projectiles(k);
    }

    pub fn sprite_prep_babasu(&mut self, k: usize) {
        self.sprite_prep_move_down_8px(k);
        self.sprite_prep_zoro(k);
    }

    pub fn sprite_prep_laser_eye_bounce(&mut self, k: usize) {
        let kind = self.game.sprite(k).kind();
        self.game.set_sprite_scratch_d(k, kind.wrapping_sub(0x95));
        if kind >= 0x97 {
            self.game
                .set_sprite_x_low(k, self.game.sprite(k).x_low().wrapping_add(8));
            let head = (self.game.sprite(k).x_low() & 16) ^ 16;
            self.game.set_sprite_head_direction(k, head);
            if head == 0 {
                let delta = if kind & 1 != 0 { -8i8 } else { 8 };
                self.game
                    .set_sprite_y_low(k, self.game.sprite(k).y_low().wrapping_add(delta as u8));
            }
        } else {
            let head = self.game.sprite(k).y_low() & 16;
            self.game.set_sprite_head_direction(k, head);
            if head == 0 {
                let delta = if kind & 1 != 0 { -8i8 } else { 8 };
                self.game
                    .set_sprite_x_low(k, self.game.sprite(k).x_low().wrapping_add(delta as u8));
            }
        }
    }

    pub fn sprite_prep_bari(&mut self, k: usize) {
        self.game.set_sprite_z(k, 6);
        if self.game.room().shown.to_le_bytes()[0] == 206 {
            self.game
                .set_sprite_scratch_c(k, self.game.sprite(k).scratch_c().wrapping_sub(1));
        }
        let delay = (self.runtime.random_number(self.game) & 63).wrapping_add(128);
        self.game.set_sprite_aux1_delay(k, delay);
    }

    pub fn sprite_prep_thieves_town_grate(&mut self, k: usize) {
        if self.game.history().has_changed(0x58) {
            self.game.set_sprite_state(k, 0);
        }
        self.sprite_prep_rupee_pull(k);
    }

    pub fn sprite_prep_storyteller(&mut self, k: usize) {
        // The first room is listed twice, and the last match counts: everyone
        // in it tells the second story.
        const ROOMS: [u8; 5] = [0x0e, 0x0e, 0x12, 0x1a, 0x14];
        let room = self.game.room().number.to_le_bytes()[0];
        let mut r = ROOMS.iter().rposition(|&v| v == room).unwrap_or(0xff) as u8;
        if r == 0 && self.game.sprite(k).x_high() & 1 != 0 {
            r = 1;
        }
        self.game.set_sprite_subtype2(k, r);
        self.sprite_prep_ignore_projectiles(k);
    }

    pub fn sprite_prep_adults(&mut self, k: usize) {
        const ROOMS: [u8; 3] = [3, 0xe1, 0x19];
        let room = self.game.room().number.to_le_bytes()[0];
        let subtype = ROOMS.iter().position(|&v| v == room).unwrap_or(0xff) as u8;
        self.game.set_sprite_subtype2(k, subtype);
        self.sprite_prep_ignore_projectiles(k);
    }

    pub fn sprite_prep_hardhat_beetle(&mut self, k: usize) {
        const CEL_FLAGS: [u8; 2] = [6, 8];
        const HEALTH: [u8; 2] = [32, 6];
        const A: [u8; 2] = [16, 12];
        const STATE: [u8; 2] = [1, 3];
        const FLAGS5: [u8; 2] = [2, 6];
        const BUMP_DAMAGE: [u8; 2] = [5, 3];
        let j = usize::from(self.game.sprite(k).x_low() & 0x10 != 0);
        self.game.set_sprite_cel_flags(k, CEL_FLAGS[j]);
        self.game.set_sprite_health(k, HEALTH[j]);
        self.game.set_sprite_scratch_a(k, A[j]);
        self.game.set_sprite_ai_state(k, STATE[j]);
        self.game.set_sprite_flags5(k, FLAGS5[j]);
        self.game.set_sprite_bump_damage(k, BUMP_DAMAGE[j]);
    }

    pub fn sprite_prep_bonk_item(&mut self, k: usize) {
        const DASH_ITEM_MASK: [u16; 2] = [0x4000, 0x2000];
        if self.game.scene().indoors == 0 {
            self.game.set_sprite_graphics(k, 2);
            return;
        }
        self.game.set_sprite_floor(k, 2);
        if self.game.room().number == 0x107 {
            if self.game.pack().book != 0 {
                self.game.set_sprite_state(k, 0);
            } else {
                self.runtime.decode_animated_sprite_tile(self.game, 0x0e);
            }
        } else {
            let j = self.game.room().item_number;
            self.game.room_mut().item_number = j.wrapping_add(1);
            self.game.set_sprite_death_action(k, j);
            if self.game.room().progress & DASH_ITEM_MASK[usize::from(j)] != 0 {
                self.game.set_sprite_state(k, 0);
            }
            self.game
                .set_sprite_graphics(k, self.game.sprite(k).graphics().wrapping_add(1));
            self.game.set_sprite_cel_flags(k, 8);
            self.game
                .set_sprite_flags3(k, self.game.sprite(k).flags3() | 0x20);
        }
    }

    pub fn sprite_prep_locksmith(&mut self, k: usize) {
        self.sprite_prep_ignore_projectiles(k);
        match self.game.companion().kind {
            9 => {
                self.game.set_sprite_state(k, 0);
                return;
            }
            12 => self.game.set_sprite_ai_state(k, 2),
            _ => {}
        }
        if self.game.story().side_events & 0x10 != 0 {
            self.game.set_sprite_ai_state(k, 4);
        }
    }

    pub fn sprite_prep_tektite(&mut self, k: usize) {
        const CEL_FLAGS: [u8; 2] = [9, 7];
        const HEALTH: [u8; 2] = [8, 12];
        const BUMP_DAMAGE: [u8; 2] = [3, 5];
        let j = usize::from((self.game.sprite(k).x_low() >> 4) & 1);
        self.game.set_sprite_scratch_a(k, j as u8);
        self.game.set_sprite_cel_flags(k, CEL_FLAGS[j]);
        self.game.set_sprite_health(k, HEALTH[j]);
        self.game.set_sprite_bump_damage(k, BUMP_DAMAGE[j]);
        self.body().sprite_apply_speed_towards_link(k, 16);
        self.game.set_sprite_velocity_z(k, 32);
        self.game
            .set_sprite_ai_state(k, self.game.sprite(k).ai_state().wrapping_add(1));
    }

    pub fn sprite_prep_big_fairy(&mut self, k: usize) {
        self.game.set_sprite_z(k, 24);
        self.sprite_prep_move_down_8px_right_8px(k);
        self.sprite_prep_ignore_projectiles(k);
    }

    pub fn sprite_prep_mrs_sahasrahla(&mut self, k: usize) {
        self.sprite_prep_move_down_8px(k);
        self.sprite_prep_magic_bat(k);
    }

    pub fn sprite_prep_fortune_teller(&mut self, k: usize) {
        self.sprite_prep_move_down_8px_right_8px(k);
        self.sprite_prep_ignore_projectiles(k);
    }

    pub fn sprite_prep_fairy_pond(&mut self, k: usize) {
        const CEL_FLAGS: [u8; 2] = [10, 2];
        let j = usize::from((self.game.sprite(k).x_low() >> 4) & 1);
        self.game.set_sprite_scratch_a(k, j as u8);
        self.game.set_sprite_cel_flags(k, CEL_FLAGS[j]);
    }

    pub fn sprite_prep_kodongo(&mut self, k: usize) {
        self.game
            .set_sprite_x_low(k, self.game.sprite(k).x_low().wrapping_add(4));
        let y = u16::from_le_bytes([self.game.sprite(k).y_low(), self.game.sprite(k).y_high()])
            .wrapping_sub(5);
        let [lo, hi] = y.to_le_bytes();
        self.game.set_sprite_y_low(k, lo);
        self.game.set_sprite_y_high(k, hi);
        self.sprite_prep_spark(k);
    }

    pub fn sprite_prep_lost_woods_bird(&mut self, k: usize) {
        let velocity = (self.runtime.random_number(self.game) & 0x1f).wrapping_sub(0x10);
        self.game.set_sprite_velocity_z(k, velocity);
        self.game.set_sprite_z(k, 64);
        self.sprite_prep_lost_woods_squirrel(k);
    }

    pub fn sprite_prep_lost_woods_squirrel(&mut self, k: usize) {
        let x_velocity = if self.runtime.is_right_of_link(self.game, k) {
            -16i8
        } else {
            16
        };
        self.game.set_sprite_velocity_x(k, x_velocity as u8);
        let y_velocity = if (self.game.camera().last_step[0] as i8) < 0 {
            4i8
        } else {
            -4
        };
        self.game.set_sprite_velocity_y(k, y_velocity as u8);
        self.game.set_sprite_ignore_projectile(k, y_velocity as u8);
    }

    pub fn sprite_prep_falling_ice(&mut self, k: usize) {
        if !self.sprite_return_if_boss_finished(k) {
            self.sprite_prep_ignore_projectiles(k);
        }
    }

    pub fn sprite_prep_armos_knight(&mut self, k: usize) {
        if self.sprite_return_if_boss_finished(k) {
            return;
        }
        self.game.set_sprite_main_delay(k, 255);
        self.game.cast_mut().next_garnish = self.game.cast().next_garnish.wrapping_add(1);
        self.sprite_prep_move_down_8px_right_8px(k);
    }

    pub fn sprite_prep_desert_statue(&mut self, k: usize) {
        let instance = self.game.cast().limited;
        self.game.set_sprite_scratch_a(k, instance);
        self.game.cast_mut().limited = instance.wrapping_add(1);
        self.sprite_prep_move_down_8px_right_8px(k);
        let x = self.game.sprite(k).x_low();
        self.game.set_sprite_scratch_d(
            k,
            if x < 0x30 {
                1
            } else if x < 0xe0 {
                3
            } else {
                2
            },
        );
    }

    pub fn sprite_prep_kyameron(&mut self, k: usize) {
        self.game
            .set_sprite_scratch_a(k, self.game.sprite(k).x_low());
        self.game
            .set_sprite_scratch_b(k, self.game.sprite(k).x_high());
        self.game
            .set_sprite_scratch_c(k, self.game.sprite(k).y_low());
        self.game
            .set_sprite_head_direction(k, self.game.sprite(k).y_high());
    }

    pub fn sprite_prep_geldman(&mut self, k: usize) {
        self.game
            .set_sprite_x_low(k, self.game.sprite(k).x_low().wrapping_add(8));
        self.sprite_prep_kyameron(k);
    }

    pub fn sprite_prep_swimming_zora(&mut self, k: usize) {
        self.game.set_sprite_main_delay(k, 64);
        self.sprite_prep_geldman(k);
    }

    pub fn sprite_prep_big_spike(&mut self, k: usize) {
        self.sprite_prep_move_down_8px_right_8px(k);
        self.sprite_prep_kyameron(k);
    }

    pub fn sprite_prep_pedestal_plaque(&mut self, k: usize) {
        self.sprite_prep_ignore_projectiles(k);
        if self.game.area().number.to_le_bytes()[0] == 48 {
            self.game
                .set_sprite_x_low(k, self.game.sprite(k).x_low().wrapping_add(7));
        }
    }

    pub fn sprite_prep_kholdstare_shell(&mut self, k: usize) {
        if self.sprite_return_if_boss_finished(k) {
            return;
        }
        self.game.set_sprite_aux1_delay(k, 192);
        self.sprite_prep_move_down_8px_right_8px(k);
    }

    pub fn sprite_prep_kholdstare(&mut self, k: usize) {
        if self.sprite_return_if_boss_finished(k) {
            return;
        }
        self.game.set_sprite_ai_state(k, 3);
        self.sprite_prep_ignore_projectiles(k);
        self.sprite_prep_move_down_8px_right_8px(k);
    }

    pub fn sprite_prep_bumper(&mut self, k: usize) {
        self.sprite_prep_ignore_projectiles(k);
        self.sprite_prep_move_down_8px_right_8px(k);
    }

    pub fn sprite_prep_moldorm(&mut self, k: usize) {
        if self.sprite_return_if_boss_finished(k) {
            return;
        }
        self.sprite_prep_ignore_projectiles(k);
        self.runtime.initialized_segmented(self.game, k);
    }

    pub fn sprite_prep_lanmolas(&mut self, k: usize) {
        const INITIAL_DELAY: [u8; 3] = [128, 192, 255];
        if self.sprite_return_if_boss_finished(k) {
            return;
        }
        self.game.set_sprite_main_delay(k, INITIAL_DELAY[k]);
        self.game.set_sprite_z(k, 0xff);
        for place in k * 64..(k + 1) * 64 {
            let [x, y, _, angle] = trails::SAND_WORMS.get(self.game, place);
            trails::SAND_WORMS.keep(self.game, place, [x, y, 0xff, angle]);
        }
        self.game.set_garnish_y_low(k, 7);
    }

    pub fn sprite_prep_crystal_switch(&mut self, k: usize) {
        const PALETTE: [u8; 2] = [2, 4];
        let j = usize::from(self.game.room().barriers & 1);
        self.game
            .set_sprite_cel_flags(k, self.game.sprite(k).cel_flags() | PALETTE[j]);
    }

    pub fn sprite_prep_flute_kid(&mut self, k: usize) {
        self.sprite_prep_ignore_projectiles(k);
        let subtype = (self.game.world_state().world >> 6) & 1;
        self.game.set_sprite_subtype2(k, subtype);
        let flute = self.game.pack().flute;
        if subtype != 0 {
            if self.game.story().side_events & 8 != 0 || flute > 2 {
                self.game.set_sprite_graphics(k, 3);
                self.game.set_sprite_ai_state(k, 5);
            } else if flute == 2 {
                self.game.set_sprite_graphics(k, 1);
            }
            self.game
                .set_sprite_x_low(k, self.game.sprite(k).x_low().wrapping_add(8));
            self.game
                .set_sprite_y_low(k, self.game.sprite(k).y_low().wrapping_sub(8));
        } else if flute >= 2 {
            self.game.set_sprite_state(k, 0);
        } else {
            self.game
                .set_sprite_x_low(k, self.game.sprite(k).x_low().wrapping_add(7));
        }
    }

    pub fn sprite_prep_arrghus(&mut self, k: usize) {
        if !self.sprite_return_if_boss_finished(k) {
            self.game.set_sprite_z(k, 24);
        }
    }

    pub fn sprite_prep_mothula(&mut self, k: usize) {
        if self.sprite_return_if_boss_finished(k) {
            return;
        }
        self.game.set_sprite_main_delay(k, 80);
        self.sprite_prep_ignore_projectiles(k);
        self.game.set_sprite_graphics(k, 2);
        at::put_low(
            self.game.room().floor_moves.to_le_bytes()[0].wrapping_add(1),
            &mut self.game.room_mut().floor_moves,
        );
        self.game.set_sprite_scratch_c(k, 112);
    }

    pub fn sprite_prep_agahnim(&mut self, k: usize) {
        const CEL_FLAGS: [u8; 2] = [11, 7];
        if self.sprite_return_if_boss_finished(k) {
            return;
        }
        self.game.set_sprite_graphics(k, 0);
        self.game.set_sprite_scratch_d(k, 3);
        self.sprite_prep_move_down_8px_right_8px(k);
        let j = usize::from(self.game.cast().in_second_world != 0);
        self.game.set_sprite_cel_flags(k, CEL_FLAGS[j]);
    }

    pub fn sprite_prep_swamola(&mut self, k: usize) {
        self.runtime.swamola_initialize_segments(self.game, k);
        self.sprite_prep_kyameron(k);
    }

    pub fn sprite_prep_blind(&mut self, k: usize) {
        if !self.sprite_return_if_boss_finished(k) {
            self.runtime.blind_prepare_battle(self.game, k);
        }
    }

    pub fn sprite_prep_ganon(&mut self, k: usize) {
        if self.sprite_return_if_boss_finished(k) {
            return;
        }
        self.runtime.ganon_animation_idle(self.game, k);
        self.game.set_sprite_main_delay(k, 128);
        self.game.set_sprite_room(k, 2);
        self.game.sounds_mut().song = 0x1e;
    }

    pub fn sprite_prep_mini_vitreous(&mut self, k: usize) {
        self.sprite_return_if_boss_finished(k);
    }

    pub fn sprite_prep_cutscene_agahnim(&mut self, k: usize) {
        if self.game.room().progress & 0x4000 != 0 {
            self.game.set_sprite_state(k, 0);
        } else {
            self.runtime.cutscene_agahnim_spawn_zelda(self.game, k);
            self.sprite_prep_ignore_projectiles(k);
        }
    }

    pub fn sprite_prep_vitreous(&mut self, k: usize) {
        if self.sprite_return_if_boss_finished(k) {
            return;
        }
        self.sprite_prep_move_down_8px_right_8px(k);
        self.game
            .set_sprite_y_low(k, self.game.sprite(k).y_low().wrapping_sub(16));
        self.runtime.vitreous_spawn_smaller_eyes(self.game, k);
        self.sprite_prep_ignore_projectiles(k);
    }

    pub fn sprite_prep_mini_moldorm_bounce(&mut self, k: usize) {
        for place in k * 32..(k + 1) * 32 {
            trails::WORMS.keep_sprite(self.game, place, k);
        }
    }

    pub fn sprite_prep_chainchomp_bounce(&mut self, k: usize) {
        let spot = (self.game.cast().x, self.game.cast().y);
        for link in k * 8..k * 8 + 6 {
            trails::set_chain_link(self.game, link, spot);
        }
        self.game
            .set_sprite_scratch_a(k, self.game.sprite(k).x_low());
        self.game
            .set_sprite_scratch_b(k, self.game.sprite(k).x_high());
        self.game
            .set_sprite_scratch_c(k, self.game.sprite(k).y_low());
        self.game
            .set_sprite_scratch_g(k, self.game.sprite(k).y_high());
    }

    pub fn sprite_prep_bully_and_victim(&mut self, k: usize) {
        self.runtime.spawn_bully(self.game, k);
        self.sprite_prep_ignore_projectiles(k);
    }

    pub fn sprite_prep_purple_chest(&mut self, k: usize) {
        let follower = self.game.companion().kind;
        let progress = self.game.story().side_events;
        if follower != 12 && progress & 0x10 == 0 && progress & 0x20 != 0 {
            self.sprite_prep_ignore_projectiles(k);
        } else {
            self.game.set_sprite_state(k, 0);
        }
    }

    pub fn sprite_prep_trinexx(&mut self, k: usize) {
        if self.sprite_return_if_boss_finished(k) {
            return;
        }
        self.runtime.trinexx_components_initialize(self.game, k);
        for i in 0..16 {
            self.game.clear_cached_sprite(i);
        }
    }

    pub fn sprite_prep_helmasaur_king(&mut self, k: usize) {
        if self.sprite_return_if_boss_finished(k) {
            return;
        }
        self.runtime.helmasaur_king_initialize(self.game, k);
        for i in 0..16 {
            self.game.clear_cached_sprite(i);
        }
    }

    pub fn sprite_prep_fire_debirando(&mut self, k: usize) {
        self.game.set_sprite_kind(k, 0x63);
        self.body().sprite_prep_load_properties(k);
        self.game
            .set_sprite_scratch_g(k, self.game.sprite(k).scratch_g().wrapping_sub(1));
        self.sprite_prep_debirando_pit(k);
    }

    pub fn sprite_prep_debirando_pit(&mut self, k: usize) {
        const CEL_FLAGS: [u8; 2] = [6, 8];
        let g = self.game.sprite(k).scratch_g().wrapping_add(1);
        self.game.set_sprite_scratch_g(k, g);
        self.game.set_sprite_main_delay(k, 0);
        self.game.set_sprite_graphics(k, 6);
        self.sprite_prep_ignore_projectiles(k);
        if let Some(j) = self.runtime.spawn_dynamic(self.game, k, 0x64) {
            self.runtime.set_spawned_coordinates(self.game, j);
            self.game.set_sprite_main_delay(j, 96);
            self.game.set_sprite_head_direction(k, j as u8);
            self.game.set_sprite_scratch_g(j, g);
            self.game.set_sprite_cel_flags(j, CEL_FLAGS[usize::from(g)]);
        }
    }

    pub fn sprite_prep_arrow_game_bounce(&mut self, k: usize) {
        const X: [u8; 8] = [0, 0x40, 0x80, 0xc0, 0x30, 0x60, 0x90, 0xc0];
        const Y: [u8; 8] = [0, 0x4f, 0x4f, 0x4f, 0x5a, 0x5a, 0x5a, 0x5a];
        const A: [u8; 8] = [0, 1, 1, 1, 2, 2, 2, 2];
        const XV: [i8; 2] = [-8, 12];
        const FLAGS4: [u8; 2] = [0x1c, 0x15];
        self.game.cast_mut().hit_streak = 0;
        self.game
            .set_sprite_y_low(k, self.game.sprite(k).y_low().wrapping_sub(9));
        for i in (1..8).rev() {
            self.game.set_sprite_kind(i, 0x65);
            self.game.set_sprite_state(i, 9);
            self.body().sprite_prep_load_properties(i);
            self.game.set_sprite_x_high(i, self.game.hero().x_high());
            self.game.set_sprite_x_low(i, X[i]);
            self.game.set_sprite_y_high(i, self.game.hero().y_high());
            self.game.set_sprite_y_low(i, Y[i]);
            self.game.set_sprite_scratch_a(i, A[i]);
            let j = usize::from(A[i] - 1);
            self.game.set_sprite_graphics(i, j as u8);
            self.game.set_sprite_velocity_x(i, XV[j] as u8);
            self.game.set_sprite_flags4(i, FLAGS4[j]);
            self.game.set_sprite_cel_flags(i, 13);
            self.game.set_sprite_floor(i, self.game.hero().layer);
            let subtype = self.runtime.random_number(self.game);
            self.game.set_sprite_subtype2(i, subtype);
        }
        self.sprite_prep_ignore_projectiles(k);
        self.game.set_sprite_subtype(k, self.game.pack().arrows);
    }

    pub fn sprite_prep_haunted_grove_animal(&mut self, k: usize) {
        let direction = u8::from(self.runtime.is_right_of_link(self.game, k));
        self.game.set_sprite_scratch_d(k, direction);
        self.sprite_prep_haunted_grove_ostrich(k);
    }

    pub fn sprite_prep_snitch_bounce_1(&mut self, k: usize) {
        self.runtime.prep_snitches(self.game, k);
    }

    pub fn sprite_prep_snitch_bounce_2(&mut self, k: usize) {
        self.runtime.prep_snitches(self.game, k);
    }

    pub fn sprite_prep_snitch_bounce_3(&mut self, k: usize) {
        self.runtime.prep_snitches(self.game, k);
    }

    pub fn sprite_prep_hobo_spawn_smoke(&mut self, k: usize) {
        if let Some(j) = self.runtime.spawn_dynamic(self.game, k, 0x2b) {
            self.runtime.set_spawned_coordinates(self.game, j);
            self.game.set_sprite_subtype2(j, 0);
            self.game.set_sprite_ignore_projectile(j, 0);
        }
    }

    pub fn sprite_prep_hobo_spawn_fire(&mut self, k: usize) {
        if let Some(j) = self.runtime.spawn_dynamic(self.game, k, 0x2b) {
            self.set_sprite_x(j, 0x194);
            self.set_sprite_y(j, 0x03f);
            self.game.set_sprite_subtype2(j, 2);
            self.game.set_sprite_ignore_projectile(j, 2);
            self.game.set_sprite_flags2(j, 0);
            self.game
                .set_sprite_cel_flags(j, (self.game.sprite(j).cel_flags() & !0x0e) | 2);
        }
    }

    pub fn sprite_prep_hobo(&mut self, k: usize) {
        for _ in 1..16 {
            self.sprite_prep_hobo_spawn_smoke(k);
        }
        for i in (1..16).rev() {
            if self.game.sprite(i).kind() == 0x2b {
                self.game.set_sprite_state(i, 0);
            }
        }
        self.sprite_prep_hobo_spawn_fire(k);
        if self.game.story().side_events & 1 != 0 {
            self.game.set_sprite_ai_state(0, 3);
        }
        self.game.set_sprite_ignore_projectile(0, 1);
    }

    pub fn sprite_prep_heart_piece(&mut self, k: usize) {
        self.runtime.heart_upgrade_check_obtained(self.game, k);
    }

    pub fn sprite_prep_blind_maiden(&mut self, k: usize) {
        if self.game.history().rooms[0xac] & 0x800 == 0 {
            self.sprite_prep_ignore_projectiles(k);
            if self.game.companion().kind != 6 {
                self.game.companion_mut().kind = 6;
                self.game.companion_mut().was_left = 0;
                self.game.companion_mut().waits = 0;
                self.runtime.load_follower_graphics(self.game);
                self.runtime.follower_initialize(self.game);
                self.game.companion_mut().kind = 0;
                return;
            }
        }
        self.game.set_sprite_state(k, 0);
    }

    pub fn sprite_prep_bomb_shoppe(&mut self, k: usize) {
        self.sprite_prep_ignore_projectiles(k);
        let source_x =
            u16::from_le_bytes([self.game.sprite(k).x_low(), self.game.sprite(k).x_high()]);
        let source_y =
            u16::from_le_bytes([self.game.sprite(k).y_low(), self.game.sprite(k).y_high()]);
        if let Some(j) = self.runtime.spawn_dynamic(self.game, k, 0xb5) {
            self.set_sprite_x(j, source_x.wrapping_sub(24));
            self.set_sprite_y(j, source_y.wrapping_sub(24));
            self.game.set_sprite_subtype2(j, 1);
            self.game.set_sprite_ignore_projectile(j, 1);
        }
        if self.game.pack().crystals & 5 == 5
            && self.game.story().side_events & 32 != 0
            && let Some(j) = self.runtime.spawn_dynamic(self.game, k, 0xb5)
        {
            self.set_sprite_x(j, source_x.wrapping_sub(56));
            self.set_sprite_y(j, source_y.wrapping_sub(24));
            self.game.set_sprite_subtype2(j, 2);
            self.game.set_sprite_ignore_projectile(j, 2);
        }
    }

    pub fn sprite_prep_arrghi(&mut self, k: usize) {
        if self.sprite_return_if_boss_finished(k) {
            return;
        }
        let subtype = self.runtime.random_number(self.game);
        self.game.set_sprite_subtype2(k, subtype);
        if k == 13 {
            self.game.set_boss_arrghi_x_low(2, 0);
            self.game.set_boss_arrghi_x_low(3, 0);
            self.runtime.arrghus_handle_puffs(self.game, 0);
        }
        self.game
            .set_sprite_x_low(k, self.game.boss_arrghi_x_low(k + 7));
        self.game
            .set_sprite_x_high(k, self.game.boss_arrghi_x_high(k + 7));
        self.game
            .set_sprite_y_low(k, self.game.boss_arrghi_y_low(k + 7));
        self.game
            .set_sprite_y_high(k, self.game.boss_arrghi_y_high(k + 7));
    }

    pub fn sprite_prep_talking_tree(&mut self, k: usize) {
        self.sprite_prep_rupee_pull(k);
        self.runtime.talking_tree_spawn_eyeball(self.game, k, 0);
        self.runtime.talking_tree_spawn_eyeball(self.game, k, 1);
    }

    pub fn sprite_prep_old_man_bounce(&mut self, k: usize) {
        self.sprite_prep_ignore_projectiles(k);
        if self.game.room().number.to_le_bytes()[0] == 0xe4 {
            self.game.set_sprite_subtype2(k, 2);
            return;
        }
        if self.game.companion().kind == 0 {
            if self.game.pack().mirror == 2 {
                self.game.set_sprite_state(k, 0);
            }
            self.game.companion_mut().kind = 4;
            self.runtime.load_follower_graphics(self.game);
            self.game.companion_mut().kind = 0;
        } else {
            self.game.set_sprite_state(k, 0);
            self.runtime.load_follower_graphics(self.game);
        }
    }

    pub fn sprite_prep_shopkeeper(&mut self, k: usize) {
        const ROOMS: [u8; 13] = [
            0x0f, 0x10, 0, 6, 0x18, 0x12, 0x1e, 0xff, 0x1f, 0x23, 0x24, 0x25, 0x27,
        ];
        self.sprite_prep_ignore_projectiles(k);
        self.game
            .set_sprite_flags2(k, self.game.sprite(k).flags2() | 2);
        self.game
            .set_sprite_cel_flags(k, self.game.sprite(k).cel_flags() | 12);
        self.game
            .set_sprite_flags3(k, self.game.sprite(k).flags3() | 16);
        let room = self.game.room().number.to_le_bytes()[0];
        let j = ROOMS.iter().position(|&v| v == room).unwrap_or(usize::MAX);
        match j {
            0 => {
                self.runtime.shopkeeper_spawn_item(self.game, k, 0, 7);
                self.runtime.shopkeeper_spawn_item(self.game, k, 1, 8);
                self.runtime.shopkeeper_spawn_item(self.game, k, 2, 12);
            }
            1 => {
                self.runtime.shopkeeper_spawn_item(self.game, k, 0, 9);
                self.runtime.shopkeeper_spawn_item(self.game, k, 1, 13);
                self.runtime.shopkeeper_spawn_item(self.game, k, 2, 11);
            }
            2 => {
                self.game.set_sprite_subtype2(k, 4);
                self.game.room_mut().chances = 0xff;
            }
            3 => {
                self.game.set_sprite_subtype2(k, 1);
                self.game.set_sprite_graphics(k, 1);
                self.game.room_mut().chances = 0xff;
            }
            4 => {
                self.game.set_sprite_subtype2(k, 3);
                self.game.room_mut().chances = 0xff;
            }
            5 | 7 | 8 => {
                self.runtime.shopkeeper_spawn_item(self.game, k, 0, 7);
                self.runtime.shopkeeper_spawn_item(self.game, k, 1, 10);
                self.runtime.shopkeeper_spawn_item(self.game, k, 2, 12);
            }
            6 | 9 | 12 => self.game.set_sprite_subtype2(k, 2),
            10 => self.game.set_sprite_subtype2(k, 5),
            11 => self.game.set_sprite_subtype2(k, 6),
            _ => panic!("unknown shopkeeper room {room:#x}"),
        }
    }

    pub fn sprite_prep_zelda_bounce(&mut self, k: usize) {
        if self.game.pack().sword >= 2 {
            self.game.set_sprite_state(k, 0);
            return;
        }
        self.sprite_prep_ignore_projectiles(k);
        let direction = self.body().sprite_direction_to_face_link(k).0 ^ 3;
        self.game.set_sprite_scratch_d(k, direction);
        self.game.set_sprite_head_direction(k, direction);
        let follower = self.game.companion().kind;
        self.game.companion_mut().kind = 1;
        self.runtime.load_follower_graphics(self.game);
        self.game.companion_mut().kind = follower;
        if self.game.room().number.to_le_bytes()[0] == 0x12 {
            self.game.set_sprite_subtype2(k, 2);
            if self.game.story().events & 4 == 0 {
                self.game.set_sprite_state(k, 0);
            } else {
                let x =
                    u16::from_le_bytes([self.game.sprite(k).x_low(), self.game.sprite(k).x_high()])
                        .wrapping_add(6);
                let y =
                    u16::from_le_bytes([self.game.sprite(k).y_low(), self.game.sprite(k).y_high()])
                        .wrapping_add(15);
                self.set_sprite_x(k, x);
                self.set_sprite_y(k, y);
                self.game.set_sprite_flags4(k, 3);
            }
        } else {
            self.game.set_sprite_subtype2(k, 0);
            if follower == 1 || self.game.story().events & 4 != 0 {
                self.game.set_sprite_state(k, 0);
            }
        }
    }

    pub fn sprite_prep_smithy(&mut self, k: usize) {
        self.sprite_prep_ignore_projectiles(k);
        let progress = self.game.story().side_events;
        if self.game.world_state().world & 64 != 0 {
            if progress & 32 != 0 || self.game.companion().kind != 0 {
                self.game.set_sprite_state(k, 0);
            } else {
                self.game.set_sprite_subtype2(k, 2);
            }
            return;
        }
        self.smithy_spawn_dumb_barrier_sprite(k);
        self.game
            .set_sprite_x_low(k, self.game.sprite(k).x_low().wrapping_add(2));
        self.game
            .set_sprite_y_low(k, self.game.sprite(k).y_low().wrapping_sub(3));
        if progress & 32 == 0 {
            return;
        }
        if let Some(j) = self.smithy_spawn_dwarf_pal(k) {
            self.smithy_spawn_dumb_barrier_sprite(j);
            self.game.set_sprite_scratch_e(j, k as u8);
            self.game.set_sprite_scratch_e(k, j as u8);
            if progress & 0x80 != 0 {
                self.game.set_sprite_ai_state(k, 5);
                self.game.set_sprite_ai_state(j, 5);
            }
        }
    }

    pub fn sprite_prep_haunted_grove_ostritch(&mut self, k: usize) {
        self.sprite_prep_haunted_grove_ostrich(k);
    }

    pub fn sprite_module_initialize(&mut self, k: usize) {
        self.body().sprite_prep_load_properties(k);
        self.game
            .set_sprite_state(k, self.game.sprite(k).state().wrapping_add(1));
        self.sprite_module_initialize_after_properties(k);
    }

    /// Dispatch the bank-1 portion of the prep table after the common property
    /// load and state increment have already been performed by the caller.
    pub fn sprite_module_initialize_after_properties(&mut self, k: usize) {
        let kind = self.game.sprite(k).kind();
        match kind {
            0x00 => self.sprite_prep_raven(k),
            0x01 => self.sprite_prep_vulture(k),
            0x02 | 0x05 | 0x0b | 0x0c | 0x0d | 0x0e | 0x10 | 0x11 | 0x12 | 0x17 | 0x1b | 0x20
            | 0x22 | 0x27 | 0x38 | 0x3e | 0x3f | 0x50 | 0x58 | 0x61 | 0x6a | 0x6b | 0x6c | 0x94
            | 0x99 | 0x9b | 0xae | 0xaf | 0xb0 | 0xb1 | 0xb8 | 0xbf | 0xc2 | 0xc4 | 0xd0 | 0xd1
            | 0xed | 0xef | 0xf0 | 0xf1 => self.sprite_prep_do_nothing_a(k),
            0x03 => {}
            0x04 | 0x06 => self.sprite_prep_switch(k),
            0x07 => self.sprite_prep_switch_facing_up(k),
            0x08 | 0x0a => self.sprite_prep_octorok(k),
            0x09 => self.sprite_prep_moldorm(k),
            0x0f => self.sprite_prep_octoballoon(k),
            0x13 => self.sprite_prep_mini_helmasaur(k),
            0x14 => self.sprite_prep_thieves_town_grate(k),
            0x15 | 0x77 => self.sprite_prep_antifairy(k),
            0x16 => self.sprite_prep_sage(k),
            0x18 => self.sprite_prep_mini_moldorm_bounce(k),
            0x19 => self.sprite_prep_poe(k),
            0x1a => self.sprite_prep_smithy(k),
            0x1c => self.sprite_prep_statue(k),
            0x1d | 0x2a | 0x2d | 0x2f | 0x30 | 0x32 | 0x36 | 0x37 | 0x3c | 0x72 | 0x75 | 0xbc
            | 0xc5 | 0xc6 | 0xd2 | 0xd4 => self.sprite_prep_ignore_projectiles(k),
            0x1e => self.sprite_prep_crystal_switch(k),
            0x1f => self.sprite_prep_sick_kid(k),
            0x21 => self.sprite_prep_water_lever(k),
            0x23 | 0x24 => self.sprite_prep_bari(k),
            0x25 => self.sprite_prep_talking_tree(k),
            0x26 => self.sprite_prep_hardhat_beetle(k),
            0x28 => self.sprite_prep_storyteller(k),
            0x29 => self.sprite_prep_adults(k),
            0x2b => self.sprite_prep_hobo(k),
            0x2c | 0x3a => self.sprite_prep_magic_bat(k),
            0x2e => self.sprite_prep_flute_kid(k),
            0x31 => self.sprite_prep_fortune_teller(k),
            0x33 => self.sprite_prep_rupee_pull(k),
            0x34 => self.sprite_prep_snitch_bounce_2(k),
            0x35 => self.sprite_prep_snitch_bounce_3(k),
            0x39 => self.sprite_prep_locksmith(k),
            0x3b => self.sprite_prep_bonk_item(k),
            0x3d => self.sprite_prep_snitch_bounce_1(k),
            0x40 => self.sprite_prep_agahnims_barrier(k),
            0x41..=0x43 => self.sprite_prep_standard_guard(k),
            0x44..=0x4a => self.sprite_prep_trooper_and_archer_soldier(k),
            0x4b => self.sprite_prep_weak_guard(k),
            0x4c => self.sprite_prep_geldman(k),
            0x4d | 0x9a => self.sprite_prep_kyameron(k),
            0x4e => self.sprite_prep_popo(k),
            0x4f => self.sprite_prep_popo2(k),
            0x51 => self.sprite_prep_do_nothing_d(k),
            0x52 => self.sprite_prep_king_zora(k),
            0x53 => self.sprite_prep_armos_knight(k),
            0x54 => self.sprite_prep_lanmolas(k),
            0x55 => self.sprite_prep_swimming_zora(k),
            0x56 => self.sprite_prep_walking_zora(k),
            0x57 => self.sprite_prep_desert_statue(k),
            0x59 => self.sprite_prep_lost_woods_bird(k),
            0x5a => self.sprite_prep_lost_woods_squirrel(k),
            0x5b | 0x5c => self.sprite_prep_spark(k),
            0x5d => self.sprite_prep_roller_vertical_down_first(k),
            0x5e => self.sprite_prep_roller_up_down(k),
            0x5f => self.sprite_prep_roller_horizontal_right_first(k),
            0x60 => self.sprite_prep_roller_left_right(k),
            0x62 => self.sprite_prep_master_sword(k),
            0x63 => self.sprite_prep_debirando_pit(k),
            0x64 => self.sprite_prep_fire_debirando(k),
            0x65 => self.sprite_prep_arrow_game_bounce(k),
            0x66..=0x69 => self.sprite_prep_wall_cannon(k),
            0x6d => self.sprite_prep_rat(k),
            0x6e => self.sprite_prep_rope(k),
            0x6f => self.sprite_prep_keese(k),
            0x70 | 0x7b | 0x80 | 0x81 | 0x85 | 0x87 | 0x89 | 0x8b | 0x8e | 0x90 | 0x91 => {
                self.sprite_prep_do_nothing_g(k)
            }
            0x71 => self.sprite_prep_fairy_pond(k),
            0x73 => self.sprite_prep_uncle_and_priest_bounce(k),
            0x74 | 0x82 | 0x83 | 0x84 | 0xe7 | 0xe8 | 0xe9 | 0xea | 0xf2 => {
                self.runtime.prep_cross_bank(self.game, k, kind)
            }
            0x76 => self.sprite_prep_zelda_bounce(k),
            0x78 => self.sprite_prep_mrs_sahasrahla(k),
            0x79 | 0xac => self.sprite_prep_overworld_bonk_item(k),
            0x7a => self.sprite_prep_agahnim(k),
            0x7c => self.sprite_prep_green_stalfos(k),
            0x7d => self.sprite_prep_big_spike(k),
            0x7e | 0x7f => self.sprite_prep_fire_bar(k),
            0x86 => self.sprite_prep_kodongo(k),
            0x88 => self.sprite_prep_mothula(k),
            0x8a => self.sprite_prep_spike(k),
            0x8c => self.sprite_prep_arrghus(k),
            0x8d => self.sprite_prep_arrghi(k),
            0x8f => self.sprite_prep_blob(k),
            0x92 => self.sprite_prep_helmasaur_king(k),
            0x93 => self.sprite_prep_bumper(k),
            0x95..=0x98 => self.sprite_prep_laser_eye_bounce(k),
            0x9c => self.sprite_prep_zoro(k),
            0x9d => self.sprite_prep_babasu(k),
            0x9e => self.sprite_prep_haunted_grove_ostrich(k),
            0x9f | 0xa0 => self.sprite_prep_haunted_grove_animal(k),
            0xa1 => self.sprite_prep_move_down_8px(k),
            0xa2 => self.sprite_prep_kholdstare(k),
            0xa3 => self.sprite_prep_kholdstare_shell(k),
            0xa4 => self.sprite_prep_falling_ice(k),
            0xa5 | 0xa6 => self.sprite_prep_zazakku(k),
            0xa7 => self.sprite_prep_stalfos(k),
            0xa8 | 0xa9 => self.sprite_prep_bomber(k),
            0xaa => self.sprite_prep_do_nothing_c(k),
            0xab => self.sprite_prep_do_nothing_h(k),
            0xad => self.sprite_prep_old_man_bounce(k),
            0xb2 => self.sprite_prep_nice_bee(k),
            0xb3 => self.sprite_prep_pedestal_plaque(k),
            0xb4 => self.sprite_prep_purple_chest(k),
            0xb5 => self.sprite_prep_bomb_shoppe(k),
            0xb6 => self.sprite_prep_kiki(k),
            0xb7 => self.sprite_prep_blind_maiden(k),
            0xb9 => self.sprite_prep_bully_and_victim(k),
            0xba => self.sprite_prep_whirlpool(k),
            0xbb => self.sprite_prep_shopkeeper(k),
            0xbd => self.sprite_prep_vitreous(k),
            0xbe => self.sprite_prep_mini_vitreous(k),
            0xc0 => self.sprite_prep_catfish(k),
            0xc1 => self.sprite_prep_cutscene_agahnim(k),
            0xc3 => self.sprite_prep_gibo(k),
            0xc7 => self.sprite_prep_pokey(k),
            0xc8 => self.sprite_prep_big_fairy(k),
            0xc9 => self.sprite_prep_tektite(k),
            0xca => self.sprite_prep_chainchomp_bounce(k),
            0xcb..=0xcd => self.sprite_prep_trinexx(k),
            0xce => self.sprite_prep_blind(k),
            0xcf => self.sprite_prep_swamola(k),
            0xd3 => self.sprite_prep_rock_stal(k),
            0xd5 => self.sprite_prep_digging_game_guy_bounce(k),
            0xd6 | 0xd7 => self.sprite_prep_ganon(k),
            0xd8..=0xe2 => self.sprite_prep_absorbable(k),
            0xe3 => self.sprite_prep_fairy(k),
            0xe4 => self.sprite_prep_small_key(k),
            0xe5 => self.sprite_prep_big_key(k),
            0xe6 => self.sprite_prep_shield_pickup(k),
            0xeb => self.sprite_prep_heart_piece(k),
            0xec => self.sprite_prep_throwable_scenery(k),
            0xee => self.sprite_prep_mantle(k),
            _ => unreachable!("sprite prep type outside 0..=0xf2: {kind:#x}"),
        }
    }

    pub fn sprite_prep_trooper_and_archer_soldier(&mut self, k: usize) {
        let submodule = self.game.scene().step;
        self.game.scene_mut().step = 0;
        self.game
            .set_sprite_deflection_bits(k, (self.game.sprite(k).deflection_bits() >> 1) | 0x80);
        self.sprite_active_main(k);
        self.sprite_active_main(k);
        self.game
            .set_sprite_deflection_bits(k, self.game.sprite(k).deflection_bits() << 1);
        self.game.scene_mut().step = submodule;
    }

    pub fn sprite_prep_standard_guard(&mut self, k: usize) {
        const SOLDIER_TAB: [u8; 8] = [0, 2, 1, 3, 6, 4, 5, 7];
        let subtype = self.game.sprite(k).subtype();
        if subtype != 0 {
            if subtype & 7 >= 5 {
                let j = usize::from(u8::from(subtype & 7 != 5) * 4 + ((subtype >> 3) & 3));
                self.game.set_sprite_scratch_b(k, SOLDIER_TAB[j]);
                self.game
                    .set_sprite_flags(k, (self.game.sprite(k).flags() & 0x0f) | 0x50);
                self.sprite_prep_trooper_and_archer_soldier(k);
                return;
            }
            self.game
                .set_sprite_scratch_d(k, ((subtype & 7).wrapping_sub(1)) ^ 1);
        }
        if self.game.scene().indoors != 0 {
            self.game
                .set_sprite_flags5(k, self.game.sprite(k).flags5() & !0x80);
            return;
        }
        self.game.set_sprite_ai_state(k, 1);
        self.game.set_sprite_main_delay(k, 112);
        let direction = self.body().sprite_direction_to_face_link(k).0;
        self.game.set_sprite_scratch_d(k, direction);
        self.game.set_sprite_head_direction(k, direction);
        self.sprite_prep_trooper_and_archer_soldier(k);
    }

    pub fn sprite_prep_uncle_and_priest_bounce(&mut self, k: usize) {
        let room = self.game.room().number.to_le_bytes()[0];
        if room == 18 {
            self.runtime.priest_spawn_mantle(self.game, k);
            if self.game.story().progress >= 3 {
                self.game.story_mut().events = self.game.story().events | 2;
            }
            if self.game.story().events & 2 != 0 {
                self.game.set_sprite_state(k, 0);
                return;
            }
            self.game.set_sprite_scratch_e(k, 1);
            self.game
                .set_sprite_flags2(k, (self.game.sprite(k).flags2() & 0xf0) | 2);
            self.game.set_sprite_flags4(k, 3);
            let j = if self.game.pack().sword >= 2 {
                self.game.set_sprite_scratch_d(k, 4);
                self.game.set_sprite_graphics(k, 0);
                0usize
            } else {
                let direction = self.body().sprite_direction_to_face_link(k).0 ^ 3;
                self.game.set_sprite_scratch_d(k, direction);
                self.game.set_sprite_head_direction(k, direction);
                if self.game.companion().kind == 1 {
                    self.game.story_mut().events = self.game.story().events | 4;
                    self.game.history_mut().change(0x1b);
                    self.game.set_sprite_main_delay(k, 170);
                    1
                } else {
                    2
                }
            };
            self.game.set_sprite_subtype2(k, j as u8);
            let x = u16::from_le_bytes([self.game.sprite(k).x_low(), self.game.sprite(k).x_high()])
                .wrapping_sub(6);
            let y = u16::from_le_bytes([self.game.sprite(k).y_low(), self.game.sprite(k).y_high()])
                .wrapping_add([0i16, -9, 0][j] as u16);
            self.set_sprite_x(k, x);
            self.set_sprite_y(k, y);
            self.sprite_prep_ignore_projectiles(k);
            self.game.change(|data: &mut Rescue| data.stage = 0);
        } else if room == 4 {
            if self.game.story().events & 0x10 == 0 {
                self.game
                    .set_sprite_x_low(k, self.game.sprite(k).x_low().wrapping_add(8));
            } else {
                self.game.set_sprite_state(k, 0);
            }
        } else if self.game.story().events & 1 == 0 {
            self.game.set_sprite_scratch_d(k, 3);
            self.game.set_sprite_subtype2(k, 1);
        } else {
            self.game.set_sprite_state(k, 0);
        }
    }
}
