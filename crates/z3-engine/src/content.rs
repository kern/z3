//! Lets a quest ship its own rooms, characters, words and artwork.
//!
//! A [`ContentPack`] starts from an existing asset file or from nothing, takes
//! what the quest puts in and builds a new file. The engine reads every quest's
//! file the same way.

mod blank;

use z3_core::assets::{
    ASSET_COUNT, AssetError, AssetFile, build_named, pack_array, packed_array_entry, rebuild,
};

use crate::dungeon::DungeonEntrance;

const ROOMS: usize = 3;
const ROOM_OFFSETS: usize = 4;
const DOOR_OFFSETS: usize = 5;
const CHESTS: usize = 8;
const CHARACTERS: usize = 58;
const CHARACTER_OFFSETS: usize = 59;
const DIALOGUE: usize = 94;
/// The four corners of every 2 by 2 group of outdoor blocks.
const BLOCK_GROUPS: usize = 60;
const SPRITE_SHEETS: usize = 64;
const BACKGROUND_SHEETS: usize = 65;
const BLOCKS: usize = 70;
const SCREENS_HIGH: usize = 105;
const SCREENS_LOW: usize = 106;
/// Blocks along each side of an outdoor screen.
pub const SCREEN_BLOCKS: usize = 32;
const END: [u8; 2] = [0xff, 0xff];
const DOORS: [u8; 2] = [0xf0, 0xff];

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct RoomLayer {
    /// Objects as the engine encodes them: position, size and kind in 3 bytes.
    pub objects: Vec<[u8; 3]>,
    /// Doors: position and direction, then kind.
    pub doors: Option<Vec<[u8; 2]>>,
}

/// Everything drawn in a room.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Room {
    /// Floor patterns: upper layer in the high half, lower layer in the low.
    pub floor: u8,
    /// Bits 2 to 4 pick the shape of the walls.
    pub shape: u8,
    pub layers: [RoomLayer; 3],
}

/// A character's place in a room.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Placement {
    /// In steps of 16 pixels from the corner of the 512-pixel room.
    pub x: u8,
    pub y: u8,
    pub kind: u8,
}

/// An 8 by 8 picture. Color 0 is see-through. Most sheets hold 64 tiles with
/// colors up to 7. Those for text and menus hold 128 with colors up to 3.
pub type Tile = [[u8; 8]; 8];

/// Where a sheet of tiles is kept.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Sheet {
    Sprite(usize),
    Background(usize),
}

/// The blocks of one outdoor screen, by row and column.
pub type OutdoorScreen = [[u16; SCREEN_BLOCKS]; SCREEN_BLOCKS];

/// An asset file under construction.
#[derive(Clone, Debug)]
pub struct ContentPack {
    /// The changed file, if there is one.
    base: Option<Vec<u8>>,
    payloads: Vec<Vec<u8>>,
    /// Entries only the quest knows, after the engine's.
    own: Vec<(String, Vec<u8>)>,
}

fn word(bytes: &[u8], index: usize) -> usize {
    usize::from(u16::from_le_bytes([bytes[index * 2], bytes[index * 2 + 1]]))
}

fn set_word(bytes: &mut [u8], index: usize, value: usize) {
    let value = u16::try_from(value).expect("room data is limited to 64 KiB");
    bytes[index * 2..index * 2 + 2].copy_from_slice(&value.to_le_bytes());
}

impl ContentPack {
    pub fn new(base: &[u8]) -> Result<Self, AssetError> {
        let file = AssetFile::parse(base)?;
        Ok(Self {
            payloads: file.iter().map(<[u8]>::to_vec).collect(),
            base: Some(base.to_vec()),
            own: Vec::new(),
        })
    }

    /// A pack without any content: rooms and screens are bare, pictures and
    /// letters are empty, and nobody is anywhere.
    #[must_use]
    pub fn blank() -> Self {
        Self {
            base: None,
            payloads: blank::payloads(),
            own: Vec::new(),
        }
    }

