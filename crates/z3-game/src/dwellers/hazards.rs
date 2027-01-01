//! Blocks, bumpers, tiles and bars of fire.

use super::*;

impl<R: DwellersRuntime> Dwellers<'_, '_, R> {
    pub fn sprite_7d_big_spike(&mut self, k: usize) {
        self.runtime.spike_trap_draw(self.game, k);
        Mind::new(self.game, self.runtime).spike(k);
    }

    pub fn sprite_laser_beam(&mut self, k: usize) {
        self.runtime.draw_single_small(self.game, k);
        Mind::new(self.game, self.runtime).laser(k, &mut |mind, k| {
            Dwellers::of(mind).laser_beam_build_up_garnish(k)
        });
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
            if self.game.pack().shield == 3 {
                self.game.set_sprite_flags5(j, 32);
            }
            self.runtime.queue_sfx3(self.game, k, 0x19);
        }
    }
    pub fn sprite_95_laser_eye_left(&mut self, k: usize) {
        if self.game.sprite(k).scratch_a() != 0 {
            self.sprite_laser_beam(k);
            return;
        }
        self.laser_eye_draw(k);
        Mind::new(self.game, self.runtime).laser_eye(k, &mut |mind, k| {
            Dwellers::of(mind).laser_eye_fire_beam(k);
        });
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

    pub fn spike_trap_draw(&mut self, k: usize) {
        const D: [DrawPiece; 4] = [
            (-8, -8, 0x00c4, 2),
            (8, -8, 0x40c4, 2),
            (-8, 8, 0x80c4, 2),
            (8, 8, 0xc0c4, 2),
        ];
        self.runtime.draw_multiple(self.game, k, &D);
    }
    pub fn sprite_7e_firebar_clockwise(&mut self, k: usize) {
        self.firebar_main(k);
        const STEPS: [i16; 4] = [-2, 2, -1, 1];
        let is_slow = self.game.room().dungeon.to_le_bytes()[0] == 18;
        let way = usize::from(self.game.sprite(k).kind() - 0x7e) + usize::from(is_slow) * 2;
        Mind::new(self.game, self.runtime).firebar(k, STEPS[way]);
    }
    pub fn firebar_main(&mut self, k: usize) {
        let Some((x, y, base_flags)) = self.runtime.firebar_prep_cel(self.game, k) else {
            return;
        };
        self.game.cast_mut().temporary = base_flags;
        let angle =
            self.game.sprite(k).scratch_a() as u16 | (self.game.sprite(k).scratch_b() as u16) << 8;
        let s = swing(angle, 0x40);
        let c = swing((angle + 0x80) & 0x1ff, 0x40);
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
        self.body().sprite_correct_cel_entries(k, 3, 0xff);
        if ((k as u8) ^ self.game.scene().frame) & 3 == 0
            && self.game.scene().step == 0
            && self.game.cast().are_paused == 0
        {
            let lx = self.game.hero().x;
            let ly = self.game.hero().y;
            for index in first..first + 4 {
                let piece = cel::read(self.game, index);
                if cel::size(self.game, index) & 1 == 0
                    && (u16::from(piece.x)
                        .wrapping_add(self.game.camera().back_x)
                        .wrapping_sub(lx)
                        .wrapping_add(12) as u8)
                        < 24
                    && piece.y < 0xf0
                    && (u16::from(piece.y)
                        .wrapping_add(self.game.camera().back_y)
                        .wrapping_sub(ly)
                        .wrapping_add(4) as u8)
                        < 16
                {
                    self.body().sprite_attempt_damage_to_link_plus_recoil(k);
                }
            }
        }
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
    pub fn sprite_94_tile(&mut self, k: usize) {
        self.game.set_sprite_object_priority(k, 0x30);
        self.flying_tile_draw(k);
        Mind::new(self.game, self.runtime).loose_tile(
            k,
            &mut |mind, k| {
                let sprite = mind.game.sprite(k);
                let y = u16::from(sprite.y_low().wrapping_add(8)) | u16::from(sprite.y_high()) << 8;
                let bank = Dwellers::of(mind);
                let x = bank.sprite_x(k);
                bank.runtime.update_common_tile(bank.game, x, y, 6);
            },
            &mut |mind, k| {
                mind.sfx2(k, 0x1f);
                mind.game.set_sprite_state(k, 6);
                mind.game.set_sprite_main_delay(k, 31);
                mind.game.set_sprite_kind(k, 0xec);
                mind.game.set_sprite_hit_timer(k, 0);
                mind.game.set_sprite_scratch_c(k, 0x80);
            },
        );
    }

    pub fn firesnake_spawn_fireball(&mut self, j: usize) {
        if (j ^ self.game.scene().frame as usize) & 7 != 0 {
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
        self.runtime.draw_single_large(self.game, k);
        Mind::new(self.game, self.runtime).fire_snake(k, &mut |mind, k| {
            Dwellers::of(mind).firesnake_spawn_fireball(k);
        });
    }

    pub fn sprite_93_bumper(&mut self, k: usize) {
        self.bumper_draw(k);
        Mind::new(self.game, self.runtime).bumper(k, &mut |mind| {
            DwellersRuntime::link_reset_swimming(mind.host, mind.game)
        });
    }

    pub fn spike_block_check_statue_collision(&self, k: usize) -> bool {
        for j in (0..16).rev() {
            if (j ^ self.game.scene().frame as usize) & 1 == 0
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
            Mind::new(self.game, self.runtime).sliding_block(k, &mut |mind, k| {
                Dwellers::of(mind).spike_block_check_statue_collision(k)
            });
            return;
        }
        self.runtime.allocate_cel_region_b(self.game, 4);
        self.runtime.draw_single_large(self.game, k);
        Mind::new(self.game, self.runtime).loose_block(k, &mut |mind, k, tile| {
            let bank = Dwellers::of(mind);
            let (x, y) = (bank.sprite_x(k), bank.sprite_y(k));
            bank.runtime.update_common_tile(bank.game, x, y, tile);
        });
    }

    pub fn sprite_ba_whirlpool(&mut self, k: usize) {
        let _screen = self.game.area().number.to_le_bytes()[0];
        Mind::new(self.game, self.runtime).whirlpool(
            k,
            &mut |mind, k| DwellersRuntime::prep_cel(mind.host, mind.game, k),
            &mut |mind, bytes| DwellersRuntime::allocate_cel_region_b(mind.host, mind.game, bytes),
            &mut |mind, k| DwellersRuntime::draw_single_large(mind.host, mind.game, k),
        );
    }
}
