//! Chests, and what is in them.

use super::names::*;
use super::shapes::tiles;
use super::*;
use crate::words::{act, ground, noise};

/// What the hero gets if a chest stays shut.
const NOTHING: u8 = 0xff;
/// A chest's place has this bit if it is a lock, and its room has it if it is large.
const IS_LARGE: u16 = 0x8000;

impl<'a, 'h, H: DungeonHooks> Dungeon<'a, 'h, H> {
    pub fn open_big_chest(&mut self, location: u16, chest_position: &mut u16) {
        let mut position = usize::from(location >> 1);
        let source = self.object_data::<{ BLOCK * TRIO }>(tiles::OPEN_BIG_CHEST);
        for column in 0..BLOCK {
            for row in 0..TRIO {
                self.set_bg2(position + xy(column, row), source[column * TRIO + row]);
            }
        }
        self.hooks
            .dungeon_prep_overlay_transfer_next(&mut self.game, 0, location);
        *chest_position = location.wrapping_add(2);
        position = usize::from(location >> 1);
        for row in 0..TRIO {
            for column in [0usize, 2] {
                self.set_collision_attribute_pair(
                    TileWordIndex::new(position + xy(column, row)),
                    ground::both(ground::FURNITURE),
                );
            }
        }
        self.dungeon_flag_room_data_quadrants();
        self.game.sounds_mut().effect_b = noise::CHEST_OPENS;
        self.game.display_mut().pending_tile_edits = 1;
        self.game.room_mut().trap_is_sprung = 1;
    }

    pub fn open_mini_game_chest(&mut self, chest_position: &mut u16) -> u8 {
        /// The hero is done with this many chances.
        const IS_DONE: u8 = 0xff;
        /// Where the hero reaches to.
        const ABOVE: u16 = 4;
        const MIDDLE: u16 = 7;
        /// Chests have one of so many prizes. In some games the last one is a grand prize,
        /// which there is only once.
        const DRAWN: u8 = 16;
        const PRIZES: u8 = 8;
        const GRAND_PRIZE: u8 = PRIZES - 1;
        const HAS_GRAND_PRIZE: u16 = 0x4000;
        let credits = self.game.room().chances;
        if credits == 0 || credits == IS_DONE {
            let message = self.game.quest().system_message(if credits == 0 {
                SystemMessage::ChestGameUnpaid
            } else {
                SystemMessage::ChestGameFinished
            });
            self.game.dialogue_mut().number = message;
            self.hooks.main_show_text_message(&mut self.game);
            return NOTHING;
        }
        self.game.room_mut().chances = credits.wrapping_sub(1);
        let mut position = usize::from(Self::tile_at(
            self.game.hero().x.wrapping_add(MIDDLE),
            self.game.hero().y.wrapping_sub(ABOVE),
        ));
        if self.collision_attribute_pair(TileWordIndex::new(position))
            != ground::both(ground::GAME_CHEST)
        {
            position -= 1;
            if self.collision_attribute_pair(TileWordIndex::new(position))
                != ground::both(ground::GAME_CHEST)
            {
                position += 2;
            }
        }
        *chest_position = (position * 2) as u16;
        self.set_collision_attribute_pair(
            TileWordIndex::new(position),
            ground::both(ground::THING),
        );
        self.set_collision_attribute_pair(
            TileWordIndex::new(position + xy(0, 1)),
            ground::both(ground::THING),
        );
        let source = self.object_data::<BLOCK>(tiles::OPEN_CHEST);
        let wrong_position = position + xy(0, 2);
        for (index, delta) in TWO_BY_TWO.into_iter().enumerate() {
            self.set_bg2(wrong_position + delta, source[index]);
        }
        self.show_2x2(position, source);

        let random = self.hooks.get_random_number(&mut self.game);
        let room = self.game.room().number.to_le_bytes()[0];
        let mut choice;
        let prize = match self.game.quest().chest_game(room) {
            ChestGame::Drawn { first, prizes } => {
                choice = first + (random % DRAWN);
                prizes[usize::from(choice)]
            }
            ChestGame::OneGrandPrize { prizes } => {
                choice = random % PRIZES;
                if choice >= 2 && choice == self.game.sequence().counter.to_le_bytes()[0] {
                    choice = choice.wrapping_add(1) % PRIZES;
                }
                if choice == GRAND_PRIZE {
                    if self.game.room().progress & HAS_GRAND_PRIZE != 0 {
                        choice = 0;
                    } else {
                        self.game.room_mut().progress |= HAS_GRAND_PRIZE;
                    }
                }
                prizes[usize::from(choice)]
            }
        };
        at::put_low(choice, &mut self.game.sequence_mut().counter);
        self.game.display_mut().pending_map_stripes = 1;
        self.game.sounds_mut().effect_b = noise::CHEST_OPENS;
        prize
    }

