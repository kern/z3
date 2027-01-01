//! Ponds that answer wishes.

use super::*;

impl<R: CreaturesRuntime> Creatures<'_, '_, R> {
    pub fn sprite_72_fairy_pond(&mut self, k: usize) {
        const X: [u8; 8] = [0, 4, 8, 12, 16, 20, 24, 0];
        const Y: [u8; 8] = [0, 8, 16, 24, 32, 40, 4, 36];
        if self.game.sprite(k).scratch_a() != 0 {
            let c = self.game.sprite(k).scratch_c().wrapping_sub(1);
            self.game.set_sprite_scratch_c(k, c);
            if c == 0 {
                self.game.set_sprite_state(k, 0);
            }
            self.game.set_sprite_graphics(k, c >> 3);
            self.body().cel_allocate_from_region_c(4);
            self.runtime.draw_single_small(self.game, k);
            return;
        }
        if self.game.sprite(k).scratch_b() != 0 {
            self.faerie_queen_draw(k);
            self.game
                .set_sprite_graphics(k, self.game.scene().frame >> 4 & 1);
            if self.game.scene().frame & 15 != 0 {
                return;
            }
            if let Some(j) = self.runtime.spawn_dynamic(self.game, k, 0x72) {
                let rx = usize::from(self.runtime.random_number(self.game) & 7);
                let ry = usize::from(self.runtime.random_number(self.game) & 7);
                self.set_sprite_x(j, self.sprite_x(k).wrapping_add(u16::from(X[rx])));
                self.set_sprite_y(j, self.sprite_y(k).wrapping_add(u16::from(Y[ry])));
                self.game.set_sprite_scratch_c(j, 31);
                self.game.set_sprite_scratch_a(j, 31);
                self.game.set_sprite_flags2(j, 0);
                self.game.set_sprite_flags3(j, 0x48);
                self.game.set_sprite_cel_flags(j, 8);
                self.game.set_sprite_scratch_b(j, 1);
            }
            return;
        }
        let _ = self.runtime.prep_cel(self.game, k);
        self.sprite_wish_pond2(k);
    }

    pub fn sprite_wish_pond2(&mut self, k: usize) {
        self.wish_pond2_draw(k);
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        if self.game.room().number.to_le_bytes()[0] != 21 {
            self.runtime.sprite_wish_pond3(self.game, k);
        } else {
            self.sprite_happiness_pond(k);
        }
    }

    pub fn wish_pond2_draw(&mut self, k: usize) {
        const D: [(i8, i8, u16, u8); 8] = [
            (32, -64, 0x0024, 0),
            (32, -56, 0x0034, 0),
            (32, -64, 0x0024, 0),
            (32, -56, 0x0034, 0),
            (32, -64, 0x0024, 2),
            (32, -64, 0x0024, 2),
            (32, -64, 0x0024, 2),
            (32, -64, 0x0024, 2),
        ];
        if self.game.room().number.to_le_bytes()[0] == 21 {
            return;
        }
        let s = self.game.sprite(k).ai_state();
        if !matches!(s, 5 | 6 | 11 | 12) {
            return;
        }
        let g = usize::from(self.game.sprite(k).graphics());
        let mut flag = self.runtime.wish_pond_item_cel_flag(g as u8);
        if flag == 0xff {
            flag = 5;
        }
        self.game.set_sprite_cel_flags(k, (flag & 7) * 2);
        let start = usize::from(self.runtime.receive_item_draw_kind(g as u8) >> 1) * 4;
        self.runtime
            .draw_multiple(self.game, k, &D[start..start + 4]);
    }

    pub fn faerie_queen_draw(&mut self, k: usize) {
        const X: [u8; 24] = [
            0, 16, 0, 8, 16, 24, 0, 8, 16, 24, 0, 16, 0, 16, 0, 8, 16, 24, 0, 8, 16, 24, 0, 16,
        ];
        const Y: [u8; 24] = [
            0, 0, 16, 16, 16, 16, 24, 24, 24, 24, 32, 32, 0, 0, 16, 16, 16, 16, 24, 24, 24, 24, 32,
            32,
        ];
        const CH: [u8; 24] = [
            0xc7, 0xc7, 0xcf, 0xca, 0xca, 0xcf, 0xdf, 0xda, 0xda, 0xdf, 0xcb, 0xcb, 0xcd, 0xcd,
            0xc9, 0xca, 0xca, 0xc9, 0xd9, 0xda, 0xda, 0xd9, 0xcb, 0xcb,
        ];
        const FL: [u8; 24] = [
            0, 0x40, 0, 0, 0x40, 0x40, 0, 0, 0x40, 0x40, 0, 0x40, 0, 0x40, 0, 0, 0x40, 0x40, 0, 0,
            0x40, 0x40, 0, 0x40,
        ];
        const SIZE: [u8; 24] = [
            2, 2, 0, 0, 0, 0, 0, 0, 0, 0, 2, 2, 2, 2, 0, 0, 0, 0, 0, 0, 0, 0, 2, 2,
        ];
        const D: [(i8, i8, u16, u8); 20] = [
            (0, 0, 0x00e9, 2),
            (16, 0, 0x40e9, 2),
            (0, 0, 0x00e9, 2),
            (16, 0, 0x40e9, 2),
            (0, 0, 0x00e9, 2),
            (16, 0, 0x40e9, 2),
            (0, 16, 0x00eb, 2),
            (16, 16, 0x40eb, 2),
            (0, 32, 0x00ed, 2),
            (16, 32, 0x40ed, 2),
            (0, 0, 0x00ef, 0),
            (24, 0, 0x40ef, 0),
            (0, 8, 0x00ff, 0),
            (24, 8, 0x40ff, 0),
            (0, 0, 0x00e9, 2),
            (16, 0, 0x40e9, 2),
            (0, 16, 0x00eb, 2),
            (16, 16, 0x40eb, 2),
            (0, 32, 0x00ed, 2),
            (16, 32, 0x40ed, 2),
        ];
        let g = usize::from(self.game.sprite(k).graphics());
        if self.game.world_state().world == 0 {
            let Some((x, y, flags)) = self.runtime.prep_cel_with_flags(self.game, k) else {
                return;
            };
            let first = crate::cel::current_index(self.game);
            for i in (0..12).rev() {
                let j = g * 12 + i;
                crate::cel::set_plain(
                    self.game,
                    first + (11 - i),
                    x.wrapping_add(X[j]),
                    y.wrapping_add(Y[j]),
                    CH[j],
                    flags | FL[j],
                    SIZE[j],
                );
            }
            self.body().sprite_correct_cel_entries(k, 11, 0xff);
        } else {
            self.runtime
                .draw_multiple(self.game, k, &D[g * 10..g * 10 + 10]);
        }
    }

