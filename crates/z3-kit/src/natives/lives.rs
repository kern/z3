//! Names for natives who need nothing but a place, or only something to throw,
//! so that a list can say who lives as whom.

use z3_engine::characters::sprite::SpriteHooks;
use z3_engine::game::Game;

use super::Mind;
use crate::habits::set_speed;

/// Someone who needs nothing else.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Native {
    /// Sits, then hops off somewhere.
    Hopper,
    /// Scurries, and stops to look around.
    Rat,
    /// Winds about, and darts at a hero in its line.
    Snake,
    /// Comes out of the ground near the hero, and goes down again.
    Digger,
    /// Sits until the hero is near, then hunts them and flees.
    Raven,
    /// Follows slowly through everything.
    Ghost,
    /// Bounces between walls and drains magic.
    Bubble,
    /// Slides over the floor in wide steps.
    Skater,
    /// Rushes from wall to wall.
    FlyingSkull,
    /// Looks around, then rushes until it hits a wall.
    Snapper,
    /// Drops out of nowhere and hops after the hero.
    Blob,
}

/// Someone who throws or spits.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Thrower {
    /// Walks up to the hero and throws from a distance.
    Bomber,
    /// Walks when the hero does, and the other way, and spits once it looks at
    /// them.
    Mimic,
    /// Peers out of the sand and spits.
    SandDweller,
    /// Walks about and spits all around.
    Spinner,
}

impl Native {
    pub const ALL: [Self; 11] = [
        Self::Hopper,
        Self::Rat,
        Self::Snake,
        Self::Digger,
        Self::Raven,
        Self::Ghost,
        Self::Bubble,
        Self::Skater,
        Self::FlyingSkull,
        Self::Snapper,
        Self::Blob,
    ];

    /// Gives someone what they need before their first turn.
    pub fn begins(self, game: &mut Game<'_>, slot: usize) {
        if self == Self::Bubble {
            let across = if game.sprite(slot).x_low() & 16 == 0 {
                16
            } else {
                -16
            };
            set_speed(game, slot, (across, -16));
        }
    }
}

impl Thrower {
    pub const ALL: [Self; 4] = [Self::Bomber, Self::Mimic, Self::SandDweller, Self::Spinner];
}

impl<H: SpriteHooks> Mind<'_, '_, H> {
    pub fn lives_as(&mut self, slot: usize, native: Native) {
        match native {
            Native::Hopper => self.hopper(slot),
            Native::Rat => self.rat(slot),
            Native::Snake => self.snake(slot),
            Native::Digger => self.digger(slot),
            Native::Raven => self.raven(slot),
            Native::Ghost => self.ghost(slot),
            Native::Bubble => self.bubble(slot),
            Native::Skater => self.skater(slot),
            Native::FlyingSkull => self.flying_skull(slot),
            Native::Snapper => self.snapper(slot),
            Native::Blob => self.blob(slot),
        }
    }

    pub fn throws_as(
        &mut self,
        slot: usize,
        thrower: Thrower,
        throws: &mut impl FnMut(&mut Self, usize),
    ) {
        match thrower {
            Thrower::Bomber => self.bomber(slot, throws),
            Thrower::Mimic => self.mimic(slot, true, throws),
            Thrower::SandDweller => self.sand_dweller(slot, throws),
            Thrower::Spinner => self.spitter(slot, true, throws),
        }
    }
}