    /// Adds an entry of the quest's own kind, of any size. It finds it again
    /// with [`AssetFile::named`]. There can be any number of them.
    ///
    /// # Panics
    /// Panics if the name is empty, has a zero in it or is taken.
    pub fn add(&mut self, name: &str, payload: Vec<u8>) {
        assert!(!name.is_empty() && !name.contains('\0'), "not a name");
        assert!(
            self.own.iter().all(|(taken, _)| taken != name),
            "{name} is there"
        );
        self.own.push((name.to_owned(), payload));
    }

    /// Builds the finished asset file.
    #[must_use]
    pub fn build(self) -> Vec<u8> {
        let payloads = self.payloads.into_iter().enumerate();
        if let Some(base) = &self.base
            && self.own.is_empty()
        {
            let file = AssetFile::parse(base).expect("checked in new");
            return rebuild(&file, &payloads.collect::<Vec<_>>());
        }
        let engine = payloads.map(|(index, payload)| (format!("engine {index}"), payload));
        build_named(&engine.chain(self.own).collect::<Vec<_>>())
    }

    /// Decides where a new or loaded game begins, by the number of the point.
    pub fn set_starting_point(&mut self, point: usize, start: &DungeonEntrance) {
        self.set_arrival(28, point, start);
        self.payloads[44][point] = start.entrance as u8;
        self.payloads[45][point] = start.music;
    }

    /// Decides where an entrance leads.
    pub fn set_entrance(&mut self, entrance: usize, arrival: &DungeonEntrance) {
        self.set_arrival(11, entrance, arrival);
        self.payloads[27][entrance] = arrival.music;
    }

    fn set_arrival(&mut self, table: usize, index: usize, arrival: &DungeonEntrance) {
        for (offset, value) in [
            (0, arrival.room),
            (2, arrival.scroll_x),
            (3, arrival.scroll_y),
            (4, arrival.player_x),
            (5, arrival.player_y),
            (6, arrival.camera_x),
            (7, arrival.camera_y),
            (15, arrival.door_settings),
        ] {
            set_word(
                &mut self.payloads[table + offset],
                index,
                usize::from(value),
            );
        }
        self.payloads[table + 1][index * 8..][..8].copy_from_slice(&arrival.relative_coords);
        for (offset, value) in [
            (8, arrival.blockset),
            (9, arrival.floor),
            (10, arrival.palace),
            (11, arrival.doorway_orientation),
            (12, arrival.starting_bg),
            (13, arrival.quadrant1),
            (14, arrival.quadrant2),
        ] {
            self.payloads[table + offset][index] = value;
        }
    }

    /// Replaces a whole table, such as a graphics pack or a palette.
    pub fn replace(&mut self, index: usize, payload: Vec<u8>) {
        assert!(index < ASSET_COUNT, "no asset {index}");
        self.payloads[index] = payload;
    }

    #[must_use]
    pub fn room(&self, room: usize) -> Room {
        let mut data = &self.payloads[ROOMS][word(&self.payloads[ROOM_OFFSETS], room)..];
        let mut next = |length| {
            let (taken, rest) = data.split_at(length);
            data = rest;
            taken
        };
        let start = next(2);
        let mut result = Room {
            floor: start[0],
            shape: start[1],
            ..Room::default()
        };
        for layer in &mut result.layers {
            loop {
                let start = [next(1)[0], next(1)[0]];
                if start == END {
                    break;
                }
                if start != DOORS {
                    layer.objects.push([start[0], start[1], next(1)[0]]);
                    continue;
                }
                let doors = layer.doors.insert(Vec::new());
                loop {
                    let door = [next(1)[0], next(1)[0]];
                    if door == END {
                        break;
                    }
                    doors.push(door);
                }
                break;
            }
        }
        result
    }

    pub fn set_room(&mut self, room: usize, content: &Room) {
        let start = self.payloads[ROOMS].len();
        let data = &mut self.payloads[ROOMS];
        data.extend([content.floor, content.shape]);
        let mut doors_at = None;
        for layer in &content.layers {
            data.extend(layer.objects.as_flattened());
            if let Some(doors) = &layer.doors {
                data.extend(DOORS);
                doors_at = Some(data.len());
                data.extend(doors.as_flattened());
            }
            data.extend(END);
        }
        // Without doors, the list is the end marker itself.
        let doors_at = doors_at.unwrap_or(data.len() - END.len());
        set_word(&mut self.payloads[ROOM_OFFSETS], room, start);
        set_word(&mut self.payloads[DOOR_OFFSETS], room, doors_at);
    }

