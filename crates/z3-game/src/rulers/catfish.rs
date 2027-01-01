//! The great catfish.

use super::*;

impl<R: RulersRuntime> Rulers<'_, '_, R> {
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
        self.game.cast_mut().x = self.game.cast().x.wrapping_add(4);
        self.runtime.draw_multiple(
            self.game,
            k,
            &BODY[(g as usize - 1) * 2..(g as usize - 1) * 2 + 2],
        );
        self.game.cast_mut().y = self
            .game
            .cast()
            .y
            .wrapping_add(self.game.sprite(k).z() as u16);
        let j = (self.game.sprite(k).z() >> 2).min(2) as usize;
        self.game.drawing_mut().cursor = self.game.drawing().cursor.wrapping_add(8);
        self.game.drawing_mut().size_cursor = self.game.drawing().size_cursor.wrapping_add(2);
        self.runtime
            .draw_multiple(self.game, k, &RIPPLE[j * 3..j * 3 + 3]);
        self.body().sprite_get_16_bit_coords(k);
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
            if self.game.scene().step == 0 && self.body().sprite_check_damage_to_link_same_layer(k)
            {
                self.game.set_sprite_state(k, 0);
                self.game.hero_mut().receipt_method = 0;
                self.runtime
                    .link_receive_item(self.game, self.game.sprite(k).scratch_a(), 0);
            }
        }
        if self.game.sprite(k).aux3_delay() != 0 {
            self.body().cel_allocate_from_region_c(8);
        }
        self.runtime.draw_single_large(self.game, k);
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        self.body().sprite_move_xyz(k);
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
        let has_given = self.game.pack().quake != 0;
        self.mind()
            .great_fish(k, [0x12a, 0x12b], has_given, &mut |mind, k, what| {
                let mut bank = Rulers::of(mind);
                match what {
                    GreatFish::Plops => bank.catfish_spawn_plop(k),
                    GreatFish::Splashes => {
                        let _ = bank.sprite_spawn_water_splash(k);
                    }
                    GreatFish::Gives => bank.catfish_regurgitate_medallion(k),
                    GreatFish::Spits => {
                        if bank.runtime.random_number(bank.game) & 1 != 0 {
                            bank.sprite_spawn_bomb(k);
                        } else {
                            bank.runtime.spawn_fireball(bank.game, k);
                        }
                    }
                }
            });
    }
}
