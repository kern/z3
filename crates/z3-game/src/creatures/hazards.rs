//! Switches, statues, tiles and mines.

use super::*;

impl<R: CreaturesRuntime> Creatures<'_, '_, R> {
    pub fn sprite_1c_statue(&mut self, k: usize) {
        if self.game.sprite(k).scratch_d() != 0 {
            self.game.set_sprite_scratch_d(k, 0);
            self.game.hero_mut().gait = 0;
            self.game.hero_mut().pushes = 0;
        }
        if self.game.sprite(k).main_delay() != 0 {
            self.game.set_sprite_scratch_d(k, 1);
            self.game.hero_mut().pushes = 129;
            self.game.hero_mut().gait = 8;
        }
        self.movable_statue_draw(k);
        Mind::new(self.game, self.runtime).push_statue(
            k,
            &mut |mind, k| Creatures::of(mind).statue_block_sprites(k),
            &mut |mind, k| Creatures::of(mind).statue_check_for_switch(k),
            &mut |mind| CreaturesRuntime::repel_dash(mind.host, mind.game),
        );
    }

    pub fn statue_check_for_switch(&mut self, k: usize) -> bool {
        const X: [i8; 4] = [3, 12, 3, 12];
        const Y: [i8; 4] = [3, 3, 12, 12];
        for i in (0..4).rev() {
            let x = self.sprite_x(k).wrapping_add(X[i] as u16);
            let y = self.sprite_y(k).wrapping_add(Y[i] as u16);
            let t = self
                .runtime
                .get_tile_attribute(self.game, self.game.sprite(k).floor(), x, y);
            if !matches!(t, 0x23 | 0x24 | 0x25 | 0x3b) {
                return false;
            }
        }
        true
    }

    pub fn statue_block_sprites(&mut self, k: usize) {
        let cx = self.sprite_x(k);
        let cy = self.sprite_y(k);
        for j in (0..16).rev() {
            if self.game.sprite(j).kind() == 0x1c
                || j == k
                || ((j as u8) ^ self.game.scene().frame) & 1 != 0
                || self.game.sprite(j).state() < 9
            {
                continue;
            }
            let x = self.sprite_x(j);
            let y = self.sprite_y(j);
            if cx.wrapping_sub(x).wrapping_add(12) < 24 && cy.wrapping_sub(y).wrapping_add(12) < 36
            {
                self.game.set_sprite_scratch_f(j, 4);
                let (vx, vy) = self
                    .runtime
                    .project_speed_towards_location(self.game, k, x, y, 32);
                self.game.set_sprite_recoil_y(j, vy as u8);
                self.game.set_sprite_recoil_x(j, vx as u8);
            }
        }
    }

    pub fn sprite_37_waterfall(&mut self, k: usize) {
        match self.game.sprite(k).subtype2() {
            0 => self.waterfall(k),
            1 => self.sprite_bat_crash(k),
            _ => {}
        }
    }

    pub fn waterfall(&mut self, k: usize) {
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        if self.body().sprite_check_damage_to_link_same_layer(k) {
            if self.game.area().number.to_le_bytes()[0] == 0x43 {
                self.runtime.ancilla_add_gt_cutscene(self.game);
            } else {
                self.runtime.ancilla_add_waterfall_splash(self.game);
            }
        }
    }

    pub fn sprite_21_water_switch(&mut self, k: usize) {
        self.push_switch_draw(k);
        Mind::new(self.game, self.runtime).lever(k);
    }

