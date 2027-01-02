//! Plays a whole [`Adventure`] by itself: plans ways with every weapon that the
//! hero has, fights whoever is met, buys what is of use and searches each
//! dungeon to its end.

use z3_engine::game_state::GameState;
use z3_engine::overworld::land::{Ground, TILE_SIZE, TilePlace, WidePlace};
use z3_engine::state::numbers::Amount;

use crate::adventure::{Adventure, Below, Doors};
use crate::dungeon::{self, ROOM, Role, Room, Works, corner, fact};
use crate::gear::{Field, Gear};
use crate::pilot::{self, A, B, DOWN, L, LEFT, RIGHT, UP, WAYS, Ways, X, Y};
use crate::places;
use crate::stage::{self, facts, middle_of_character, tile_of};
use crate::things::{self, What};
use crate::wilds::Wilds;

#[derive(Debug)]
pub struct Guide {
    pub adventure: &'static Adventure,
}

/// What the hero does to go on over a tile.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Step {
    Walk,
    /// Pushes a door open.
    Push,
    Use(u8),
}

/// The hero drinks with fewer hearts than two of five, and looks for more with
/// fewer than two of three.
const LOW: (i64, i64) = (2, 5);
const HURT: (i64, i64) = (2, 3);

/// Half a tile, in dots.
const HALF: i64 = TILE_SIZE / 2;

/// How close someone must be for what the hero does, in dots.
mod near {
    /// To matter outdoors at all.
    pub const OUTDOORS: i64 = 48;
    /// For a blow with the hammer.
    pub const HAMMER: i64 = 52;
    /// For frost, if they are strong.
    pub const FROST: i64 = 90;
    /// Closer than this, the sword is better than a bolt.
    pub const SWORD: i64 = 26;
    /// To fight them over a pit, and at all.
    pub const CROSSING: i64 = 40;
    pub const FIGHT: i64 = 44;
}

/// Whether something is less than a part of a whole.
const fn is_below(amount: i64, (part, of): (i64, i64), whole: i64) -> bool {
    amount * of < whole * part
}

/// Something to do in a dungeon.
#[derive(Clone, Copy, Debug)]
enum Goal {
    Visit,
    Open((i64, i64)),
    Light((i64, i64)),
}

const fn toward((across, down): (i64, i64)) -> u16 {
    match (across, down) {
        (_, down) if down < 0 => UP,
        (_, down) if down > 0 => DOWN,
        (across, _) if across < 0 => LEFT,
        _ => RIGHT,
    }
}

/// Presses for a moment, again and again.
const fn tap(button: u16, turn: u64) -> u16 {
    const AGAIN: u64 = 8;
    if turn % AGAIN < 2 { button } else { 0 }
}

/// The buttons to the middle of the hero's tile, but only across the way that
/// they are about to look.
fn line_up(state: &GameState, here: TilePlace, way: (i64, i64), turn: u64) -> u16 {
    let across = if way.0 == 0 { LEFT | RIGHT } else { UP | DOWN };
    pilot::step_to(state, here, turn) & across
}

/// Now and then, the number of a place from where to lure someone.
const fn lures(turn: u64) -> Option<usize> {
    /// It takes so many turns, one time of six. The places are far from each
    /// other.
    const WHILE: u64 = 100;
    const TIMES: u64 = 6;
    const APART: usize = 7;
    let time = turn / WHILE;
    if time % TIMES == TIMES - 1 {
        Some(time as usize * APART)
    } else {
        None
    }
}