    /// Decides who is in a room.
    pub fn set_characters(&mut self, room: usize, characters: &[Placement]) {
        let start = self.payloads[CHARACTERS].len();
        self.payloads[CHARACTERS].push(0);
        for character in characters {
            assert!(character.x < 32 && character.y < 32, "outside the room");
            self.payloads[CHARACTERS].extend([character.y, character.x, character.kind]);
        }
        self.payloads[CHARACTERS].push(0xff);
        set_word(&mut self.payloads[CHARACTER_OFFSETS], room, start);
    }

    /// Decides what a room's chests hold, in the order the chests are drawn.
    /// The table has a fixed size, so chests must be freed before adding more.
    pub fn set_chests(&mut self, room: u16, items: &[u8]) {
        const UNUSED: [u8; 2] = 0x7fff_u16.to_le_bytes();
        let records = self.payloads[CHESTS].as_chunks_mut::<3>().0;
        for record in &mut *records {
            if u16::from_le_bytes([record[0], record[1]]) & 0x7fff == room {
                record[..2].copy_from_slice(&UNUSED);
            }
        }
        let mut free = records.iter_mut().filter(|record| record[..2] == UNUSED);
        for &item in items {
            let record = free.next().expect("no free chest");
            let [low, high] = room.to_le_bytes();
            *record = [low, high, item];
        }
    }

    /// The tiles of a graphics sheet.
    #[must_use]
    pub fn sheet(&self, sheet: Sheet) -> Vec<Tile> {
        let (table, index) = sheet.location();
        let packed = packed_array_entry(&self.payloads[table], index).expect("no such sheet");
        decode_tiles(&unpack_sheet(sheet, packed))
    }

    /// Redraws a graphics sheet.
    ///
    /// # Panics
    /// Panics if the number of tiles changes, since the engine loads sheets
    /// by size, or if a pixel's color is out of the sheet's range.
    pub fn set_sheet(&mut self, sheet: Sheet, tiles: &[Tile]) {
        assert_eq!(
            tiles.len(),
            self.sheet(sheet).len(),
            "sheets keep their size"
        );
        let (table, index) = sheet.location();
        let mut sheets = entries(&self.payloads[table]);
        sheets[index] = pack_stream(&encode_tiles(tiles));
        self.payloads[table] = pack_array(&sheets);
    }

    /// The four tiles of an outdoor block, left to right and top row first,
    /// with their palette and flip bits.
    #[must_use]
    pub fn block(&self, block: u16) -> [u16; 4] {
        let start = usize::from(block) * 4;
        std::array::from_fn(|corner| word(&self.payloads[BLOCKS], start + corner) as u16)
    }

    pub fn set_block(&mut self, block: u16, tiles: [u16; 4]) {
        let start = usize::from(block) * 4;
        for (corner, tile) in tiles.into_iter().enumerate() {
            set_word(
                &mut self.payloads[BLOCKS],
                start + corner,
                usize::from(tile),
            );
        }
    }

    /// How many outdoor blocks there are.
    #[must_use]
    pub fn block_count(&self) -> usize {
        self.payloads[BLOCKS].len() / 8
    }

    #[must_use]
    pub fn outdoor_screen(&self, screen: usize) -> OutdoorScreen {
        let half = |table: usize| {
            let packed = packed_array_entry(&self.payloads[table], screen).expect("no such screen");
            let mut bytes = [0; 4096];
            crate::overworld::decompress_bank02(&mut bytes, packed);
            bytes
        };
        let (high, low) = (half(SCREENS_HIGH), half(SCREENS_LOW));
        let mut blocks = [[0; SCREEN_BLOCKS]; SCREEN_BLOCKS];
        for index in 0..256 {
            let group = self.group(usize::from(u16::from_le_bytes([low[index], high[index]])));
            let (row, column) = (index / 16 * 2, index % 16 * 2);
            for (corner, block) in group.into_iter().enumerate() {
                blocks[row + corner / 2][column + corner % 2] = block;
            }
        }
        blocks
    }

