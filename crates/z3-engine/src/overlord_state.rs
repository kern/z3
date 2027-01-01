//! The controllers: unseen things that run a room or an area, such as a trap
//! or the moving floor of a boss.
//!
//! Some bosses use the controllers' fields as working space and index past the
//! eight slots. The accessors then reach whatever the original's layout has
//! there.
use crate::fields::store::{Bytes, Stored, part};
use crate::fields::{self as at, Place};
use crate::game::Game;
use crate::game_state::GameState;

pub const SLOT_COUNT: usize = 8;

/// An inactive slot keeps what it held, as in the original.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct Controller {
    pub kind: u8,
    pub x: u16,
    pub y: u16,
    pub scratch_a: u8,
    pub timer: u8,
    pub scratch_c: u8,
    pub floor: u8,
    pub spawned_area: u8,
    /// Where in the area's list it came from.
    pub source_position: u16,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct Controllers {
    slots: [Controller; SLOT_COUNT],
}

impl Controllers {
    /// Moves every one back by a distance across and down.
    pub(crate) fn move_places(&mut self, across: u16, down: u16) {
        for controller in &mut self.slots {
            controller.x = controller.x.wrapping_sub(across);
            controller.y = controller.y.wrapping_sub(down);
        }
    }
}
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
        match self.bytes.controllers.slots.get(self.index) {
            Some(controller) => controller.source_position,
            None => self
                .bytes
                .get_u16(at::OVERLORD_SPAWNED_POS.unbounded() + self.index * 2),
        }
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
        match self.bytes.controllers.slots.get_mut(self.index) {
            Some(controller) => controller.source_position = value,
            None => self
                .bytes
                .set_u16(at::OVERLORD_SPAWNED_POS.unbounded() + self.index * 2, value),
        }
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
    ($($get:ident, $set:ident, $read:ident, $write:ident => $part:tt = $place:expr;)*) => {
        impl Stored for Controllers {
            fn name(&self) -> &'static str {
                "controllers"
            }

            fn places(&self) -> &'static [Place] {
                const PLACES: &[Place] = &[
                    $(Place::new($place, SLOT_COUNT),)*
                    Place::new(at::OVERLORD_SPAWNED_POS, 2 * SLOT_COUNT),
                ];
                PLACES
            }

            fn byte(&self, place: usize, offset: usize) -> u8 {
                const FIELDS: &[fn(&Controller) -> u8] =
                    &[$(|controller| part!(get controller $part),)*];
                match FIELDS.get(place) {
                    Some(field) => field(&self.slots[offset]),
                    None => self.slots[offset / 2].source_position.byte(offset % 2),
                }
            }

            fn set_byte(&mut self, place: usize, offset: usize, value: u8) {
                const FIELDS: &[fn(&mut Controller, u8)] =
                    &[$(|controller, value| part!(set controller $part value),)*];
                match FIELDS.get(place) {
                    Some(field) => field(&mut self.slots[offset], value),
                    None => {
                        let position = &mut self.slots[offset / 2].source_position;
                        position.set_byte(offset % 2, value);
                    }
                }
            }
        }

        impl ControllerRef<'_> {
            $(pub fn $get(&self) -> u8 {
                match self.bytes.controllers.slots.get(self.index) {
                    Some(controller) => part!(get controller $part),
                    None => self.bytes.get_u8(($place).unbounded() + self.index),
                }
            })*
        }

        impl ControllerMut<'_> {
            $(pub fn $get(&self) -> u8 {
                self.as_read_only().$get()
            }

            pub fn $set(&mut self, value: u8) {
                match self.bytes.controllers.slots.get_mut(self.index) {
                    Some(controller) => part!(set controller $part value),
                    None => self.bytes.set_u8(($place).unbounded() + self.index, value),
                }
            })*
        }

        // Forwarding keeps nested expressions that read and then write short.
        impl Game<'_> {
            $(pub fn $read(&self, index: usize) -> u8 {
                self.controller(index).$get()
            }

            pub fn $write(&mut self, index: usize, value: u8) {
                self.controller_mut(index).$set(value);
            })*
        }
    };
}

controller_fields! {
    kind, set_kind, controller_kind, set_controller_kind => (whole kind) = at::OVERLORD_TYPE;
    x_low, set_x_low, controller_x_low, set_controller_x_low => (low x) = at::OVERLORD_X_LO;
    x_high, set_x_high, controller_x_high, set_controller_x_high => (high x) = at::OVERLORD_X_HI;
    y_low, set_y_low, controller_y_low, set_controller_y_low => (low y) = at::OVERLORD_Y_LO;
    y_high, set_y_high, controller_y_high, set_controller_y_high => (high y) = at::OVERLORD_Y_HI;
    scratch_a, set_scratch_a, controller_scratch_a, set_controller_scratch_a => (whole scratch_a) = at::OVERLORD_GEN1;
    timer, set_timer, controller_timer, set_controller_timer => (whole timer) = at::OVERLORD_GEN2;
    scratch_c, set_scratch_c, controller_scratch_c, set_controller_scratch_c => (whole scratch_c) = at::OVERLORD_GEN3;
    floor, set_floor, controller_floor, set_controller_floor => (whole floor) = at::OVERLORD_FLOOR;
    spawned_area, set_spawned_area, controller_spawned_area, set_controller_spawned_area => (whole spawned_area) = at::OVERLORD_SPAWNED_IN_AREA;
}
