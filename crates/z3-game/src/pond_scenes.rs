//! Coins and gifts thrown into the original adventure's wishing ponds, the bed
//! the hero wakes up in, and the bird that arrives in the village.

use crate::ancilla::*;
use crate::fields::{self as at, Field};
use crate::frame_support;
use crate::misc::RECEIVE_ITEM_GFX;

pub trait PondScenes {
    fn add_tossed_pond_item(&mut self, kind: u8, item: u8, limit: u8) -> Option<usize>;
    fn wish_pond_item_draw(&mut self, k: usize);
    fn wish_pond_item(&mut self, k: usize);
    fn add_happiness_pond_rupees(&mut self, arg: u8) -> Option<usize>;
    fn happiness_pond_get_state(&mut self, ancilla: usize, pond: usize);
    fn happiness_pond_save_state(&mut self, pond: usize, ancilla: usize);
    fn happiness_pond_execute_rupee(&mut self, k: usize, pond: usize);
    fn happiness_pond_rupees(&mut self, k: usize);
    fn add_blanket(&mut self, kind: u8);
    fn blanket(&mut self, k: usize);
    fn add_snoring(&mut self, kind: u8, limit: u8) -> Option<usize>;
    fn snore(&mut self, k: usize);
    fn add_cutscene_duck(&mut self, kind: u8, limit: u8);
}

impl<R: AncillaRuntime> PondScenes for Ancilla<'_, '_, R> {
    /// Exact port of `AncillaAdd_TossedPondItem`.
    fn add_tossed_pond_item(&mut self, kind: u8, item: u8, limit: u8) -> Option<usize> {
        const X: [u8; 76] = [
            4, 4, 4, 4, 4, 0, 0, 4, 4, 4, 4, 4, 5, 0, 0, 0, 0, 0, 0, 4, 0, 4, 0, 0, 4, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 11, 0, 0, 0, 2, 0, 5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 4, 4, 4, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 4, 4, 0, 4, 0, 0, 0, 4, 0, 0,
        ];
        const Y: [i8; 76] = [
            -13, -13, -13, -13, -13, -12, -12, -13, -13, -12, -12, -12, -10, -12, -12, -12, -12,
            -12, -12, -12, -12, -12, -12, -12, -12, -12, -12, -12, -12, -12, -12, -12, -12, -12,
            -12, -13, -12, -12, -12, -12, -12, -12, -10, -12, -12, -12, -12, -12, -12, -12, -12,
            -12, -12, -12, -12, -12, -12, -12, -12, -12, -12, -12, -12, -12, -12, -12, -12, -12,
            -12, -12, -12, -12, -12, -13, -12, -12,
        ];
        self.game.set_u8(at::LINK_RECEIVEITEM_INDEX, item);
        let k = self.add_ancilla(kind, limit)?;
        self.game.set_u8(
            at::SOUND_EFFECT_2,
            frame_support::link_calculate_sfx_pan(self.game) | 0x13,
        );
        let graphics = RECEIVE_ITEM_GFX[usize::from(item)];
        if graphics != 0xff {
            if graphics == 0x20 {
                self.runtime.decompress_shield_graphics(self.game);
            }
            self.runtime
                .decode_animated_sprite_tile(self.game, graphics);
        } else {
            self.runtime.decode_animated_sprite_tile(self.game, 0);
        }
        if graphics == 6 {
            self.runtime.decompress_sword_graphics(self.game);
        }
        self.game.set_u8(at::LINK_STATE_BITS, 0x80);
        self.game.set_u8(at::LINK_PICKING_THROW_STATE, 0);
        self.game.set_u8(at::LINK_DIRECTION_FACING, 0);
        self.game.set_u8(at::LINK_ANIMATION_STEPS, 0);
        self.set_z_velocity(k, 20);
        self.set_y_velocity(k, (-40_i8) as u8);
        self.set_x_velocity(k, 0);
        self.set_height(k, 0);
        self.set_timer(k, 16);
        self.set_item_to_link(k, item);
        self.set_xy(
            k,
            self.game
                .get_u16(at::LINK_X_COORD)
                .wrapping_add(u16::from(X[usize::from(item)])),
            self.game
                .get_u16(at::LINK_Y_COORD)
                .wrapping_add(i16::from(Y[usize::from(item)]) as u16),
        );
        Some(k)
    }

