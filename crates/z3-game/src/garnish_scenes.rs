//! Visual effects that belong to particular characters of the original adventure.

use crate::fields as at;
use crate::sprite::*;

pub trait GarnishScenes {
    /// Runs the effect with this number.
    fn run_scene(&mut self, slot: usize, effect: u8);
    fn garnish0c_trinexx_ice_breath(&mut self, slot: usize);
    fn garnish0e_trinexx_fire_breath(&mut self, slot: usize);
    fn garnish0f_blind_laser_trail(&mut self, slot: usize);
    fn garnish10_ganon_bat_flame(&mut self, slot: usize);
    fn garnish11_withering_ganon_bat_flame(&mut self, slot: usize);
    fn garnish13_pyramid_debris(&mut self, slot: usize);
    fn garnish02_mothula_beam_trail(&mut self, slot: usize);
    fn garnish08_kholdstare_trail(&mut self, slot: usize);
    fn garnish15_arrghus_splash(&mut self, slot: usize);
}

impl<H: SpriteHooks> GarnishScenes for Sprite<'_, '_, H> {
    fn run_scene(&mut self, slot: usize, effect: u8) {
        match effect {
            2 => self.garnish02_mothula_beam_trail(slot),
            8 => self.garnish08_kholdstare_trail(slot),
            12 => self.garnish0c_trinexx_ice_breath(slot),
            14 => self.garnish0e_trinexx_fire_breath(slot),
            15 => self.garnish0f_blind_laser_trail(slot),
            16 => self.garnish10_ganon_bat_flame(slot),
            17 => self.garnish11_withering_ganon_bat_flame(slot),
            19 => self.garnish13_pyramid_debris(slot),
            21 => self.garnish15_arrghus_splash(slot),
            _ => unreachable!("garnish {effect} is not a scene"),
        }
    }

    fn garnish0c_trinexx_ice_breath(&mut self, slot: usize) {
        const CHAR: [u8; 12] = [
            0xe8, 0xe8, 0xe6, 0xe6, 0xe4, 0xe4, 0xe4, 0xe4, 0xe4, 0xe4, 0xe4, 0xe4,
        ];
        const FLAGS: [u8; 4] = [0, 0x40, 0xc0, 0x80];
        let countdown = self.game.garnish_countdown(slot);
        if countdown == 0x50
            && self.game.get_u8(at::SUBMODULE_INDEX) | self.game.get_u8(at::FLAG_UNK1) == 0
        {
            let x = self.garnish_get_x(slot);
            let y = self.garnish_get_y(slot).wrapping_sub(16);
            self.hooks
                .dungeon_update_tilemap_with_common_tile(&mut self.game, x, y, 18);
        }
        let Some((x, y)) = self.garnish_return_if_prep_fails(slot) else {
            return;
        };
        self.set_cel_plain(
            self.current_cel_index(),
            x,
            y,
            CHAR[usize::from(countdown >> 4)],
            FLAGS[usize::from((countdown >> 2) & 3)] | 0x35,
            2,
        );
    }

    fn garnish0e_trinexx_fire_breath(&mut self, slot: usize) {
        const CHAR: [u8; 4] = [0x83, 0xc7, 0x80, 0x9d];
        let Some((x, y)) = self.garnish_return_if_prep_fails(slot) else {
            return;
        };
        let sprite = usize::from(self.game.garnish_source_sprite(slot));
        self.set_cel_plain(
            self.current_cel_index(),
            x,
            y,
            CHAR[usize::from(self.game.garnish_countdown(slot) >> 3)],
            (self.game.sprite(sprite).cel_flags() | self.game.sprite(sprite).object_priority())
                & 0xf0
                | 0x0e,
            0,
        );
    }

    fn garnish0f_blind_laser_trail(&mut self, slot: usize) {
        const CHAR: [u8; 4] = [0x61, 0x71, 0x70, 0x60];
        let Some((x, y)) = self.garnish_return_if_prep_fails(slot) else {
            return;
        };
        let sprite = usize::from(self.game.garnish_source_sprite(slot));
        self.set_cel_plain(
            self.current_cel_index(),
            x,
            y,
            CHAR[usize::from(self.game.garnish_cel_flags(slot).wrapping_sub(7))],
            self.game.sprite(sprite).cel_flags() | self.game.sprite(sprite).object_priority(),
            0,
        );
    }

    fn garnish10_ganon_bat_flame(&mut self, slot: usize) {
        const INDEX: [u8; 32] = [
            7, 6, 5, 4, 5, 4, 5, 4, 5, 4, 5, 4, 5, 4, 5, 4, 5, 4, 5, 4, 5, 4, 5, 4, 5, 4, 5, 4, 5,
            4, 5, 4,
        ];
        const CHAR: [u8; 7] = [0xac, 0xac, 0x66, 0x66, 0x8e, 0xa0, 0xa2];
        const FLAGS: [u8; 7] = [1, 0x41, 1, 0x41, 0, 0, 0];
        if self.game.garnish_countdown(slot) == 8 {
            self.game.set_garnish_kind(slot, 0x11);
        }
        let Some((x, y)) = self.garnish_return_if_prep_fails(slot) else {
            return;
        };
        let frame = usize::from(INDEX[usize::from(self.game.garnish_countdown(slot) >> 3)]);
        self.set_cel_plain(
            self.current_cel_index(),
            x,
            y,
            CHAR[frame],
            FLAGS[frame] | 0x22,
            2,
        );
        self.garnish_check_player_collision(slot, x as u8, y as u8);
    }