    /// Whether the hero can open what has a big lock. If not, they are told so.
    fn has_big_key(&mut self) -> bool {
        let palace = usize::from(self.game.room().dungeon >> 1);
        let mask = UPPER_BITMASKS.get(palace).copied().unwrap_or(0);
        if self.game.pack().big_keys & mask != 0 {
            return true;
        }
        let message = self
            .game
            .quest()
            .system_message(SystemMessage::BigKeyNeeded);
        self.game.dialogue_mut().number = message;
        self.hooks.main_show_text_message(&mut self.game);
        false
    }

    pub fn open_chest_for_item(&mut self, tile: u8, chest_position: &mut u16) -> u8 {
        /// A room's number, and what is in the chest.
        const RECORD: usize = 3;
        if tile == ground::GAME_CHEST {
            return self.open_mini_game_chest(chest_position);
        }
        let original_index = usize::from(tile.wrapping_sub(ground::CHEST));
        let mut chest_index = original_index as i32;
        let location = self.game.room().chest_places[original_index];
        let (position, source, attribute, data) = if location & IS_LARGE != 0 {
            if !self.has_big_key() {
                return NOTHING;
            }
            self.game.room_mut().progress |= CHEST_OPEN_MASKS[original_index];
            self.game.sounds_mut().effect_a = act::LOCK_OPENS;
            self.game.sounds_mut().effect_b = noise::DOOR_OPENS;
            let source =
                self.object_data::<BLOCK>(usize::from(self.game.room().second_floor_tiles));
            (
                usize::from(location % IS_LARGE / 2),
                source,
                ground::FLOOR,
                NOTHING,
            )
        } else {
            let chest_data = self.hooks.dungeon_room_chests().to_vec();
            let mut data = None;
            for record in chest_data.as_chunks::<RECORD>().0.iter() {
                let room = u16::from_le_bytes([record[0], record[1]]);
                if room % IS_LARGE == self.game.room().number {
                    chest_index -= 1;
                    if chest_index < 0 {
                        data = Some((room, record[2]));
                        break;
                    }
                }
            }
            let Some((room, data)) = data else {
                return NOTHING;
            };
            if room & IS_LARGE != 0 {
                if !self.has_big_key() {
                    return NOTHING;
                }
                self.game.room_mut().progress |= CHEST_OPEN_MASKS[original_index];
                self.open_big_chest(location, chest_position);
                return data;
            }
            self.game.room_mut().progress |= CHEST_OPEN_MASKS[original_index];
            (
                usize::from(location >> 1),
                self.object_data::<BLOCK>(tiles::OPEN_CHEST),
                ground::FURNITURE,
                data,
            )
        };

        for (index, delta) in TWO_BY_TWO.into_iter().enumerate() {
            self.set_bg2_tile(TileWordIndex::new(position + delta), source[index]);
            self.set_collision_attribute(TileWordIndex::new(position + delta), attribute);
        }
        self.show_2x2(position, source);
        self.game.display_mut().pending_map_stripes = 1;
        self.dungeon_flag_room_data_quadrants();
        if self.game.sounds().effect_b == 0 {
            self.game.sounds_mut().effect_b = noise::CHEST_OPENS;
        }
        *chest_position = location % IS_LARGE;
        data
    }

    #[must_use]
    pub fn room_tag_build_chest_stripes(&self, position: u16, index_x2: u16) -> u16 {
        let position =
            position.wrapping_add(self.game.room().chest_places[usize::from(index_x2 / 2)]);
        Self::dungeon_map_canvas_addr(position / 2)
    }
}