    fn wish_pond_item_draw(&mut self, k: usize) {
        let (x, y) = self.prep_adjusted_cel_coord(k);
        if self.item_to_link(k) == 1 {
            self.set_arr4(k, 5);
        }
        let index =
            self.receive_item_draw(k, x, y.wrapping_sub(i16::from(self.height(k) as i8) as u16));
        let z_velocity = self.z_velocity(k);
        if self.game.get_u8(at::LINK_PICKING_THROW_STATE) != 2
            || (z_velocity as i8) >= 0 && z_velocity >= 2
        {
            return;
        }
        let kind = self.runtime.generated_wish_pond_item(self.item_to_link(k));
        self.draw_shadow(
            index,
            if kind == 2 { 1 } else { 2 },
            x.wrapping_sub(if kind == 2 { 0 } else { 4 }),
            y.wrapping_add(40),
            (self.game.get_u16(at::CEL_PRIORITY_VALUE) >> 8) as u8,
        );
    }

    fn wish_pond_item(&mut self, k: usize) {
        self.allocate_cel_from_region_a_d_f(k, 0x10);
        if self.game.get_u8(at::SUBMODULE_INDEX) == 0 && self.timer(k) == 0 {
            self.game.set_u8(at::LINK_PICKING_THROW_STATE, 2);
            self.game.set_u8(at::LINK_STATE_BITS, 0);
            self.set_z_velocity(k, self.z_velocity(k).wrapping_sub(2));
            self.move_z(k);
            self.move_y(k);
            self.move_x(k);
            let z = self.height(k);
            if (z as i8) < 0 && z < 228 {
                self.set_height(k, 228);
                let generated = self.runtime.generated_wish_pond_item(self.item_to_link(k));
                self.set_xy(
                    k,
                    self.get_x(k)
                        .wrapping_add(if generated != 0 { 8 } else { 4 }),
                    self.get_y(k).wrapping_add(18),
                );
                self.transmute_to_splash(k);
                return;
            }
        }
        self.wish_pond_item_draw(k);
    }

    /// Exact port of `AddHappinessPondRupees`.
    fn add_happiness_pond_rupees(&mut self, arg: u8) -> Option<usize> {
        const START: [i8; 4] = [0, 4, 4, 9];
        const END: [i8; 4] = [-1, 0, -1, -1];
        const X_VEL: [i8; 10] = [0, -12, -6, 6, 12, -9, -5, 0, 5, 9];
        const Y_VEL: [i8; 10] = [-40, -40, -40, -40, -40, -32, -32, -32, -32, -32];
        const Z_VEL: [u8; 10] = [20, 20, 20, 20, 20, 16, 16, 16, 16, 16];

        let ancilla = self.add_ancilla(0x42, 9)?;
        self.game.set_u8(
            at::SOUND_EFFECT_2,
            frame_support::link_calculate_sfx_pan(self.game) | 0x13,
        );
        self.runtime
            .decode_animated_sprite_tile(self.game, RECEIVE_ITEM_GFX[0x35]);
        self.game.set_u8(at::LINK_STATE_BITS, 0x80);
        self.game.set_u8(at::LINK_PICKING_THROW_STATE, 0);
        self.game.set_u8(at::LINK_DIRECTION_FACING, 0);
        self.game.set_u8(at::LINK_ANIMATION_STEPS, 0);
        self.game.bytes_at_mut(at::BOMBOS_Y_HI + 0x8, 10).fill(0);
        let x = self.game.get_u16(at::LINK_X_COORD).wrapping_add(4);
        let y = self.game.get_u16(at::LINK_Y_COORD).wrapping_sub(12);
        let mut item = START[usize::from(arg)];
        let end = END[usize::from(arg)];
        let mut slot = 9_usize;
        loop {
            let j = item as usize;
            self.game.set_u8(at::BOMBOS_Y_HI + 0x8 + slot, 1);
            self.game.set_u8(at::ETHER_X + 0x3 + slot, Z_VEL[j]);
            self.game.set_u8(at::QUAKE_ARR1 + slot, Y_VEL[j] as u8);
            self.game
                .set_u8(at::QUAKE_VAR1 + 0x1 + slot, X_VEL[j] as u8);
            self.game.set_u8(at::BOMBOS_Y_LO + 0x30 + slot, 0);
            self.game.set_u8(at::BOMBOS_X_LO + 0x6 + slot, 0);
            self.game.set_u8(at::BOMBOS_Y_LO + 0x3c + slot, 16);
            self.game.set_u8(at::BOMBOS_Y_HI + 0x16 + slot, 53);
            self.game.set_u8(at::BOMBOS_Y_LO + 0x18 + slot, x as u8);
            self.game
                .set_u8(at::BOMBOS_Y_LO + 0x24 + slot, (x >> 8) as u8);
            self.game.set_u8(at::BOMBOS_Y_LO + slot, y as u8);
            self.game
                .set_u8(at::BOMBOS_Y_LO + 0xc + slot, (y >> 8) as u8);
            slot = slot.wrapping_sub(1);
            item -= 1;
            if item == end {
                break;
            }
        }
        Some(ancilla)
    }

