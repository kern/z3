//! Access by original address, for frozen translations of C and for tests.

use z3_core::WRAM_SIZE;
use z3_engine::fields::Field;
use z3_engine::game::Game;

use super::image::field_at;

#[track_caller]
fn field(address: usize) -> Field {
    assert!(address < WRAM_SIZE, "{address:#x} is no address");
    field_at(address).unwrap_or_else(|| panic!("only C has the byte at {address:#x}"))
}

/// Turning a field into its address and back.
pub trait OriginalPlace: Copy {
    /// The open-ended place at an address.
    #[must_use]
    fn original(address: usize) -> Self;
    #[must_use]
    fn address(self) -> usize;
}

impl OriginalPlace for Field {
    #[track_caller]
    fn original(address: usize) -> Self {
        field(address)
    }
    fn address(self) -> usize {
        super::image::address_of(self)
    }
}

/// Reads and writes of single bytes, wherever their authority lives now.
pub trait OriginalAccess {
    #[must_use]
    fn read_u8(&self, address: usize) -> u8;
    fn write_u8(&mut self, address: usize, value: u8);

    #[must_use]
    fn read_bytes(&self, address: usize, length: usize) -> Vec<u8> {
        (address..address + length)
            .map(|address| self.read_u8(address))
            .collect()
    }
    fn write_bytes(&mut self, address: usize, bytes: &[u8]) {
        for (offset, &byte) in bytes.iter().enumerate() {
            self.write_u8(address + offset, byte);
        }
    }
    #[must_use]
    fn read_i8(&self, address: usize) -> i8 {
        self.read_u8(address).cast_signed()
    }
    fn write_i8(&mut self, address: usize, value: i8) {
        self.write_u8(address, value.cast_unsigned());
    }
    #[must_use]
    fn read_u16(&self, address: usize) -> u16 {
        u16::from_le_bytes([self.read_u8(address), self.read_u8(address + 1)])
    }
    fn write_u16(&mut self, address: usize, value: u16) {
        for (offset, byte) in value.to_le_bytes().into_iter().enumerate() {
            self.write_u8(address + offset, byte);
        }
    }
    #[must_use]
    fn read_i16(&self, address: usize) -> i16 {
        self.read_u16(address).cast_signed()
    }
    fn write_i16(&mut self, address: usize, value: i16) {
        self.write_u16(address, value.cast_unsigned());
    }
}

impl OriginalAccess for Game<'_> {
    #[track_caller]
    fn read_u8(&self, address: usize) -> u8 {
        self.memory().stored_byte(field(address))
    }
    #[track_caller]
    fn write_u8(&mut self, address: usize, value: u8) {
        // The original clears its whole memory, also what nothing uses.
        if value == 0 && address < WRAM_SIZE && field_at(address).is_none() {
            return;
        }
        self.bytes_mut().set_stored_byte(field(address), value);
    }
}
