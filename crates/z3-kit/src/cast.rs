//! Everyone on a quest's lands: who is in the hero's way, who stands around
//! and talks, and what lies there to find. A quest lists them in a [`Cast`]:
//! how they look, how strong they are and what they do. How they are shown,
//! hit, frozen and kept in their rooms is here.

use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

use z3_engine::characters::CharacterRules;
use z3_engine::characters::bodies::{Facing, Gait};
use z3_engine::characters::sprite::{Sprite, SpriteSpawnInfo};
use z3_engine::characters::sprite_state::{SpriteField, SpriteInitialProperties};
use z3_engine::drawing::artwork::{Depth, Image};
use z3_engine::game::Game;
use z3_engine::game_state::GameState;
use z3_engine::overworld::land::{Ground, TILE_SIZE, TilePlace, WidePlace};
use z3_engine::scenes::QuestScenes;
use z3_engine::state::delays::{CharacterDelay, Delay};
use z3_engine::state::numbers::Amount;

use crate::art;
use crate::dungeon::{Dungeons, Room, Works};
use crate::folk;
use crate::gear::{self, Gear};
use crate::habits::{self, Area, STAGE, chance, live, speed_of, throw_ahead, throw_in_line};
use crate::natives::orbit::swing;
use crate::natives::{Mind, Native, PULLED_OUT, Thrower};
use crate::partner::Partner;
use crate::rides;
use crate::rulers::Ruler;
use crate::sheet::{FLASHES, flashing, picture};
use crate::sounds;
use crate::stage::{self, Body, Host, middle_of_character as middle, tile_of, toward, turns};
use crate::things::{self, What};

/// What someone does all day: as one of the [natives](crate::natives) does.
#[derive(Clone, Copy, Debug)]
pub enum Act {
    /// Walks about, stops and spits.
    Spit(What),
    /// Marches, and throws when it stands before the hero.
    March(What),
    /// Walks to and fro, and jumps away from the sword.
    Dodge,
    /// Turns slowly to the hero and walks straight on.
    Shamble,
    /// Runs at the hero, up to a speed.
    Charge(u8),
    /// Runs like a crab.
    Scuttle,
    /// Leaps about on long legs.
    Leap,
    /// Wakes when the hero comes near and flutters in circles.
    Flutter(Option<What>),
    /// Runs at the hero and slides until it hits a wall.
    Slide,
    /// Shoots out of its corner when in line. Nothing hurts it.
    Trap,
    /// Comes and goes, and casts spells.
    Phantom,
    /// A tile of the floor. One after the other they get up and fly at the hero.
    Loose,
    /// Hops after the hero, at a speed.
    Hop(u8),
    /// Lives as one of the natives who need nothing else.
    Like(Native),
    /// The same for one who throws something.
    Throws(Thrower, What),
    /// Rules a dungeon.
    Rule(Ruler),
    /// What the quest makes of the natives and the moves in
    /// [`rulers`](crate::rulers).
    Own,
    /// Stands around and talks.
    Talk(&'static Talk),
    /// Waits for the hero, says something and goes along from then on.
    Join(&'static Partner, u16),
    /// Lies there until the hero touches it.
    Find(Find),
    /// Carries the hero along its [track](crate::natives::track).
    Ride,
    /// A switch in the wall above the hero, who pulls it out with the button held.
    /// That sets this flag for good, which a [`Gate`](crate::goals::Gate) can ask
    /// for.
    Pull(u64),
}

/// What lies around to find.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Find {
    Heart,
    /// One more heart for good.
    BigHeart,
    /// Something that the quest asks for. Finding it saves the game.
    Token,
    /// The same, and the hero wakes up there after fainting.
    Beacon,
}

/// What someone says.
#[derive(Debug)]
pub struct Talk {
    pub says: fn(&GameState) -> u16,
    pub asks: Option<Ask>,
}

/// A question that someone has now and then, instead of what they say.
#[derive(Debug)]
pub struct Ask {
    pub now: fn(&GameState) -> bool,
    pub question: u16,
    /// Does what was agreed, and returns what they say to it.
    pub answer: fn(&mut GameState, bool) -> u16,
}

/// How someone is to see now.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Look {
    /// The number of the picture.
    pub pose: u8,
    pub turned: bool,
    /// Not there at all: nothing is seen, and nothing is hit.
    pub hidden: bool,
}

impl Look {
    pub const HIDDEN: Self = Self {
        pose: 0,
        turned: false,
        hidden: true,
    };