    fn happiness_pond_get_state(&mut self, ancilla: usize, pond: usize) {
        const SOURCE: [Field; 14] = [
            at::HAPPINESS_POND_Y_LO,
            at::HAPPINESS_POND_Y_HI,
            at::HAPPINESS_POND_X_LO,
            at::HAPPINESS_POND_X_HI,
            at::HAPPINESS_POND_Z,
            at::HAPPINESS_POND_Y_VEL,
            at::HAPPINESS_POND_X_VEL,
            at::HAPPINESS_POND_Z_VEL,
            at::HAPPINESS_POND_Y_SUBPIXEL,
            at::HAPPINESS_POND_X_SUBPIXEL,
            at::HAPPINESS_POND_Z_SUBPIXEL,
            at::HAPPINESS_POND_ITEM_TO_LINK,
            at::HAPPINESS_POND_STEP,
            at::HAPPINESS_POND_TIMER,
        ];
        const DESTINATION: [Field; 14] = [
            at::ANCILLA_Y_LO,
            at::ANCILLA_Y_HI,
            at::ANCILLA_X_LO,
            at::ANCILLA_X_HI,
            at::ANCILLA_Z,
            at::ANCILLA_Y_VEL,
            at::ANCILLA_X_VEL,
            at::ANCILLA_Z_VEL,
            at::ANCILLA_Y_SUBPIXEL,
            at::ANCILLA_X_SUBPIXEL,
            at::ANCILLA_Z_SUBPIXEL,
            at::ANCILLA_ITEM_TO_LINK,
            at::ANCILLA_STEP,
            at::ANCILLA_TIMER,
        ];
        for (source, destination) in SOURCE.into_iter().zip(DESTINATION) {
            let mut value = self.read(source + pond);
            if source == at::HAPPINESS_POND_TIMER && value != 0 {
                value -= 1;
            }
            self.write(destination + ancilla, value);
        }
    }

