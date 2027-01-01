//! The sword in its stone, its lights, and false ones.

use super::*;
use z3_kit::natives::SwordPart;

impl<R: FolkRuntime> Folk<'_, '_, R> {
    pub const fn sprite_prep_fake_sword(_slot: usize) {}

    pub fn sprite_62_master_sword(&mut self, slot: usize) {
        let Some(part) = SwordPart::of(self.game.sprite(slot).subtype2()) else {
            return;
        };
        match part {
            SwordPart::Sword => {}
            SwordPart::Fountain | SwordPart::Well => self.sprite_draw_light_fountain(slot),
            SwordPart::Beam => self.body().sprite_draw_single_large(slot),
            SwordPart::Charm => {
                self.body().cel_allocate_from_region_b(4);
                self.body().sprite_draw_single_large(slot);
            }
        }
        let mut mind = Mind::new(self.game, self.runtime);
        match part {
            SwordPart::Sword => self.master_sword_main(slot),
            SwordPart::Fountain => mind.sword_light(slot, true),
            SwordPart::Well => mind.sword_light(slot, false),
            SwordPart::Beam => mind.sword_beam(slot),
            SwordPart::Charm => mind.sword_charm(slot),
        }
    }

    pub fn master_sword_main(&mut self, slot: usize) {
        const SONG: u8 = 10;
        const PENDANTS: [u8; 3] = [9, 11, 15];
        let screen = usize::from(self.game.area().number.to_le_bytes()[0]);
        if self.game.scene().module != 26 && self.game.history().prize_is_taken(screen) {
            self.game.set_sprite_state(slot, 0);
            return;
        }
        if self.game.sprite(slot).ai_state() != 5 {
            self.master_sword_draw(slot);
        }
        let has_pendants = self.game.pack().pendants & 7 == 7;
        Mind::new(self.game, self.runtime).sword_in_stone(
            slot,
            has_pendants,
            (SONG, &PENDANTS),
            &mut |mind, _| {
                mind.game.history_mut().take_prize(screen);
                mind.game.hero_mut().receipt_method = 0;
                mind.gives(1);
                mind.game.story_mut().map_marker = 5;
            },
        );
    }

    pub fn sprite_draw_light_fountain(&mut self, slot: usize) {
        const DATA: [DrawMultipleData; 12] = [
            DrawMultipleData {
                x: -6,
                y: 4,
                char_flags: 0x0082,
                ext: 2,
            },
            DrawMultipleData {
                x: -6,
                y: 4,
                char_flags: 0x4082,
                ext: 2,
            },
            DrawMultipleData {
                x: -6,
                y: 4,
                char_flags: 0xc082,
                ext: 2,
            },
            DrawMultipleData {
                x: -6,
                y: 4,
                char_flags: 0x8082,
                ext: 2,
            },
            DrawMultipleData {
                x: -6,
                y: 4,
                char_flags: 0x00a0,
                ext: 2,
            },
            DrawMultipleData {
                x: -6,
                y: 4,
                char_flags: 0x40a0,
                ext: 2,
            },
            DrawMultipleData {
                x: -6,
                y: 4,
                char_flags: 0xc0a0,
                ext: 2,
            },
            DrawMultipleData {
                x: -6,
                y: 4,
                char_flags: 0x80a0,
                ext: 2,
            },
            DrawMultipleData {
                x: -6,
                y: 4,
                char_flags: 0x0080,
                ext: 2,
            },
            DrawMultipleData {
                x: -6,
                y: 4,
                char_flags: 0x4080,
                ext: 2,
            },
            DrawMultipleData {
                x: -6,
                y: 4,
                char_flags: 0xc080,
                ext: 2,
            },
            DrawMultipleData {
                x: -6,
                y: 4,
                char_flags: 0x8080,
                ext: 2,
            },
        ];
        self.body().cel_allocate_from_region_c(4);
        let index = usize::from(self.game.sprite(slot).graphics()) * 4
            + usize::from(self.game.sprite(slot).scratch_d());
        self.runtime
            .draw_multiple(self.game, slot, &DATA[index..index + 1]);
    }

    pub fn master_sword_draw(&mut self, slot: usize) {
        const X: [i8; 6] = [-8, 0, -8, 0, -8, 0];
        const Y: [i8; 6] = [-8, -8, 0, 0, 8, 8];
        const CHARACTER: [u8; 6] = [0xc3, 0xc4, 0xd3, 0xd4, 0xe0, 0xf0];
        let Some(info) = self.runtime.prep_cel_coord_or_double_ret(self.game, slot) else {
            return;
        };
        let first_cel = crate::cel::current_index(self.game);
        for (entry, piece) in (0..6).rev().enumerate() {
            crate::cel::write(
                self.game,
                first_cel + entry,
                z3_engine::drawing::cel::CelEnt {
                    x: info.x.wrapping_add(X[piece] as i16 as u16) as u8,
                    y: info.y.wrapping_add(Y[piece] as i16 as u16) as u8,
                    charnum: CHARACTER[piece],
                    flags: info.flags,
                },
            );
        }
        self.body().sprite_correct_cel_entries(slot, 5, 0);
    }

    pub fn sprite_e8_fake_sword(&mut self, slot: usize) {
        self.fake_sword_draw(slot);
        if self.body().sprite_return_if_paused(slot) {
            return;
        }
        if self.game.sprite(slot).unknown3() == 3 {
            if self.game.sprite(slot).scratch_c() == 0 {
                self.game.set_sprite_scratch_c(slot, 1);
                self.body().sprite_show_message_unconditional(0x6f);
            }
        } else {
            self.body().sprite_move_xy(slot);
            self.body().thrown_sprite_tile_and_sprite_interaction(slot);
        }
    }

    pub fn fake_sword_draw(&mut self, slot: usize) {
        const PIECES: [DrawMultipleData; 2] = [
            DrawMultipleData {
                x: 4,
                y: 0,
                char_flags: 0x00f4,
                ext: 0,
            },
            DrawMultipleData {
                x: 4,
                y: 8,
                char_flags: 0x00f5,
                ext: 0,
            },
        ];
        let _ = self
            .runtime
            .draw_multiple_player_deferred_slice(self.game, slot, &PIECES);
    }
}
