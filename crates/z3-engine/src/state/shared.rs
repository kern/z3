//! Memory that scenes take turns to use.
//!
//! The original lays the data of several spells and scenes over the same
//! bytes, and now and then one finds what another has left. Each has a struct
//! here, which is read from there and written back.

use crate::fields::store::{Stored, stored};
use crate::game::Game;
use crate::game_state::GameState;

impl GameState {
    /// What a scene has in the shared memory.
    #[must_use]
    pub fn shared<T: Stored + Default>(&self) -> T {
        let mut data = T::default();
        for (index, place) in data.places().iter().enumerate() {
            // A scene may lay one thing over several of the named places.
            let field = place.field.unbounded();
            for offset in 0..place.length {
                data.set_byte(index, offset, self.get_u8(field + offset));
            }
        }
        data
    }

    /// Changes what a scene has there.
    pub fn change<T: Stored + Default, V>(&mut self, change: impl FnOnce(&mut T) -> V) -> V {
        let mut data: T = self.shared();
        let result = change(&mut data);
        for (index, place) in data.places().iter().enumerate() {
            // A scene may lay one thing over several of the named places.
            let field = place.field.unbounded();
            for offset in 0..place.length {
                let byte = data.byte(index, offset);
                if self.get_u8(field + offset) != byte {
                    self.set_u8(field + offset, byte);
                }
            }
        }
        result
    }

    /// Changes one thing that a scene has there.
    pub fn put<T: Stored + Default, V>(&mut self, part: impl FnOnce(&mut T) -> &mut V, value: V) {
        self.change(|data| *part(data) = value);
    }
}

impl Game<'_> {
    /// What a scene has in the shared memory.
    #[must_use]
    pub fn shared<T: Stored + Default>(&self) -> T {
        self.memory().shared()
    }

    /// Changes what a scene has there.
    pub fn change<T: Stored + Default, V>(&mut self, change: impl FnOnce(&mut T) -> V) -> V {
        self.bytes_mut().change(change)
    }

    /// Changes one thing that a scene has there.
    pub fn put<T: Stored + Default, V>(&mut self, part: impl FnOnce(&mut T) -> &mut V, value: V) {
        self.bytes_mut().put(part, value);
    }
}

/// Sparks or balls that go around a middle.
#[derive(Clone, Debug, Default)]
pub struct Ring {
    /// Where on the ring each is, 64 being once around.
    pub angles: [u8; Ring::BALLS],
    pub radius: u8,
    pub center_x: u16,
    pub center_y: u16,
}

impl Ring {
    pub const BALLS: usize = 8;
}

stored! { Ring, "ring";
    QUAKE_ARR1: angles, [u8; Ring::BALLS];
    QUAKE_ARR2 + 3: radius, u8;
    QUAKE_VAR2 + 1: center_x, u16;
    ETHER_Y3: center_y, u16;
}

/// The lightning of a spell, besides its [`Ring`].
#[derive(Clone, Debug, Default)]
pub struct Lightning {
    /// Where it strikes.
    pub end_y: u16,
    /// The row of tiles that it has reached.
    pub row: u16,
    pub time: u8,
    pub y: u16,
    pub x: u16,
}

stored! { Lightning, "lightning";
    QUAKE_VAR5: end_y, u16;
    QUAKE_VAR1 + 1: row, u16;
    ETHER_VAR1: time, u8;
    ETHER_Y: y, u16;
    ETHER_X: x, u16;
}

/// Cracks that run through the ground.
#[derive(Clone, Debug, Default)]
pub struct Earthquake {
    pub delays: [u8; Earthquake::CRACKS],
    pub frames: [u8; Earthquake::CRACKS],
    /// The first crack that still grows.
    pub part: u8,
    pub y: u16,
    pub x: u16,
    pub next_step: u8,
    /// How far the view shakes.
    pub shift: u16,
}

impl Earthquake {
    pub const CRACKS: usize = 5;
}