    #[must_use]
    pub const fn pose(pose: u8) -> Self {
        Self {
            pose,
            turned: false,
            hidden: false,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Rank {
    Common,
    /// Its health is shown, but blows throw it back like anyone.
    Known,
    /// Stands like a rock, and its health is shown.
    Strong,
    /// The same, and a dungeon is won when it falls.
    Ruler,
}

/// How large the part of someone is that can be hit.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Size {
    Small,
    Large,
    Huge,
    Vast,
}

/// What [`Actor::left`] says of someone who was never hurt.
pub const WHOLE: i64 = 100;

/// So many ways to look.
const WAYS: u8 = 4;

/// How what flutters hovers, if its kind does not say.
const FLUTTERS: Lift = Lift::Hover {
    high: 10,
    sway: 3,
    pace: 12,
};
/// Turns that frost lasts, if a kind does not say.
const CHILL: u8 = 80;

impl Size {
    /// Half of the size that the hero's weapons hit, in dots.
    #[must_use]
    pub const fn reach(self) -> i64 {
        const SMALL: i64 = 8;
        const LARGE: i64 = 12;
        const HUGE: i64 = 22;
        const VAST: i64 = 30;
        match self {
            Self::Small => SMALL,
            Self::Large => LARGE,
            Self::Huge => HUGE,
            Self::Vast => VAST,
        }
    }
    /// The engine's number of the box that the sword hits: 16 by 16, 32 by
    /// 40, 48 by 48 and 80 by 48 dots around someone's middle.
    const fn hit_box(self) -> u8 {
        const LARGE: u8 = 7;
        const HUGE: u8 = 13;
        const VAST: u8 = 29;
        match self {
            Self::Small => 0,
            Self::Large => LARGE,
            Self::Huge => HUGE,
            Self::Vast => VAST,
        }
    }
}

/// How high above its shadow someone is, in dots, besides their leaps.
#[derive(Clone, Copy, Debug)]
pub enum Lift {
    Ground,
    /// Up and down by `sway` around `high`, so many of 512 steps each turn.
    Hover {
        high: i64,
        sway: u8,
        pace: i64,
    },
}

/// What protects someone, or bares them. Who is frozen takes twice as much.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Guard {
    None,
    /// Takes half unless frozen.
    Hard,
    /// The same, but only in one [stage](STAGE) of what it does.
    HardIn(u8),
    /// Takes twice as much in one stage.
    BareIn(u8),
    /// Nothing hurts it until the hammer has hit its mask so many times.
    Mask(u8),
}

#[derive(Clone, Copy, Debug)]
pub struct Kind {
    /// What it is called in the plan of a room.
    pub letter: u8,
    pub pictures: &'static str,
    /// The bottom of the pictures, in dots below its place.
    pub bottom: i64,
    pub health: i64,
    /// How hard its touch is, a class of the engine's.
    pub touch: u8,
    pub act: Act,
    /// The name above its health, for all but common ones.
    pub title: &'static str,
    pub rank: Rank,
    pub size: Size,
    pub lift: Lift,
    pub shadow: bool,
    pub guard: Guard,
    /// Turns, in twos, that it stays frozen. None for whom frost only hurts.
    pub chill: u8,
    /// Sends these after the hero every ten seconds, until so many are there.
    pub sends: Option<(u8, usize)>,
    /// Every other one leaves this behind, by its letter, and nothing else.
    pub leaves: Option<u8>,
}

/// A common actor. Everyone else changes some of it.
#[must_use]
pub const fn kind(
    letter: u8,
    pictures: &'static str,
    bottom: i64,
    (health, touch): (i64, u8),
    act: Act,
) -> Kind {
    Kind {
        letter,
        pictures,
        bottom,
        health,
        touch,
        act,
        title: "",
        rank: Rank::Common,
        size: Size::Small,
        lift: match act {
            Act::Flutter(_) => FLUTTERS,
            _ => Lift::Ground,
        },
        shadow: !matches!(
            act,
            Act::Trap | Act::Loose | Act::Find(_) | Act::Ride | Act::Pull(_)
        ),
        guard: Guard::None,
        chill: CHILL,
        sends: None,
        leaves: None,
    }
}

/// Someone who stands around.
#[must_use]
pub const fn person(letter: u8, pictures: &'static str, act: Act) -> Kind {
    kind(letter, pictures, 0, (1, 0), act)
}

/// Something to find.
#[must_use]
pub const fn find(letter: u8, pictures: &'static str, bottom: i64, what: Find) -> Kind {
    kind(letter, pictures, bottom, (1, 0), Act::Find(what))
}

impl Kind {
    #[must_use]
    pub fn is_strong(&self) -> bool {
        self.rank != Rank::Common
    }
    /// Whether they can hurt the hero.
    #[must_use]
    pub const fn is_foe(&self) -> bool {
        !matches!(
            self.act,
            Act::Talk(_) | Act::Join(..) | Act::Find(_) | Act::Ride | Act::Pull(_)
        )
    }
    /// Whether the hero cannot walk through them.
    const fn is_solid(&self) -> bool {
        matches!(self.act, Act::Talk(_) | Act::Join(..))
    }
    const fn is_trap(&self) -> bool {
        matches!(self.act, Act::Trap)
    }
    /// Whether a room is not solved while they are there.
    const fn counts(&self) -> bool {
        self.is_foe() && !self.is_trap()
    }
    /// The order of the pictures of those who walk about.
    #[must_use]
    pub fn gait(&self) -> Option<&'static Gait> {
        match self.pictures {
            _ if !self.is_foe() => None,
            "spitter" | "boar" | "guard" => Some(&Gait::LOOKS_RIGHT),
            "penguin" => Some(&Gait::LOOKS_LEFT),
            "skeleton" | "mummy" | "cyclops" => Some(&Gait::BOTH_SIDES),
            _ => None,
        }
    }
}

/// What is noted about each character. Their own fields belong to what they do.
#[derive(Clone, Copy, Debug)]
enum Note {
    /// What a hit takes, as worked out when it hit.
    Power,
    /// Turns, in twos, that someone stays frozen.
    Frozen,
    /// Cracks in a mask.
    Cracks,
    /// The room where someone belongs, counted from 1.
    Home,
    Pose,
    Turned,
    Hidden,
    /// Where someone rises again, across and down.
    HomeX,
    HomeY,
}

impl Note {
    /// The quest's numbers from here on are for notes.
    const FIRST: u64 = 1 << 21;
    const COUNT: u64 = 16;
    const ALL: [Self; 9] = [
        Self::Power,
        Self::Frozen,
        Self::Cracks,
        Self::Home,
        Self::Pose,
        Self::Turned,
        Self::Hidden,
        Self::HomeX,
        Self::HomeY,
    ];

    const fn place(self, slot: usize) -> u64 {
        Self::FIRST + slot as u64 * Self::COUNT + self as u64
    }

    fn read(self, state: &GameState, slot: usize) -> i64 {
        state.number(self.place(slot))
    }

    fn write(self, state: &mut GameState, slot: usize, value: i64) {
        state.set_number(self.place(slot), value);
    }
}