    pub fn push_switch_draw(&mut self, k: usize) {
        const O: [(i8, i8, u8, u8); 40] = [
            (4, 20, 0xdc, 0x20),
            (4, 12, 0xdd, 0x20),
            (4, 12, 0xdd, 0x20),
            (4, 12, 0xdd, 0x20),
            (0, 0, 0xca, 0x20),
            (3, 12, 0xdd, 0x20),
            (3, 20, 0xdc, 0x20),
            (3, 20, 0xdc, 0x20),
            (3, 20, 0xdc, 0x20),
            (0, 0, 0xca, 0x20),
            (-8, 8, 0xea, 0x20),
            (0, 8, 0xeb, 0x20),
            (-8, 16, 0xfa, 0x20),
            (0, 16, 0xfb, 0x20),
            (0, 0, 0xca, 0x20),
            (-12, 4, 0xcc, 0x20),
            (-4, 4, 0xcd, 0x20),
            (-4, 4, 0xcd, 0x20),
            (-4, 4, 0xcd, 0x20),
            (0, 0, 0xca, 0x20),
            (-10, 4, 0xcc, 0x20),
            (-4, 4, 0xcd, 0x20),
            (-4, 4, 0xcd, 0x20),
            (-4, 4, 0xcd, 0x20),
            (0, 0, 0xca, 0x20),
            (-8, 4, 0xcc, 0x20),
            (-4, 4, 0xcd, 0x20),
            (-4, 4, 0xcd, 0x20),
            (-4, 4, 0xcd, 0x20),
            (0, 0, 0xca, 0x20),
            (4, 3, 0xe2, 0x20),
            (-6, 4, 0xcc, 0x20),
            (-4, 4, 0xcd, 0x20),
            (-4, 4, 0xcd, 0x20),
            (0, 0, 0xca, 0x20),
            (4, 3, 0xf1, 0x20),
            (-6, 4, 0xcc, 0x20),
            (-4, 4, 0xcd, 0x20),
            (-4, 4, 0xcd, 0x20),
            (0, 0, 0xca, 0x20),
        ];
        const WH: [u8; 16] = [8, 6, 16, 16, 16, 8, 16, 8, 16, 8, 16, 8, 16, 3, 16, 8];
        self.body().cel_allocate_defer_to_player(k);
        let Some((_x, _y, _prep_flags)) = self.runtime.prep_cel_with_flags(self.game, k) else {
            return;
        };
        let d = usize::from(self.game.sprite(k).scratch_d());
        let flags = if self.game.look().is_swapped != 0 {
            self.game.sprite(k).cel_flags() | 0xe
        } else {
            self.game.sprite(k).cel_flags() & !0xe
        };
        self.game.set_sprite_cel_flags(k, flags);
        let r1 = self.game.sprite(k).scratch_b() >> 2 & 3;
        let map = u16::from_le_bytes(self.game.work().drawn_at);
        let xv = (map as u8).wrapping_sub(r1);
        let yv = (map >> 8) as u8 - (r1 >> 1);
        // C reserves one cel entry, then writes five entries starting at the
        // next one without advancing the shared pointer past those writes.
        let cel_start = self.game.drawing().cursor.wrapping_add(4);
        let ext_start = self.game.drawing().size_cursor.wrapping_add(1);
        self.game.drawing_mut().cursor = cel_start;
        self.game.drawing_mut().size_cursor = ext_start;
        for (i, &(ox, oy, ch, fl)) in O[d * 5..d * 5 + 5].iter().enumerate() {
            let size = if i == 4 { 2 } else { 0 };
            let piece_x = if i == 4 { map as u8 } else { xv };
            let piece_y = if i == 4 { (map >> 8) as u8 } else { yv };
            self.runtime.emit_cel_sized(
                self.game,
                k,
                (
                    piece_x.wrapping_add(ox as u8),
                    piece_y.wrapping_add(oy as u8),
                    ch,
                    fl | flags,
                    size,
                ),
            );
        }
        self.game.drawing_mut().cursor = cel_start;
        self.game.drawing_mut().size_cursor = ext_start;
        self.body().sprite_correct_cel_entries(k, 4, 0xff);
        if self.game.sprite(k).floor() != self.game.hero().layer {
            return;
        }
        self.game.set_sprite_scratch_c(k, 0);
        let hit_x = self.sprite_x(k).wrapping_add(O[d * 4].0 as i16 as u16);
        let hit_y = self.sprite_y(k).wrapping_add(O[d * 4].1 as i16 as u16);
        let overlaps = self.runtime.check_player_hitbox_overlap(
            self.game,
            hit_x,
            hit_y,
            WH[d * 2],
            WH[d * 2 + 1],
        );
        if overlaps {
            let old_y = self.sprite_y(k);
            self.set_sprite_y(k, old_y.wrapping_add(19));
            let direction = self.body().sprite_direction_to_face_link(k).0;
            self.set_sprite_y(k, old_y);
            if direction == 0 && self.game.hero().facing == 4 {
                self.game.set_sprite_scratch_c(k, 1);
            }
        } else if !self.body().sprite_check_damage_to_link_same_layer(k) {
            return;
        }
        self.body().sprite_nullify_hookshot_drag();
        self.game.hero_mut().gait = 0;
        self.runtime.repel_dash(self.game);
    }

