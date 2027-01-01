//! Other creatures of the second world.

use super::*;

impl<R: RulersRuntime> Rulers<'_, '_, R> {
    pub fn sprite_d1_bunny_beam(&mut self, k: usize) {
        if self.game.scene().indoors != 0 {
            self.sprite_bunny_beam(k)
        } else {
            self.sprite_chimney(k)
        }
    }

    pub fn sprite_bunny_beam(&mut self, k: usize) {
        const GFX: [u8; 6] = [0xd7, 0xd7, 0xd7, 0x91, 0x91, 0x91];
        if self.game.sprite(k).ai_state() == 0 {
            self.runtime.prep_cel(self.game, k);
            if self.body().sprite_return_if_inactive(k) {
                return;
            }
            if !(self.body().sprite_check_tile_collision(k) != 0) {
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
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        if self.game.sprite(k).main_delay() == 0 {
            self.game.set_sprite_bump_damage(k, 0x30);
            if self.body().sprite_check_damage_to_link(k) {
                self.game.set_sprite_state(k, 0);
                self.game.hero_mut().bunny_for = 256;
            }
            if self.game.hero().layer == self.game.sprite(k).floor() {
                self.body().sprite_apply_speed_towards_link(k, 16);
            }
            self.body().sprite_move_xy(k);
            if self.body().sprite_check_tile_collision(k) != 0 {
                self.game.set_sprite_state(k, 0);
                self.runtime.spawn_poof_garnish(self.game, k);
                self.runtime.sfx2_with_pan(self.game, k, 0x15);
            }
        }
    }

    pub fn sprite_d0_lynel(&mut self, k: usize) {
        self.lynel_draw(k);
        Mind::new(self.game, self.runtime).centaur(k, &mut |mind, k| {
            RulersRuntime::spawn_fire_phlegm(mind.host, mind.game, k)
        });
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
    pub fn sprite_cc_cd_common(&mut self, k: usize) {
        if self.game.scene().frame & 3 == 0 {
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
        if self.body().sprite_check_tile_collision(k) != 0 {
            self.game.set_sprite_state(k, 0);
        }
    }
    pub fn sprite_ca_chain_chomp(&mut self, k: usize) {
        self.chain_chomp_draw(k);
        Mind::new(self.game, self.runtime).chained_beast(k);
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
            let (x, y) = trails::chain_link(self.game, history);
            let x = x
                .wrapping_add(radius)
                .wrapping_sub(self.game.camera().back_x);
            let y = y
                .wrapping_add(radius)
                .wrapping_sub(self.game.camera().back_y);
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
        Mind::new(self.game, self.runtime).strider(k);
    }

    pub fn toppo_flustered(&mut self, k: usize) {
        self.game.set_sprite_flags2(k, 130);
        self.game.set_sprite_ignore_projectile(k, 130);
        self.game.set_sprite_flags3(k, 73);
        let s = self.game.sprite(k).subtype();
        if s == 0 {
            if self.body().sprite_check_damage_to_link(k) {
                self.game.dialogue_mut().number = 0x174;
                self.body().sprite_show_message_minimal();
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
                self.body().force_prize_drop(j, 6, 6);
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
            at::put_low(TRANSFER[j], &mut self.game.motion_mut().companion_picture);
            at::put_low(
                TRANSFER[j + 1],
                &mut self.game.motion_mut().companion_picture_below,
            );
            self.runtime
                .draw_multiple_player_deferred(self.game, k, &D1[j..j + 2]);
        } else {
            self.runtime
                .draw_multiple_player_deferred(self.game, k, &D0);
        }
    }
    pub fn rupee_pull_spawn_prize(&mut self, k: usize) {
        const X: [i8; 4] = [-18, -12, 12, 18];
        const Y: [i8; 4] = [16, 24, 24, 16];
        const TY: [u8; 3] = [0xd9, 0xda, 0xdb];
        let killed = self.game.cast().kills;
        if killed != 0 {
            let kind = if killed < 4 {
                0
            } else if self.game.cast().hits_on_hero != 0 {
                1
            } else {
                2
            };
            self.game.cast_mut().temporary = kind;
            self.game.cast_mut().counter = 3;
            loop {
                let i = self.game.cast().counter as usize;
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
                self.game.cast_mut().counter = t;
                if (t as i8) < 0 {
                    break;
                }
            }
        }
        self.game.cast_mut().kills = 0;
        self.game.cast_mut().hits_on_hero = 0;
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
        if self.game.scene().indoors == 0 {
            self.boulder_outdoors_main(k);
            return;
        }
        if self.game.look().loaded_characters < 3 {
            self.runtime.draw_single_small(self.game, k);
        }
        Mind::new(self.game, self.runtime).boulder(k);
    }
    pub fn boulder_outdoors_main(&mut self, k: usize) {
        self.game.set_sprite_object_priority(k, 0x30);
        self.boulder_draw(k);
        Mind::new(self.game, self.runtime).rolling_boulder(k);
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

    pub fn sprite_c5_medusa(&mut self, k: usize) {
        self.runtime.prep_cel(self.game, k);
        Mind::new(self.game, self.runtime).gorgon(k, 0x19, &mut |mind, k| {
            RulersRuntime::spawn_fireball(mind.host, mind.game, k)
        });
    }

    pub fn sprite_c6_4_way_shooter(&mut self, k: usize) {
        self.runtime.prep_cel(self.game, k);
        Mind::new(self.game, self.runtime).four_way_shooter(k, &mut |mind, k| {
            RulersRuntime::spawn_fireball(mind.host, mind.game, k)
        });
    }

    pub fn sprite_armos_crusher(&mut self, k: usize) {
        self.game.set_sprite_cel_flags(k, 7);
        let shake = self.game.sprite(k).aux4_delay();
        self.game.camera_mut().shake_y = if shake == 0 {
            0
        } else if shake & 1 != 0 {
            u16::MAX
        } else {
            1
        };
        match self.game.sprite(k).scratch_g() {
            0 => {
                self.body().sprite_check_damage_to_and_from_link(k);
                if self.game.sprite(k).main_delay() | self.game.sprite(k).z() == 0 {
                    self.body().sprite_apply_speed_towards_link(k, 32);
                    self.game.set_sprite_velocity_z(k, 32);
                    self.game.set_sprite_scratch_g(k, 1);
                    let [xl, xh] = self.game.hero().x.to_le_bytes();
                    let [yl, yh] = self.game.hero().y.to_le_bytes();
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
                let mut advance = self.body().sprite_check_tile_collision(k) != 0;
                if !advance {
                    self.body().sprite_get_16_bit_coords(k);
                    let x = u16::from_le_bytes([
                        self.game.sprite(k).scratch_b(),
                        self.game.sprite(k).scratch_c(),
                    ]);
                    let y = u16::from_le_bytes([
                        self.game.sprite(k).scratch_e(),
                        self.game.sprite(k).head_direction(),
                    ]);
                    advance = x.wrapping_sub(self.game.cast().x).wrapping_add(16) < 32
                        && y.wrapping_sub(self.game.cast().y).wrapping_add(16) < 32;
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

    pub fn sprite_raven(&mut self, k: usize) {
        self.game
            .set_sprite_object_priority(k, self.game.sprite(k).object_priority() | 0x30);
        self.runtime.draw_single_large(self.game, k);
        Mind::new(self.game, self.runtime).raven(k);
    }

    pub fn sprite_evil_barrier(&mut self, k: usize) {
        self.evil_barrier_draw(k);
        if self.game.sprite(k).graphics() == 4 {
            return;
        }
        self.game
            .set_sprite_graphics(k, self.game.scene().frame >> 1 & 3);
        Mind::new(self.game, self.runtime).barrier(k);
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
        self.game.cast_mut().y = self.game.cast().y.wrapping_add(8);
        let i = self.game.sprite(k).graphics() as usize * 9;
        self.runtime.draw_multiple(self.game, k, &D[i..i + 9]);
        self.body().sprite_get_16_bit_coords(k);
    }

    pub(super) fn gibo_throws(&mut self, k: usize) {
        if let Some(j) = self.runtime.spawn_dynamic(self.game, k, 0xc3) {
            const XV: [i8; 8] = [16, 16, 0, -16, -16, -16, 0, 16];
            const YV: [i8; 8] = [0, 0, 16, -16, 16, 16, -16, -16];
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
                self.body().sprite_direction_to_face_link(k).0 as usize
            } else {
                (self.runtime.random_number(self.game) & 7) as usize
            };
            self.game.set_sprite_velocity_x(j, XV[i] as u8);
            self.game.set_sprite_velocity_y(j, YV[i] as u8);
        }
    }

    pub fn sprite_c3_gibo(&mut self, k: usize) {
        if self.game.sprite(k).scratch_b() != 0 {
            self.runtime.draw_single_large(self.game, k);
            Mind::new(self.game, self.runtime).thrown_core(k);
            return;
        }
        self.gibo_draw(k);
        Mind::new(self.game, self.runtime)
            .core_thrower(k, &mut |mind, k| Rulers::of(mind).gibo_throws(k));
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
        self.game.drawing_mut().cursor = self.game.drawing().cursor.wrapping_add(8);
        self.game.drawing_mut().size_cursor = self.game.drawing().size_cursor.wrapping_add(2);
        let i = (self
            .game
            .sprite(k)
            .subtype2()
            .wrapping_add(self.game.sprite(k).scratch_d())) as usize
            * 4;
        self.runtime.draw_multiple(self.game, k, &D[i..i + 4]);
    }

    pub(super) fn pokey_loses_part(&mut self, k: usize) {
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

    pub fn sprite_c7_pokey(&mut self, k: usize) {
        if self.game.sprite(k).scratch_c() != 0 {
            self.runtime.draw_single_large(self.game, k);
            Mind::new(self.game, self.runtime).tower_part(k);
            return;
        }
        self.hokbok_draw(k);
        Mind::new(self.game, self.runtime)
            .tower(k, &mut |mind, k| Rulers::of(mind).pokey_loses_part(k));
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
        self.game.drawing_mut().cursor = self.game.drawing().cursor.wrapping_add(4);
        self.game.drawing_mut().size_cursor = self.game.drawing().size_cursor.wrapping_add(1);
        let g = self.game.sprite(k).graphics() as usize;
        self.runtime.draw_multiple(self.game, k, &D[O[g]..O[g + 1]]);
        self.game
            .set_sprite_flags2(k, self.game.sprite(k).flags2().wrapping_sub(1));
        self.runtime.draw_shadow(self.game, k);
        self.game
            .set_sprite_flags2(k, self.game.sprite(k).flags2().wrapping_add(1));
    }

    pub fn sprite_d5_dig_game_guy(&mut self, k: usize) {
        self.digging_game_guy_draw(k);
        let refuses = (self.game.companion().kind != 0).then_some(0x18c);
        self.mind()
            .digging_host(k, DIGGING, 30, [14, 9], refuses, &mut |mind, _| {
                mind.host.initialize_secondary_item_minigame(mind.game, 1);
            });
    }

    pub fn sprite_aa_pikit(&mut self, k: usize) {
        self.runtime.pikit_draw(self.game, k);
        Mind::new(self.game, self.runtime).snatcher(k);
    }

    pub fn sprite_a8_green_zirro(&mut self, k: usize) {
        const G: [u8; 4] = [9, 10, 8, 7];
        self.game.set_sprite_object_priority(k, 0x30);
        if self.game.sprite(k).scratch_a() != 0 {
            if self.game.sprite(k).ai_state() == 0 {
                self.runtime.draw_single_small(self.game, k);
                Mind::new(self.game, self.runtime).falling_bomb(k);
            } else if self.game.sprite(k).ai_state() == 1 {
                self.runtime.draw_zirro_bomb(self.game, k);
                Mind::new(self.game, self.runtime).bomb_cloud(k);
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
        let has_bombs = self.game.sprite(k).kind() == 0xa8;
        Mind::new(self.game, self.runtime).bomb_flyer(k, has_bombs, &mut |mind, k| {
            mind.host.zirro_drop_bomb(mind.game, k)
        });
    }
}