/// The fields that the natives keep their plans in.
const PLANS: [SpriteField; 12] = [
    STAGE,
    SpriteField::ScratchA,
    SpriteField::ScratchB,
    SpriteField::ScratchC,
    SpriteField::ScratchD,
    SpriteField::ScratchE,
    SpriteField::ScratchG,
    SpriteField::HeadDirection,
    SpriteField::Subtype2,
    SpriteField::Graphics,
    SpriteField::Z,
    SpriteField::VelocityZ,
];
/// The stage of a phantom who can be hit.
const THERE: u8 = 2;
/// The stages of a tile that still lies in the floor, and of one that flies.
const LIES: u8 = 0;
const FLIES: u8 = 2;

/// Someone's pictures: as they are, turned around, and frozen.
type Forms = [Body; 3];

/// Everyone a quest has. A kind's number is its place in the list.
#[derive(Debug)]
pub struct Cast {
    pub kinds: &'static [Kind],
    /// The weapons besides the sword, and what makes the sword stronger.
    pub gear: Option<&'static Gear>,
    pub dungeons: Option<&'static Dungeons>,
    /// What the sword takes without any gear.
    sword: i64,
    pictures: OnceLock<HashMap<&'static str, Forms>>,
}

/// Someone who has their turn now.
#[derive(Clone, Copy, Debug)]
pub struct Actor {
    pub cast: &'static Cast,
    pub kind: &'static Kind,
    pub slot: usize,
}

