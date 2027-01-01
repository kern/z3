//! Other creatures of dungeons.

use super::*;

impl<R: DwellersRuntime> Dwellers<'_, '_, R> {
    pub fn sprite_8f_blob(&mut self, k: usize) {
        if self.game.sprite(k).state() == 9 && self.game.sprite(k).scratch_e() != 0 {
            self.game.set_sprite_scratch_e(k, 0);
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityX, 1);
            let t = self.body().sprite_check_tile_collision(k);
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
        Mind::new(self.game, self.runtime).slime(k, 48);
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
            self.game.drawing_mut().cursor = self.game.drawing().cursor.wrapping_add(8);
            self.game.drawing_mut().size_cursor = self.game.drawing().size_cursor.wrapping_add(2);
            let i = if gfx == 14 { 0 } else { 2 };
            self.runtime.draw_multiple(self.game, k, &FEET[i..i + 2]);
        }
        self.runtime.draw_shadow(self.game, k);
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
        Mind::new(self.game, self.runtime).ice_man(k, &mut |mind, x, y, tile| {
            DwellersRuntime::update_common_tile(mind.host, mind.game, x, y, tile)
        });
    }

    pub fn zoro(&mut self, k: usize) {
        if self.game.sprite(k).scratch_c() == 0 {
            self.game.set_sprite_scratch_c(k, 1);
            if self.body().sprite_is_below_link(k).a != 0 {
                self.game.set_sprite_state(k, 0);
                return;
            }
        }
        self.runtime.draw_single_small(self.game, k);
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        self.body().sprite_check_damage_to_and_from_link(k);
        let s = self.game.sprite(k).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(k, s);
        self.game.set_sprite_graphics(k, s >> 1 & 1);
        self.game.set_sprite_signed_field(
            k,
            SpriteField::VelocityX,
            [16, -16][(s >> 2 & 1) as usize],
        );
        self.body().sprite_move_xy(k);
        if self.game.sprite(k).main_delay() == 0 && self.body().sprite_check_tile_collision(k) != 0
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
        if self.body().sprite_return_if_inactive(k) {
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
                self.body().sprite_check_damage_to_and_from_link(k);
                self.body().sprite_move_xy(k);
                let d = self.game.sprite(k).scratch_d();
                self.game.set_sprite_graphics(
                    k,
                    (self.game.scene().frame >> 1 & 1) + [18, 14, 12, 16][d as usize],
                );
                if self.game.sprite(k).main_delay() == 0
                    && self.body().sprite_check_tile_collision(k) != 0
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
        self.game.cast_mut().counter = 2;
        loop {
            let i = self.game.cast().counter as usize;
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
            let n = self.game.cast().counter.wrapping_sub(1);
            self.game.cast_mut().counter = n;
            if (n as i8) < 0 {
                break;
            }
        }
    }

    pub fn sprite_82_antifairy_circle(&mut self, k: usize) {
        self.runtime.draw_antifairy(self.game, k);
        Mind::new(self.game, self.runtime).circler(k, 0x15);
    }

    pub fn sprite_81_hover(&mut self, k: usize) {
        self.game
            .set_sprite_object_priority(k, self.game.sprite(k).object_priority() | 48);
        self.runtime.draw_single_large(self.game, k);
        Mind::new(self.game, self.runtime).skater(k);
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
        if self.game.pack().shield >= 3 {
            self.game.set_sprite_flags5(j, 0x20);
        }
        j as i32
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
                if self.game.pack().shield == 3 {
                    0x20
                } else {
                    0
                },
            );
            self.game.set_sprite_flags4(j, 0x14);
        }
    }

    pub fn sprite_9b_wizzrobe(&mut self, k: usize) {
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
        Mind::new(self.game, self.runtime)
            .wizard(k, &mut |mind, k| Dwellers::of(mind).wizzrobe_fire_beam(k));
    }

    pub fn sprite_90_wallmaster(&mut self, k: usize) {
        self.game
            .set_sprite_object_priority(k, self.game.sprite(k).object_priority() | 0x30);
        self.wall_master_draw(k);
        if self.game.sprite(k).state() != 9 {
            self.game.hero_mut().is_held = 0;
            self.game.hero_mut().untouchable = 0;
        }
        Mind::new(self.game, self.runtime).hand(
            k,
            &mut |mind| {
                DwellersRuntime::wallmaster_send_player_to_last_entrance(mind.host, mind.game)
            },
            &mut |mind| DwellersRuntime::link_initialize(mind.host, mind.game),
        );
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
        if self.game.sprite(k).cel_flags() & 1 == 0 && self.game.look().loaded_characters >= 3 {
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
        self.runtime.draw_single_large(self.game, k);
        self.body().sprite_check_tile_collision(k);
        Mind::new(self.game, self.runtime).turtle(k, &mut |mind, k| {
            Dwellers::of(mind).terrorpin_check_for_hammer(k);
        });
    }
    pub fn terrorpin_check_for_hammer(&mut self, k: usize) {
        if self.game.sprite(k).z() == 0
            && self.game.sprite(k).aux2_delay() == 0
            && self.game.sprite(k).floor() == self.game.hero().layer
            && self.game.hero().sword_y != Hero::NO_REACH
            && self.game.hero().item_in_hand & 0xa != 0
        {
            let mut hb = SpriteHitBox::default();
            self.body().player_setup_action_hit_box(&mut hb);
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
    pub fn sprite_8b_gibdo(&mut self, k: usize) {
        self.gibdo_draw(k);
        Mind::new(self.game, self.runtime).mummy(k);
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

    pub fn sprite_86_kodongo(&mut self, k: usize) {
        self.runtime.draw_single_large(self.game, k);
        Mind::new(self.game, self.runtime).lizard(
            k,
            &mut |mind, k| {
                Dwellers::of(mind).kodongo_set_direction(k);
            },
            &mut |mind, k| {
                Dwellers::of(mind).kodongo_spawn_fire(k);
            },
        );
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
    pub fn sprite_9c_zoro(&mut self, k: usize) {
        if self.game.sprite(k).scratch_e() != 0 {
            self.zoro(k)
        } else {
            self.babasu(k)
        }
    }
    pub fn sprite_prep_eyegore(&mut self, k: usize) {
        if matches!(self.game.room().shown.to_le_bytes()[0], 12 | 27 | 75 | 107) {
            self.game
                .set_sprite_scratch_b(k, self.game.sprite(k).scratch_b().wrapping_add(1));
            if self.game.sprite(k).kind() == 0x83 {
                self.game.set_sprite_deflection_bits(k, 0);
            }
        }
    }
    pub fn sprite_83_green_eyegore(&mut self, k: usize) {
        if self.game.sprite(k).scratch_b() == 0 {
            self.eyegore_main(k);
            return;
        }
        self.runtime.goriya_draw(self.game, k);
        let spits = self.game.sprite(k).kind() == 0x84;
        Mind::new(self.game, self.runtime).mimic(k, spits, &mut |mind, k| {
            Dwellers::of(mind).sprite_spawn_fire_phlegm(k);
        });
    }
    pub fn eyegore_main(&mut self, k: usize) {
        self.eyegore_draw(k);
        let is_red = self.game.sprite(k).kind() == 0x84;
        Mind::new(self.game, self.runtime).cyclops(k, is_red);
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
    pub fn sprite_94_pirogusu(&mut self, k: usize) {
        if self.game.sprite(k).scratch_e() != 0 {
            self.runtime.sprite_94_tile(self.game, k);
            return;
        }
        self.game
            .set_sprite_object_priority(k, self.game.sprite(k).object_priority() | 0x30);
        self.pirogusu_draw(k);
        Mind::new(self.game, self.runtime).eel(
            k,
            &mut |mind, k| DwellersRuntime::spawn_small_splash(mind.host, mind.game, k),
            &mut |mind, k| Dwellers::of(mind).pirogusu_spawn_splash(k),
        );
    }
    pub fn pirogusu_spawn_splash(&mut self, k: usize) {
        const T: [u8; 4] = [3, 4, 5, 4];
        if (k ^ self.game.scene().frame as usize) & 3 != 0 {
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
            self.game.cast_mut().x = self.game.cast().x.wrapping_add(4);
            self.game.cast_mut().y = self.game.cast().y.wrapping_add(4);
            self.runtime.draw_single_small(self.game, k);
        } else {
            self.runtime.draw_single_large(self.game, k);
        }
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
        let _delay = self.game.sprite(k).main_delay();
        Mind::new(self.game, self.runtime).flame(
            k,
            &mut |mind, k| DwellersRuntime::draw_single_large(mind.host, mind.game, k),
            &mut |mind, k| Dwellers::of(mind).flame_draw(k),
        );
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
        Mind::new(self.game, self.runtime).water_drop(k);
    }

    pub fn sprite_99_pengator(&mut self, k: usize) {
        const BASE: [u8; 4] = [5, 0, 10, 15];
        let d = self.game.sprite(k).scratch_d() as usize;
        self.game
            .set_sprite_graphics(k, self.game.sprite(k).scratch_a() + BASE[d]);
        self.pengator_draw(k);
        Mind::new(self.game, self.runtime).penguin(k);
    }
}