    /// Redraws an outdoor screen. Combinations of blocks that no screen has
    /// used before are added to the shared table.
    ///
    /// # Panics
    /// Panics if a block does not exist.
    pub fn set_outdoor_screen(&mut self, screen: usize, blocks: &OutdoorScreen) {
        let mut known = std::collections::HashMap::new();
        for index in (0..self.group_count()).rev() {
            known.insert(self.group(index), index);
        }
        let count = self.block_count();
        let mut added = Vec::new();
        let first = self.group_count();
        let (mut high, mut low) = ([0; 256], [0; 256]);
        for index in 0..256 {
            let (row, column) = (index / 16 * 2, index % 16 * 2);
            let group: [u16; 4] =
                std::array::from_fn(|corner| blocks[row + corner / 2][column + corner % 2]);
            assert!(
                group.iter().all(|&block| usize::from(block) < count),
                "no such block"
            );
            let number = *known.entry(group).or_insert_with(|| {
                added.push(group);
                first + added.len() - 1
            });
            // The engine doubles this number in 16 bits.
            assert!(number < 0x8000, "too many block combinations");
            [low[index], high[index]] = (number as u16).to_le_bytes();
        }
        self.add_groups(added);
        for (table, half) in [(SCREENS_HIGH, high), (SCREENS_LOW, low)] {
            let mut screens = entries(&self.payloads[table]);
            screens[screen] = pack_stream(&half);
            self.payloads[table] = pack_array(&screens);
        }
    }

    fn group_count(&self) -> usize {
        self.payloads[BLOCK_GROUPS].len() / 6 * 4
    }

    /// Groups are stored in fours: four low bytes, then four high halves.
    fn group(&self, index: usize) -> [u16; 4] {
        let (start, member) = (index / 4 * 6, index % 4);
        std::array::from_fn(|corner| {
            let packed = &self.payloads[BLOCK_GROUPS + corner][start..start + 6];
            let high = packed[4 + member / 2] >> if member % 2 == 0 { 4 } else { 0 } & 15;
            u16::from_le_bytes([packed[member], high])
        })
    }

    fn add_groups(&mut self, mut groups: Vec<[u16; 4]>) {
        groups.resize(groups.len().next_multiple_of(4), [0; 4]);
        for four in groups.as_chunks::<4>().0 {
            for corner in 0..4 {
                let block = four.map(|group| group[corner]);
                let high = block.map(|block| (block >> 8) as u8);
                let table = &mut self.payloads[BLOCK_GROUPS + corner];
                table.extend(block.map(|block| block as u8));
                table.extend([high[0] << 4 | high[1], high[2] << 4 | high[3]]);
            }
        }
    }

    /// Replaces a message, or adds one at the next free number.
    ///
    /// Lines hold about 25 letters. The player reads on after every third.
    ///
    /// # Panics
    /// Panics if the font has no picture for a letter.
    pub fn set_message(&mut self, number: usize, text: &str) {
        self.put_message(number, encode_text(text));
    }

    /// Writes the two messages which move the pointer of a question. Every
    /// question uses the same ones, so a quest with questions keeps the numbers
    /// in [`POINTER_MESSAGES`] free for them.
    pub fn set_pointer_messages(&mut self) {
        use crate::messaging::{
            CMD_CHOOSE, CMD_LINE2, CMD_LINE3, CMD_SPEED, TEXT_COMMAND_START_US,
        };
        let command = |command| TEXT_COMMAND_START_US + command;
        for (chosen, number) in POINTER_MESSAGES.into_iter().enumerate() {
            let mark = |answer| letter_code(if answer == chosen { POINTER } else { ' ' });
            let bytes = [
                command(CMD_SPEED),
                0,
                command(CMD_LINE2),
                mark(0),
                command(CMD_LINE3),
                mark(1),
                command(CMD_CHOOSE),
            ];
            self.put_message(number, bytes.to_vec());
        }
    }