impl Actor {
    /// The room where they belong.
    fn home(&self, game: &Game<'_>) -> Option<&'static Room> {
        let (_, works) = self.cast.dungeon(game.memory())?;
        let number = Note::Home.read(game.memory(), self.slot).checked_sub(1)?;
        works.plan.rooms.get(usize::try_from(number).ok()?)
    }

    fn area(&self, game: &Game<'_>) -> Option<Area> {
        self.home(game).map(area_of)
    }

    /// Keeps them inside their room.
    pub fn stay_in_room(&self, game: &mut Game<'_>, edge: i64) {
        if let Some(area) = self.area(game) {
            habits::stay_in(game, self.slot, &area, edge);
        }
    }

    /// Whether the hero is in the same room. Outdoors all are.
    fn is_met(&self, game: &Game<'_>) -> bool {
        let state = game.memory();
        self.cast.dungeon(state).is_none_or(|(_, works)| {
            let hero = works.plan.room_at(stage::hero_tile(state));
            let hero = hero.map(|room| &works.plan.rooms[room]);
            self.home(game)
                .zip(hero)
                .is_some_and(|(own, hero)| own == hero)
        })
    }

    /// The strong ones wait in the middle of their room, where nobody runs
    /// into them at the door.
    fn go_home(&self, game: &mut Game<'_>) {
        let Some(room) = self.home(game) else {
            return;
        };
        let middle = middle_of(room);
        let (x, y) = game.memory().character_place(self.slot);
        let step = |from: i64, to: i64| from + (to - from).signum();
        let next = (step(x, middle.0), step(y, middle.1));
        game.bytes_mut().place_character(self.slot, next);
    }

    /// The part of their health that they still have, of [`WHOLE`].
    #[must_use]
    pub fn left(&self, game: &Game<'_>) -> i64 {
        let health = Amount::CharacterHealth(self.slot as u8);
        game.memory().amount(health) * WHOLE / self.kind.health
    }

    fn lift(&self, game: &Game<'_>) -> i64 {
        let leap = i64::from(game.sprite(self.slot).z().cast_signed());
        leap + match self.kind.lift {
            Lift::Ground => 0,
            Lift::Hover { high, sway, pace } => {
                /// So that no two go up and down together.
                const APART: i64 = 9;
                let turn = turns(game.memory()) + self.slot as i64 * APART;
                high + i64::from(swing((turn * pace) as u16, sway))
            }
        }
    }

    fn look(&self, state: &GameState) -> Look {
        let read = |note: Note| note.read(state, self.slot);
        Look {
            pose: read(Note::Pose) as u8,
            turned: read(Note::Turned) != 0,
            hidden: read(Note::Hidden) != 0,
        }
    }

    fn set_look(&self, state: &mut GameState, look: Look) {
        Note::Pose.write(state, self.slot, i64::from(look.pose));
        Note::Turned.write(state, self.slot, i64::from(look.turned));
        Note::Hidden.write(state, self.slot, i64::from(look.hidden));
    }

    /// How someone looks who goes where they go. Whoever stands still goes on
    /// looking the same way.
    fn strides(&self, game: &Game<'_>) -> Look {
        let way = Facing::of(speed_of(game, self.slot));
        match (self.kind.gait(), way) {
            (Some(gait), Some(way)) => Look {
                turned: gait.turns == Some(way),
                ..Look::pose(gait.pose(way, turns(game.memory()) as u8))
            },
            (Some(_), None) => self.look(game.memory()),
            (None, _) => Look::pose(game.sprite(self.slot).graphics()),
        }
    }

    /// What a blow does to them now.
    fn soften(&self, game: &Game<'_>, damage: i64, cold: bool) -> i64 {
        let stage = game.sprite(self.slot).field(STAGE);
        match self.kind.guard {
            _ if self.cast.is_masked(game.memory(), self.slot) => 0,
            Guard::Hard if !cold => damage / 2,
            Guard::HardIn(hard) if stage == hard && !cold => damage / 2,
            Guard::BareIn(bare) if stage == bare => damage * 2,
            _ if cold => damage * 2,
            _ => damage,
        }
    }

    fn draw(&self, game: &mut Game<'_>, (x, y): WidePlace) {
        let look = self.look(game.memory());
        if look.hidden {
            return;
        }
        let sprite = game.sprite(self.slot);
        let form = match Note::Frozen.read(game.memory(), self.slot) {
            0 => usize::from(look.turned),
            _ => 2,
        };
        let body = &self.cast.forms(self.kind)[form];
        let pose = usize::from(look.pose) % body.len();
        let flash = usize::from(sprite.object_priority() >> 1) % FLASHES;
        let up = self.lift(game);
        let state = game.bytes_mut();
        if self.kind.shadow || up > 0 {
            stage::show(
                state,
                &picture("shadow"),
                (x, y + stage::SHADOW_BELOW),
                Depth::SHADOW,
            );
        }
        let image = &body[pose][flash];
        if matches!(self.kind.act, Act::Ride) {
            // The hero stands on it. Its place is the middle of a quarter of a tile,
            // and the track is shown in the middle of the whole.
            const ASIDE: i64 = 4;
            let half = (image.width() as i64 / 2, image.height() as i64 / 2);
            let corner = (x - half.0 + ASIDE, y - half.1 + ASIDE);
            stage::show(state, image, corner, Depth::SHADOW);
            return;
        }
        if matches!(self.kind.act, Act::Pull(_)) {
            // It grows downward when it is pulled.
            stage::show(state, image, (x, y - 1), Depth::SHADOW);
            return;
        }
        stage::hover(state, image, (x + TILE_SIZE / 2, y + self.kind.bottom), up);
    }

    fn rides<S: QuestScenes>(&self, host: &mut Host<'_, S>, game: &mut Game<'_>) {
        let slot = self.slot;
        let state = game.memory();
        let (x, y) = state.character_place(slot);
        let is_called = rides::is_called(state, stage::tile_of((x, y)), stage::hero_tile(state));
        let mut mind = Mind::new(game, host);
        if mind.game.sprite(slot).graphics() == 0 {
            mind.faces_track(slot);
            mind.finds_track(slot);
        } else if is_called {
            mind.platform_comes(slot);
        } else {
            mind.platform(slot, false);
        }
    }

    fn is_pulled<S: QuestScenes>(&self, host: &mut Host<'_, S>, game: &mut Game<'_>, flag: u64) {
        if game.memory().flag(flag) && game.sprite(self.slot).graphics() == 0 {
            // It was pulled in a game that was saved.
            game.set_sprite_graphics(self.slot, PULLED_OUT);
        }
        let mut mind = Mind::new(game, host);
        if mind.return_if_inactive(self.slot) {
            return;
        }
        mind.switch_from_below(self.slot, &mut Mind::link_cancel_dash, &mut |mind, _| {
            let state = mind.game.bytes_mut();
            stage::play(state, sounds::OPENED);
            state.set_flag(flag, true);
            state.set_flag(stage::facts::SAVE, true);
        });
        let is_out = game.sprite(self.slot).graphics() > 1;
        self.set_look(game.bytes_mut(), Look::pose(u8::from(is_out)));
    }

    /// Lets one of the natives live here.
    fn lives<S: QuestScenes>(
        &self,
        host: &mut Host<'_, S>,
        game: &mut Game<'_>,
        act: Act,
    ) -> Option<Look> {
        let slot = self.slot;
        match act {
            Act::Spit(what) => live(host, game, slot, |mind| {
                mind.spitter(slot, false, &mut |mind, slot| {
                    throw_ahead(mind.game, slot, what)
                });
            }),
            Act::March(what) => live(host, game, slot, |mind| {
                mind.spearman(slot, &mut |mind, slot| throw_ahead(mind.game, slot, what));
            }),
            Act::Dodge => live(host, game, slot, |mind| {
                mind.skeleton_dodges(slot);
                if mind.game.sprite(slot).z() == 0 {
                    mind.patrol(slot, false, &mut |_, _| {});
                } else {
                    mind.skeleton_in_air(slot);
                }
            }),
            Act::Shamble => live(host, game, slot, |mind| mind.mummy(slot)),
            Act::Charge(speed) => {
                game.set_sprite_scratch_a(slot, speed);
                live(host, game, slot, |mind| mind.beetle(slot));
            }
            Act::Scuttle => {
                live(host, game, slot, |mind| mind.crab(slot));
                let sprite = game.sprite(slot);
                return Some(Look {
                    turned: Facing::from_number(sprite.scratch_d() % WAYS) == Facing::Left,
                    ..Look::pose(sprite.graphics())
                });
            }
            Act::Leap => {
                live(host, game, slot, |mind| mind.strider(slot));
                return Some(Look::pose(u8::from(game.sprite(slot).z() != 0)));
            }
            Act::Flutter(throws) => {
                live(host, game, slot, |mind| mind.bat(slot));
                if let Some(what) = throws {
                    const WAIT: u8 = 170;
                    throw_in_line(game, slot, what, WAIT);
                }
            }
            Act::Slide => {
                const SLIDES: u8 = 3;
                /// Its pictures on its belly.
                const DOWN: u8 = 6;
                const UP: u8 = 7;
                const ASIDE: u8 = 8;
                live(host, game, slot, |mind| mind.penguin(slot));
                let look = self.strides(game);
                if game.sprite(slot).field(STAGE) != SLIDES {
                    return Some(look);
                }
                return Some(Look {
                    pose: match Facing::of(speed_of(game, slot)) {
                        Some(Facing::Up) => UP,
                        Some(Facing::Left | Facing::Right) => ASIDE,
                        _ => DOWN,
                    },
                    ..look
                });
            }
            Act::Trap => live(host, game, slot, |mind| mind.spike(slot)),
            Act::Phantom => return Some(self.haunts(host, game)),
            Act::Loose => return Some(self.flies_up(host, game)),
            Act::Hop(speed) => {
                const HOPS: u8 = 3;
                /// It is out of the ground already.
                const OUT: u8 = 16;
                const STAYS: i64 = 12;
                if game.sprite(slot).field(STAGE) != HOPS {
                    game.set_sprite_field(slot, STAGE, HOPS);
                    game.set_sprite_head_direction(slot, OUT);
                }
                live(host, game, slot, |mind| mind.slime(slot, speed));
                return Some(Look::pose((turns(game.memory()) / STAYS % 2) as u8));
            }
            Act::Like(native) => {
                let home = [Note::HomeX, Note::HomeY].map(|note| note.read(game.memory(), slot));
                native.knows_home(game, slot, (home[0], home[1]));
                live(host, game, slot, |mind| mind.lives_as(slot, native));
                if native.is_under_ground(game.sprite(slot).field(STAGE)) {
                    return Some(Look::HIDDEN);
                }
            }
            Act::Throws(thrower, what) => live(host, game, slot, |mind| {
                mind.throws_as(slot, thrower, &mut |mind, slot| {
                    throw_ahead(mind.game, slot, what);
                });
            }),
            Act::Rule(ruler) => return ruler.run(host, game, self),
            Act::Own | Act::Talk(_) | Act::Join(..) | Act::Find(_) | Act::Ride | Act::Pull(_) => {}
        }
        None
    }

    /// Appears beside the hero, casts a spell and vanishes again.
    fn haunts<S: QuestScenes>(&self, host: &mut Host<'_, S>, game: &mut Game<'_>) -> Look {
        /// The picture for each way of looking.
        const POSES: [u8; 4] = [4, 3, 0, 1];
        let slot = self.slot;
        let sprite = game.sprite(slot);
        if sprite.field(STAGE) == 0 && sprite.main_delay() == 0 {
            let cast = self.cast;
            if !habits::appear(game, slot, |state, place| cast.is_free(state, place)) {
                game.set_sprite_main_delay(slot, 2);
                return Look::HIDDEN;
            }
        }
        live(host, game, slot, |mind| {
            mind.wizard(slot, &mut |mind, slot| {
                throw_ahead(mind.game, slot, What::Spell)
            });
        });
        let sprite = game.sprite(slot);
        let stage = sprite.field(STAGE);
        let flickers = stage != THERE && sprite.main_delay() & 1 != 0;
        Look {
            hidden: stage == 0 || flickers,
            ..Look::pose(POSES[usize::from(sprite.scratch_d() % WAYS)])
        }
    }

    /// Waits for its turn, gets up and flies at the hero.
    fn flies_up<S: QuestScenes>(&self, host: &mut Host<'_, S>, game: &mut Game<'_>) -> Look {
        const FLAT: Look = Look::pose(0);
        let slot = self.slot;
        let sprite = game.sprite(slot);
        let is_next = |&(other, kind, _): &(usize, &Kind, WidePlace)| {
            let stage = game.sprite(other).field(STAGE);
            matches!(kind.act, Act::Loose) && (stage == 1 || stage == LIES && other < slot)
        };
        if sprite.field(STAGE) == LIES
            && (sprite.main_delay() != 0 || self.cast.near(game.memory()).iter().any(is_next))
        {
            return FLAT;
        }
        live(host, game, slot, |mind| {
            mind.loose_tile(slot, &mut |_, _| {}, &mut |mind, slot| {
                let state = mind.game.bytes_mut();
                let place = middle(state.character_place(slot));
                things::add(state, What::Puff, place, (0, 0));
                stage::play(state, sounds::CUT);
                mind.game.set_sprite_state(slot, 0);
            });
        });
        Look::pose(game.sprite(slot).graphics())
    }

    /// Stands there and talks with the hero.
    fn talks<S: QuestScenes>(&self, host: &mut Host<'_, S>, game: &mut Game<'_>, talk: &Talk) {
        let slot = self.slot;
        folk::show(game.bytes_mut(), slot, self.kind.pictures);
        if let Some(ask) = &talk.asks
            && let Some(agreed) = folk::answer(host, game, slot)
        {
            let said = (ask.answer)(game.bytes_mut(), agreed);
            stage::say(game, said);
        } else if folk::is_asked(host, game, slot) {
            match &talk.asks {
                Some(ask) if (ask.now)(game.memory()) => folk::ask(game, slot, ask.question),
                _ => {
                    let said = (talk.says)(game.memory());
                    stage::say(game, said);
                }
            }
        }
    }

    /// Lies there until the hero has it.
    fn is_found<S: QuestScenes>(&self, host: &mut Host<'_, S>, game: &mut Game<'_>, what: Find) {
        const STAYS: i64 = 10;
        let pose = (turns(game.memory()) / STAYS % self.cast.poses(self.kind) as i64) as u8;
        self.set_look(game.bytes_mut(), Look::pose(pose));
        if !stage::is_taken(host, game, self.slot) {
            return;
        }
        let state = game.bytes_mut();
        match what {
            Find::Heart => stage::heal(state, stage::HEART),
            Find::BigHeart => stage::grow(state),
            Find::Token => {}
            Find::Beacon => state.set_return_place(stage::standing_on(stage::hero_tile(state))),
        }
        if what != Find::Heart {
            state.set_flag(stage::facts::SAVE, true);
        }
    }

    /// Sends someone after the hero, unless enough are there.
    fn sends<S: QuestScenes>(
        &self,
        host: &mut Host<'_, S>,
        game: &mut Game<'_>,
        (letter, most): (u8, usize),
    ) {
        const BETWEEN: u64 = 600;
        let delay = Delay::Character(CharacterDelay::Main, self.slot as u8);
        if !stage::is_playing(game.memory()) || game.memory().delay(delay) != 0 {
            return;
        }
        game.bytes_mut().set_delay(delay, BETWEEN);
        let all = self.cast.awake(game.memory());
        let Some(number) = self.cast.named(letter) else {
            return;
        };
        if all.iter().filter(|one| one.1.letter == letter).count() >= most {
            return;
        }
        let mut body = Sprite::new(game.bytes_mut(), host);
        let new = body.sprite_spawn_dynamically(self.slot, number, &mut SpriteSpawnInfo::default());
        if let Ok(new) = usize::try_from(new) {
            let place = game.memory().character_place(self.slot);
            game.bytes_mut().place_character(new, place);
            self.cast.prepare(game, new);
        }
    }

    /// Lets weapons hit, and works out how much each hit takes.
    fn take_blows<S: QuestScenes>(&self, host: &mut Host<'_, S>, game: &mut Game<'_>) {
        let Self { cast, kind, slot } = *self;
        let sprite = game.sprite(slot);
        let is_out_of_reach = match kind.act {
            Act::Trap => true,
            Act::Phantom => sprite.field(STAGE) != THERE,
            Act::Loose => sprite.field(STAGE) != FLIES,
            _ => self.look(game.memory()).hidden,
        };
        if sprite.hit_timer() != 0 || is_out_of_reach {
            return;
        }
        let cold = cast.is_frozen(game.memory(), slot);
        let place = middle(game.memory().character_place(slot));
        let up = self.lift(game);
        let sword = cast
            .gear
            .map_or(cast.sword, |gear| gear.sword(game.memory()));
        let sword = self.soften(game, sword, cold);
        Note::Power.write(game.bytes_mut(), slot, sword.max(0));
        let place = (place.0, place.1 - up / 2);
        let blow = cast
            .gear
            .and_then(|gear| gear.blow_at(game.bytes_mut(), place, kind.size.reach()));
        let Some(blow) = blow else {
            return;
        };
        if blow.what == What::Quake && cast.is_masked(game.memory(), slot) {
            let state = game.bytes_mut();
            let cracks = Note::Cracks.read(state, slot);
            Note::Cracks.write(state, slot, cracks + 1);
            things::add(state, What::Puff, place, (0, 0));
        }
        let damage = self.soften(game, blow.damage, cold);
        let chills = if blow.what == What::Frost {
            kind.chill
        } else {
            0
        };
        if chills > 0 && !cold {
            Note::Frozen.write(game.bytes_mut(), slot, i64::from(chills));
            game.set_sprite_velocity_x(slot, 0);
            game.set_sprite_velocity_y(slot, 0);
        }
        Note::Power.write(game.bytes_mut(), slot, damage.max(0));
        /// How fast it is thrown back, and the engine's number of a blow that
        /// does so.
        const BACK: i64 = 32;
        const THROWS_BACK: u8 = 0x20;
        let back = toward(blow.from, place, BACK);
        let mut body = Sprite::new(game.bytes_mut(), host);
        body.sprite_give_damage(slot, 1, THROWS_BACK);
        if chills == 0 {
            game.set_sprite_recoil_x(slot, back.0 as i8 as u8);
            game.set_sprite_recoil_y(slot, back.1 as i8 as u8);
        }
        stage::play(game.bytes_mut(), sounds::HIT);
    }
}

/// The floor of a room, in dots.
fn area_of(room: &Room) -> Area {
    let bounds = room.bounds();
    bounds.map(|tiles| tiles.start * TILE_SIZE..tiles.end * TILE_SIZE)
}

/// Where someone in the middle of a room is.
fn middle_of(room: &Room) -> WidePlace {
    let [across, down] = room
        .bounds()
        .map(|tiles| (tiles.start + tiles.end) * TILE_SIZE / 2 - TILE_SIZE / 2);
    (across, down)
}

/// What a quest answers the engine about its characters.
impl Cast {
    /// For a hero with nothing but a sword, which takes so much.
    #[must_use]
    pub const fn new(kinds: &'static [Kind], sword: i64) -> Self {
        Self {
            kinds,
            gear: None,
            dungeons: None,
            sword,
            pictures: OnceLock::new(),
        }
    }

