//! Skeletons of every kind.

use super::*;

impl<R: DwellersRuntime> Dwellers<'_, '_, R> {
    // Entries above the self-contained shop/platform tail retain an explicit
    // integration seam while their callees are migrated from the adjacent bank.

    pub fn stalfos_skellington(&mut self, k: usize) {
        const ANIM: [u8; 4] = [8, 9, 10, 11];
        Mind::new(self.game, self.runtime).skeleton_dodges(k);
        if self.game.sprite(k).z() == 0 {
            self.sprite_zazak_main(k);
            return;
        }
        self.game
            .set_sprite_graphics(k, ANIM[self.game.sprite(k).scratch_d() as usize]);
        self.runtime.dwellers_stalfos_draw(self.game, k);
        Mind::new(self.game, self.runtime).skeleton_in_air(k);
    }

    pub fn sprite_zazak_main(&mut self, k: usize) {
        const ANIM: [u8; 8] = [6, 4, 0, 2, 7, 5, 1, 3];
        if self.game.sprite(k).scratch_b() != 0 {
            self.fire_phlegm_draw(k);
            if self.body().sprite_return_if_inactive(k) {
                return;
            }
            self.game
                .set_sprite_graphics(k, self.game.scene().frame >> 1 & 1);
            self.body().sprite_check_damage_to_link(k);
            self.body().sprite_move_xy(k);
            if self.body().sprite_check_tile_collision(k) != 0 {
                self.game.set_sprite_state(k, 0);
                self.body().sprite_place_rupulse_spark_2(k);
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
            let d = self.body().sprite_direction_to_face_link(k).0;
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
            self.runtime.dwellers_stalfos_draw(self.game, k);
        } else {
            self.runtime.dwellers_zazak_draw(self.game, k);
        }
        let is_zazak = self.game.sprite(k).kind() == 0xa6;
        Mind::new(self.game, self.runtime).patrol(k, is_zazak, &mut |mind, k| {
            Dwellers::of(mind).sprite_spawn_fire_phlegm(k);
        });
    }

    pub fn sprite_91_stalfos_knight(&mut self, k: usize) {
        if self.game.sprite(k).ai_state() == 0 {
            self.runtime.prep_cel(self.game, k);
        } else {
            self.stalfos_knight_draw(k);
        }
        Mind::new(self.game, self.runtime).bone_knight(k);
    }
    pub fn sprite_85_yellow_stalfos(&mut self, k: usize) {
        const PRIO: [u8; 6] = [0x30, 0, 0, 0, 0x30, 0];
        if self.game.sprite(k).scratch_a() == 0 {
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityX, 1);
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityY, 1);
            if self.body().sprite_check_tile_collision(k) != 0 {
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
        Mind::new(self.game, self.runtime).head_thrower(
            k,
            &mut |mind, k| {
                Dwellers::of(mind).yellow_stalfos_animate(k);
            },
            &mut |mind, k| {
                Dwellers::of(mind).yellow_stalfos_emancipate_head(k);
            },
        );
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
        let cel = self.game.drawing().cursor;
        self.game.drawing_mut().cursor = cel.wrapping_add(4);
        self.runtime.draw_multiple(self.game, k, &D[i..i + 2]);
        self.game.drawing_mut().cursor = cel;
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
        self.game.drawing_mut().cursor = self.game.drawing().cursor.wrapping_add(4);
        self.game.drawing_mut().size_cursor = self.game.drawing().size_cursor.wrapping_add(1);
        self.runtime.draw_multiple(self.game, k, &D[i..i + 5]);
        self.game.drawing_mut().cursor = self.game.drawing().cursor.wrapping_sub(4);
        self.game.drawing_mut().size_cursor = self.game.drawing().size_cursor.wrapping_sub(1);
        self.runtime.draw_shadow_custom(self.game, k, 18);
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
        Mind::new(self.game, self.runtime).bone(k);
    }

    pub fn stalfos_throw_bone(&mut self, k: usize) {
        if let Some((j, x, y, z)) = self.runtime.spawn_dynamic(self.game, k, 0xa7) {
            self.game.set_sprite_scratch_a(j, 1);
            self.set_sprite_x(j, x);
            self.set_sprite_y(j, y);
            self.game.set_sprite_z(j, z);
            self.body().sprite_apply_speed_towards_link(j, 32);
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
    pub fn yellow_stalfos_animate(&mut self, k: usize) {
        const G: [u8; 4] = [6, 3, 1, 1];
        let d = self.game.sprite(k).scratch_d() as usize;
        self.game.set_sprite_graphics(k, G[d]);
        self.game
            .set_sprite_flags3(k, self.game.sprite(k).flags3() & !0x40);
    }
    pub fn yellow_stalfos_emancipate_head(&mut self, k: usize) {
        if let Some((j, x, y, _)) = self.runtime.spawn_dynamic(self.game, k, 2) {
            self.set_sprite_x(j, x);
            self.set_sprite_y(j, y);
            self.game.set_sprite_z(j, 13);
            self.body().sprite_apply_speed_towards_link(j, 16);
            self.game.set_sprite_main_delay(j, 255);
            self.game.set_sprite_aux1_delay(j, 32);
        }
    }

    pub fn sprite_7c_green_stalfos(&mut self, k: usize) {
        const FLAGS: [u8; 4] = [0x40, 0, 0, 0];
        const GFX: [u8; 4] = [0, 0, 1, 2];
        let d = self.game.sprite(k).scratch_d() as usize;
        self.game
            .set_sprite_cel_flags(k, self.game.sprite(k).cel_flags() & !0x40 | FLAGS[d]);
        self.game.set_sprite_graphics(k, GFX[d]);
        self.runtime.draw_single_large(self.game, k);
        Mind::new(self.game, self.runtime).shy_skull(k);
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
            if self.body().sprite_check_tile_collision(k) != 0 {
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
}
