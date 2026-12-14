//! Sub-pixel coordinates and velocities.
//!
//! Positions are kept in 256ths of a pixel and velocities in 16ths of a pixel
//! per frame, the units the original movement code uses. Whether a coordinate
//! wraps, and at what width, comes from the [`Profile`](crate::Profile).

/// Velocity in sixteenths of a pixel per frame.
///
/// The original game stores velocities as signed bytes; wider values only
/// occur under non-vanilla profiles.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Velocity(pub i16);

impl Velocity {
    pub const ZERO: Self = Self(0);

    #[must_use]
    pub const fn sixteenths(self) -> i16 {
        self.0
    }

    #[must_use]
    pub const fn is_zero(self) -> bool {
        self.0 == 0
    }
}

impl From<i8> for Velocity {
    fn from(value: i8) -> Self {
        Self(i16::from(value))
    }
}

/// A position along one axis, in 256ths of a pixel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WorldCoord {
    subpixels: i64,
}

/// Height above the ground. Same representation as [`WorldCoord`]; the two
/// differ only in the profile width they wrap at.
pub type Height = WorldCoord;

impl WorldCoord {
    const FRACTION_BITS: u32 = 8;

    #[must_use]
    pub const fn from_subpixels(subpixels: i64) -> Self {
        Self { subpixels }
    }

    /// Builds a coordinate from whole pixels and a 1/256 fraction.
    #[must_use]
    pub const fn new(pixels: i64, fraction: u8) -> Self {
        Self {
            subpixels: pixels * 256 + fraction as i64,
        }
    }

    #[must_use]
    pub const fn subpixels(self) -> i64 {
        self.subpixels
    }

    /// Whole pixels, rounded toward negative infinity.
    #[must_use]
    pub const fn pixels(self) -> i64 {
        self.subpixels >> Self::FRACTION_BITS
    }

    /// The 1/256-pixel remainder.
    #[must_use]
    pub const fn fraction(self) -> u8 {
        (self.subpixels & 0xff) as u8
    }

    /// Reduces the coordinate to `bits` whole-pixel bits, or leaves it
    /// unbounded for `None`.
    #[must_use]
    pub const fn wrapped(self, bits: Option<u32>) -> Self {
        match bits {
            Some(bits) => Self {
                subpixels: self.subpixels.rem_euclid(1 << (bits + Self::FRACTION_BITS)),
            },
            None => self,
        }
    }

    /// Moves by one frame of `velocity`, wrapping to `bits` whole-pixel bits.
    ///
    /// A velocity of `v` sixteenths moves `16 * v` 256ths, so `-1` borrows
    /// from the whole-pixel part when the fraction is below 16.
    #[must_use]
    pub const fn advanced(self, velocity: Velocity, bits: Option<u32>) -> Self {
        Self {
            subpixels: self.subpixels + velocity.0 as i64 * 16,
        }
        .wrapped(bits)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sixteen_bit_world_coordinates_carry_borrow_and_wrap() {
        let bits = Some(16);
        let advance = |pixels, fraction, velocity| {
            WorldCoord::new(pixels, fraction).advanced(Velocity(velocity), bits)
        };
        assert_eq!(advance(0x12ff, 0xf8, 1), WorldCoord::new(0x1300, 8));
        assert_eq!(advance(0xffff, 0xf0, 1), WorldCoord::new(0, 0));
        assert_eq!(advance(0, 0, -1), WorldCoord::new(0xffff, 0xf0));
        assert_eq!(advance(0, 0, -128), WorldCoord::new(0xfff8, 0));
    }

    #[test]
    fn unbounded_coordinates_go_negative_and_past_sixty_four_thousand() {
        let start = WorldCoord::new(0, 0);
        let left = start.advanced(Velocity(-1), None);
        assert_eq!((left.pixels(), left.fraction()), (-1, 0xf0));
        let far = WorldCoord::new(0xffff, 0xf0).advanced(Velocity(1), None);
        assert_eq!(far.pixels(), 0x10000);
    }

    #[test]
    fn eight_bit_heights_wrap_independently_of_world_width() {
        let height = Height::new(0xff, 0xf0).advanced(Velocity(1), Some(8));
        assert_eq!(height, Height::new(0, 0));
    }
}