impl Guide {
    fn gear(&self) -> &'static Gear {
        self.adventure.cast.gear.expect("the hero has weapons")
    }
    fn below(&self) -> Below {
        self.adventure.below.expect("there are dungeons")
    }
    fn field(&self, state: &GameState) -> Field<'static> {
        self.adventure.field(state).expect("the hero has weapons")
    }

    /// How the hero comes over a tile, if at all.
    fn step_over(&self, state: &GameState, place: TilePlace) -> Option<Step> {
        let (tile, look) = (state.land_tile(place)?, state.land_look(place)?);
        let with = |what: What| self.gear().sending(state, what).map(Step::Use);
        let field = self.field(state);
        if field.water.contains(&tile) {
            return with(What::Frost);
        }
        if look.ground == Ground::Wall && field.burns.iter().any(|fuel| fuel.tile == tile) {
            return with(What::Bolt);
        }
        if let Some((number, works)) = field.dungeon {
            let tiles = &works.tiles;
            if tile == tiles.cracked {
                return with(What::Quake);
            }
            if tile == tiles.locked {
                return (state.number(fact::keys(number)) > 0).then_some(Step::Push);
            }
            if tile == tiles.great {
                return state.flag(fact::great_key(number)).then_some(Step::Push);
            }
            if tile == tiles.light {
                return state.flag(fact::fell(number)).then_some(Step::Walk);
            }
        }
        matches!(
            look.ground,
            Ground::Open | Ground::TallGrass | Ground::Bush | Ground::Soft
        )
        .then_some(Step::Walk)
    }

    /// The ways from here. Those over what has to be opened first are longer.
    #[must_use]
    pub fn ways(&self, state: &GameState) -> Ways {
        /// As long as so many steps.
        const OPENING: i64 = 5;
        let bounds = self.field(state).land.bounds();
        let size = bounds.map_or((0, 0), |[columns, rows]| (columns.end, rows.end));
        Ways::new(state, size, |place| {
            let step = self.step_over(state, place)?;
            Some(if step == Step::Walk { 1 } else { OPENING })
        })
    }

    /// Turns the hero one way, takes a weapon and uses it.
    fn use_weapon(&self, state: &GameState, weapon: u8, way: (i64, i64), turn: u64) -> u16 {
        let gear = self.gear();
        if gear.chosen(state) != Some(weapon) {
            return tap(X, turn);
        }
        if stage::facing(state) != way {
            return toward(way);
        }
        if state.clock(gear.numbers.busy) > 0 {
            return 0;
        }
        tap(Y, turn)
    }

    fn go(&self, state: &GameState, ways: &Ways, goal: TilePlace, turn: u64) -> u16 {
        if goal == ways.from {
            return pilot::step_to(state, goal, turn);
        }
        let next = ways.first_step(goal);
        let way = (next.0 - ways.from.0, next.1 - ways.from.1);
        let step = self.step_over(state, next);
        if !matches!(step, Some(Step::Use(_) | Step::Push)) {
            return pilot::step_to(state, next, turn);
        }
        // First to the middle of the tile, to hit the right one.
        match (line_up(state, ways.from, way, turn), step) {
            (0, Some(Step::Use(weapon))) => self.use_weapon(state, weapon, way, turn),
            (0, _) => toward(way),
            (aside, _) => aside,
        }
    }

    /// The buttons to press now to win.
    #[must_use]
    pub fn buttons(&self, state: &GameState, turn: u64) -> u16 {
        if let Some(buttons) = pilot::read_on(state, turn) {
            return buttons;
        }
        let potions = state.number(self.gear().numbers.potions);
        let hearts = state.amount(Amount::MaxHealth);
        let low = is_below(state.amount(Amount::Health), LOW, hearts);
        if low && potions > 0 {
            return tap(L, turn);
        }
        if let Some(buttons) = dodge(state) {
            return buttons;
        }
        if let Some(wilds) = self.adventure.wilds(state)
            && self.below().dungeons.current(state).is_none()
        {
            return self.trek(state, wilds, turn);
        }
        let ways = self.ways(state);
        if let Some(buttons) = self.fight(state, &ways, turn) {
            return buttons;
        }
        if let Some(place) = find(state, &ways) {
            return self.go(state, &ways, place, turn);
        }
        match self.below().dungeons.current(state) {
            Some(dungeon) => self.explore(state, &ways, dungeon, turn),
            None => self.travel(state, &ways, turn),
        }
    }

    /// Over an endless land to what is below it, one after the other.
    fn trek(&self, state: &GameState, wilds: &Wilds, turn: u64) -> u16 {
        /// Dots to someone who has to be fought.
        const CLOSE: i64 = 40;
        /// Turns to fight, out of so many.
        const FIGHTING: u64 = 300;
        const WHILE: u64 = 400;
        let (x, y) = state.hero_place();
        let mut near = self.adventure.cast.awake(state);
        near.retain(|(_, _, place)| (place.0 - x).abs().max((place.1 - y).abs()) < CLOSE);
        let is_swimming = state.hero().in_deep_water != 0;
        // Someone may be behind a tree, so the hero goes on after a while.
        let fights = turn % WHILE < FIGHTING && !is_swimming;
        if let Some((_, _, place)) = near.first().filter(|_| fights) {
            return pilot::fight(state, *place, turn);
        }
        let here = stage::hero_tile(state);
        let unknown = |place: &places::Place| !places::was_below(state, place.plot);
        let goal = wilds.nearest_below(here, unknown);
        match goal.and_then(|place| place.door()) {
            Some(door) => pilot::travel(state, door, turn),
            None => pilot::roam(state, turn),
        }
    }

    fn travel(&self, state: &GameState, ways: &Ways, turn: u64) -> u16 {
        if state.flag(facts::WON) {
            return 0;
        }
        let coins = state.amount(Amount::Money);
        let errands = (self.adventure.errands)(state);
        if let Some(errand) = errands.iter().find(|errand| coins >= errand.price) {
            if errand.place != ways.from {
                return self.go(state, ways, errand.place, turn);
            }
            let aside = pilot::step_to(state, errand.place, turn) & (LEFT | RIGHT);
            return if aside != 0 {
                aside
            } else if stage::facing(state) != errand.way {
                toward(errand.way)
            } else {
                tap(A, turn)
            };
        }
        let Doors::Listed(doors) = self.below().doors else {
            return 0;
        };
        // The first dungeon whose ruler is left, or else the last.
        let last = doors.len() - 1;
        let next = (0..last).find(|&number| !state.flag(fact::fell(number)));
        let door = doors[next.unwrap_or(last)].tiles[0];
        if ways.far(door).is_none() {
            return 0;
        }
        self.go(state, ways, door, turn)
    }

    fn fight(&self, state: &GameState, ways: &Ways, turn: u64) -> Option<u16> {
        const SOME_MAGIC: i64 = 3;
        const MUCH_MAGIC: i64 = 12;
        let (gear, cast, dungeons) = (self.gear(), self.adventure.cast, self.below().dungeons);
        let (x, y) = stage::middle(state);
        let outdoors = dungeons.current(state).is_none();
        let far = |(other_x, other_y): WidePlace| {
            (other_x + HALF - x).abs().max((other_y + HALF - y).abs())
        };
        let mut near = cast.awake(state);
        near.retain(|&(_, _, place)| {
            dungeons.share_room(state, tile_of(middle_of_character(place)))
                && (!outdoors || far(place) < near::OUTDOORS)
        });
        let &(slot, kind, place) = near.iter().min_by_key(|(_, _, place)| far(*place))?;
        let (across, down) = (place.0 + HALF - x, place.1 + HALF - y);
        let magic = state.amount(Amount::Magic);
        let way = if across.abs() > down.abs() {
            (across.signum(), 0)
        } else {
            (0, down.signum())
        };
        if cast.is_masked(state, slot)
            && let Some(hammer) = gear.sending(state, What::Quake)
        {
            let cost = gear.weapons[usize::from(hammer)].cost;
            if far(place) < near::HAMMER && magic >= cost {
                return Some(self.use_weapon(state, hammer, way, turn));
            }
            if magic < cost {
                // Out of its way until there is magic again.
                return Some(toward((-way.0, -way.1)) | toward((way.1, way.0)));
            }
        }
        let in_line = across.abs().min(down.abs()) < kind.size.reach() + 2;
        let shoots = if cast.is_frozen(state, slot) || !in_line || magic < SOME_MAGIC {
            None
        } else if kind.is_strong()
            && far(place) < near::FROST
            && gear.sending(state, What::Frost).is_some()
        {
            gear.sending(state, What::Frost)
        } else if far(place) > near::SWORD && magic > MUCH_MAGIC {
            gear.sending(state, What::Bolt)
        } else {
            None
        };
        if let Some(weapon) = shoots {
            return Some(self.use_weapon(state, weapon, way, turn));
        }
        let tile = tile_of(middle_of_character(place));
        if ways.far(tile).is_none() && far(place) > near::CROSSING {
            // Over a pit or water: they come by themselves.
            return self.wait_for(state, ways, tile, turn);
        }
        if far(place) > near::FIGHT {
            return Some(self.go(state, ways, tile, turn));
        }
        // Someone common may be stuck behind a corner.
        if !kind.is_strong() && lures(turn).is_some() {
            return self.wait_for(state, ways, tile, turn);
        }
        // The near edge of someone large is what counts.
        let edge = kind.size.reach() - HALF;
        let closest = |from: i64, to: i64| to + (from - to).clamp(-edge, edge);
        let place = (closest(x - HALF, place.0), closest(y - HALF, place.1));
        let buttons = pilot::fight(state, place, turn);
        // Around a pillar between the two.
        let to = [
            (UP, (0, -1)),
            (DOWN, (0, 1)),
            (LEFT, (-1, 0)),
            (RIGHT, (1, 0)),
        ];
        let to = to.iter().find(|(button, _)| buttons & button != 0);
        let is_blocked = to.is_some_and(|(_, way)| {
            let next = (ways.from.0 + way.0, ways.from.1 + way.1);
            self.step_over(state, next) != Some(Step::Walk)
        });
        let around = is_blocked && tile != ways.from && ways.far(tile).is_some();
        Some(if around {
            self.go(state, ways, tile, turn)
        } else {
            buttons
        })
    }

    /// Goes as close as possible to a place out of reach in a dungeon. Whoever
    /// is there may be stuck on their way here, so now and then the hero lures
    /// them from somewhere else.
    fn wait_for(
        &self,
        state: &GameState,
        ways: &Ways,
        (column, row): TilePlace,
        turn: u64,
    ) -> Option<u16> {
        /// Steps to somewhere else, and turns from one blow to the next.
        const FARTHEST: i64 = 40;
        const AGAIN: u64 = 14;
        let (_, works) = self.below().dungeons.current(state)?;
        let room = works.plan.room_at(ways.from)?;
        let near = works.plan.rooms[room].places();
        let near = near.filter_map(|(place, _)| Some((place, ways.far(place)?)));
        let mut near: Vec<_> = near.filter(|(_, far)| *far < FARTHEST).collect();
        near.sort_by_key(|((x, y), far)| ((x - column).abs() + (y - row).abs(), *far, *x, *y));
        let &(goal, _) = near.get(lures(turn).unwrap_or(0) % near.len().max(1))?;
        if goal == ways.from {
            return Some(if turn % AGAIN < 2 { B } else { 0 });
        }
        Some(self.go(state, ways, goal, turn))
    }

    /// Finds the next thing to do in a dungeon.
    fn explore(
        &self,
        state: &GameState,
        ways: &Ways,
        (number, works): (usize, &Works),
        turn: u64,
    ) -> u16 {
        /// Steps that count more than all others.
        const LAST: i64 = 1000;
        /// A brazier is as far as so many more.
        const LIGHTING: i64 = 4;
        let bow = self.gear().sending(state, What::Bolt);
        let mut goals: Vec<(i64, TilePlace, Goal)> = Vec::new();
        let mut add = |place: TilePlace, goal: Goal, more: i64| {
            if let Some(far) = ways.far(place) {
                goals.push((far + more, place, goal));
            }
        };
        for (room, plan) in works.plan.rooms.iter().enumerate() {
            if let Some(chest) = plan.chest()
                && state.land_tile(chest) == Some(works.tiles.chest)
            {
                for way in WAYS {
                    add((chest.0 - way.0, chest.1 - way.1), Goal::Open(way), 0);
                }
            }
            let land = dungeon::land_of(number);
            if plan.chest() == Some(ways.from) && dungeon::is_solved(state, land, works, room) {
                // A chest only appears where nobody stands.
                for way in WAYS {
                    add((ways.from.0 + way.0, ways.from.1 + way.1), Goal::Visit, 0);
                }
            }
            for (place, letter) in plan.places() {
                if letter == b'x' && state.land_tile(place) == Some(works.tiles.plate) {
                    add(place, Goal::Visit, 0);
                }
            }
            if bow.is_some() {
                for (place, way) in shots(state, (number, works), room) {
                    add(place, Goal::Light(way), LIGHTING);
                }
            }
            if let Some((place, more)) = self.visit(state, ways, (number, works), room, turn) {
                add(place, Goal::Visit, more);
            }
        }
        // Out of a cave, once it holds nothing more.
        if works.plan.rooms.iter().all(|room| room.role != Role::Ruler) {
            let (column, row) = works.plan.doorway();
            add((column, row + 2), Goal::Visit, LAST);
        }
        if state.flag(fact::fell(number)) {
            let mut all = works.plan.rooms.iter().flat_map(Room::places);
            let light = Some(works.tiles.light);
            if let Some((place, _)) = all.find(|(place, _)| state.land_tile(*place) == light) {
                add(place, Goal::Visit, LAST);
            }
        }
        goals.sort_by_key(|&(far, place, _)| (far, place));
        let Some(&(_, place, goal)) = goals.first() else {
            return 0;
        };
        if place != ways.from {
            return self.go(state, ways, place, turn);
        }
        let aside = pilot::step_to(state, place, turn);
        match (goal, bow) {
            (Goal::Open(way), _) => match line_up(state, place, way, turn) {
                0 => toward(way) | tap(A, turn),
                aside => aside,
            },
            // How far away it is does not matter, only the line.
            (Goal::Light(way), Some(bow)) => match line_up(state, place, way, turn) {
                0 => self.use_weapon(state, bow, way, turn),
                aside => aside,
            },
            _ => aside,
        }
    }

    /// Where to go in a room that was not seen or has someone to fight, and
    /// how much later than others.
    fn visit(
        &self,
        state: &GameState,
        ways: &Ways,
        (number, works): (usize, &Works),
        room: usize,
        turn: u64,
    ) -> Option<(TilePlace, i64)> {
        let land = dungeon::land_of(number);
        let is_here = works.plan.room_at(ways.from) == Some(room);
        let seen = is_here || state.flag(fact::seen(number, room));
        if seen && !dungeon::has_foes(state, land, works, room) {
            return None;
        }
        let plan = &works.plan.rooms[room];
        let has_ruler = plan.role == Role::Ruler;
        // Whoever is left may be anywhere, so look into the corners too.
        const WHILE: u64 = 200;
        const CORNERS: [(i64, i64); 5] = [(1, 1), (12, 8), (12, 1), (1, 8), (6, 5)];
        let (cell, (across, down)) = if is_here {
            let part = (turn / WHILE) as usize;
            let cells = &plan.cells;
            let (round, corner) = (part / CORNERS.len(), part % CORNERS.len());
            (cells[round % cells.len()], CORNERS[corner])
        } else {
            (plan.cells[0], (ROOM.0 / 2 - 1, ROOM.1 / 2))
        };
        let (left, top) = corner(cell);
        let places = plan.places().map(|(place, _)| place);
        let place = places
            .filter(|place| ways.far(*place).is_some())
            .min_by_key(|(x, y)| (x - left - across).abs() + (y - top - down).abs())?;
        /// In steps, as if it were so much farther.
        const HERE: i64 = -100;
        const ELSEWHERE: i64 = 10;
        const RULER: i64 = 500;
        let more = match (is_here, has_ruler) {
            (true, _) => HERE,
            // The ruler comes last.
            (_, true) => RULER,
            _ => ELSEWHERE,
        };
        Some((place, more))
    }
}

