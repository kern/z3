//! Changes to the tiles of the picture that wait to be shown.

use crate::fields::store::stored;

const SIZE: usize = 0x980;
const QUEUE: usize = 2;
const STRIPS: usize = 0x100;
const END: u16 = 0xffff;

/// One buffer with three uses, never two at once: a queue of changes with its
/// length in front, the strips that the map grows by, and the tiles of a whole
/// screen, such as the menu.
///
/// A change is the place in the picture, how many bytes follow, and the tiles.
/// 0xffff ends them.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Edits {
    bytes: [u8; SIZE],
}

impl Default for Edits {
    fn default() -> Self {
        Self { bytes: [0; SIZE] }
    }
}

impl Edits {
    fn read(&self, offset: usize) -> u16 {
        u16::from_le_bytes([self.bytes[offset], self.bytes[offset + 1]])
    }

    fn write(&mut self, offset: usize, value: u16) {
        self.bytes[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
    }

    /// How many bytes of changes wait.
    #[must_use]
    pub fn length(&self) -> u16 {
        self.read(0)
    }

    pub fn set_length(&mut self, length: u16) {
        self.write(0, length);
    }

    /// Adds changes of single tiles: the place of each and the tile. There is
    /// always room taken for four, as in the original.
    pub fn add_tiles<const COUNT: usize>(&mut self, changes: [(u16, u16); COUNT]) {
        const ONE_TILE: u16 = 0x100;
        let start = usize::from(self.length());
        for (index, (place, tile)) in changes.into_iter().enumerate() {
            self.set_word(start + index * 6, place.swap_bytes());
            self.set_word(start + index * 6 + 2, ONE_TILE);
            self.set_word(start + index * 6 + 4, tile);
        }
        self.end_at(start + COUNT * 6);
        self.set_length(self.length().wrapping_add(24));
    }

    /// Marks where the changes end.
    pub fn end_at(&mut self, offset: usize) {
        self.set_word(offset, END);
    }

    #[must_use]
    pub fn queue(&self) -> &[u8] {
        &self.bytes[QUEUE..]
    }

    pub fn queue_mut(&mut self) -> &mut [u8] {
        &mut self.bytes[QUEUE..]
    }

    /// Two bytes of the queue.
    #[must_use]
    pub fn word(&self, offset: usize) -> u16 {
        self.read(QUEUE + offset)
    }

    pub fn set_word(&mut self, offset: usize, value: u16) {
        self.write(QUEUE + offset, value);
    }

    #[must_use]
    pub fn strips(&self) -> &[u8] {
        &self.bytes[STRIPS..]
    }

    pub fn strips_mut(&mut self) -> &mut [u8] {
        &mut self.bytes[STRIPS..]
    }

    /// Two bytes of the strips.
    #[must_use]
    pub fn strip_word(&self, offset: usize) -> u16 {
        self.read(STRIPS + offset)
    }

    pub fn set_strip_word(&mut self, offset: usize, value: u16) {
        self.write(STRIPS + offset, value);
    }

    /// The whole screen, two bytes for each tile.
    #[must_use]
    pub fn screen(&self) -> &[u8] {
        &self.bytes
    }

    pub fn screen_mut(&mut self) -> &mut [u8] {
        &mut self.bytes
    }

    /// A tile of the whole screen.
    #[must_use]
    pub fn tile(&self, index: usize) -> u16 {
        self.read(index * 2)
    }

    pub fn set_tile(&mut self, index: usize, tile: u16) {
        self.write(index * 2, tile);
    }
}

stored! { Edits, "edits";
    TILE_EDITS_LENGTH: bytes, [u8; SIZE];
}

#[cfg(test)]
mod tests {
    use super::Edits;

    #[test]
    fn the_three_uses_share_one_buffer() {
        let mut edits = Edits::default();
        edits.set_length(6);
        edits.set_word(0xfe, 0x1234);
        assert_eq!(edits.length(), 6);
        assert_eq!(edits.strip_word(0), 0x1234);
        assert_eq!(edits.tile(0x80), 0x1234);
        assert_eq!(edits.queue()[0xfe..0x100], [0x34, 0x12]);
    }

    #[test]
    fn added_tiles_follow_what_waits_already() {
        let mut edits = Edits::default();
        edits.add_tiles([(0x0102, 7)]);
        edits.add_tiles([(0x0304, 8), (0x0506, 9)]);
        assert_eq!(edits.length(), 48);
        assert_eq!(edits.queue()[..4], [1, 2, 0, 1]);
        assert_eq!(edits.queue()[24..28], [3, 4, 0, 1]);
        assert_eq!((edits.word(28), edits.word(34)), (8, 9));
        assert_eq!(edits.word(36), 0xffff);
    }
}
