//! Access by original address, only for tests that compare with C or with
//! frozen translations of it.

use crate::game::Game;
#[cfg(test)]
use crate::game_state::GameState;

impl Game<'_> {
    /// Rejects raw access to state that has moved out of memory. Whole-image
    /// borrows are exempt: the typed views index them with their own schema.
    #[inline]
    #[track_caller]
    fn debug_check_raw(&self, address: usize, length: usize) {
        // An owned byte always holds the marker unless a bypassing write already
        // replaced it, so small accesses can skip the ownership lookup.
        if cfg!(debug_assertions)
            && length < z3_core::WRAM_SIZE
            && (length > 4
                || self.memory()[address..address + length].contains(&z3_mapping::VACATED))
            && let Some(owner) = self.memory().owner_of(address, length)
        {
            panic!("raw access to MEMORY {address:#07x}, which is owned by the {owner} state");
        }
    }

    #[must_use]
    #[track_caller]
    pub fn read_u8(&self, address: usize) -> u8 {
        self.debug_check_raw(address, 1);
        self.memory()[address]
    }

    #[track_caller]
    pub fn write_u8(&mut self, address: usize, value: u8) {
        self.debug_check_raw(address, 1);
        self.bytes_mut()[address] = value;
    }

    #[must_use]
    pub fn read_i8(&self, address: usize) -> i8 {
        self.read_u8(address) as i8
    }

    pub fn write_i8(&mut self, address: usize, value: i8) {
        self.write_u8(address, value as u8);
    }

    #[must_use]
    #[track_caller]
    pub fn read_u16(&self, address: usize) -> u16 {
        self.debug_check_raw(address, 2);
        u16::from_le_bytes([self.memory()[address], self.memory()[address + 1]])
    }

    #[track_caller]
    pub fn write_u16(&mut self, address: usize, value: u16) {
        self.debug_check_raw(address, 2);
        self.bytes_mut()[address..address + 2].copy_from_slice(&value.to_le_bytes());
    }

    #[must_use]
    pub fn read_i16(&self, address: usize) -> i16 {
        self.read_u16(address) as i16
    }

    pub fn write_i16(&mut self, address: usize, value: i16) {
        self.write_u16(address, value as u16);
    }

    #[must_use]
    #[track_caller]
    pub fn read_u32(&self, address: usize) -> u32 {
        self.debug_check_raw(address, 4);
        u32::from_le_bytes([
            self.memory()[address],
            self.memory()[address + 1],
            self.memory()[address + 2],
            self.memory()[address + 3],
        ])
    }

    #[track_caller]
    pub fn write_u32(&mut self, address: usize, value: u32) {
        self.debug_check_raw(address, 4);
        self.bytes_mut()[address..address + 4].copy_from_slice(&value.to_le_bytes());
    }

    #[must_use]
    #[track_caller]
    pub fn slice(&self, address: usize, length: usize) -> &[u8] {
        self.debug_check_raw(address, length);
        &self.memory()[address..address + length]
    }

    #[track_caller]
    pub fn slice_mut(&mut self, address: usize, length: usize) -> &mut [u8] {
        self.debug_check_raw(address, length);
        &mut self.bytes_mut()[address..address + length]
    }

    /// Writes by original address, including state that has left memory.
    /// See [`GameState::legacy_write`] for when this is appropriate.
    pub fn legacy_write_u8(&mut self, address: usize, value: u8) {
        self.bytes_mut().legacy_write(address, value);
    }

    /// Little-endian word form of [`Self::legacy_write_u8`].
    pub fn legacy_write_u16(&mut self, address: usize, value: u16) {
        // Same bounds failure as the raw word access this stands in for.
        let _ = &self.memory()[address..address + 2];
        let [low, high] = value.to_le_bytes();
        self.bytes_mut().legacy_write(address, low);
        self.bytes_mut().legacy_write(address + 1, high);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_access_is_little_endian_and_preserves_signed_bits() {
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        game.write_u16(0x20, 0xabcd);
        assert_eq!(game.slice(0x20, 2), &[0xcd, 0xab]);
        game.write_i16(0x30, -2);
        assert_eq!(game.read_u16(0x30), 0xfffe);
        game.write_i8(0x40, -128);
        assert_eq!(game.read_u8(0x40), 0x80);
        game.write_u32(0x50, 0x7856_3412);
        assert_eq!(game.slice(0x50, 4), &[0x12, 0x34, 0x56, 0x78]);
        assert_eq!(game.read_u32(0x50), 0x7856_3412);
    }
}
