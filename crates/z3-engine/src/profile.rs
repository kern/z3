//! Engine limits as configuration rather than storage layout.
//!
//! The original game's observable behavior depends on its hardware-era limits:
//! a full enemy pool makes a spawn fail, coordinates wrap at 16 bits and the
//! frame counter at 8 bits. A faithful recreation keeps those limits; a new
//! quest can lift them. Both run the same engine code.

/// Limits that shape observable gameplay.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Profile {
    /// Maximum number of simultaneous actors (enemies, NPCs, bosses). `None`
    /// grows the pool on demand.
    pub actor_capacity: Option<usize>,
    /// Width in whole-pixel bits of world coordinates before they wrap.
    /// `None` keeps full 64-bit precision.
    pub world_coordinate_bits: Option<u32>,
    /// Width in whole-pixel bits of an actor's height above the ground.
    pub height_bits: Option<u32>,
    /// Whether a new actor takes the highest free slot (the original search
    /// order, which decides update and draw order) or the lowest.
    pub allocate_from_top: bool,
}

impl Profile {
    /// The original game's limits. Required for oracle comparison.
    pub const VANILLA: Self = Self {
        actor_capacity: Some(16),
        world_coordinate_bits: Some(16),
        height_bits: Some(8),
        allocate_from_top: true,
    };

    /// No hardware-era limits, for new quests and shared MMO worlds.
    pub const UNLIMITED: Self = Self {
        actor_capacity: None,
        world_coordinate_bits: None,
        height_bits: None,
        allocate_from_top: false,
    };

    /// Whether this profile promises frame-exact equivalence with the
    /// original game.
    #[must_use]
    pub fn is_vanilla(&self) -> bool {
        *self == Self::VANILLA
    }
}

impl Default for Profile {
    fn default() -> Self {
        Self::VANILLA
    }
}
