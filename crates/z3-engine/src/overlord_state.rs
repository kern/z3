//! Live views of controller storage and its shared boss workspaces.
//!
//! Eight is the controller allocation/traversal limit, not an address bound:
//! boss algorithms intentionally use raw indices crossing those byte lanes.
//! These views never initialize or claim exclusive phase ownership of B00..B57.
//! Select-file's B10..B16 aliases and player storage beginning at B58 remain
//! shared fields. Never retain a view across a runtime callback.
use crate::fields as at;
use crate::game::Game;
use crate::game_state::GameState;

pub const SLOT_COUNT: usize = 8;
#[derive(Clone, Copy)]
pub struct ControllerRef<'a> {
    bytes: &'a GameState,
    index: usize,
}
pub struct ControllerMut<'a> {
    bytes: &'a mut GameState,
    index: usize,
}
impl ControllerRef<'_> {
    pub fn x(&self) -> u16 {
        u16::from(self.x_low()) | u16::from(self.x_high()) << 8
    }
    pub fn y(&self) -> u16 {
        u16::from(self.y_low()) | u16::from(self.y_high()) << 8
    }
    pub fn source_position(&self) -> u16 {
        self.bytes
            .get_u16(at::OVERLORD_SPAWNED_POS.unbounded() + self.index * 2)
    }
}
impl ControllerMut<'_> {
    pub fn as_read_only(&self) -> ControllerRef<'_> {
        ControllerRef {
            bytes: self.bytes,
            index: self.index,
        }
    }
    pub fn set_x(&mut self, value: u16) {
        self.set_x_low(value as u8);
        self.set_x_high((value >> 8) as u8);
    }
    pub fn set_y(&mut self, value: u16) {
        self.set_y_low(value as u8);
        self.set_y_high((value >> 8) as u8);
    }
    pub fn set_source_position(&mut self, value: u16) {
        self.bytes
            .set_u16(at::OVERLORD_SPAWNED_POS.unbounded() + self.index * 2, value);
    }
}
#[derive(Clone, Copy)]
pub struct ControllerPoolRef<'a> {
    bytes: &'a GameState,
}
impl<'a> ControllerPoolRef<'a> {
    pub fn slot(&self, index: usize) -> ControllerRef<'a> {
        ControllerRef {
            bytes: self.bytes,
            index,
        }
    }
    /// A reverse scan only: the free slot is not reserved or initialized.
    pub fn find_free(&self) -> Option<usize> {
        (0..SLOT_COUNT).rev().find(|&i| self.slot(i).kind() == 0)
    }
    pub fn room_clear(&self) -> bool {
        (0..SLOT_COUNT).all(|i| !matches!(self.slot(i).kind(), 20 | 24))
    }
}
impl Game<'_> {
    pub fn controller(&self, index: usize) -> ControllerRef<'_> {
        ControllerRef {
            bytes: self.memory(),
            index,
        }
    }
    pub fn controller_mut(&mut self, index: usize) -> ControllerMut<'_> {
        ControllerMut {
            bytes: self.bytes_mut(),
            index,
        }
    }
    pub fn controllers(&self) -> ControllerPoolRef<'_> {
        ControllerPoolRef {
            bytes: self.memory(),
        }
    }
    pub fn controller_source_position(&self, index: usize) -> u16 {
        self.controller(index).source_position()
    }
    pub fn set_controller_source_position(&mut self, index: usize, value: u16) {
        self.controller_mut(index).set_source_position(value);
    }
    /// Clear ONLY kinds, in original reverse order; boss and inactive payload
    /// bytes, spawned-area records and source words are not pool-owned resets.
    pub fn clear_controller_kinds_reverse(&mut self) {
        for i in (0..SLOT_COUNT).rev() {
            self.set_controller_kind(i, 0);
        }
    }
}

macro_rules! controller_fields {
    ($($get:ident, $set:ident, $read:ident, $write:ident => $field:expr;)*) => {
        impl ControllerRef<'_> { $(pub fn $get(&self) -> u8 { self.bytes.get_u8(($field).unbounded() + self.index) })* }
        impl ControllerMut<'_> { $(pub fn $get(&self) -> u8 { self.as_read_only().$get() }
            pub fn $set(&mut self, value: u8) { self.bytes.set_u8(($field).unbounded() + self.index, value); })* }
        // Receiver forwarding preserves u8 expected types and two-phase
        // borrowing for nested read/modify/write expressions.
        impl Game<'_> { $(pub fn $read(&self, index: usize) -> u8 { self.controller(index).$get() }
            pub fn $write(&mut self, index: usize, value: u8) { self.controller_mut(index).$set(value); })* }
    };
}
controller_fields! {
    kind, set_kind, controller_kind, set_controller_kind => at::OVERLORD_TYPE;
    x_low, set_x_low, controller_x_low, set_controller_x_low => at::OVERLORD_X_LO;
    x_high, set_x_high, controller_x_high, set_controller_x_high => at::OVERLORD_X_HI;
    y_low, set_y_low, controller_y_low, set_controller_y_low => at::OVERLORD_Y_LO;
    y_high, set_y_high, controller_y_high, set_controller_y_high => at::OVERLORD_Y_HI;
    scratch_a, set_scratch_a, controller_scratch_a, set_controller_scratch_a => at::OVERLORD_GEN1;
    timer, set_timer, controller_timer, set_controller_timer => at::OVERLORD_GEN2;
    scratch_c, set_scratch_c, controller_scratch_c, set_controller_scratch_c => at::OVERLORD_GEN3;
    floor, set_floor, controller_floor, set_controller_floor => at::OVERLORD_FLOOR;
    spawned_area, set_spawned_area, controller_spawned_area, set_controller_spawned_area => at::OVERLORD_SPAWNED_IN_AREA;
}