    pub fn sprite_1e_crystal_switch(&mut self, k: usize) {
        let pal = [2u8, 4][usize::from(self.game.room().barriers & 1)];
        self.game
            .set_sprite_cel_flags(k, (self.game.sprite(k).cel_flags() & !0xe) | pal);
        self.body().cel_allocate_defer_to_player(k);
        self.runtime.draw_single_large(self.game, k);
        Mind::new(self.game, self.runtime).switch(
            k,
            &mut |mind| CreaturesRuntime::repel_dash(mind.host, mind.game),
            &mut |mind, k, a, b| {
                CreaturesRuntime::garnish_spawn_sparkle(mind.host, mind.game, k, a, b)
            },
        );
    }

    pub fn sprite_magic_bat_spawn_lightning(&mut self, k: usize) {
        const XV: [i8; 4] = [-8, -4, 4, 8];
        const ST2: [u8; 4] = [0, 0x11, 0x22, 0x33];
        for _ in 0..4 {
            let Some(j) = self.runtime.spawn_dynamic(self.game, k, 0x3a) else {
                continue;
            };
            self.runtime.sfx3_with_pan(self.game, k, 1);
            self.runtime.set_spawned_coordinates(self.game, j);
            let x = u16::from_le_bytes([self.game.sprite(j).x_low(), self.game.sprite(j).x_high()])
                .wrapping_add(4);
            let y = u16::from_le_bytes([self.game.sprite(j).y_low(), self.game.sprite(j).y_high()])
                .wrapping_add(12)
                .wrapping_sub(u16::from(self.game.sprite(k).z()));
            self.set_sprite_x(j, x);
            self.set_sprite_y(j, y);
            self.game.set_sprite_z(j, 0);
            self.game.set_sprite_velocity_y(j, 24);
            self.game.set_sprite_head_direction(j, 24);
            self.game.set_sprite_ignore_projectile(j, 24);
            self.game.set_sprite_flags2(j, 0x80);
            self.game.set_sprite_flags3(j, 3);
            self.game.set_sprite_cel_flags(j, 3);
            self.game.set_sprite_main_delay(j, 32);
            self.game.set_sprite_graphics(j, 2);
            let g = self.game.sprite(k).scratch_g();
            self.game.set_sprite_velocity_x(j, XV[usize::from(g)] as u8);
            self.game.set_sprite_subtype2(j, ST2[usize::from(g)]);
            self.game.set_sprite_floor(j, 2);
            self.game.set_sprite_scratch_g(k, g.wrapping_add(1));
        }
    }

    pub fn movable_statue_draw(&mut self, k: usize) {
        const D: [(i8, i8, u16, u8); 3] =
            [(0, -8, 0x00c2, 0), (8, -8, 0x40c2, 0), (0, 0, 0x00c0, 2)];
        self.runtime.draw_multiple_player_deferred(self.game, k, &D);
    }

    pub fn sprite_d4_landmine(&mut self, k: usize) {
        self.landmine_draw(k);
        Mind::new(self.game, self.runtime).mine(
            k,
            &mut |mind, k| {
                CreaturesRuntime::landmine_check_detonation_from_hammer(mind.host, mind.game, k)
            },
            &mut |mind, k| CreaturesRuntime::spawn_bomb(mind.host, mind.game, k),
            &mut |mind, k| CreaturesRuntime::calculate_sfx_pan(mind.host, mind.game, k),
        );
    }

    pub fn landmine_draw(&mut self, k: usize) {
        const P: [(i8, i8, u16, u8); 2] = [(0, 4, 0x0070, 0), (8, 4, 0x4070, 0)];
        self.body().cel_allocate_from_region_b(8);
        if self.game.look().loaded_characters < 3 {
            self.runtime.draw_multiple(self.game, k, &P);
        }
    }

    pub fn sprite_33_rupee_pull(&mut self, k: usize) {
        let _ = self.runtime.prep_cel(self.game, k);
        if self.body().sprite_return_if_inactive(k) || self.body().sprite_check_if_link_is_busy() {
            return;
        }
        if self.body().sprite_check_damage_to_link_same_layer(k) {
            self.game.hero_mut().pulls_character = 1;
            self.game.set_sprite_scratch_a(k, 1);
        } else if self.game.sprite(k).scratch_a() != 0 {
            self.game.hero_mut().pulls_character = 0;
            if self.game.hero().carries & 1 != 0 {
                self.game.set_sprite_state(k, 0);
                self.runtime.rupee_pull_spawn_prize(self.game, k);
                self.runtime.spawn_poof_garnish(self.game, k);
            }
        }
    }

