//! Scripted dungeon scenes of the original adventure: the wizard's and the final
//! boss's rooms, and the rescue after each crystal.

use crate::dungeon::*;
use crate::fields::{self as at, Field};
use crate::game::Game;
use crate::world_data::BOSS_ROOMS;

pub const CRYSTAL_MAIDEN_PAL: [u16; 8] =
    [0, 0x3821, 0x4463, 0x54a5, 0x5ce7, 0x6d29, 0x79ad, 0x7e10];

pub const CRYSTAL_TAB0: [u16; 7] = [0x1618, 0x1658, 0x1658, 0x1618, 0x658, 0x1618, 0x1658];

pub const OPEN_GANON_DOOR_TAB: [u16; 4] = [0x2556, 0x2596, 0x25d6, 0x2616];

/// Help the crystal cutscene needs from outside the dungeon.
pub trait CrystalHooks {
    fn palette_filter_crystal(&mut self, _game: &mut Game<'_>) {}
    fn crystal_cutscene_initialize_polyhedral(&mut self, _game: &mut Game<'_>) {}
    fn polyhedral_initialize_thread(&mut self, _game: &mut Game<'_>) {}
}

pub trait DungeonScenes {
    fn room_tag_agahnim(&mut self, _slot: usize);
    fn room_tag_ganon_door(&mut self, _slot: usize);
    fn layer_effect_trinexx(&mut self);
    fn layer_effect_agahnim2(&mut self);
    fn layer_effect_ganon(&mut self);
    fn ganon_extinguish_torch_adjust_translucency(&mut self);
    fn ganon_extinguish_torch(&mut self);
    fn module07_18_rescued_maiden(&mut self);
    fn module07_1a_room_draw_open_triforce_door_bounce(&mut self);
    fn crystal_cutscene_initialize(&mut self);
    fn crystal_cutscene_spawn_maiden(&mut self);
    fn load_subtype3_agahnim_altar(&mut self, dsto: u16);
    fn room_draw_agahnims_windows(&mut self, destination: usize);
    fn room_draw_fortune_teller_room(&mut self, destination: usize);
    fn load_sanctuary_wall(&mut self, source: &[u16], dst: Field, dsto: u16);
}

impl<H: DungeonHooks + CrystalHooks> DungeonScenes for Dungeon<'_, '_, H> {
    fn room_tag_agahnim(&mut self, _slot: usize) {
        if self.game.get_u8(at::SAVE_OW_EVENT_INFO + 0x5b) & 0x20 == 0
            && self.game.get_u16(at::DUNG_SAVEGAME_STATE_BITS) & 0x8000 != 0
        {
            self.hooks.palette_revert_translucency_swap(&mut self.game);
            self.game.set_u8(at::DUNG_HDR_TAG, 0);
            self.prepare_dungeon_exit_from_boss_fight();
        }
    }

    fn room_tag_ganon_door(&mut self, _slot: usize) {
        for sprite in (0..16).rev() {
            let state = self.game.get_u8(at::SPRITE_STATE + sprite);
            if state == 4 || state != 0 && self.game.get_u8(at::SPRITE_FLAGS4 + sprite) & 64 == 0 {
                return;
            }
        }
        if self.game.get_u8(at::LINK_PLAYER_HANDLER_STATE) != 1 {
            self.game.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, 26);
            self.game.set_u8(at::SUBMODULE_INDEX, 26);
            self.game.set_u8(at::SUBSUBMODULE_INDEX, 0);
            self.game.set_u8(at::DUNG_HDR_TAG, 0);
            self.game.set_u8(at::LINK_FORCE_HOLD_SWORD_UP, 1);
            self.game.set_u8(at::BUTTON_MASK_B_Y, 0);
            self.game.set_u8(at::BUTTON_B_FRAMES, 0);
            self.game.set_u16(at::SEQUENCE_COUNTER, 0x364);
        }
    }

    fn layer_effect_trinexx(&mut self) {
        self.game.set_u16(
            at::DUNG_FLOOR_X_OFFS,
            self.game
                .get_u16(at::DUNG_FLOOR_X_OFFS)
                .wrapping_add(self.game.get_u16(at::DUNG_FLOOR_X_VEL)),
        );
        self.game.set_u16(
            at::DUNG_FLOOR_Y_OFFS,
            self.game
                .get_u16(at::DUNG_FLOOR_Y_OFFS)
                .wrapping_add(self.game.get_u16(at::DUNG_FLOOR_Y_VEL)),
        );
        self.game.set_u16(at::DUNG_FLOOR_X_VEL, 0);
        self.game.set_u16(at::DUNG_FLOOR_Y_VEL, 0);
    }

    fn layer_effect_agahnim2(&mut self) {
        match self.game.get_u8(at::FRAME_COUNTER) & 0x7f {
            3 | 36 => {
                self.game
                    .set_u16(at::MAIN_PALETTE_BUFFER + 0x6d * 2, 0x1d59);
                self.game
                    .set_u16(at::MAIN_PALETTE_BUFFER + 0x6e * 2, 0x25ff);
                self.game.set_u16(at::MAIN_PALETTE_BUFFER + 0x6f * 2, 0x1a);
                self.game.set_u16(at::MAIN_PALETTE_BUFFER + 0x77 * 2, 0x1a);
                self.game.set_u8(
                    at::COLORS_CHANGED,
                    self.game.get_u8(at::COLORS_CHANGED).wrapping_add(1),
                );
            }
            5 | 38 => {
                for index in [0x6d, 0x6e, 0x6f] {
                    self.game.set_u16(
                        at::MAIN_PALETTE_BUFFER + index * 2,
                        self.game.get_u16(at::AUX_PALETTE_BUFFER + index * 2),
                    );
                }
                self.game.set_u16(
                    at::MAIN_PALETTE_BUFFER + 0x77 * 2,
                    self.game.get_u16(at::AUX_PALETTE_BUFFER + 0x6f * 2),
                );
                self.game.set_u8(
                    at::COLORS_CHANGED,
                    self.game.get_u8(at::COLORS_CHANGED).wrapping_add(1),
                );
            }
            _ => {}
        }
        self.game.set_u8(at::BLEND_LAYERS, 2);
    }

    fn layer_effect_ganon(&mut self) {
        let count = (0..16)
            .filter(|&i| self.game.get_u16(at::DUNG_OBJECT_TILEMAP_POS + i * 2) & 0x8000 != 0)
            .count() as u8;
        self.game.set_u8(at::LIT_TORCH_COUNT, count);
        let (ts, color_math) = match count {
            0 => (0, 0xb3),
            1 => (2, 0x70),
            _ => (0, 0x70),
        };
        self.game.set_u8(at::BLEND_LAYERS, ts);
        self.game.set_u8(at::BLEND_MODE, color_math);
    }

    fn ganon_extinguish_torch_adjust_translucency(&mut self) {
        self.hooks.palette_assert_translucency_swap(&mut self.game);
        self.game.set_u8(at::TORCH_ATTRIBUTE, 0xc0);
        self.dungeon_extinguish_torch();
    }

    fn ganon_extinguish_torch(&mut self) {
        self.game.set_u8(at::TORCH_ATTRIBUTE, 193);
        self.dungeon_extinguish_torch();
    }

    fn module07_18_rescued_maiden(&mut self) {
        match self.game.get_u8(at::SUBSUBMODULE_INDEX) {
            0 => {
                self.hooks
                    .palette_filter_restore_bg_subtractive_strict(&mut self.game);
                self.game.set_u16(
                    at::MAIN_PALETTE_BUFFER,
                    self.game.get_u16(at::MAIN_PALETTE_BUFFER + 0x40),
                );
                if self.game.get_u8(at::DARKENING_OR_LIGHTENING_SCREEN) != 0xff {
                    return;
                }
                for position in 0..0x1000 {
                    self.set_bg1(position, 0x1ec);
                    self.set_bg2(position, 0x1ec);
                }
                self.game.set_u16(at::BG1_Y_OFFSET, 0);
                self.game.set_u16(at::BG1_X_OFFSET, 0);
                self.game.set_u16(at::DUNG_FLOOR_X_OFFS, 0);
                self.game.set_u16(at::DUNG_FLOOR_Y_OFFS, 0);
                self.game.set_u8(at::OVERWORLD_SCREEN_TRANSITION, 0);
                self.game.set_u8(at::DUNG_CUR_QUADRANT_UPLOAD, 0);
                self.game.set_u8(at::SUBSUBMODULE_INDEX, 1);
            }
            1 => {
                self.hooks.palette_filter_crystal(&mut self.game);
                self.game.set_u8(at::BLEND_LAYERS, 1);
                self.game.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, 2);
                let room = self.game.get_u16(at::DUNGEON_ROOM_INDEX);
                let boss = BOSS_ROOMS
                    .iter()
                    .position(|&candidate| candidate == room)
                    .expect("crystal cutscene boss room");
                let mut destination = usize::from(CRYSTAL_TAB0[boss - 4] >> 1);
                let mut tile = 0u16;
                for _ in 0..4 {
                    for column in 0..8 {
                        self.set_bg1(destination + xy(column, 0), 0x1f80 | tile);
                        self.set_bg1(destination + xy(column, 4), 0x1f88 | tile);
                        tile = tile.wrapping_add(1);
                    }
                    tile = tile.wrapping_add(8);
                    destination += xy(0, 1);
                }
                self.game.set_u8(at::SUBSUBMODULE_INDEX, 2);
            }
            2 | 4 | 6 | 8 => self.dungeon_inter_room_trans_not_dark_room(),
            3 | 5 | 7 | 9 => self.dungeon_inter_room_trans_state4(),
            10 => {
                self.game.set_u8(
                    at::POLYHEDRAL_ACTIVE,
                    self.game.get_u8(at::POLYHEDRAL_ACTIVE).wrapping_add(1),
                );
                self.hooks.polyhedral_initialize_thread(&mut self.game);
                self.crystal_cutscene_initialize();
                self.game.set_u8(at::SUBMODULE_INDEX, 0);
                self.game.set_u8(at::SUBSUBMODULE_INDEX, 0);
            }
            _ => {}
        }
    }

    fn module07_1a_room_draw_open_triforce_door_bounce(&mut self) {
        self.game.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, 1);
        if self.game.get_u16(at::SEQUENCE_COUNTER) != 0 {
            let low = self.game.get_u8(at::SEQUENCE_COUNTER).wrapping_sub(1);
            self.game.set_u8(at::SEQUENCE_COUNTER, low);
            if low != 0 {
                return;
            }
            let high = self.game.get_u8(at::SEQUENCE_COUNTER + 0x1).wrapping_sub(1);
            self.game.set_u8(at::SEQUENCE_COUNTER + 0x1, high);
            if high != 0 {
                return;
            }
            self.game.set_u8(at::SOUND_EFFECT_AMBIENT, 21);
            self.game.set_u8(at::LINK_FORCE_HOLD_SWORD_UP, 0);
            self.game.set_u8(at::LINK_CANT_CHANGE_DIRECTION, 0);
        }
        self.game.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, 0);
        let state = self.game.get_u8(at::SUBSUBMODULE_INDEX).wrapping_add(1);
        self.game.set_u8(at::SUBSUBMODULE_INDEX, state);
        if state & 3 != 0 {
            return;
        }
        let source_offset = OPEN_GANON_DOOR_TAB[usize::from(state.wrapping_sub(4) >> 2)];
        let source = self.object_data::<32>(usize::from(source_offset));
        for column in 0..8 {
            for row in 0..4 {
                self.set_bg2(xy(44 + column, 3 + row), source[column * 4 + row]);
            }
        }
        self.hooks
            .dungeon_prep_overlay_transfer_watergate(&mut self.game, 0, 0x1d8, 0x881, 8);
        if state == 16 {
            self.write_attr2(xy(44, 5), 0x202);
            self.write_attr2(xy(44, 6), 0x202);
            self.write_attr2(xy(50, 5), 0x200);
            self.write_attr2(xy(50, 6), 0x200);
            for column in (45..=49).step_by(2) {
                for row in 0..=6 {
                    self.write_attr2(xy(column, row), 0);
                }
            }
            self.game.set_u16(at::ROOM_BOUNDS_Y, 0xffc0);
            self.game.set_u8(at::SUBMODULE_INDEX, 0);
            self.game.set_u8(at::SUBSUBMODULE_INDEX, 0);
        }
        self.game.set_u8(at::PENDING_TILE_EDITS, 1);
    }

    fn crystal_cutscene_initialize(&mut self) {
        self.game.set_u8(at::BLEND_MODE, 0x33);
        self.game.set_u8(at::DARKENING_OR_LIGHTENING_SCREEN, 0);
        self.game.set_u8(at::PALETTE_FILTER_COUNTDOWN, 0);
        self.hooks.palette_assert_translucency_swap(&mut self.game);
        self.hooks.palette_filter_crystal(&mut self.game);
        for (index, &color) in CRYSTAL_MAIDEN_PAL.iter().enumerate() {
            self.game
                .set_u16(at::MAIN_PALETTE_BUFFER + (112 + index) * 2, color);
        }
        self.game.set_u8(
            at::COLORS_CHANGED,
            self.game.get_u8(at::COLORS_CHANGED).wrapping_add(1),
        );
        self.crystal_cutscene_spawn_maiden();
        self.hooks
            .crystal_cutscene_initialize_polyhedral(&mut self.game);
    }

    fn crystal_cutscene_spawn_maiden(&mut self) {
        self.game.bytes_at_mut(at::SPRITE_STATE, 16).fill(0);
        let sprite = self.hooks.sprite_spawn_dynamically(&mut self.game, 0, 0xab);
        assert!(sprite >= 0);
        let sprite = sprite as usize;
        self.game.set_u8(
            at::SPRITE_X_HI + sprite,
            (self.game.get_u16(at::LINK_X_COORD) >> 8) as u8,
        );
        self.game.set_u8(
            at::SPRITE_Y_HI + sprite,
            (self.game.get_u16(at::LINK_Y_COORD) >> 8) as u8,
        );
        self.game.set_u8(at::SPRITE_X_LO + sprite, 0x78);
        self.game.set_u8(at::SPRITE_Y_LO + sprite, 0x7c);
        self.game.set_u8(at::SPRITE_D + sprite, 1);
        self.game.set_u8(at::SPRITE_CEL_FLAGS + sprite, 0xb);
        self.game.set_u8(at::SPRITE_SUBTYPE2 + sprite, 0);
        self.game.set_u8(at::SPRITE_FLOOR + sprite, 0);
        let interactive = self
            .hooks
            .ancilla_terminate_select_interactives(&mut self.game, sprite as u8);
        self.game.set_u8(at::SPRITE_A + sprite, interactive);
        self.game.set_u8(at::ITEM_RECEIPT_METHOD, 0);
        let companion = prize_companion(self.game.get_u16(at::CUR_PALACE_INDEX_X2) as u8);
        if let Some(palette) = companion.palette {
            self.game.set_u8(at::SPRITE_CEL_FLAGS + sprite, palette);
        }
        self.game.set_u8(at::FOLLOWER_INDICATOR, companion.follower);
        self.hooks.load_follower_graphics(&mut self.game);
        self.game.set_u8(at::FOLLOWER_INDICATOR, 0);
        self.game.set_u16(
            at::DUNG_FLOOR_X_OFFS,
            self.game
                .get_u16(at::BACK_SCROLL_X)
                .wrapping_sub(self.game.get_u16(at::LINK_X_COORD))
                .wrapping_add(0x79),
        );
        self.game.set_u16(
            at::DUNG_FLOOR_Y_OFFS,
            0x30u16.wrapping_sub(u16::from(self.game.get_u16(at::FRONT_SCROLL_Y) as u8)),
        );
        self.game.set_u8(at::DUNG_HDR_COLLISION_2_MIRROR, 1);
    }

    fn load_subtype3_agahnim_altar(&mut self, dsto: u16) {
        let source = self.object_data::<84>(0x1b4a);
        let base = usize::from(dsto);
        for row in 0..14 {
            let values = [
                source[row],
                source[14 + row],
                source[28 + row],
                source[42 + row],
                source[56 + row],
                source[70 + row],
            ];
            self.set_bg2(base + xy(0, row), values[0]);
            self.set_bg2(base + xy(13, row), values[0] | 0x4000);
            for column in [1, 2] {
                self.set_bg2(base + xy(column, row), values[1]);
            }
            for column in [11, 12] {
                self.set_bg2(base + xy(column, row), values[1] ^ 0x4000);
            }
            for (column, value) in [
                (3, values[2]),
                (4, values[3]),
                (5, values[4]),
                (6, values[5]),
            ] {
                self.set_bg2(base + xy(column, row), value);
                self.set_bg2(base + xy(13 - column, row), value ^ 0x4000);
            }
        }
    }

    fn room_draw_agahnims_windows(&mut self, destination: usize) {
        let source = self.object_data::<24>(0x1bf2);
        for column in 0..6 {
            for row in 0..4 {
                let tile = source[column * 4 + row];
                for x in [7, 13, 19] {
                    self.set_bg2(destination + xy(x + column, 4 + row), tile);
                }
            }
        }

        let source = self.object_data::<5>(0x1c22);
        for (row_offset, &tile) in source.iter().enumerate() {
            for step in 0..7 {
                self.set_bg2(destination + xy(2 + step, 10 - step + row_offset), tile);
                self.set_bg2(
                    destination + xy(23 + step, 4 + step + row_offset),
                    tile | 0x4000,
                );
            }
        }

        let source = self.object_data::<24>(0x1c2c);
        for row_offset in 0..6 {
            for column_offset in 0..4 {
                let tile = source[row_offset * 4 + column_offset];
                for y in [11, 17, 23] {
                    self.set_bg2(destination + xy(2 + column_offset, y + row_offset), tile);
                    self.set_bg2(
                        destination + xy(29 - column_offset, y + row_offset),
                        tile | 0x4000,
                    );
                }
            }
        }

        let source = self.object_data::<12>(0x1c5c);
        for column_offset in 0..6 {
            for x in [12, 18] {
                self.set_bg2(
                    destination + xy(x + column_offset, 9),
                    source[column_offset],
                );
                self.set_bg2(
                    destination + xy(x + column_offset, 10),
                    source[column_offset + 6],
                );
            }
        }

        let source = self.object_data::<12>(0x1c74);
        for row_offset in 0..6 {
            for y in [14, 20] {
                self.set_bg2(destination + xy(7, y + row_offset), source[row_offset * 2]);
                self.set_bg2(
                    destination + xy(8, y + row_offset),
                    source[row_offset * 2 + 1],
                );
            }
        }

        let source = self.object_data::<25>(0x1c8c);
        for column_offset in 0..5 {
            for row_offset in 0..5 {
                self.set_bg2(
                    destination + xy(7 + column_offset, 9 + row_offset),
                    source[column_offset * 5 + row_offset],
                );
            }
        }
        for column in 14..18 {
            for row in [28, 29] {
                let address = at::DUNG_BG2 + (destination + xy(column, row)) * 2;
                self.game
                    .set_u16(address, self.game.get_u16(address) | 0x2000);
            }
        }
    }

    fn room_draw_fortune_teller_room(&mut self, destination: usize) {
        let source = self.object_data::<26>(0x202e);
        for section in 0..6 {
            let x = section * 2;
            for row in 0..2 {
                self.set_bg2(destination + xy(x + 1, row), source[0]);
                self.set_bg2(destination + xy(x + 2, row), source[0]);
            }
            self.set_bg2(destination + xy(x + 1, 2), source[1]);
            self.set_bg2(destination + xy(x + 2, 2), source[1] | 0x4000);
        }
        for row_offset in 0..3 {
            let outer = source[2 + row_offset];
            for x in [0, 2, 10, 12] {
                self.set_bg2(destination + xy(x, 3 + row_offset), outer);
                self.set_bg2(destination + xy(x + 1, 3 + row_offset), outer | 0x4000);
            }
            let inner = source[5 + row_offset];
            for x in [4, 6, 8] {
                self.set_bg2(destination + xy(x, 3 + row_offset), inner);
                self.set_bg2(destination + xy(x + 1, 3 + row_offset), inner | 0x4000);
            }
        }
        for row in 0..2 {
            self.set_bg2(destination + xy(0, row), source[8]);
            self.set_bg2(destination + xy(13, row), source[8] | 0x4000);
        }
        self.set_bg2(destination + xy(0, 2), source[9]);
        self.set_bg2(destination + xy(13, 2), source[9] | 0x4000);

        for row_offset in 0..4 {
            for (x, source_index) in [(3, 10), (4, 14), (5, 18), (6, 22)] {
                let tile = source[source_index + row_offset];
                self.set_bg2(destination + xy(x, 10 + row_offset), tile);
                self.set_bg2(destination + xy(13 - x, 10 + row_offset), tile ^ 0x4000);
            }
        }
    }

    fn load_sanctuary_wall(&mut self, source: &[u16], dst: Field, dsto: u16) {
        let mut p = usize::from(dsto);
        for row in 0..6 {
            for o in [0, 4, 8, 14, 18, 22] {
                self.set_bg2(p + o, source[row]);
            }
            for o in [1, 5, 9, 15, 19, 23] {
                self.set_bg2(p + o, source[row] | 0x4000);
            }
            for o in [2, 6, 16, 20] {
                self.set_bg2(p + o, source[6 + row]);
            }
            for o in [3, 7, 17, 21] {
                self.set_bg2(p + o, source[6 + row] | 0x4000);
            }
            p += xy(0, 1);
        }
        self.room_draw_1x3_rightwards(4, &source[12..], dst + 20);
    }
}

/// Follower graphics borrowed for the figure inside a dungeon prize.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct PrizeCompanion {
    follower: u8,
    palette: Option<u8>,
}

/// Who appears out of this dungeon's prize.
const fn prize_companion(dungeon: u8) -> PrizeCompanion {
    if dungeon == 24 {
        PrizeCompanion {
            follower: 1,
            palette: Some(9),
        }
    } else {
        PrizeCompanion {
            follower: 6,
            palette: None,
        }
    }
}
