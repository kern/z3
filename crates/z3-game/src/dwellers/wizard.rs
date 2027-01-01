//! The wizard.

use super::*;

impl<R: DwellersRuntime> Dwellers<'_, '_, R> {
    pub fn sprite_7a_agahnim(&mut self, k: usize) {
        self.agahnim_draw(k);
        let is_last = self.game.cast().in_second_world != 0;
        self.mind().warlock(k, 0x7b, is_last, &mut |mind, k, what| {
            Dwellers::of(mind).agahnim_does(k, what);
        });
    }

    /// What the original shows and tells while he fights.
    pub(super) fn agahnim_does(&mut self, k: usize, what: Warlock) {
        match what {
            Warlock::Greets => self.runtime.show_message_quietly(self.game, 0x13f),
            Warlock::Boasts => self.runtime.show_message_quietly(self.game, 0x141),
            Warlock::Fades(index) => self.runtime.agahnim_warp_shadow_filter(self.game, index),
            Warlock::Trails(colors) => {
                let image = self.runtime.agahnim_apply_motion_blur(self.game, k);
                if let (Some(j), Some(colors)) = (image, colors) {
                    self.game.set_sprite_cel_flags(j, colors);
                }
            }
            Warlock::Strikes => self.runtime.spawn_lightning(self.game, k),
            Warlock::ShowsItself => {
                self.runtime.spawn_phantom_ganon(self.game, k);
                self.game.sounds_mut().song = 0x1d;
            }
            Warlock::Dims => {
                self.game.display_mut().blend_mode = 0x7f;
                self.game.display_mut().visible_layers = 6;
                self.game.display_mut().blend_layers = 0x10;
                self.runtime.palette_filter_sp5f(self.game);
            }
            Warlock::Leaves => self
                .runtime
                .dwellers_prepare_dungeon_exit_from_boss_fight(self.game),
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
        if self.game.scene().step != 0 {
            self.body().sprite_correct_cel_entries(k, 3, 0xff);
        }
        let Some((x, y, _)) = self.runtime.prep_cel_coords(self.game, k) else {
            return;
        };
        if self.game.sprite(k).scratch_d() != 0 {
            self.body().cel_allocate_from_region_c(8);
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
        let flags = ((((self.game.scene().frame >> 1) & 2) + 2) + 0x31) as u16;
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
                self.body().sprite_apply_speed_towards_link(k, 32);
            }
            self.game.set_sprite_cel_flags(k, 5);
        } else {
            self.game
                .set_sprite_cel_flags(k, (self.game.scene().frame >> 1 & 2) + 3);
        }
        if self.game.sprite(k).ai_state() != 0 {
            if self.game.sprite(k).graphics() != 2 {
                self.runtime.draw_single_large(self.game, k);
            } else {
                self.runtime.draw_single_small(self.game, k);
            }
            self.mind().bolt_trail(k);
            return;
        }
        if seeker {
            self.seeker_energy_ball_draw(k);
        } else {
            self.runtime.draw_single_large(self.game, k);
        }
        self.mind().warlock_bolt(k, 0x55);
    }

    pub fn create_six_blue_balls(&mut self, k: usize) {
        self.mind().six_sparks(k, 0x55);
    }
}