    fn happiness_pond_save_state(&mut self, pond: usize, ancilla: usize) {
        const DESTINATION: [Field; 14] = [
            at::HAPPINESS_POND_Y_LO,
            at::HAPPINESS_POND_Y_HI,
            at::HAPPINESS_POND_X_LO,
            at::HAPPINESS_POND_X_HI,
            at::HAPPINESS_POND_Z,
            at::HAPPINESS_POND_Y_VEL,
            at::HAPPINESS_POND_X_VEL,
            at::HAPPINESS_POND_Z_VEL,
            at::HAPPINESS_POND_Y_SUBPIXEL,
            at::HAPPINESS_POND_X_SUBPIXEL,
            at::HAPPINESS_POND_Z_SUBPIXEL,
            at::HAPPINESS_POND_ITEM_TO_LINK,
            at::HAPPINESS_POND_TIMER,
            at::HAPPINESS_POND_STEP,
        ];
        const SOURCE: [Field; 14] = [
            at::ANCILLA_Y_LO,
            at::ANCILLA_Y_HI,
            at::ANCILLA_X_LO,
            at::ANCILLA_X_HI,
            at::ANCILLA_Z,
            at::ANCILLA_Y_VEL,
            at::ANCILLA_X_VEL,
            at::ANCILLA_Z_VEL,
            at::ANCILLA_Y_SUBPIXEL,
            at::ANCILLA_X_SUBPIXEL,
            at::ANCILLA_Z_SUBPIXEL,
            at::ANCILLA_ITEM_TO_LINK,
            at::ANCILLA_TIMER,
            at::ANCILLA_STEP,
        ];
        for (destination, source) in DESTINATION.into_iter().zip(SOURCE) {
            self.write(destination + pond, self.read(source + ancilla));
        }
    }

    fn happiness_pond_execute_rupee(&mut self, k: usize, pond: usize) {
        self.allocate_cel_from_region_a_d_f(k, 0x10);
        self.happiness_pond_get_state(k, pond);
        if self.step(k) != 0 {
            if self.game.get_u8(at::SUBMODULE_INDEX) == 0 && self.timer(k) == 0 {
                self.set_timer(k, 6);
                let frame = self.item_to_link(k).wrapping_add(1);
                self.set_item_to_link(k, frame);
                if frame == 5 {
                    self.set_step(k, self.step(k).wrapping_add(1));
                } else {
                    self.object_splash_draw(k);
                }
            } else {
                self.object_splash_draw(k);
            }
        } else if self.game.get_u8(at::SUBMODULE_INDEX) == 0 && self.timer(k) == 0 {
            self.set_z_velocity(k, self.z_velocity(k).wrapping_sub(2));
            self.move_y(k);
            self.move_x(k);
            self.move_z(k);
            let z = self.height(k);
            if (z as i8) < 0 && z < 0xe4 {
                self.set_height(k, 0xe4);
                self.set_xy(
                    k,
                    self.get_x(k).wrapping_sub(4),
                    self.get_y(k).wrapping_add(30),
                );
                self.set_item_to_link(k, 0);
                self.set_timer(k, 6);
                self.sfx2_pan(k, 0x28);
                self.set_step(k, self.step(k).wrapping_add(1));
                self.object_splash_draw(k);
            } else {
                self.set_arr4(k, 2);
                self.set_floor(k, 0);
                self.wish_pond_item_draw(k);
            }
        } else {
            self.set_arr4(k, 2);
            self.set_floor(k, 0);
            self.wish_pond_item_draw(k);
        }
        self.happiness_pond_save_state(pond, k);
    }

    fn happiness_pond_rupees(&mut self, k: usize) {
        self.game.set_u8(at::LINK_PICKING_THROW_STATE, 2);
        self.game.set_u8(at::LINK_STATE_BITS, 0);
        for pond in (0..10).rev() {
            if self.game.get_u8(at::BOMBOS_Y_HI + 0x8 + pond) != 0 {
                self.happiness_pond_execute_rupee(k, pond);
                if self.game.get_u8(at::BOMBOS_X_LO + 0x6 + pond) == 2 {
                    self.game.set_u8(at::BOMBOS_Y_HI + 0x8 + pond, 0);
                }
            }
        }
        if (0..10).all(|pond| self.game.get_u8(at::BOMBOS_Y_HI + 0x8 + pond) == 0) {
            self.clear(k);
        }
    }