    /// For a hero with weapons, and perhaps dungeons whose rooms keep everyone inside.
    #[must_use]
    pub const fn armed(
        kinds: &'static [Kind],
        gear: &'static Gear,
        dungeons: Option<&'static Dungeons>,
    ) -> Self {
        Self {
            kinds,
            gear: Some(gear),
            dungeons,
            sword: 1,
            pictures: OnceLock::new(),
        }
    }

    /// The dungeon that the hero is in, and its number.
    #[must_use]
    pub fn dungeon(&self, state: &GameState) -> Option<(usize, &'static Works)> {
        self.dungeons?.current(state)
    }

    /// Whether a place is in the same room as the hero. Outdoors all are.
    #[must_use]
    pub fn share_room(&self, state: &GameState, place: TilePlace) -> bool {
        self.dungeons
            .is_none_or(|dungeons| dungeons.share_room(state, place))
    }

    /// Who goes with the hero once they were asked to.
    #[must_use]
    pub fn partner(&self) -> Option<&'static Partner> {
        self.kinds.iter().find_map(|kind| match kind.act {
            Act::Join(partner, _) => Some(partner),
            _ => None,
        })
    }

    #[must_use]
    pub fn get(&self, number: u8) -> Option<&'static Kind> {
        self.kinds.get(usize::from(number))
    }

    /// The number of the kind that a letter stands for.
    #[must_use]
    pub fn named(&self, letter: u8) -> Option<u8> {
        let found = self.kinds.iter().position(|kind| kind.letter == letter);
        found.map(|kind| kind as u8)
    }

    /// Whether a room is not solved while someone of a kind is there.
    #[must_use]
    pub fn counts(&self, number: u8) -> bool {
        self.get(number).is_some_and(Kind::counts)
    }

    #[must_use]
    pub fn stats(&self, number: u8) -> SpriteInitialProperties {
        /// The engine's numbers of the boxes of a raft and a tongue.
        const RIDE: u8 = 27;
        const PULL: u8 = 3;
        match self.get(number) {
            Some(kind) if kind.is_foe() => SpriteInitialProperties {
                flags4: kind.size.hit_box(),
                ..stage::enemy(kind.touch)
            },
            // These two reach as far as the original's.
            Some(Kind { act: Act::Ride, .. }) => SpriteInitialProperties {
                flags4: RIDE,
                ..stage::thing()
            },
            Some(Kind {
                act: Act::Pull(_), ..
            }) => SpriteInitialProperties {
                flags4: PULL,
                ..stage::thing()
            },
            _ => stage::thing(),
        }
    }

    /// Whether the hero cannot walk through a kind.
    #[must_use]
    pub fn is_solid(&self, number: u8) -> bool {
        self.get(number).is_some_and(Kind::is_solid)
    }

    #[must_use]
    pub fn rules(&self, number: u8) -> CharacterRules {
        let is_firm =
            |kind: &Kind| matches!(kind.rank, Rank::Strong | Rank::Ruler) || kind.is_trap();
        let mut rules = CharacterRules::ORDINARY;
        if self.get(number).is_some_and(is_firm) {
            rules.knockback = 0;
        }
        rules
    }

    #[must_use]
    pub fn health(&self, number: u8) -> Option<i64> {
        self.get(number).map(|kind| kind.health)
    }

    /// What a hit takes, as worked out when it hit.
    #[must_use]
    pub fn hit_strength(&self, state: &GameState, slot: usize) -> i64 {
        Note::Power.read(state, slot)
    }
}