    fn put_message(&mut self, number: usize, message: Vec<u8>) {
        let languages = entries(&self.payloads[DIALOGUE]);
        let mut blocks = entries(&languages[0]);
        let mut messages = entries(&blocks[1]);
        assert!(number <= messages.len(), "messages are numbered in order");
        messages.resize(messages.len().max(number + 1), Vec::new());
        messages[number] = message;
        blocks[1] = pack_array(&messages);
        let mut languages = languages;
        languages[0] = pack_array(&blocks);
        self.payloads[DIALOGUE] = pack_array(&languages);
    }

    /// Draws a letter: sixteen rows of up to eight dots in colors up to 3.
    ///
    /// # Panics
    /// Panics if the letter is wider than eight dots or has no place.
    pub fn set_letter(&mut self, letter: char, width: u8, dots: &[[u8; 8]; 16]) {
        const FONTS: usize = 95;
        assert!(width <= 8, "letters are up to eight dots wide");
        let code = usize::from(letter_code(letter));
        let mut fonts = entries(&self.payloads[FONTS]);
        let mut font = entries(&fonts[0]);
        // The lower halves of sixteen letters follow their upper halves.
        let top = (code / 16 * 32 + code % 16) * 16;
        for (half, rows) in dots.as_chunks::<8>().0.iter().enumerate() {
            let bytes = encode_tiles(&[*rows]);
            font[0][top + half * 256..][..16].copy_from_slice(&bytes);
        }
        font[1][code] = width;
        fonts[0] = pack_array(&font);
        self.payloads[FONTS] = pack_array(&fonts);
    }

    /// How many messages there are: the next free number.
    #[must_use]
    pub fn message_count(&self) -> usize {
        entries(&entries(&entries(&self.payloads[DIALOGUE])[0])[1]).len()
    }
}

impl Sheet {
    fn location(self) -> (usize, usize) {
        match self {
            Self::Sprite(index) => (SPRITE_SHEETS, index),
            Self::Background(index) => (BACKGROUND_SHEETS, index),
        }
    }
}

fn unpack_sheet(sheet: Sheet, packed: &[u8]) -> Vec<u8> {
    // The engine also stores some sprite sheets as they are.
    if matches!(sheet, Sheet::Sprite(index) if index < 103) && packed.len() == 0x600 {
        return packed.to_vec();
    }
    let mut bytes = vec![0; 0x10000];
    let length = crate::load_gfx::decompress(&mut bytes, packed);
    bytes.truncate(length);
    bytes
}

/// Colors take two bits in sheets of 128 tiles and three in sheets of 64.
/// Rows of the first two bits come first, in pairs, then those of the third.
fn plane_offsets(three_bits: bool, y: usize) -> impl Iterator<Item = usize> {
    [y * 2, y * 2 + 1]
        .into_iter()
        .chain(three_bits.then_some(16 + y))
}

fn decode_tiles(bytes: &[u8]) -> Vec<Tile> {
    let three_bits = bytes.len() == 64 * 24;
    let tiles = bytes.chunks_exact(if three_bits { 24 } else { 16 });
    let row = |tile: &[u8], y| {
        std::array::from_fn(|x| {
            plane_offsets(three_bits, y)
                .enumerate()
                .map(|(plane, at)| (tile[at] >> (7 - x) & 1) << plane)
                .sum()
        })
    };
    tiles
        .map(|tile| std::array::from_fn(|y| row(tile, y)))
        .collect()
}

fn encode_tiles(tiles: &[Tile]) -> Vec<u8> {
    let three_bits = tiles.len() == 64;
    let (size, colors) = if three_bits { (24, 8) } else { (16, 4) };
    let mut bytes = vec![0; tiles.len() * size];
    for (tile, packed) in tiles.iter().zip(bytes.chunks_exact_mut(size)) {
        for (y, row) in tile.iter().enumerate() {
            for (x, &color) in row.iter().enumerate() {
                assert!(color < colors, "this sheet has {colors} colors");
                for (plane, at) in plane_offsets(three_bits, y).enumerate() {
                    packed[at] |= (color >> plane & 1) << (7 - x);
                }
            }
        }
    }
    bytes
}

/// Wraps bytes in the engine's compressed format without shrinking them.
fn pack_stream(bytes: &[u8]) -> Vec<u8> {
    let mut stream = Vec::with_capacity(bytes.len() + 8);
    for run in bytes.chunks(1024) {
        let length = run.len() - 1;
        stream.extend([0xe0 | (length >> 8) as u8, length as u8]);
        stream.extend(run);
    }
    stream.push(0xff);
    stream
}