stored! { Earthquake, "earthquake";
    QUAKE_ARR1: delays, [u8; Earthquake::CRACKS];
    QUAKE_ARR2: frames, [u8; Earthquake::CRACKS];
    QUAKE_VAR5: part, u8;
    QUAKE_VAR1: y, u16;
    QUAKE_VAR2: x, u16;
    QUAKE_VAR4: next_step, u8;
    QUAKE_VAR3: shift, u16;
}

/// Columns of fire that go around, and then blasts all over the screen.
#[derive(Clone, Debug, Default)]
pub struct Firestorm {
    pub column_delays: [u8; Firestorm::COLUMNS],
    pub column_frames: [u8; Firestorm::COLUMNS],
    pub angle: u8,
    pub y_low: [u8; Firestorm::COLUMNS],
    pub y_high: [u8; Firestorm::COLUMNS],
    pub x_low: [u8; Firestorm::COLUMNS],
    pub x_high: [u8; Firestorm::COLUMNS],
    pub center_y: u16,
    pub center_x: u16,
    pub step: u8,
    pub blast_frames: [u8; Firestorm::BLASTS],
    pub blast_delays: [u8; Firestorm::BLASTS],
    pub blast_y: [u16; Firestorm::BLASTS],
    pub blast_x: [u16; Firestorm::BLASTS],
    pub time: u8,
    /// Whether no more blasts come.
    pub ends: u8,
    pub radius: u8,
}

impl Firestorm {
    pub const COLUMNS: usize = 10;
    pub const BLASTS: usize = 16;
}

stored! { Firestorm, "firestorm";
    QUAKE_ARR1: column_delays, [u8; Firestorm::COLUMNS];
    ETHER_Y3: column_frames, [u8; Firestorm::COLUMNS];
    BOMBOS_ARR7: angle, u8;
    BOMBOS_Y_LO: y_low, [u8; Firestorm::COLUMNS];
    BOMBOS_Y_HI: y_high, [u8; Firestorm::COLUMNS];
    BOMBOS_X_LO: x_low, [u8; Firestorm::COLUMNS];
    BOMBOS_X_HI: x_high, [u8; Firestorm::COLUMNS];
    BOMBOS_Y_COORD2: center_y, u16;
    BOMBOS_X_COORD2: center_x, u16;
    BOMBOS_VAR4: step, u8;
    BOMBOS_ARR3: blast_frames, [u8; Firestorm::BLASTS];
    BOMBOS_ARR4: blast_delays, [u8; Firestorm::BLASTS];
    BOMBOS_Y_COORD: blast_y, [u16; Firestorm::BLASTS];
    BOMBOS_X_COORD: blast_x, [u16; Firestorm::BLASTS];
    BOMBOS_VAR3: time, u8;
    BOMBOS_VAR2: ends, u8;
    BOMBOS_VAR1: radius, u8;
}

/// A wall that is blown open, by two groups of four blasts.
#[derive(Clone, Debug, Default)]
pub struct WallBlast {
    pub frames: [u8; 2],
    pub delays: [u8; 2],
    unused: [u8; 2],
    pub center_y: u16,
    pub center_x: u16,
    pub direction: u16,
    pub y: [u16; WallBlast::BLASTS],
    pub x: [u16; WallBlast::BLASTS],
    /// How long each effect that is a ball of fire lasts.
    pub fire_times: [u8; WallBlast::FIRES],
}

stored! { WallBlast, "wall blast";
    BLASTWALL_VAR5: frames, [u8; 2];
    BLASTWALL_VAR6: delays, [u8; 2];
    BLASTWALL_VAR1: unused, [u8; 2];
    BLASTWALL_VAR8: center_y, u16;
    BLASTWALL_VAR9: center_x, u16;
    BLASTWALL_VAR7: direction, u16;
    BLASTWALL_VAR10: y, [u16; WallBlast::BLASTS];
    BLASTWALL_VAR11: x, [u16; WallBlast::BLASTS];
    BLASTWALL_VAR12: fire_times, [u8; WallBlast::FIRES];
}

impl WallBlast {
    pub const BLASTS: usize = 8;
    /// As many as there could be effects.
    pub const FIRES: usize = 16;

    /// Two bytes that the original clears and never looks at.
    pub(crate) fn unused_mut(&mut self) -> &mut [u8; 2] {
        &mut self.unused
    }
}