impl Cast {
    fn forms(&self, kind: &Kind) -> &Forms {
        let pictures = self.pictures.get_or_init(|| {
            let forms = |kind: &Kind| {
                let body = flashing(kind.pictures);
                let change = |change: fn(&Image) -> Arc<Image>| -> Body {
                    body.iter()
                        .map(|pose| std::array::from_fn(|flash: usize| change(&pose[flash])))
                        .collect()
                };
                let (turned, frozen) = (change(art::turned), change(art::frozen));
                (kind.pictures, [body, turned, frozen])
            };
            self.kinds.iter().map(forms).collect()
        });
        &pictures[kind.pictures]
    }

    /// How many pictures a kind has.
    #[must_use]
    pub fn poses(&self, kind: &Kind) -> usize {
        self.forms(kind)[0].len()
    }

    /// Whether a mask still protects someone.
    #[must_use]
    pub fn is_masked(&self, state: &GameState, slot: usize) -> bool {
        let kind = self.get(state.sprite(slot).kind());
        kind.is_some_and(|kind| match kind.guard {
            Guard::Mask(cracks) => Note::Cracks.read(state, slot) < i64::from(cracks),
            _ => false,
        })
    }

    #[must_use]
    pub fn is_frozen(&self, state: &GameState, slot: usize) -> bool {
        Note::Frozen.read(state, slot) > 0
    }