fn entries(packed: &[u8]) -> Vec<Vec<u8>> {
    (0..)
        .map_while(|index| packed_array_entry(packed, index))
        .map(<[u8]>::to_vec)
        .collect()
}

/// Starts the lines of a question's answers, and points at the chosen one.
pub const POINTER: char = '>';
/// The messages that show which answer is chosen, for the first and the second.
pub const POINTER_MESSAGES: [usize; 2] = [1, 2];

/// The number of a letter in the font.
///
/// # Panics
/// Panics if the font has no place for it.
fn letter_code(letter: char) -> u8 {
    const LETTERS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789!?-.,";
    match letter {
        ' ' => 0x59,
        POINTER => 0x44,
        '\'' => 0x51,
        '"' => 0x4c,
        '(' => 0x45,
        ')' => 0x46,
        _ => LETTERS
            .find(letter)
            .unwrap_or_else(|| panic!("the font has no {letter:?}")) as u8,
    }
}

/// A question ends with two lines that start with a pointer, its answers. They
/// come to lie in the lower two lines of the panel.
fn encode_text(text: &str) -> Vec<u8> {
    use crate::messaging::{
        CMD_CHOOSE, CMD_LINE2, CMD_LINE3, CMD_SCROLL, CMD_WAIT_KEY, TEXT_COMMAND_START_US,
    };
    let command = |command| TEXT_COMMAND_START_US + command;
    let mut bytes = Vec::new();
    let asked = text.lines().take_while(|line| !line.starts_with(POINTER));
    let (asked, lines) = (asked.count(), text.lines().count());
    assert!(
        asked == lines || (asked > 0 && asked + 2 == lines),
        "a question has two answers: {text:?}"
    );
    for (line, words) in text.lines().enumerate() {
        // What scrolls away for the answers was read before.
        if line == asked && asked > 1 {
            bytes.push(command(CMD_WAIT_KEY));
        }
        match line {
            0 => {}
            1 => bytes.push(command(CMD_LINE2)),
            2 => bytes.push(command(CMD_LINE3)),
            _ if line % 3 == 0 && line < asked => {
                bytes.extend([command(CMD_WAIT_KEY), command(CMD_SCROLL)])
            }
            _ => bytes.push(command(CMD_SCROLL)),
        }
        // The first answer is chosen until the pointer moves.
        let blank = (line > asked).then(|| words.replacen(POINTER, " ", 1));
        let words = blank.as_deref().unwrap_or(words);
        bytes.extend(words.chars().map(letter_code));
    }
    if asked < lines {
        bytes.push(command(CMD_CHOOSE));
    }
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assets::RuntimeAssets;
    use crate::z3_mapping::{OriginalAccess, OriginalPlace};

    fn base() -> Vec<u8> {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../zelda3_assets.dat");
        std::fs::read(path).expect("compiled assets")
    }

    #[test]
    fn an_unchanged_pack_keeps_every_table() {
        let base = base();
        let built = ContentPack::new(&base).unwrap().build();
        let (before, after) = (
            AssetFile::parse(&base).unwrap(),
            AssetFile::parse(&built).unwrap(),
        );
        assert!(before.iter().eq(after.iter()));
        assert_eq!(before.key_table(), after.key_table());
    }

    #[test]
    fn a_question_ends_with_its_answers() {
        // Letters are below the commands: a new line, a wait, a choice.
        let commands = |text: &str| -> Vec<u8> {
            let bytes = encode_text(text);
            bytes.into_iter().filter(|byte| *byte >= 0x67).collect()
        };
        assert_eq!(commands("Well?\n>Yes\n>No"), [0x75, 0x76, 0x68]);
        assert_eq!(
            commands("You see,\nwell?\n>Yes\n>No"),
            [0x75, 0x7e, 0x76, 0x73, 0x68]
        );
        let bytes = encode_text("Well?\n>Yes\n>No");
        assert_eq!(bytes.iter().filter(|byte| **byte == 0x44).count(), 1);
        assert_eq!(commands("One\ntwo\nthree\nfour"), [0x75, 0x76, 0x7e, 0x73]);
    }

    #[test]
    fn every_original_room_survives_reading_and_writing() {
        let base = base();
        let original = ContentPack::new(&base).unwrap();
        for room in 0..320 {
            let content = original.room(room);
            let mut pack = original.clone();
            pack.set_room(room, &content);
            assert_eq!(pack.room(room), content, "room {room}");
            let start = original.payloads[ROOMS].len();
            let written = &pack.payloads[ROOMS][start..];
            let from = word(&original.payloads[ROOM_OFFSETS], room);
            let source = &original.payloads[ROOMS][from..from + written.len()];
            assert_eq!(written, source, "room {room}");
        }
    }

    #[test]
    fn every_original_sheet_survives_reading_and_writing() {
        let mut pack = ContentPack::new(&base()).unwrap();
        let unpacked = |pack: &ContentPack, sheet: Sheet| {
            let (table, index) = sheet.location();
            unpack_sheet(sheet, &entries(&pack.payloads[table])[index])
        };
        let count = |table: usize| entries(&pack.payloads[table]).len();
        let sheets: Vec<_> = (0..count(SPRITE_SHEETS))
            .map(Sheet::Sprite)
            .chain((0..count(BACKGROUND_SHEETS)).map(Sheet::Background))
            .collect();
        for sheet in sheets {
            let before = unpacked(&pack, sheet);
            assert!([0x600, 0x800].contains(&before.len()), "{sheet:?}");
            let tiles = pack.sheet(sheet);
            pack.set_sheet(sheet, &tiles);
            assert_eq!(unpacked(&pack, sheet), before, "{sheet:?}");
        }
    }

    #[test]
    fn every_original_screen_survives_and_new_ones_load_in_the_engine() {
        use crate::game::Game;
        use crate::game_state::GameState;
        use crate::overworld::decompress_and_draw_one_quadrant;
        const MAP: usize = 0x2000;
        let base = base();
        let mut pack = ContentPack::new(&base).unwrap();
        let screens = entries(&pack.payloads[SCREENS_LOW]).len();
        let groups = pack.group_count();
        let originals: Vec<_> = (0..screens)
            .map(|screen| pack.outdoor_screen(screen))
            .collect();
        for (screen, blocks) in originals.iter().enumerate() {
            pack.set_outdoor_screen(screen, blocks);
        }
        assert_eq!(pack.group_count(), groups, "nothing new was needed");
        // A pattern no original screen has, on the first screen.
        let drawn = std::array::from_fn(|y| std::array::from_fn(|x| (y * 32 + x) as u16));
        pack.set_outdoor_screen(0, &drawn);
        assert!(pack.group_count() > groups);
        let built = pack.build();
        let assets = RuntimeAssets::parse(&built).unwrap();
        for (screen, blocks) in originals.iter().enumerate() {
            let expected = if screen == 0 { &drawn } else { blocks };
            let mut memory = GameState::filled(0);
            let mut game = Game::new(&mut memory);
            decompress_and_draw_one_quadrant(
                &mut game,
                &assets,
                crate::fields::Field::original(MAP),
                screen,
            );
            for (y, row) in expected.iter().enumerate() {
                for (x, &block) in row.iter().enumerate() {
                    let loaded = game.read_u16(MAP + y * 128 + x * 2);
                    assert_eq!(loaded, block, "screen {screen} at {x}, {y}");
                }
            }
        }
    }

    #[test]
    fn every_original_message_can_be_kept_while_adding_one() {
        let base = base();
        let mut pack = ContentPack::new(&base).unwrap();
        let count = pack.message_count();
        pack.set_message(count, "It's new.");
        let built = pack.build();
        let (old, new) = (
            RuntimeAssets::parse(&base).unwrap(),
            RuntimeAssets::parse(&built).unwrap(),
        );
        let (old, new) = (old.messaging(None), new.messaging(None));
        let (old, new) = (old.as_assets(), new.as_assets());
        assert_eq!(new.messages[..count], old.messages[..]);
        assert_eq!(new.dictionary, old.dictionary);
        assert_eq!(new.messages.len(), count + 1);
    }
}
