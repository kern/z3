//! The thief who fears light.

use super::*;

impl<R: RulersRuntime> Rulers<'_, '_, R> {
    pub fn sprite_prep_blind_prepare_battle(&mut self, k: usize) {
        if self.game.companion().kind != 6 && self.game.room().progress & 0x2000 != 0 {
            self.game.set_sprite_aux2_delay(k, 96);
            self.game.set_sprite_scratch_c(k, 1);
            self.game.set_sprite_scratch_d(k, 2);
            self.game.set_sprite_head_direction(k, 4);
            self.game.set_sprite_graphics(k, 7);
            self.game.cast_mut().maiden_step = 0;
        } else {
            self.game.set_sprite_state(k, 0);
        }
    }
    pub fn blind_laser_spawn_trail_garnish(&mut self, j: usize) {
        let k = self.runtime.garnish_alloc_overwrite_old(self.game);
        self.game.set_garnish_kind(k, 15);
        self.game.set_garnish_active_marker(15);
        self.game
            .set_garnish_cel_flags(k, self.game.sprite(j).graphics());
        self.game.set_garnish_source_sprite(k, j as u8);
        self.game.set_garnish_x_low(k, self.game.sprite(j).x_low());
        self.game
            .set_garnish_x_high(k, self.game.sprite(j).x_high());
        let y = self.sprite_y(j).wrapping_add(16);
        self.game.set_garnish_y_low(k, y as u8);
        self.game.set_garnish_y_high(k, (y >> 8) as u8);
        self.game.set_garnish_countdown(k, 10);
    }
    pub fn sprite_blind_head(&mut self, k: usize) {
        const CH: [u8; 16] = [
            0x86, 0x86, 0x84, 0x82, 0x80, 0x82, 0x84, 0x86, 0x86, 0x86, 0x88, 0x8a, 0x8c, 0x8a,
            0x88, 0x86,
        ];
        const FL: [u8; 16] = [
            0, 0, 0, 0, 0, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0, 0, 0, 0,
        ];
        self.game
            .set_sprite_object_priority(k, self.game.sprite(k).object_priority() | 48);
        self.runtime.draw_single_large(self.game, k);
        let h = self.game.sprite(k).head_direction() as usize;
        self.runtime
            .set_current_cel_char_flags(self.game, CH[h], FL[h]);
        Mind::new(self.game, self.runtime).flying_head(k, &mut |mind, k, every| {
            Rulers::of(mind).blind_spit_fireball(k, every)
        });
    }
    pub fn sprite_ce_blind(&mut self, k: usize) {
        let a = self.game.sprite(k).scratch_a();
        if (a as i8) < 0 {
            self.sprite_blind_laser(k);
        } else if a == 2 {
            self.sprite_blind_head(k);
        } else {
            self.sprite_blind_blind_blind(k);
        }
    }
    pub fn sprite_blind_laser(&mut self, k: usize) {
        const G: [u8; 16] = [7, 7, 8, 9, 10, 9, 8, 7, 7, 7, 8, 9, 10, 9, 8, 7];
        const F: [u8; 16] = [
            0, 0, 0, 0, 0, 0x40, 0x40, 0x40, 0x40, 0x40, 0xc0, 0xc0, 0x80, 0x80, 0x80, 0x80,
        ];
        let h = self.game.sprite(k).head_direction() as usize;
        self.game.set_sprite_graphics(k, G[h]);
        self.game.set_sprite_cel_flags(k, F[h] | 3);
        self.runtime.prep_cel(self.game, k);
        Mind::new(self.game, self.runtime).eye_beam(k, &mut |mind, k| {
            Rulers::of(mind).blind_laser_spawn_trail_garnish(k);
        });
    }
    pub fn sprite_blind_blind_blind(&mut self, k: usize) {
        self.game
            .set_sprite_object_priority(k, self.game.sprite(k).object_priority() | 0x30);
        self.blind_draw(k);
        self.game.set_sprite_cel_flags(k, 1);
        self.mind().hooded(
            k,
            &mut |mind, k| mind.host.spawn_fireball(mind.game, k),
            &mut |mind, k, what| match what {
                Hooded::Greets => mind.show_message(0x123),
                Hooded::Appears => {
                    let _ = Rulers::of(mind).spawn_boss_poof(k);
                }
                Hooded::Looks(way) => mind.host.spawn_probe_always(mind.game, k, way),
            },
        );
    }
    pub fn blind_draw(&mut self, k: usize) {
        const POOF: [DrawPiece; 37] = [
            (-16, -20, 0x0586, 2),
            (-11, -28, 0x0586, 2),
            (-23, -26, 0x0586, 2),
            (-8, -17, 0x0586, 2),
            (-20, -13, 0x0586, 2),
            (-16, -37, 0x0586, 2),
            (-27, -31, 0x0586, 2),
            (-10, -28, 0x0586, 2),
            (-5, -28, 0x0586, 2),
            (-20, -27, 0x0586, 2),
            (-27, -17, 0x0586, 2),
            (-4, -17, 0x0586, 2),
            (-16, -13, 0x0586, 2),
            (-18, -37, 0x458a, 2),
            (-5, -33, 0x458a, 2),
            (-32, -32, 0x058a, 2),
            (-23, -31, 0x458a, 2),
            (-15, -24, 0x458a, 2),
            (-23, -31, 0x458a, 2),
            (-15, -24, 0x458a, 2),
            (-29, -22, 0x058a, 2),
            (-5, -22, 0x058a, 2),
            (-16, -14, 0x058a, 2),
            (-12, -32, 0x458a, 2),
            (-26, -29, 0x458a, 2),
            (-6, -22, 0x458a, 2),
            (-19, -20, 0x058a, 2),
            (-26, -29, 0x458a, 2),
            (-6, -22, 0x458a, 2),
            (-19, -20, 0x058a, 2),
            (-17, -27, 0x059b, 0),
            (-10, -26, 0x059b, 0),
            (0, -22, 0x459b, 0),
            (-19, -16, 0x459b, 0),
            (-6, -12, 0x059b, 0),
            (0, 13, 0x0b20, 2),
            (0, 23, 0x0b22, 2),
        ];
        const POOF_OFFSETS: [usize; 8] = [0, 1, 5, 13, 23, 30, 35, 37];
        const BODY: [DrawPiece; 105] = [
            (-8, 7, 0x0c8e, 2),
            (8, 7, 0x4c8e, 2),
            (-8, 23, 0x0ca0, 2),
            (8, 23, 0x4ca4, 2),
            (0, 0, 0x0a8c, 2),
            (-19, 3, 0x0aa6, 2),
            (19, 3, 0x4aa6, 2),
            (-8, 7, 0x0c8e, 2),
            (8, 7, 0x4c8e, 2),
            (-8, 23, 0x0ca2, 2),
            (8, 23, 0x4ca0, 2),
            (0, 0, 0x0a8c, 2),
            (-19, 3, 0x0aa8, 2),
            (19, 3, 0x4aa8, 2),
            (-8, 7, 0x0c8e, 2),
            (8, 7, 0x4c8e, 2),
            (-8, 23, 0x0ca4, 2),
            (8, 23, 0x4ca2, 2),
            (0, 0, 0x0a8c, 2),
            (-19, 3, 0x0aaa, 2),
            (19, 3, 0x4aaa, 2),
            (-15, 5, 0x0aa6, 2),
            (-6, 7, 0x0c8e, 2),
            (6, 7, 0x4c8e, 2),
            (-6, 23, 0x0ca4, 2),
            (6, 23, 0x4ca0, 2),
            (0, 0, 0x0a8a, 2),
            (16, -1, 0x4aa6, 2),
            (-11, 9, 0x0aa6, 2),
            (-4, 7, 0x0c8e, 2),
            (5, 7, 0x4c8e, 2),
            (-4, 23, 0x0ca4, 2),
            (5, 23, 0x4ca0, 2),
            (0, 0, 0x0a88, 2),
            (10, -2, 0x4aa6, 2),
            (0, 0, 0x0a84, 2),
            (13, 8, 0x4aa6, 2),
            (-10, -2, 0x0aa6, 2),
            (-5, 7, 0x0c8e, 2),
            (5, 7, 0x4c8e, 2),
            (-5, 23, 0x0ca0, 2),
            (5, 23, 0x4ca4, 2),
            (0, 0, 0x0a82, 2),
            (18, 4, 0x4aa6, 2),
            (-15, -1, 0x0aa6, 2),
            (-6, 7, 0x0c8e, 2),
            (6, 7, 0x4c8e, 2),
            (-6, 23, 0x0ca0, 2),
            (6, 23, 0x4ca4, 2),
            (0, 0, 0x0a80, 2),
            (-19, 3, 0x0aa6, 2),
            (19, 3, 0x4aa6, 2),
            (-8, 7, 0x0c8e, 2),
            (8, 7, 0x4c8e, 2),
            (-8, 23, 0x0ca0, 2),
            (8, 23, 0x4ca4, 2),
            (0, 0, 0x0a80, 2),
            (-19, 3, 0x0aa8, 2),
            (19, 3, 0x4aa8, 2),
            (-8, 7, 0x0c8e, 2),
            (8, 7, 0x4c8e, 2),
            (-8, 23, 0x0ca2, 2),
            (8, 23, 0x4ca0, 2),
            (0, 0, 0x0a80, 2),
            (-19, 3, 0x0aaa, 2),
            (19, 3, 0x4aaa, 2),
            (-8, 7, 0x0c8e, 2),
            (8, 7, 0x4c8e, 2),
            (-8, 23, 0x0ca0, 2),
            (8, 23, 0x4ca4, 2),
            (-8, 9, 0x0c8e, 2),
            (8, 9, 0x4c8e, 2),
            (-8, 23, 0x0cae, 2),
            (8, 23, 0x4cae, 2),
            (8, 23, 0x4cae, 2),
            (8, 23, 0x4cae, 2),
            (0, 2, 0x0a8c, 2),
            (-8, 16, 0x0c8e, 2),
            (8, 16, 0x4c8e, 2),
            (-8, 23, 0x0cae, 2),
            (8, 23, 0x4cae, 2),
            (8, 23, 0x4cae, 2),
            (8, 23, 0x4cae, 2),
            (0, 9, 0x0a8c, 2),
            (-8, 23, 0x0cae, 2),
            (8, 23, 0x4cae, 2),
            (8, 23, 0x4cae, 2),
            (8, 23, 0x4cae, 2),
            (8, 23, 0x4cae, 2),
            (8, 23, 0x4cae, 2),
            (0, 16, 0x0a8c, 2),
            (-8, 23, 0x0cac, 2),
            (8, 23, 0x4cac, 2),
            (8, 23, 0x4cac, 2),
            (8, 23, 0x4cac, 2),
            (8, 23, 0x4cac, 2),
            (8, 23, 0x4cac, 2),
            (0, 20, 0x0a8c, 2),
            (-8, 23, 0x0cac, 2),
            (8, 23, 0x4cac, 2),
            (8, 23, 0x4cac, 2),
            (8, 23, 0x4cac, 2),
            (8, 23, 0x4cac, 2),
            (8, 23, 0x4cac, 2),
            (0, 23, 0x0a8c, 2),
        ];
        const HEAD_CHARS: [u8; 16] = [
            0x86, 0x86, 0x84, 0x82, 0x80, 0x82, 0x84, 0x86, 0x86, 0x86, 0x88, 0x8a, 0x8c, 0x8a,
            0x88, 0x86,
        ];
        const HEAD_FLAGS: [u8; 16] = [
            0, 0, 0, 0, 0, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0, 0, 0, 0,
        ];
        const HEAD_CEL_INDEX: [usize; 10] = [4, 4, 4, 5, 5, 0, 0, 0, 0, 0];

        let graphics = self.game.sprite(k).graphics() as usize;
        if graphics >= 15 {
            let frame = graphics - 15;
            let start = POOF_OFFSETS[frame];
            let end = POOF_OFFSETS[frame + 1];
            self.runtime.draw_multiple(self.game, k, &POOF[start..end]);
            return;
        }

        self.runtime
            .draw_multiple(self.game, k, &BODY[graphics * 7..graphics * 7 + 7]);
        if self.game.sprite(k).wall_collision() == 0 {
            if self.game.sprite(k).scratch_c() == 6 {
                self.runtime.set_current_cel_y(self.game, 6, 0xf0);
                return;
            }
            if self.game.sprite(k).scratch_c() == 4 {
                return;
            }
        }
        if graphics >= 10 {
            return;
        }
        let head = self.game.sprite(k).head_direction() as usize;
        self.runtime.set_cel_char_flags(
            self.game,
            HEAD_CEL_INDEX[graphics],
            HEAD_CHARS[head],
            HEAD_FLAGS[head],
        );
    }
    pub fn blind_spit_fireball(&mut self, k: usize, every: u8) -> Option<usize> {
        self.mind().hood_spits(k, every, &mut |mind, k| {
            mind.host.spawn_fireball(mind.game, k)
        })
    }
}