    /// Everyone awake whom the hero could fight, with their kind and place.
    #[must_use]
    pub fn awake(&self, state: &GameState) -> Vec<(usize, &'static Kind, WidePlace)> {
        const AWAKE: u8 = 9;
        (0..16)
            .filter(|&slot| state.sprite(slot).state() == AWAKE)
            .filter_map(|slot| {
                let kind = self.get(state.sprite(slot).kind())?;
                kind.counts()
                    .then(|| (slot, kind, state.character_place(slot)))
            })
            .collect()
    }

    /// The same, but only who is in the hero's room.
    fn near(&self, state: &GameState) -> Vec<(usize, &'static Kind, WidePlace)> {
        let mut all = self.awake(state);
        all.retain(|(_, _, place)| self.share_room(state, tile_of(middle(*place))));
        all
    }

    /// The strong one who fights the hero now, and the health they have left.
    #[must_use]
    pub fn champion(&self, state: &GameState) -> Option<(&'static Kind, i64)> {
        if self.dungeons.is_some() {
            self.dungeon(state)?;
        }
        let mut near = self.near(state).into_iter();
        let (slot, kind, _) = near.find(|(_, kind, _)| kind.is_strong())?;
        Some((kind, state.amount(Amount::CharacterHealth(slot as u8))))
    }

    /// Clears what the one before in this slot left.
    pub fn prepare(&self, game: &mut Game<'_>, slot: usize) {
        for note in Note::ALL {
            note.write(game.bytes_mut(), slot, 0);
        }
        for field in PLANS {
            game.set_sprite_field(slot, field, 0);
        }
        // Traps go back to where they started.
        let sprite = game.sprite(slot);
        let (x, y) = (sprite.x_low(), sprite.y_low());
        if self.get(sprite.kind()).is_some_and(Kind::is_trap) {
            game.set_sprite_scratch_a(slot, x);
            game.set_sprite_scratch_c(slot, y);
        }
        if let Some(Act::Like(native)) = self.get(game.sprite(slot).kind()).map(|kind| kind.act) {
            native.begins(game, slot);
            let (x, y) = game.memory().character_place(slot);
            Note::HomeX.write(game.bytes_mut(), slot, x);
            Note::HomeY.write(game.bytes_mut(), slot, y);
        }
        // Platforms and switches count their steps with it.
        game.set_sprite_graphics(slot, 0);
        let state = game.memory();
        let tile = tile_of(middle(state.character_place(slot)));
        let room = self
            .dungeon(state)
            .and_then(|(_, works)| works.plan.room_at(tile));
        let home = room.map_or(0, |room| room as i64 + 1);
        Note::Home.write(game.bytes_mut(), slot, home);
        /// They wait at least so long, and up to so much longer.
        const WAIT: u8 = 40;
        const MORE: u64 = 50;
        let first = WAIT + (chance(game.memory(), slot) % MORE) as u8;
        game.set_sprite_main_delay(slot, first);
    }

