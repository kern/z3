//! Actors: enemies, NPCs, bosses and other world objects with their own logic.

use crate::coord::{Height, Velocity, WorldCoord};
use crate::profile::Profile;

/// Index of an actor in its [`ActorPool`]. Under the vanilla profile this is
/// also the original slot number, which decides update and draw order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ActorId(pub usize);

/// Where an actor is in its life cycle.
///
/// The named values are the original game's states. `Other` keeps values the
/// game never assigns deliberately, so imported state round-trips exactly.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Lifecycle {
    #[default]
    Inactive,
    Falling,
    Poof,
    Drowning,
    Exploding,
    FallingIntoPit,
    Dying,
    Burning,
    Initializing,
    Active,
    Carried,
    Stunned,
    Other(u8),
}

impl Lifecycle {
    #[must_use]
    pub const fn from_code(code: u8) -> Self {
        match code {
            0 => Self::Inactive,
            1 => Self::Falling,
            2 => Self::Poof,
            3 => Self::Drowning,
            4 => Self::Exploding,
            5 => Self::FallingIntoPit,
            6 => Self::Dying,
            7 => Self::Burning,
            8 => Self::Initializing,
            9 => Self::Active,
            10 => Self::Carried,
            11 => Self::Stunned,
            other => Self::Other(other),
        }
    }

    #[must_use]
    pub const fn code(self) -> u8 {
        match self {
            Self::Inactive => 0,
            Self::Falling => 1,
            Self::Poof => 2,
            Self::Drowning => 3,
            Self::Exploding => 4,
            Self::FallingIntoPit => 5,
            Self::Dying => 6,
            Self::Burning => 7,
            Self::Initializing => 8,
            Self::Active => 9,
            Self::Carried => 10,
            Self::Stunned => 11,
            Self::Other(code) => code,
        }
    }

    #[must_use]
    pub const fn is_inactive(self) -> bool {
        matches!(self, Self::Inactive)
    }
}

/// One actor. Inactive actors keep their last values, as the original game's
/// slots do; spawning reuses them without clearing every field.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Actor {
    /// Which behavior and properties this actor uses.
    pub kind: u8,
    pub lifecycle: Lifecycle,
    pub x: WorldCoord,
    pub y: WorldCoord,
    pub z: Height,
    pub velocity_x: Velocity,
    pub velocity_y: Velocity,
    pub velocity_z: Velocity,
}

impl Actor {
    /// Applies one frame of horizontal velocity.
    pub fn move_x(&mut self, profile: &Profile) {
        self.x = self
            .x
            .advanced(self.velocity_x, profile.world_coordinate_bits);
    }

    /// Applies one frame of vertical (north/south) velocity.
    pub fn move_y(&mut self, profile: &Profile) {
        self.y = self
            .y
            .advanced(self.velocity_y, profile.world_coordinate_bits);
    }

    /// Applies one frame of velocity away from the ground.
    pub fn move_z(&mut self, profile: &Profile) {
        self.z = self.z.advanced(self.velocity_z, profile.height_bits);
    }

    pub fn move_xy(&mut self, profile: &Profile) {
        self.move_x(profile);
        self.move_y(profile);
    }

    /// Height first, then x and y: the original order, which matters once
    /// collision is checked between axes.
    pub fn move_xyz(&mut self, profile: &Profile) {
        self.move_z(profile);
        self.move_x(profile);
        self.move_y(profile);
    }
}

/// All actors in the current world, in slot order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActorPool {
    slots: Vec<Actor>,
}

impl ActorPool {
    /// Creates the pool a profile starts with: every fixed slot present and
    /// inactive, or an empty pool that grows.
    #[must_use]
    pub fn new(profile: &Profile) -> Self {
        Self {
            slots: vec![Actor::default(); profile.actor_capacity.unwrap_or(0)],
        }
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.slots.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.slots.is_empty()
    }

    #[must_use]
    pub fn get(&self, id: ActorId) -> Option<&Actor> {
        self.slots.get(id.0)
    }

    pub fn get_mut(&mut self, id: ActorId) -> Option<&mut Actor> {
        self.slots.get_mut(id.0)
    }

    pub fn iter(&self) -> impl DoubleEndedIterator<Item = (ActorId, &Actor)> {
        self.slots.iter().enumerate().map(|(i, a)| (ActorId(i), a))
    }

    /// Finds a slot for a new actor without changing anything.
    ///
    /// The vanilla profile searches from the highest slot down and fails when
    /// every slot is busy. An unlimited pool reuses the lowest free slot or
    /// reports the next new one.
    #[must_use]
    pub fn find_free_slot(&self, profile: &Profile) -> Option<ActorId> {
        let mut free = self
            .slots
            .iter()
            .enumerate()
            .filter(|(_, actor)| actor.lifecycle.is_inactive())
            .map(|(index, _)| ActorId(index));
        let found = if profile.allocate_from_top {
            free.next_back()
        } else {
            free.next()
        };
        found.or_else(|| {
            let fits = profile
                .actor_capacity
                .is_none_or(|capacity| self.slots.len() < capacity);
            fits.then_some(ActorId(self.slots.len()))
        })
    }

    /// Returns the slot for a new actor, creating it if the pool grows. The
    /// slot keeps its stale values; the caller sets what it needs.
    pub fn claim(&mut self, profile: &Profile) -> Option<ActorId> {
        let id = self.find_free_slot(profile)?;
        if id.0 == self.slots.len() {
            self.slots.push(Actor::default());
        }
        Some(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vanilla_pool_has_sixteen_slots_and_fills_from_the_top() {
        let profile = Profile::VANILLA;
        let mut pool = ActorPool::new(&profile);
        assert_eq!(pool.len(), 16);
        for expected in (0..16).rev() {
            let id = pool.claim(&profile).unwrap();
            assert_eq!(id, ActorId(expected));
            pool.get_mut(id).unwrap().lifecycle = Lifecycle::Active;
        }
        assert_eq!(pool.claim(&profile), None);
    }

    #[test]
    fn unlimited_pool_grows_past_any_hardware_limit() {
        let profile = Profile::UNLIMITED;
        let mut pool = ActorPool::new(&profile);
        for expected in 0..1000 {
            let id = pool.claim(&profile).unwrap();
            assert_eq!(id, ActorId(expected));
            pool.get_mut(id).unwrap().lifecycle = Lifecycle::Active;
        }
        assert_eq!(pool.len(), 1000);
    }

    #[test]
    fn lifecycle_codes_round_trip_every_byte() {
        for code in 0..=u8::MAX {
            assert_eq!(Lifecycle::from_code(code).code(), code);
        }
    }
}