/// Something to pick up that is worth the way.
fn find(state: &GameState, ways: &Ways) -> Option<TilePlace> {
    /// Steps.
    const WORTH_IT: i64 = 30;
    let hearts = state.amount(Amount::MaxHealth);
    let hurt = is_below(state.amount(Amount::Health), HURT, hearts);
    let wants =
        |what: What| matches!(what, What::BigHeart | What::Shard) || hurt && what == What::Heart;
    let finds = things::all(state).into_iter();
    finds
        .filter(|(_, thing)| wants(thing.what))
        .map(|(_, thing)| tile_of(thing.dot()))
        .filter(|place| ways.far(*place).is_some_and(|far| far < WORTH_IT))
        .min_by_key(|place| ways.far(*place))
}

/// Steps out of the way of what flies at the hero.
fn dodge(state: &GameState) -> Option<u16> {
    const NEAR: i64 = 38;
    const MISSES_BY: f64 = 15.0;
    let (x, y) = stage::middle(state);
    things::all(state).into_iter().find_map(|(_, thing)| {
        let (from, speed) = (thing.dot(), thing.speed);
        let to = (x - from.0, y - from.1);
        let comes = to.0 * speed.0 + to.1 * speed.1 > 0;
        if !thing.what.hurts_hero() || !comes || to.0.abs().max(to.1.abs()) > NEAR {
            return None;
        }
        // On which side of its way the hero is, and how far from it.
        let side = to.0 * speed.1 - to.1 * speed.0;
        let long = (speed.0 as f64).hypot(speed.1 as f64);
        if side.abs() as f64 / long > MISSES_BY {
            return None;
        }
        let away = if side >= 0 {
            (speed.1, -speed.0)
        } else {
            (-speed.1, speed.0)
        };
        Some(if away.0.abs() > away.1.abs() {
            toward((away.0, 0))
        } else {
            toward((0, away.1))
        })
    })
}

/// Places in line with a cold brazier, and the way to shoot from there.
fn shots(
    state: &GameState,
    (number, works): (usize, &Works),
    room: usize,
) -> Vec<(TilePlace, (i64, i64))> {
    const FAR: i64 = 9;
    let field = Field::of_dungeon(number, works);
    let is_cold = |place: TilePlace| state.land_tile(place) == Some(works.tiles.cold);
    let is_free =
        |place: TilePlace| works.plan.rooms[room].has(place) && !field.stops(state, place);
    let mut shots = Vec::new();
    for (brazier, _) in works.plan.rooms[room]
        .places()
        .filter(|(place, _)| is_cold(*place))
    {
        for way in WAYS {
            let line = (1..=FAR).map(|away| (brazier.0 - way.0 * away, brazier.1 - way.1 * away));
            let free = line.take_while(|place| is_free(*place));
            shots.extend(free.map(|place| (place, way)));
        }
    }
    shots
}