    /// Runs someone for a turn. `own` does what is the quest's own, and says how
    /// they look, if not just the way they go.
    pub fn run<S: QuestScenes>(
        &'static self,
        host: &mut Host<'_, S>,
        game: &mut Game<'_>,
        (slot, number): (usize, u8),
        own: impl FnOnce(&mut Host<'_, S>, &mut Game<'_>, &Actor) -> Option<Look>,
    ) {
        let Some(kind) = self.get(number) else {
            return;
        };
        let actor = Actor {
            cast: self,
            kind,
            slot,
        };
        match kind.act {
            Act::Talk(talk) => return actor.talks(host, game, talk),
            Act::Join(partner, said) => {
                if partner.waits(host, game, slot) {
                    stage::say(game, said);
                }
                return;
            }
            _ => {}
        }
        let place = game.memory().character_place(slot);
        actor.draw(game, place);
        match kind.act {
            Act::Find(what) => return actor.is_found(host, game, what),
            Act::Ride => return actor.rides(host, game),
            Act::Pull(flag) => return actor.is_pulled(host, game, flag),
            _ => {}
        }
        if Sprite::new(game.bytes_mut(), host).sprite_return_if_inactive(slot) {
            return;
        }
        if !actor.is_met(game) {
            /// So long after the hero came in.
            const WAIT: u8 = 50;
            game.set_sprite_main_delay(slot, WAIT);
            if kind.is_strong() {
                actor.go_home(game);
            }
            return;
        }
        actor.take_blows(host, game);
        let cold = Note::Frozen.read(game.memory(), slot);
        if cold > 0 {
            if turns(game.memory()) % 2 == 0 {
                Note::Frozen.write(game.bytes_mut(), slot, cold - 1);
            }
            let mut body = Sprite::new(game.bytes_mut(), host);
            if !body.sprite_return_if_recoiling(slot) {
                body.sprite_check_damage_from_link(slot);
            }
            return;
        }
        if let Some(sent) = kind.sends {
            actor.sends(host, game, sent);
        }
        let look = match kind.act {
            Act::Own => own(host, game, &actor),
            act => actor.lives(host, game, act),
        };
        let look = look.unwrap_or_else(|| actor.strides(game));
        actor.set_look(game.bytes_mut(), look);
        // Nobody follows the hero out of their room.
        actor.stay_in_room(game, 0);
    }

    /// Whether someone can stand on a tile in the hero's room.
    fn is_free(&self, state: &GameState, place: TilePlace) -> bool {
        let look = state.land_look(place);
        look.is_some_and(|look| look.ground == Ground::Open) && self.share_room(state, place)
    }

    /// The closest place to a dot in the hero's room where something can lie
    /// for the hero to take.
    #[must_use]
    pub fn floor_near(&self, state: &GameState, (x, y): WidePlace) -> WidePlace {
        let room = self.dungeon(state).and_then(|(_, works)| {
            let room = works.plan.room_at(stage::hero_tile(state))?;
            Some(&works.plan.rooms[room])
        });
        if self.is_free(state, tile_of((x, y))) {
            return (x, y);
        }
        let places = room.into_iter().flat_map(Room::places);
        let free = places.filter(|(place, _)| self.is_free(state, *place));
        let dots = free.map(|(place, _)| stage::middle_of(place));
        let near = dots.min_by_key(|dot| (dot.0 - x).pow(2) + (dot.1 - y).pow(2));
        near.unwrap_or((x, y))
    }

    /// Where someone in the middle of the hero's room is.
    #[must_use]
    pub fn room_middle(&self, state: &GameState) -> Option<WidePlace> {
        let (_, works) = self.dungeon(state)?;
        let room = works.plan.room_at(stage::hero_tile(state))?;
        Some(middle_of(&works.plan.rooms[room]))
    }

    /// Someone fell, and leaves what their kind does.
    pub fn fall(&self, game: &mut Game<'_>, slot: usize, number: u8) -> Fall {
        let state = game.bytes_mut();
        let place = middle(state.character_place(slot));
        state.add_number(stage::facts::FELLED, 1);
        let Some(kind) = self.get(number) else {
            return Fall::Gone;
        };
        if let Some(number) = kind.leaves.and_then(|letter| self.named(letter)) {
            const WAKES: u8 = 8;
            if state.number(stage::facts::FELLED) % 2 != 0 {
                return Fall::Gone;
            }
            game.set_sprite_kind(slot, number);
            game.set_sprite_state(slot, WAKES);
            return Fall::Changed;
        }
        match kind.rank {
            Rank::Common if self.gear.is_some() => {
                let chance = chance(state, slot);
                gear::drop_prize(state, place, chance);
            }
            Rank::Known | Rank::Strong if self.gear.is_some() => {
                things::add(state, What::RedCoin, place, (0, 0));
                things::add(state, What::Heart, (place.0 + TILE_SIZE, place.1), (0, 0));
            }
            Rank::Common | Rank::Known | Rank::Strong => {}
            Rank::Ruler => return self.ruler_falls(state, kind, place),
        }
        Fall::Gone
    }

    fn ruler_falls(&self, state: &mut GameState, kind: &'static Kind, place: WidePlace) -> Fall {
        const PUFFS: [(i64, i64); 5] = [(0, 0), (-20, -12), (20, -12), (-14, 14), (14, 14)];
        for (across, down) in PUFFS {
            let place = (place.0 + across, place.1 + down);
            things::add(state, What::Puff, place, (0, 0));
        }
        // Nothing that was thrown before hurts any more.
        for (index, thing) in things::all(state) {
            if thing.what.hurts_hero() {
                things::set(state, index, None);
            }
        }
        stage::play(state, sounds::ROAR);
        state.set_flag(stage::facts::SAVE, true);
        Fall::Ruler(kind, place)
    }
}

/// What became of someone who fell.
#[derive(Clone, Copy, Debug)]
pub enum Fall {
    Gone,
    /// They turned into something else.
    Changed,
    /// A ruler fell in a place: what they leave is up to the quest.
    Ruler(&'static Kind, WidePlace),
}
