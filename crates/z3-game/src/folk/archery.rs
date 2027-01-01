//! The archery game.

use super::*;

impl<R: FolkRuntime> Folk<'_, '_, R> {
    pub fn sprite_good_or_bad_archery_target(&mut self, slot: usize) {
        const CASH_PRIZE: [u16; 10] = [4, 8, 16, 32, 64, 99, 99, 99, 99, 99];
        if self.game.sprite(slot).scratch_a() == 1 {
            if self.game.sprite(slot).scratch_g() >= 5 {
                self.game.set_sprite_scratch_b(slot, 6);
            }
            let flags2 = self.game.sprite(slot).flags2() & !0x1f;
            self.game.set_sprite_flags2(slot, flags2);
            let aux2 = self.game.sprite(slot).aux2_delay();
            let animation = if aux2 != 0 {
                aux2
            } else {
                self.game.sprite(slot).subtype2() >> 3
            };
            let cel_flags = (self.game.sprite(slot).cel_flags() & !0x40) | ((animation & 4) << 4);
            self.game.set_sprite_cel_flags(slot, cel_flags);
            at::put_low(
                self.game.cast().y.to_le_bytes()[0].wrapping_sub(3),
                &mut self.game.cast_mut().y,
            );
            self.body().sprite_draw_single_large(slot);
            if aux2 != 0 {
                self.mind().pays_for_hit(slot, &CASH_PRIZE);
                self.game.set_sprite_flags2(slot, flags2 | 5);
                self.archery_game_draw_prize(slot);
            }
        } else {
            let flags2 = self.game.sprite(slot).flags2() & !0x1f;
            self.game.set_sprite_flags2(slot, flags2);
            at::put_low(
                self.game.cast().y.to_le_bytes()[0].wrapping_add(3),
                &mut self.game.cast_mut().y,
            );
            self.body().sprite_draw_single_large(slot);
        }
        self.mind().archery_target(slot);
    }

    pub fn sprite_65_archery_game(&mut self, slot: usize) {
        if self.game.limits().is_none() {
            self.game.pack_mut().arrows = self.game.sprite(slot).subtype();
        }
        if self.game.sprite(slot).scratch_a() == 0 {
            self.archery_game_host(slot);
        } else {
            self.sprite_good_or_bad_archery_target(slot);
        }
    }

    pub fn archery_game_host(&mut self, slot: usize) {
        if self.game.cast().borrowed_arrows == 0 {
            self.game.cast_mut().borrowed_arrows_gone =
                self.game.cast().borrowed_arrows_gone.wrapping_add(1);
        }
        self.runtime.archery_game_guy_draw(self.game, slot);
        self.mind().archery_host(
            slot,
            ARCHERY,
            &mut |mind, _| {
                mind.host
                    .sprite_initialize_secondary_item_minigame(mind.game, 2);
            },
            &mut |mind, k| Folk::of(mind).archery_game_draw_arrows_left(k),
        );
    }

    /// Paints the arrows that are left. False if the host is out of sight.
    pub(super) fn archery_game_draw_arrows_left(&mut self, slot: usize) -> bool {
        const NUM_SPRITES: [u8; 6] = [5, 4, 3, 2, 1, 0];
        const X: [i8; 18] = [
            0, 0, 0, 0, 48, 48, 48, 48, 8, 8, 16, 16, 24, 24, 32, 32, 40, 40,
        ];
        const Y: [i8; 18] = [-8, 0, 8, 16, -8, 0, 8, 16, 0, 8, 0, 8, 0, 8, 0, 8, 0, 8];
        const CHARACTER: [u8; 18] = [
            0x2b, 0x3b, 0x3b, 0x2b, 0x2b, 0x3b, 0x3b, 0x2b, 0x63, 0x73, 0x63, 0x73, 0x63, 0x73,
            0x63, 0x73, 0x63, 0x73,
        ];
        const FLAGS: [u8; 18] = [
            0x33, 0x33, 0xb3, 0xb3, 0x73, 0x73, 0xf3, 0xf3, 0x32, 0x32, 0x32, 0x32, 0x32, 0x32,
            0x32, 0x32, 0x32, 0x32,
        ];
        self.body().cel_allocate_from_region_a(0x34);
        let Some(info) = self.runtime.prep_cel_coord_or_double_ret(self.game, slot) else {
            return false;
        };
        let aux1 = self.game.sprite(slot).aux1_delay();
        let sprite_count = if aux1 != 0 {
            NUM_SPRITES[usize::from(aux1 >> 3)]
        } else {
            self.game.cast().borrowed_arrows
        };
        let last = usize::from(sprite_count) * 2 + 7;
        let first_cel = crate::cel::current_index(self.game);
        for (entry, index) in (0..=last).rev().enumerate() {
            let x = info
                .x
                .wrapping_sub(20)
                .wrapping_add(X[index] as i16 as u16)
                .wrapping_add(1) as u8;
            let y = info
                .y
                .wrapping_sub(48)
                .wrapping_add(Y[index] as i16 as u16)
                .wrapping_add(1) as u8;
            crate::cel::set_plain(
                self.game,
                first_cel + entry,
                x,
                y,
                CHARACTER[index],
                FLAGS[index],
                0,
            );
        }
        true
    }

    pub fn archery_game_draw_prize(&mut self, slot: usize) {
        const X: [i8; 5] = [-8, -8, 0, 8, 16];
        const Y: [i8; 5] = [-24, -16, -20, -20, -20];
        const CHARACTER: [u8; 3] = [0xb, 0x1b, 0xb6];
        const FLAGS: [u8; 5] = [0x38, 0x38, 0x34, 0x35, 0x35];
        const CHARACTER_3: [u8; 6] = [0x12, 0x32, 0x31, 3, 0x22, 0x33];
        const CHARACTER_4: [u8; 6] = [0x7c, 0x7c, 0x22, 2, 0x12, 0x33];
        let Some(info) = self.runtime.prep_cel_coord_or_double_ret(self.game, slot) else {
            return;
        };
        let first_cel = crate::cel::current_index(self.game) + 1;
        let prize = usize::from(self.game.sprite(slot).scratch_b().wrapping_sub(1));
        for (entry, index) in (0..=4).rev().enumerate() {
            let character = match index {
                4 => CHARACTER_4[prize],
                3 => CHARACTER_3[prize],
                _ => CHARACTER[index],
            };
            crate::cel::set_plain(
                self.game,
                first_cel + entry,
                info.x.wrapping_add(X[index] as i16 as u16) as u8,
                info.y.wrapping_add(Y[index] as i16 as u16) as u8,
                character,
                FLAGS[index] & if character < 0x7c { 0xff } else { 0xfe },
                0,
            );
        }
        let frame = self.game.scene().frame;
        self.body()
            .sprite_draw_distress_custom(info.x, info.y, frame);
    }
}
