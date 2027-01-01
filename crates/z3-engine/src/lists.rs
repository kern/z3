//! Lists of what has moved or changed in the place where the hero is.

use crate::fields::store::stored;

const SIZE: usize = 0x260;
/// Where the tiles are that belong to the remembered places.
const TILES: usize = 0x100;
const BLOCKS: usize = 0xa0;
const TORCHES: usize = 0x1a0;
const PLACES_TO_FORGET: usize = 0x80;

/// One buffer with two uses, never both at once. Outdoors it remembers the
/// tiles that changed, until the hero leaves the area. Indoors it has the
/// blocks and torches of all rooms.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Lists {
    words: [u16; SIZE],
}

/// A block that can be pushed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Block {
    pub room: u16,
    pub place: u16,
}

impl Default for Lists {
    fn default() -> Self {
        Self { words: [0; SIZE] }
    }
}

impl Lists {
    pub const BLOCKS: usize = 99;
    /// Where the unused end of the list of torches begins.
    pub const TORCHES_END: usize = 0x90;

    /// The place and the new tile of a remembered change.
    #[must_use]
    pub fn change(&self, index: usize) -> (u16, u16) {
        (self.words[index], self.words[TILES + index])
    }

    pub fn remember_change(&mut self, index: usize, place: u16, tile: u16) {
        self.words[TILES + index] = tile;
        self.words[index] = place;
    }

    pub fn forget_changes(&mut self) {
        self.words[..PLACES_TO_FORGET].fill(0);
    }

    #[must_use]
    pub fn block(&self, index: usize) -> Block {
        let at = BLOCKS + index * 2;
        Block {
            room: self.words[at],
            place: self.words[at + 1],
        }
    }

    pub fn set_block(&mut self, index: usize, block: Block) {
        let at = BLOCKS + index * 2;
        self.words[at] = block.room;
        self.words[at + 1] = block.place;
    }

    pub fn set_torch(&mut self, index: usize, value: u16) {
        self.words[TORCHES + index] = value;
    }

    /// Puts all blocks and torches where they are at first. The original
    /// copies too much of the blocks, and with them some of the torches.
    pub fn reset(&mut self, blocks: &[u8], torches: &[u8], torches_end: &[u8]) {
        put(&mut self.words[BLOCKS..TORCHES], blocks);
        put(&mut self.words[BLOCKS + Self::BLOCKS * 2..TORCHES], torches);
        put(&mut self.words[TORCHES..], torches);
        put(&mut self.words[TORCHES + Self::TORCHES_END..], torches_end);
    }
}

fn put(words: &mut [u16], bytes: &[u8]) {
    for (word, &bytes) in words.iter_mut().zip(bytes.as_chunks::<2>().0) {
        *word = u16::from_le_bytes(bytes);
    }
}

stored! { Lists, "lists";
    MEMORIZED_TILE_ADDR: words, [u16; SIZE];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_are_followed_by_a_copy_of_the_first_torches() {
        let mut lists = Lists::default();
        let blocks = [1; Lists::BLOCKS * 4];
        lists.reset(&blocks, &[2; 0x120], &[3; 0x60]);
        let (first, last) = (lists.block(0), lists.block(Lists::BLOCKS - 1));
        assert_eq!((first.room, last.place), (0x101, 0x101));
        assert_eq!(
            lists.words[BLOCKS + Lists::BLOCKS * 2..TORCHES],
            [0x202; 58]
        );
        assert_eq!(lists.words[TORCHES + Lists::TORCHES_END - 1], 0x202);
        assert_eq!(lists.words[TORCHES + Lists::TORCHES_END], 0x303);
    }

    #[test]
    fn changes_are_remembered_in_order() {
        let mut lists = Lists::default();
        lists.remember_change(3, 0x822, 7);
        assert_eq!(lists.change(3), (0x822, 7));
        lists.forget_changes();
        assert_eq!(lists.change(3), (0, 7));
    }
}