    pub fn sprite_3a_magic_bat(&mut self, k: usize) {
        if self.game.sprite(k).head_direction() != 0 {
            self.runtime.sprite_mad_batter_bolt(self.game, k);
            return;
        }
        if self.game.sprite(k).ai_state() != 0 {
            self.runtime.draw_single_large(self.game, k);
        }
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        self.body().sprite_move_xy(k);
        self.body().sprite_move_z(k);
        match self.game.sprite(k).ai_state() {
            0 => {
                if self.game.pack().magic_savings >= 2
                    || !self.body().sprite_check_damage_to_link_same_layer(k)
                {
                    return;
                }
                for i in (0..5).rev() {
                    if self.game.ancilla(i).kind() == 0x1a {
                        self.sprite_spawn_superficial_bomb_blast(k);
                        let pan = self.runtime.calculate_sfx_pan(self.game, k);
                        self.game.sounds_mut().ambient = pan | 0xd;
                        self.game.set_sprite_ai_state(k, 1);
                        self.game.set_sprite_scratch_a(k, 20);
                        self.game.hero_mut().is_held = 1;
                        self.game
                            .set_sprite_cel_flags(k, self.game.sprite(k).cel_flags() | 32);
                        return;
                    }
                }
            }
            1 => {
                if self.game.sprite(k).main_delay() == 0 {
                    let a = self.game.sprite(k).scratch_a().wrapping_sub(1);
                    self.game.set_sprite_scratch_a(k, a);
                    self.game.set_sprite_main_delay(k, a);
                    if a != 1 {
                        self.game.set_sprite_velocity_z(k, a >> 2);
                        let accel = [(-8i8) as u8, 7][usize::from(a & 1)];
                        self.game.set_sprite_velocity_x(
                            k,
                            self.game.sprite(k).velocity_x().wrapping_add(accel),
                        );
                        self.game
                            .set_sprite_graphics(k, self.game.sprite(k).graphics() ^ 1);
                    } else {
                        self.body().sprite_show_message_unconditional(0x110);
                        self.game.set_sprite_ai_state(k, 2);
                        self.game.set_sprite_graphics(k, 0);
                        self.game.set_sprite_velocity_z(k, 0);
                        self.game.set_sprite_velocity_x(k, 0);
                        self.game.set_sprite_main_delay(k, 255);
                    }
                }
            }
            2 => {
                let d = self.game.sprite(k).main_delay();
                if d == 0 {
                    self.game.set_sprite_ai_state(k, 3);
                    self.game.set_sprite_aux1_delay(k, 64);
                }
                const FL: [u8; 8] = [0xa, 4, 2, 4, 2, 0xa, 4, 2];
                self.game.set_sprite_cel_flags(
                    k,
                    (self.game.sprite(k).cel_flags() & !0xe) | FL[usize::from(d >> 1 & 7)],
                );
                if d == 240 {
                    self.sprite_magic_bat_spawn_lightning(k);
                }
            }
            3 => {
                let d = self.game.sprite(k).aux1_delay();
                if d == 0 {
                    self.body().sprite_show_message_unconditional(0x111);
                    self.runtime.palette_restore_bg_and_hud(self.game);
                    self.game.display_mut().colors_changed =
                        self.game.display().colors_changed.wrapping_add(1);
                    self.game.set_sprite_ai_state(k, 4);
                    self.game.pack_mut().magic_savings = 1;
                    self.runtime.hud_refresh_icon(self.game);
                } else if d == 0x10 {
                    self.game.look_mut().flashes = 0x10;
                }
            }
            4 => {
                self.sprite_spawn_dummy_death_animation(k);
                self.game.set_sprite_state(k, 0);
                self.game.hero_mut().is_held = 0;
            }
            _ => {}
        }
    }

    pub fn sprite_38_eye_statue(&mut self, k: usize) {
        if self.game.sprite(k).scratch_b() != 0 {
            return;
        }
        if self.runtime.prep_cel(self.game, k).is_none() || self.body().sprite_return_if_inactive(k)
        {
            return;
        }
        if self.body().sprite_direction_to_face_link(k).0 == 2
            && self.game.sprite(k).unknown2() == 9
        {
            self.game.room_mut().water_puzzle = self.game.room().water_puzzle.wrapping_add(1);
            self.game.set_sprite_scratch_b(k, 1);
        }
    }
}