    fn add_blanket(&mut self, kind: u8) {
        self.set_kind(0, kind);
        self.set_sprite_count(0, PFLAGS[usize::from(kind)]);
        self.set_floor(0, self.game.get_u8(at::LINK_IS_ON_LOWER_LEVEL));
        self.set_floor2(0, self.game.get_u8(at::LINK_IS_ON_LOWER_LEVEL_MIRROR));
        self.set_object_priority(0, 0);
        self.set_xy(0, 0x938, 0x2162);
    }

    fn blanket(&mut self, k: usize) {
        const CHAR: [u8; 8] = [0x0a, 0x0a, 0x0a, 0x0a, 0x0c, 0x0c, 0x0a, 0x0a];
        const FLAGS: [u8; 8] = [0, 0x60, 0xa0, 0xe0, 0, 0x60, 0xa0, 0xe0];
        let (mut x, mut y) = self.prep_cel_coord(k);
        let opening_pose = self.game.get_u8(at::LINK_POSE_DURING_OPENING) != 0;
        self.runtime
            .allocate_cel_region(self.game, if opening_pose { b'A' } else { b'B' }, 0x10);
        let mut frame = if opening_pose { 4 } else { 0 };
        let index = self.current_cel_index();
        for i in (0..4).rev() {
            self.set_cel(
                index + (3 - i),
                x,
                y,
                CHAR[frame],
                FLAGS[frame] | 0x0d | (self.game.get_u16(at::CEL_PRIORITY_VALUE) >> 8) as u8,
                2,
            );
            x = x.wrapping_add(16);
            if i == 2 {
                x = x.wrapping_sub(32);
                y = y.wrapping_add(8);
            }
            frame += 1;
        }
    }

    fn add_snoring(&mut self, kind: u8, limit: u8) -> Option<usize> {
        let k = self.add_ancilla(kind, limit)?;
        self.set_item_to_link(k, 0);
        self.set_y_velocity(k, (-8_i8) as u8);
        self.set_aux_timer(k, 7);
        self.set_x_velocity(k, 8);
        self.set_step(k, 0xff);
        self.set_xy(
            k,
            self.game.get_u16(at::LINK_X_COORD).wrapping_add(16),
            self.game.get_u16(at::LINK_Y_COORD).wrapping_add(4),
        );
        Some(k)
    }

    fn snore(&mut self, k: usize) {
        const TRANSFER: [u8; 3] = [0x44, 0x43, 0x42];
        let delay = self.aux_timer(k).wrapping_sub(1);
        self.set_aux_timer(k, delay);
        if (delay as i8) < 0 {
            if self.item_to_link(k) != 2 {
                self.set_item_to_link(k, self.item_to_link(k).wrapping_add(1));
            }
            self.set_aux_timer(k, 7);
        }
        let velocity = self.x_velocity(k).wrapping_add(self.step(k));
        self.set_x_velocity(k, velocity);
        if (velocity as i8).unsigned_abs() >= 8 {
            self.set_step(k, self.step(k).wrapping_neg());
        }
        self.move_y(k);
        self.move_x(k);
        if self.get_y(k) <= self.game.get_u16(at::LINK_Y_COORD).wrapping_sub(24) {
            self.clear(k);
        }
        self.game.set_u8(
            at::LINK_TRANSFER_VAR5,
            TRANSFER[usize::from(self.item_to_link(k))],
        );
        let (x, y) = self.prep_cel_coord(k);
        self.set_cel(self.current_cel_index(), x, y, 9, 0x24, 0);
    }

    fn add_cutscene_duck(&mut self, kind: u8, limit: u8) {
        if (0..=5).any(|slot| self.kind(slot) == kind) {
            return;
        }
        if let Some(k) = self.add_ancilla(kind, limit) {
            self.set_direction(k, 2);
            self.set_arr3(k, 3);
            self.set_step(k, 0);
            self.set_aux_timer(k, 32);
            self.set_item_to_link(k, 116);
            self.set_z_velocity(k, 0);
            self.set_state_l(k, 0);
            self.set_height(k, 0);
            self.set_state_s(k, 0);
            self.set_xy(k, 0x200, 0x788);
        }
    }
}
