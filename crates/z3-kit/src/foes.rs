//! Everyone who is in the hero's way. A quest lists them in a [`Foes`]: how
//! they look, how strong they are and what they do. How they are shown, hit,
//! frozen and kept in their rooms is here.

use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

use z3_engine::artwork::{Depth, Image};
use z3_engine::bodies::Gait;
use z3_engine::characters::CharacterRules;
use z3_engine::fields as at;
use z3_engine::game::Game;
use z3_engine::game_state::GameState;
use z3_engine::land::{Ground, TILE_SIZE, TilePlace, WidePlace};
use z3_engine::numbers::Amount;
use z3_engine::scenes::QuestScenes;
use z3_engine::sprite::Sprite;
use z3_engine::sprite_state::{SpriteField, SpriteInitialProperties};

use crate::art;
use crate::dungeon::{Dungeons, ROOM, Room, corner};
use crate::gear::{self, Gear};
use crate::habits::{self, Area, Nature, STAGE, chance, fights, haunt_shows, haunts_now, throw};
use crate::sheet::{FLASHES, flashing, picture};
use crate::sounds;
use crate::stage::{self, Body, Host, middle_of_character as middle, tile_of, toward, turns};
use crate::things::{self, What};

/// What someone does all day.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Act {
    /// Walks around and after the hero, and throws something when in line.
    Walk(Option<What>),
    /// Runs like a crab.
    Scuttle,
    Hop,
    Fly(Option<What>),
    /// Slides across the floor when in line.
    Slide,
    /// Shoots out of its corner when in line. Nothing hurts it.
    Trap,
    /// Comes and goes, and casts spells.
    Phantom,
    /// What the quest makes of the moves in [`rulers`](crate::rulers).
    Own,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Rank {
    Common,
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

impl Size {
    /// Half of the size that the hero's weapons hit, in dots.
    #[must_use]
    pub const fn reach(self) -> i64 {
        match self {
            Self::Small => 8,
            Self::Large => 12,
            Self::Huge => 22,
            Self::Vast => 30,
        }
    }
    /// The engine's number of the box that the sword hits: 16 by 16, 32 by
    /// 40, 48 by 48 and 80 by 48 dots around someone's middle.
    const fn hit_box(self) -> u8 {
        match self {
            Self::Small => 0,
            Self::Large => 7,
            Self::Huge => 13,
            Self::Vast => 29,
        }
    }
}

/// How high above its shadow someone is, in dots.
#[derive(Clone, Copy, Debug)]
pub enum Lift {
    Ground,
    /// Up and down by `sway` around `high`, faster the lower `pace` is.
    Hover {
        high: i64,
        sway: f64,
        pace: f64,
    },
    /// So high in the middle of a leap of so many turns.
    Leap {
        turns: f64,
        high: f64,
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
    pub speed: u8,
    /// From how close it comes after the hero.
    pub sees: i64,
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
}

/// A common foe. Everyone else changes some of it.
#[must_use]
pub const fn kind(
    letter: u8,
    pictures: &'static str,
    bottom: i64,
    (health, touch): (i64, u8),
    (speed, sees): (u8, i64),
    act: Act,
) -> Kind {
    Kind {
        letter,
        pictures,
        bottom,
        health,
        touch,
        speed,
        sees,
        act,
        title: "",
        rank: Rank::Common,
        size: Size::Small,
        lift: match act {
            Act::Fly(_) => Lift::Hover {
                high: 10,
                sway: 3.0,
                pace: 7.0,
            },
            Act::Hop => Lift::Leap {
                turns: 32.0,
                high: 14.0,
            },
            _ => Lift::Ground,
        },
        shadow: !matches!(act, Act::Trap),
        guard: Guard::None,
        chill: 80,
    }
}

impl Kind {
    #[must_use]
    pub fn is_strong(&self) -> bool {
        self.rank != Rank::Common
    }
    /// Whether a room is not solved while they are there.
    fn counts(&self) -> bool {
        self.act != Act::Trap
    }
    #[must_use]
    pub const fn nature(&self) -> Nature {
        Nature {
            speed: self.speed,
            sees: self.sees,
        }
    }
    /// The order of the pictures of those who walk about.
    #[must_use]
    pub fn gait(&self) -> Option<&'static Gait> {
        match self.pictures {
            "spitter" | "boar" | "guard" => Some(&Gait::LOOKS_RIGHT),
            "penguin" => Some(&Gait::LOOKS_LEFT),
            "skeleton" | "mummy" | "cyclops" => Some(&Gait::BOTH_SIDES),
            _ => None,
        }
    }
}

// What the fields of a character mean here. The engine leaves the first ones
// alone.
const POWER: SpriteField = SpriteField::HeadDirection;
/// Turns, in twos, that someone stays frozen.
const FROZEN: SpriteField = SpriteField::AnimationClock;
/// 1 for whoever looks to the left.
pub(crate) const FACING: SpriteField = SpriteField::ScratchD;
/// Cracks in a mask, and other things to count.
pub(crate) const COUNT: SpriteField = SpriteField::ScratchB;
/// The room where someone belongs, counted from 1.
const HOME: SpriteField = SpriteField::Unknown2;

/// Someone's pictures: as they are, turned around, and frozen.
type Forms = [Body; 3];

/// Everyone a quest has. A kind's number is its place in the list.
#[derive(Debug)]
pub struct Foes {
    pub kinds: &'static [Kind],
    pub gear: &'static Gear,
    pub dungeons: &'static Dungeons,
    /// The quest's number that counts who fell.
    felled: u64,
    cast: OnceLock<HashMap<&'static str, Forms>>,
}

/// Someone who has their turn now.
#[derive(Clone, Copy, Debug)]
pub struct Foe {
    pub foes: &'static Foes,
    pub kind: &'static Kind,
    pub slot: usize,
}

impl Foe {
    /// The room where they belong.
    fn home(&self, game: &Game<'_>) -> Option<&'static Room> {
        let (_, works) = self.foes.dungeons.current(game.memory())?;
        let number = usize::from(game.sprite(self.slot).field(HOME)).checked_sub(1)?;
        works.plan.rooms.get(number)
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
        self.foes.dungeons.current(state).is_none_or(|(_, works)| {
            let hero = works.plan.room_at(stage::hero_tile(state));
            self.home(game)
                .zip(hero)
                .is_some_and(|(own, hero)| own.at == hero.at)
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

    /// The part of their health that they still have, in hundredths.
    #[must_use]
    pub fn left(&self, game: &Game<'_>) -> i64 {
        let health = Amount::CharacterHealth(self.slot as u8);
        game.memory().amount(health) * 100 / self.kind.health
    }

    fn lift(&self, game: &Game<'_>) -> i64 {
        match self.kind.lift {
            Lift::Ground => 0,
            Lift::Hover { high, sway, pace } => {
                let turn = turns(game.memory()) + self.slot as i64 * 9;
                high + ((turn as f64 / pace).sin() * sway) as i64
            }
            Lift::Leap { turns, high } => {
                let left = f64::from(game.sprite(self.slot).aux2_delay());
                ((left / turns * std::f64::consts::PI).sin() * high).max(0.0) as i64
            }
        }
    }

    /// What a blow does to them now.
    fn soften(&self, game: &Game<'_>, damage: i64, cold: bool) -> i64 {
        let stage = game.sprite(self.slot).field(STAGE);
        match self.kind.guard {
            _ if self.foes.is_masked(game.memory(), self.slot) => 0,
            Guard::Hard if !cold => damage / 2,
            Guard::HardIn(hard) if stage == hard && !cold => damage / 2,
            Guard::BareIn(bare) if stage == bare => damage * 2,
            _ if cold => damage * 2,
            _ => damage,
        }
    }

    fn draw(&self, game: &mut Game<'_>, (x, y): WidePlace) {
        let is_hidden = self.kind.act == Act::Phantom && !haunt_shows(game, self.slot);
        if is_hidden {
            return;
        }
        let sprite = game.sprite(self.slot);
        let form = match sprite.field(FROZEN) {
            1.. => 2,
            0 => usize::from(game.memory().is_turned(self.slot)),
        };
        let body = &self.foes.forms(self.kind)[form];
        let pose = usize::from(sprite.graphics()) % body.len();
        let flash = usize::from(sprite.object_priority() >> 1) % FLASHES;
        let up = self.lift(game);
        let state = game.bytes_mut();
        if self.kind.shadow {
            stage::show(state, &picture("shadow"), (x, y + 11), Depth::Characters);
        }
        let image = &body[pose][flash];
        stage::stand(state, image, (x + 8, y + self.kind.bottom - up));
    }

    /// Lets weapons hit, and works out how much each hit takes.
    fn take_blows<S: QuestScenes>(&self, host: &mut Host<'_, S>, game: &mut Game<'_>) {
        let Self { foes, kind, slot } = *self;
        let sprite = game.sprite(slot);
        let is_out_of_reach = match kind.act {
            Act::Trap => true,
            Act::Phantom => !haunts_now(game, slot),
            _ => false,
        };
        if sprite.hit_timer() != 0 || is_out_of_reach {
            return;
        }
        let cold = sprite.field(FROZEN) > 0;
        let place = middle(game.memory().character_place(slot));
        let up = self.lift(game);
        let sword = self.soften(game, foes.gear.sword(game.memory()), cold);
        game.set_sprite_field(slot, POWER, sword.clamp(0, 250) as u8);
        let place = (place.0, place.1 - up / 2);
        let blow = foes
            .gear
            .blow_at(game.bytes_mut(), place, kind.size.reach());
        let Some(blow) = blow else {
            return;
        };
        if blow.what == What::Quake && foes.is_masked(game.memory(), slot) {
            let cracks = game.sprite(slot).field(COUNT);
            game.set_sprite_field(slot, COUNT, cracks + 1);
            things::add(game.bytes_mut(), What::Puff, place, (0, 0));
        }
        let damage = self.soften(game, blow.damage, cold);
        let chills = if blow.what == What::Frost {
            kind.chill
        } else {
            0
        };
        if chills > 0 && !cold {
            game.set_sprite_field(slot, FROZEN, chills);
            game.set_sprite_velocity_x(slot, 0);
            game.set_sprite_velocity_y(slot, 0);
        }
        game.set_sprite_field(slot, POWER, damage.clamp(0, 250) as u8);
        let back = toward(blow.from, place, 32);
        let mut body = Sprite::new(game.bytes_mut(), host);
        body.sprite_give_damage(slot, 1, 0x20);
        if chills == 0 {
            game.set_sprite_recoil_x(slot, back.0 as i8 as u8);
            game.set_sprite_recoil_y(slot, back.1 as i8 as u8);
        }
        stage::play(game.bytes_mut(), sounds::HIT);
    }
}

/// The floor of a room, in dots.
fn area_of(room: &'static Room) -> Area {
    let (left, top) = corner(room.at);
    [(left, ROOM.0), (top, ROOM.1)]
        .map(|(first, tiles)| first * TILE_SIZE..(first + tiles) * TILE_SIZE)
}

/// Where someone in the middle of a room is.
fn middle_of(room: &Room) -> WidePlace {
    let (left, top) = corner(room.at);
    (
        (left * 2 + ROOM.0) * TILE_SIZE / 2 - 8,
        (top * 2 + ROOM.1) * TILE_SIZE / 2 - 8,
    )
}

/// What a quest answers the engine about its characters.
impl Foes {
    #[must_use]
    pub const fn new(
        kinds: &'static [Kind],
        gear: &'static Gear,
        dungeons: &'static Dungeons,
        felled: u64,
    ) -> Self {
        Self {
            kinds,
            gear,
            dungeons,
            felled,
            cast: OnceLock::new(),
        }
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
        self.get(number)
            .map_or_else(stage::thing, |kind| SpriteInitialProperties {
                flags4: kind.size.hit_box(),
                ..stage::enemy(kind.touch)
            })
    }

    #[must_use]
    pub fn rules(&self, number: u8) -> CharacterRules {
        let is_firm = |kind: &Kind| kind.is_strong() || kind.act == Act::Trap;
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
        i64::from(state.get_u8(at::SPRITE_HEAD_DIR + slot))
    }
}

impl Foes {
    fn forms(&self, kind: &Kind) -> &Forms {
        let cast = self.cast.get_or_init(|| {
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
        &cast[kind.pictures]
    }

    /// How many pictures a kind has.
    #[must_use]
    pub fn poses(&self, kind: &Kind) -> usize {
        self.forms(kind)[0].len()
    }

    /// Whether a mask still protects someone.
    #[must_use]
    pub fn is_masked(&self, state: &GameState, slot: usize) -> bool {
        let kind = self.get(state.get_u8(at::SPRITE_TYPE + slot));
        kind.is_some_and(|kind| match kind.guard {
            Guard::Mask(cracks) => state.get_u8(at::SPRITE_B + slot) < cracks,
            _ => false,
        })
    }

    #[must_use]
    pub fn is_frozen(&self, state: &GameState, slot: usize) -> bool {
        state.get_u8(at::SPRITE_ANIM_CLOCK + slot) > 0
    }

    /// Everyone awake whom the hero could fight, with their kind and place.
    #[must_use]
    pub fn awake(&self, state: &GameState) -> Vec<(usize, &'static Kind, WidePlace)> {
        const AWAKE: u8 = 9;
        (0..16)
            .filter(|&slot| state.get_u8(at::SPRITE_STATE + slot) == AWAKE)
            .filter_map(|slot| {
                let kind = self.get(state.get_u8(at::SPRITE_TYPE + slot))?;
                kind.counts()
                    .then(|| (slot, kind, state.character_place(slot)))
            })
            .collect()
    }

    /// The strong one who fights the hero now, and the health they have left.
    #[must_use]
    pub fn champion(&self, state: &GameState) -> Option<(&'static Kind, i64)> {
        self.dungeons.current(state)?;
        let all = self.awake(state).into_iter();
        let mut strong = all.filter(|(_, kind, _)| kind.is_strong());
        let (slot, kind, _) = strong
            .find(|(_, _, place)| self.dungeons.share_room(state, tile_of(middle(*place))))?;
        Some((kind, state.amount(Amount::CharacterHealth(slot as u8))))
    }

    /// Clears what the one before in this slot left.
    pub fn prepare(&self, game: &mut Game<'_>, slot: usize) {
        for field in [POWER, FROZEN, HOME, FACING, STAGE, COUNT] {
            game.set_sprite_field(slot, field, 0);
        }
        game.set_sprite_graphics(slot, 0);
        let state = game.memory();
        let tile = tile_of(middle(state.character_place(slot)));
        let room = self.dungeons.current(state).and_then(|(_, works)| {
            let own = works.plan.room_at(tile)?;
            works.plan.rooms.iter().position(|room| room.at == own.at)
        });
        game.set_sprite_field(slot, HOME, room.map_or(0, |room| room as u8 + 1));
        let first = 40 + (chance(game.memory(), slot) % 50) as u8;
        game.set_sprite_main_delay(slot, first);
    }

    /// Runs someone for a turn. `own` does what is the quest's own.
    pub fn run<S: QuestScenes>(
        &'static self,
        host: &mut Host<'_, S>,
        game: &mut Game<'_>,
        (slot, number): (usize, u8),
        own: impl FnOnce(&mut Host<'_, S>, &mut Game<'_>, &Foe),
    ) {
        let Some(kind) = self.get(number) else {
            return;
        };
        let foe = Foe {
            foes: self,
            kind,
            slot,
        };
        let place = game.memory().character_place(slot);
        foe.draw(game, place);
        if Sprite::new(game.bytes_mut(), host).sprite_return_if_inactive(slot) {
            return;
        }
        if !foe.is_met(game) {
            game.set_sprite_main_delay(slot, 50);
            if kind.is_strong() {
                foe.go_home(game);
            }
            return;
        }
        foe.take_blows(host, game);
        let cold = game.sprite(slot).field(FROZEN);
        if cold > 0 {
            if turns(game.memory()) % 2 == 0 {
                game.set_sprite_field(slot, FROZEN, cold - 1);
            }
            let mut body = Sprite::new(game.bytes_mut(), host);
            if !body.sprite_return_if_recoiling(slot) {
                body.sprite_check_damage_from_link(slot);
            }
            return;
        }
        let nature = kind.nature();
        let area = foe.area(game);
        let area = area.as_ref();
        match kind.act {
            Act::Walk(throws) => {
                habits::prowl(host, game, slot, nature);
                if let Some(what) = throws {
                    throw(game, slot, what, 100);
                }
            }
            Act::Scuttle => {
                habits::scuttle(host, game, slot);
                let step = (turns(game.memory()) / 6 % 2) as u8;
                game.set_sprite_graphics(slot, step);
            }
            Act::Hop => habits::hop(host, game, slot, nature),
            Act::Fly(throws) => {
                if fights(host, game, slot) {
                    habits::fly(host, game, slot, (nature, area));
                    if let Some(what) = throws {
                        throw(game, slot, what, 170);
                    }
                }
            }
            Act::Slide => habits::slide(host, game, slot, nature),
            Act::Trap => habits::dart(host, game, slot, (nature, area)),
            Act::Phantom => {
                habits::haunt(host, game, slot, |state, place| self.is_free(state, place));
            }
            Act::Own => own(host, game, &foe),
        }
        // Nobody follows the hero out of their room.
        foe.stay_in_room(game, 0);
    }

    /// Whether someone can stand on a tile in the hero's room.
    fn is_free(&self, state: &GameState, place: TilePlace) -> bool {
        let look = state.land_look(place);
        look.is_some_and(|look| look.ground == Ground::Open)
            && self.dungeons.share_room(state, place)
    }

    /// Where someone in the middle of the hero's room is.
    #[must_use]
    pub fn room_middle(&self, state: &GameState) -> Option<WidePlace> {
        let (_, works) = self.dungeons.current(state)?;
        let room = works.plan.room_at(stage::hero_tile(state))?;
        Some(middle_of(room))
    }

    /// Someone fell. Returns where, and the number of the dungeon, if it was
    /// its ruler: what they leave is up to the quest.
    pub fn fall(&self, game: &mut Game<'_>, slot: usize, number: u8) -> Option<(usize, WidePlace)> {
        let state = game.bytes_mut();
        let place = middle(state.character_place(slot));
        state.add_number(self.felled, 1);
        match self.get(number)?.rank {
            Rank::Common => {
                let chance = chance(state, slot);
                gear::drop_prize(state, place, chance);
                return None;
            }
            Rank::Strong => {
                things::add(state, What::RedCoin, place, (0, 0));
                things::add(state, What::Heart, (place.0 + 16, place.1), (0, 0));
                return None;
            }
            Rank::Ruler => {}
        }
        let (dungeon, _) = self.dungeons.current(state)?;
        for (across, down) in [(0, 0), (-20, -12), (20, -12), (-14, 14), (14, 14)] {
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
        Some((dungeon, place))
    }
}
