//! Names for natives who need nothing but a place, or only something to throw,
//! so that a list can say who lives as whom.

use z3_engine::characters::sprite::SpriteHooks;
use z3_engine::game::Game;
use z3_engine::overworld::land::WidePlace;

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
    /// Rises from the sand when the hero is near, rushes at them and sinks. It
    /// rises again at home.
    Sandman,
    /// Runs along the walls around it. It begins at the next one, not far away.
    Spark,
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
    pub const ALL: [Self; 13] = [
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
        Self::Sandman,
        Self::Spark,
    ];

    /// Gives someone what they need before their first turn.
    pub fn begins(self, game: &mut Game<'_>, slot: usize) {
        const DIAGONAL: i64 = 16;
        if self == Self::Bubble {
            let is_odd = i64::from(game.sprite(slot).x_low()) & DIAGONAL != 0;
            let across = if is_odd { -DIAGONAL } else { DIAGONAL };
            set_speed(game, slot, (across, -DIAGONAL));
        }
    }

    /// Tells who goes back there where their home is. The engine's numbers for
    /// it change while the hero walks over a land.
    pub fn knows_home(self, game: &mut Game<'_>, slot: usize, home: WidePlace) {
        if self != Self::Sandman {
            return;
        }
        let Some((x, y)) = game.memory().near_place(home) else {
            return;
        };
        let ([left, right], [upper, lower]) = (x.to_le_bytes(), y.to_le_bytes());
        game.set_sprite_scratch_a(slot, left);
        game.set_sprite_scratch_b(slot, right);
        game.set_sprite_scratch_c(slot, upper);
        game.set_sprite_head_direction(slot, lower);
    }

    /// Whether someone is not to be seen in a stage of what they do.
    #[must_use]
    pub const fn is_under_ground(self, stage: u8) -> bool {
        match self {
            Self::Digger => stage == 0,
            Self::Sandman => stage < 2,
            _ => false,
        }
    }
}

impl Thrower {
    pub const ALL: [Self; 4] = [Self::Bomber, Self::Mimic, Self::SandDweller, Self::Spinner];
}

impl<H: SpriteHooks> Mind<'_, '_, H> {
    /// Takes someone to the next wall above, below or beside them, if there is one
    /// not more than two tiles away.
    fn finds_wall(&mut self, slot: usize) {
        const FAR: i16 = 32;
        const WAYS: [(i16, i16); 4] = [(0, -1), (0, 1), (-1, 0), (1, 0)];
        let (x, y) = (self.sprite_x(slot), self.sprite_y(slot));
        for far in 0..FAR {
            for (across, down) in WAYS {
                self.set_sprite_x(slot, x.wrapping_add_signed(across * far));
                self.set_sprite_y(slot, y.wrapping_add_signed(down * far));
                self.get_16bit_coords(slot);
                set_speed(self.game, slot, (across.into(), down.into()));
                if self.check_tile_collision(slot) != 0 {
                    return;
                }
            }
        }
        self.set_sprite_x(slot, x);
        self.set_sprite_y(slot, y);
        self.get_16bit_coords(slot);
    }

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
            Native::Sandman => self.sandman(slot),
            Native::Spark => {
                if self.game.sprite(slot).ai_state() == 0 {
                    self.finds_wall(slot);
                }
                self.spark(slot, true);
            }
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