    pub fn sprite_happiness_pond(&mut self, k: usize) {
        const SAYS: WellSays = WellSays {
            asks: 0x89,
            how_much: 0x14e,
            no: 0x14c,
            thanks: 0x94,
            offers: 0x95,
            bombs: 0x96,
            arrows: 0x97,
            has_all: 0x98,
            tells_luck: 0x154,
            lucks: [0x150, 0x151, 0x152, 0x153],
            prices: [5, 20, 25, 50],
        };
        self.mind().money_water(
            k,
            &SAYS,
            &mut |mind, choice| mind.host.add_happiness_pond_rupees(mind.game, choice),
            &mut |mind, _, what| Creatures::of(mind).happiness_pond_does(what),
        );
    }

    /// What the original shows while the fairy comes and goes.
    pub(super) fn happiness_pond_does(&mut self, what: Pond) {
        match what {
            Pond::Stills => {
                self.runtime.link_reset_properties_a(self.game);
                self.runtime.ancilla_terminate_sparkle_objects(self.game);
            }
            Pond::Darkens => {
                self.runtime.palette_assert_translucency_swap(self.game);
                self.runtime.palette_filter_wish_ponds(self.game);
            }
            Pond::Fades => self.runtime.palette_filter_sp5f(self.game),
            Pond::Shows => {
                self.runtime.palette_revert_translucency_swap(self.game);
                self.happiness_pond_blends(0, 0x20);
            }
            Pond::Dissolves => {
                self.runtime.palette_assert_translucency_swap(self.game);
                self.happiness_pond_blends(2, 0x30);
            }
            Pond::Clears => {
                self.runtime.palette_filter_restore_sp5f(self.game);
                self.runtime.palette_revert_translucency_swap(self.game);
            }
        }
    }

    pub(super) fn happiness_pond_blends(&mut self, layers: u8, mode: u8) {
        self.game.display_mut().blend_layers = layers;
        self.game.display_mut().blend_mode = mode;
        let changed = self.game.display().colors_changed;
        self.game.display_mut().colors_changed = changed.wrapping_add(1);
    }
    pub fn sprite_e3_fairy(&mut self, k: usize) {
        self.game.set_sprite_ignore_projectile(k, 1);
        let state = self.game.sprite(k).ai_state();
        if state == 0 {
            if self.game.scene().indoors == 0 {
                self.game.set_sprite_object_priority(k, 48);
            }
            if self.body().sprite_draw_absorbable_transient(k, true) {
                return;
            }
        }
        self.fairy_check_if_touchable(k);
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        match state {
            0 => {
                if self.game.sprite(k).aux4_delay() == 0 {
                    if self.body().sprite_check_damage_to_link(k) {
                        self.body().sprite_handle_absorption_by_player(k);
                    } else if self.body().sprite_check_damage_from_link(k) & 2 != 0 {
                        self.game.set_sprite_ai_state(k, 1);
                        self.body().sprite_show_message_unconditional(0xc9);
                        return;
                    }
                }
                if self.game.sprite(k).state() == 0 && self.runtime.misc_bug_fixes_enabled() {
                    return;
                }
                if self.body().sprite_handle_dragging_by_ancilla(k) {
                    return;
                }
                self.runtime.faerie_handle_movement(self.game, k);
            }
            1 => {
                if self.mind().hears_yes() {
                    if let Some(j) = self.runtime.find_empty_bottle(self.game) {
                        self.game.pack_mut().bottles[j] = 6;
                        self.runtime.hud_refresh_icon(self.game);
                        self.game.set_sprite_state(k, 0);
                        return;
                    }
                    self.body().sprite_show_message_unconditional(0xca);
                }
                self.game.set_sprite_aux4_delay(k, 48);
                self.game.set_sprite_ai_state(k, 0);
            }
            _ => {}
        }
    }

    pub fn sprite_15_antifairy(&mut self, k: usize) {
        self.runtime.antfairy_draw(self.game, k);
        Mind::new(self.game, self.runtime).bubble(k);
    }

    pub fn fairy_check_if_touchable(&mut self, k: usize) {
        if self.game.scene().step == 2 {
            let message = self.game.dialogue().number;
            if message == 0xc9 || message == 0xca {
                self.game.set_sprite_aux4_delay(k, 40);
            }
        }
    }
}
