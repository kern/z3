//! The great fairy.

use super::*;

impl<R: RulersRuntime> Rulers<'_, '_, R> {
    pub fn sprite_draw_antfairy(&mut self, k: usize) {
        const D: [DrawPiece; 30] = [
            (4, 2, 0x02e1, 0),
            (4, -3, 0x02e3, 0),
            (-1, 2, 0x02e3, 0),
            (9, 2, 0x02e3, 0),
            (4, 7, 0x02e3, 0),
            (4, 2, 0x02e1, 0),
            (3, -3, 0x02e3, 0),
            (9, 1, 0x02e3, 0),
            (-1, 3, 0x02e3, 0),
            (5, 7, 0x02e3, 0),
            (4, 2, 0x02e1, 0),
            (1, -3, 0x02e3, 0),
            (9, -1, 0x02e3, 0),
            (-1, 5, 0x02e3, 0),
            (7, 7, 0x02e3, 0),
            (4, 2, 0x02e1, 0),
            (0, -2, 0x02e3, 0),
            (8, -2, 0x02e3, 0),
            (0, 6, 0x02e3, 0),
            (8, 6, 0x02e3, 0),
            (4, 2, 0x02e1, 0),
            (7, -3, 0x02e3, 0),
            (-1, -1, 0x02e3, 0),
            (9, 5, 0x02e3, 0),
            (1, 7, 0x02e3, 0),
            (4, 2, 0x02e1, 0),
            (5, -3, 0x02e3, 0),
            (-1, 1, 0x02e3, 0),
            (9, 3, 0x02e3, 0),
            (3, 7, 0x02e3, 0),
        ];
        let s = self.game.sprite(k).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(k, s);
        if s & 1 | self.game.scene().step | self.game.cast().are_paused == 0 {
            let g = self.game.sprite(k).graphics().wrapping_add(1);
            self.game.set_sprite_graphics(k, if g == 6 { 0 } else { g });
        }
        let i = self.game.sprite(k).graphics() as usize * 5;
        self.runtime.draw_multiple(self.game, k, &D[i..i + 5]);
    }

    pub fn sprite_c8_big_fairy(&mut self, k: usize) {
        if self.game.sprite(k).head_direction() != 0 {
            self.sprite_fairy_cloud(k);
        } else {
            self.sprite_big_fairy(k);
        }
    }
    pub fn big_faerie_draw(&mut self, k: usize) {
        const D: [DrawPiece; 16] = [
            (-4, -8, 0x008e, 2),
            (4, -8, 0x408e, 2),
            (-4, 8, 0x00ae, 2),
            (4, 8, 0x40ae, 2),
            (-4, -8, 0x008c, 2),
            (4, -8, 0x408c, 2),
            (-4, 8, 0x00ac, 2),
            (4, 8, 0x40ac, 2),
            (-4, -8, 0x008a, 2),
            (4, -8, 0x408a, 2),
            (-4, 8, 0x00aa, 2),
            (4, 8, 0x40aa, 2),
            (-4, -8, 0x008c, 2),
            (4, -8, 0x408c, 2),
            (-4, 8, 0x00ac, 2),
            (4, 8, 0x40ac, 2),
        ];
        let i = self.game.sprite(k).graphics() as usize * 4;
        self.runtime.draw_multiple(self.game, k, &D[i..i + 4]);
        self.runtime.draw_shadow(self.game, k);
    }
    pub fn faerie_cloud_draw(&mut self, k: usize) {
        const XY: [i8; 8] = [-12, -6, 0, 6, 12, 18, 0, 6];
        let a = self.game.sprite(k).scratch_a();
        if (a as i8) >= 0 && a & self.game.sprite(k).subtype2() == 0 {
            let x = XY[(self.runtime.random_number(self.game) & 7) as usize];
            let y = XY[(self.runtime.random_number(self.game) & 7) as usize];
            self.runtime.garnish_spawn_sparkle(self.game, k, x, y);
        }
    }
    pub fn sprite_fairy_cloud(&mut self, k: usize) {
        self.runtime.prep_cel(self.game, k);
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        self.game
            .set_sprite_subtype2(k, self.game.sprite(k).subtype2().wrapping_add(1));
        self.faerie_cloud_draw(k);
        if self.game.sprite(k).subtype2() & 31 == 0 {
            self.runtime.sfx2_with_pan(self.game, k, 0x31);
        }
        match self.game.sprite(k).ai_state() {
            0 => {
                self.game.set_sprite_scratch_a(k, 0);
                self.body().sprite_apply_speed_towards_link(k, 8);
                self.body().sprite_move_xy(k);
                self.body().sprite_get_16_bit_coords(k);
                if self
                    .game
                    .hero()
                    .x
                    .wrapping_sub(self.game.cast().x)
                    .wrapping_add(3)
                    < 6
                    && self
                        .game
                        .hero()
                        .y
                        .wrapping_sub(self.game.cast().y)
                        .wrapping_add(11)
                        < 6
                {
                    self.game.add_amount(Amount::HealthRefill, 0xa0);
                    self.game.set_sprite_ai_state(k, 1);
                }
            }
            1 => {
                if self.game.amount(Amount::Health) == self.game.amount(Amount::MaxHealth) {
                    self.game.set_sprite_ai_state(k, 2);
                    self.game.set_sprite_aux2_delay(0, 112);
                }
            }
            2 => {
                let a = self.game.sprite(k).scratch_a();
                if self.game.sprite(k).subtype2() & 15 == 0 && (a as i8) >= 0 {
                    let a = a.wrapping_mul(2).wrapping_add(1);
                    self.game.set_sprite_scratch_a(k, a);
                    if a >= 0x80 {
                        self.game.set_sprite_scratch_a(k, 255);
                        self.game.hero_mut().is_held = 0;
                        self.game.set_sprite_state(k, 0);
                    }
                }
            }
            _ => {}
        }
    }
    pub fn sprite_big_fairy(&mut self, k: usize) {
        let mut i = self.game.sprite(k).aux2_delay();
        if i != 0 && i < 0x40 {
            i -= 1;
            if i == 0 {
                self.game.set_sprite_state(k, 0);
            }
            if i & 1 != 0 {
                return;
            }
        }
        self.big_faerie_draw(k);
        let g = self.game.sprite(k).scratch_g().wrapping_sub(1);
        self.game.set_sprite_scratch_g(k, g);
        if (g as i8) < 0 {
            self.game.set_sprite_scratch_g(k, 5);
            self.game
                .set_sprite_graphics(k, self.game.sprite(k).graphics().wrapping_add(1) & 3);
        }
        Mind::new(self.game, self.runtime).big_fairy(
            k,
            &mut |mind, k| Rulers::of(mind).faerie_cloud_draw(k),
            &mut |mind, source, kind| {
                RulersRuntime::spawn_dynamic(mind.host, mind.game, source, kind)
            },
            &mut |mind, slot| RulersRuntime::set_spawned_coordinates(mind.host, mind.game, slot),
        );
    }
}
