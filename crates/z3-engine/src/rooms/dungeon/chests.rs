//! Chests, and what is in them.

use super::*;

impl<'a, 'h, H: DungeonHooks> Dungeon<'a, 'h, H> {
    pub fn open_big_chest(&mut self, location: u16, chest_position: &mut u16) {
        let mut position = usize::from(location >> 1);
        let source = self.object_data::<12>(0x14c4);
        for column in 0..4 {
            for row in 0..3 {
                self.set_bg2(position + xy(column, row), source[column * 3 + row]);
            }
        }
        self.hooks
            .dungeon_prep_overlay_transfer_next(&mut self.game, 0, location);
        *chest_position = location.wrapping_add(2);
        position = usize::from(location >> 1);
        for row in 0..3 {
            for column in [0usize, 2] {
                self.set_collision_attribute_pair(
                    TileWordIndex::new(position + xy(column, row)),
                    0x2727,
                );
            }
        }
        self.dungeon_flag_room_data_quadrants();
        self.game.sounds_mut().effect_b = 14;
        self.game.display_mut().pending_tile_edits = 1;
        self.game.room_mut().trap_is_sprung = 1;
    }

    pub fn open_mini_game_chest(&mut self, chest_position: &mut u16) -> u8 {
        let credits = self.game.room().chances;
        if credits == 0 || credits == 0xff {
            let message = self.game.quest().system_message(if credits == 0 {
                SystemMessage::ChestGameUnpaid
            } else {
                SystemMessage::ChestGameFinished
            });
            self.game.dialogue_mut().number = message;
            self.hooks.main_show_text_message(&mut self.game);
            return 0xff;
        }
        self.game.room_mut().chances = credits.wrapping_sub(1);
        let mut position = usize::from(
            (self.game.hero().y.wrapping_sub(4) & 0x1f8).wrapping_mul(8)
                | ((self.game.hero().x.wrapping_add(7) & 0x1f8) >> 3),
        );
        if self.collision_attribute_pair(TileWordIndex::new(position)) != 0x6363 {
            position -= 1;
            if self.collision_attribute_pair(TileWordIndex::new(position)) != 0x6363 {
                position += 2;
            }
        }
        *chest_position = (position * 2) as u16;
        self.set_collision_attribute_pair(TileWordIndex::new(position), 0x202);
        self.set_collision_attribute_pair(TileWordIndex::new(position + xy(0, 1)), 0x202);
        let source = self.object_data::<4>(0x14a4);
        let wrong_position = position + xy(0, 2);
        for (index, delta) in [0usize, xy(0, 1), xy(1, 0), xy(1, 1)]
            .into_iter()
            .enumerate()
        {
            self.set_bg2(wrong_position + delta, source[index]);
        }
        self.show_2x2(position, source);

        let random = self.hooks.get_random_number(&mut self.game);
        let room = self.game.room().number.to_le_bytes()[0];
        let mut choice;
        let prize = match self.game.quest().chest_game(room) {
            ChestGame::Drawn { first, prizes } => {
                choice = first + (random & 0xf);
                prizes[usize::from(choice)]
            }
            ChestGame::OneGrandPrize { prizes } => {
                choice = random & 7;
                if choice >= 2 && choice == self.game.sequence().counter.to_le_bytes()[0] {
                    choice = choice.wrapping_add(1) & 7;
                }
                if choice == 7 {
                    if self.game.room().progress & 0x4000 != 0 {
                        choice = 0;
                    } else {
                        self.game.room_mut().progress |= 0x4000;
                    }
                }
                prizes[usize::from(choice)]
            }
        };
        at::put_low(choice, &mut self.game.sequence_mut().counter);
        self.game.display_mut().pending_map_stripes = 1;
        self.game.sounds_mut().effect_b = 14;
        prize
    }

    pub fn open_chest_for_item(&mut self, tile: u8, chest_position: &mut u16) -> u8 {
        if tile == 0x63 {
            return self.open_mini_game_chest(chest_position);
        }
        let original_index = usize::from(tile.wrapping_sub(0x58));
        let mut chest_index = original_index as i32;
        let location = self.game.room().chest_places[original_index];
        let (position, source, attribute, data) = if location & 0x8000 != 0 {
            let palace = usize::from(self.game.room().dungeon >> 1);
            if self.game.pack().big_keys & UPPER_BITMASKS.get(palace).copied().unwrap_or(0) == 0 {
                let message = self
                    .game
                    .quest()
                    .system_message(SystemMessage::BigKeyNeeded);
                self.game.dialogue_mut().number = message;
                self.hooks.main_show_text_message(&mut self.game);
                return 0xff;
            }
            self.game.room_mut().progress |= CHEST_OPEN_MASKS[original_index];
            self.game.sounds_mut().effect_a = 0x29;
            self.game.sounds_mut().effect_b = 0x15;
            let source = self.object_data::<4>(usize::from(self.game.room().second_floor_tiles));
            (usize::from((location & 0x7fff) >> 1), source, 0, 0xff)
        } else {
            let chest_data = self.hooks.dungeon_room_chests().to_vec();
            let mut data = None;
            for record in chest_data.as_chunks::<3>().0.iter() {
                let room = u16::from_le_bytes([record[0], record[1]]);
                if room & 0x7fff == self.game.room().number {
                    chest_index -= 1;
                    if chest_index < 0 {
                        data = Some((room, record[2]));
                        break;
                    }
                }
            }
            let Some((room, data)) = data else {
                return 0xff;
            };
            if room & 0x8000 != 0 {
                let palace = usize::from(self.game.room().dungeon >> 1);
                if self.game.pack().big_keys & UPPER_BITMASKS.get(palace).copied().unwrap_or(0) == 0
                {
                    let message = self
                        .game
                        .quest()
                        .system_message(SystemMessage::BigKeyNeeded);
                    self.game.dialogue_mut().number = message;
                    self.hooks.main_show_text_message(&mut self.game);
                    return 0xff;
                }
                self.game.room_mut().progress |= CHEST_OPEN_MASKS[original_index];
                self.open_big_chest(location, chest_position);
                return data;
            }
            self.game.room_mut().progress |= CHEST_OPEN_MASKS[original_index];
            (
                usize::from(location >> 1),
                self.object_data::<4>(0x14a4),
                0x27,
                data,
            )
        };

        for (index, delta) in [0usize, 64, 1, 65].into_iter().enumerate() {
            self.set_bg2_tile(TileWordIndex::new(position + delta), source[index]);
            self.set_collision_attribute(TileWordIndex::new(position + delta), attribute);
        }
        self.show_2x2(position, source);
        self.game.display_mut().pending_map_stripes = 1;
        self.dungeon_flag_room_data_quadrants();
        if self.game.sounds().effect_b == 0 {
            self.game.sounds_mut().effect_b = 14;
        }
        *chest_position = location & 0x7fff;
        data
    }

    #[must_use]
    pub fn room_tag_build_chest_stripes(&self, position: u16, index_x2: u16) -> u16 {
        let position =
            position.wrapping_add(self.game.room().chest_places[usize::from(index_x2 / 2)]);
        (((position & 0x40) << 4) | ((position & 0x303f) >> 1) | ((position & 0x0f80) >> 2))
            .swap_bytes()
    }
}