    fn garnish11_withering_ganon_bat_flame(&mut self, slot: usize) {
        if self.game.get_u8(at::SUBMODULE_INDEX) | self.game.get_u8(at::FLAG_UNK1) == 0 {
            let y = self.garnish_get_y(slot).wrapping_sub(1);
            self.garnish_set_y(slot, y);
        }
        let Some((x, y)) = self.garnish_return_if_prep_fails(slot) else {
            return;
        };
        let index = self.current_cel_index();
        self.set_cel_plain(index, x, y, 0xa4, 0x22, 0);
        self.set_cel_plain(index + 1, x.wrapping_add(8), y, 0xa5, 0x22, 0);
    }

    fn garnish13_pyramid_debris(&mut self, slot: usize) {
        let y = (i32::from(self.game.garnish_y_low(slot)) << 8)
            + i32::from(self.game.garnish_y_fraction(slot))
            + (i32::from(self.game.garnish_y_velocity(slot) as i8) << 4);
        self.game.set_garnish_y_fraction(slot, y as u8);
        self.game.set_garnish_y_low(slot, (y >> 8) as u8);
        let x = (i32::from(self.game.garnish_x_low(slot)) << 8)
            + i32::from(self.game.garnish_x_fraction(slot))
            + (i32::from(self.game.garnish_x_velocity(slot) as i8) << 4);
        self.game.set_garnish_x_fraction(slot, x as u8);
        self.game.set_garnish_x_low(slot, (x >> 8) as u8);
        self.game
            .set_garnish_y_velocity(slot, self.game.garnish_y_velocity(slot).wrapping_add(3));
        let screen_x = self
            .game
            .garnish_x_low(slot)
            .wrapping_sub(self.game.get_u16(at::BACK_SCROLL_X) as u8);
        if screen_x >= 248 {
            self.game.set_garnish_kind(slot, 0);
            return;
        }
        // The C routine writes the cel x byte before testing whether y is visible.
        // Preserve that partial write when the debris exits the bottom of the screen.
        let cel_index = self.current_cel_index();
        self.game.set_u8(at::CEL_BUF + cel_index * 4, screen_x);
        let screen_y = self
            .game
            .garnish_y_low(slot)
            .wrapping_sub(self.game.get_u16(at::BACK_SCROLL_Y) as u8);
        if screen_y >= 240 {
            self.game.set_garnish_kind(slot, 0);
            return;
        }
        self.set_cel_plain(
            self.current_cel_index(),
            u16::from(screen_x),
            u16::from(screen_y),
            0x5c,
            self.game.get_u8(at::FRAME_COUNTER).wrapping_shl(3) & 0xc0 | 0x34,
            0,
        );
    }

    fn garnish02_mothula_beam_trail(&mut self, slot: usize) {
        let sprite = usize::from(self.game.garnish_source_sprite(slot));
        self.set_cel_plain(
            self.current_cel_index(),
            u16::from(self.game.garnish_x_low(slot))
                .wrapping_sub(self.game.get_u16(at::BACK_SCROLL_X)),
            u16::from(self.game.garnish_y_low(slot))
                .wrapping_sub(self.game.get_u16(at::BACK_SCROLL_Y)),
            0xaa,
            self.game.sprite(sprite).cel_flags() | self.game.sprite(sprite).object_priority(),
            2,
        );
    }

    fn garnish08_kholdstare_trail(&mut self, slot: usize) {
        const XY: [i8; 3] = [-1, -1, 0];
        const CHAR: [u8; 3] = [0x9c, 0x9d, 0x8d];
        let Some((x, y)) = self.garnish_return_if_prep_fails(slot) else {
            return;
        };
        let frame = usize::from(self.game.garnish_countdown(slot) >> 2);
        let sprite = usize::from(self.game.garnish_source_sprite(slot));
        let offset = XY[frame] as i16 as u16;
        self.set_cel_plain(
            self.current_cel_index(),
            x.wrapping_add(offset),
            y.wrapping_add(offset),
            CHAR[frame],
            (self.game.sprite(sprite).cel_flags() | self.game.sprite(sprite).object_priority())
                & !1,
            0,
        );
    }

    fn garnish15_arrghus_splash(&mut self, slot: usize) {
        const X: [i8; 8] = [-12, 20, -10, 10, -8, 8, -4, 4];
        const Y: [i8; 8] = [-4, -4, -2, -2, 0, 0, 0, 0];
        const CHAR: [u8; 8] = [0xae, 0xae, 0xae, 0xae, 0xae, 0xae, 0xac, 0xac];
        const FLAGS: [u8; 8] = [0x34, 0x74, 0x34, 0x74, 0x34, 0x74, 0x34, 0x74];
        const EXT: [u8; 8] = [0, 0, 2, 2, 2, 2, 2, 2];
        let Some((x, y)) = self.garnish_return_if_prep_fails(slot) else {
            return;
        };
        let group = usize::from((self.game.garnish_countdown(slot) >> 1) & 6);
        let cel_index = self.current_cel_index();
        for output in (0..=1).rev() {
            let frame = output + group;
            self.set_cel_plain(
                cel_index + (1 - output),
                x.wrapping_add(X[frame] as i16 as u16),
                y.wrapping_add(Y[frame] as i16 as u16),
                CHAR[frame],
                FLAGS[frame],
                EXT[frame],
            );
        }
    }
}
