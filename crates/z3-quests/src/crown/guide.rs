//! Plays the adventure by itself: plans a way with everything the hero has,
//! and fights whoever is met.

use z3_engine::fields as at;
use z3_engine::game_state::GameState;
use z3_engine::land::{Ground, TilePlace, WidePlace};
use z3_engine::numbers::Amount;

use super::hero::GEAR;
use super::{dungeon, fact, foes, hero, world};
use z3_kit::dungeon::{self as works, ROOM, Room, Works, fact as kept};
use z3_kit::grid::Grid;
use z3_kit::pilot::{self, A, B, DOWN, LEFT, RIGHT, UP, Ways};
use z3_kit::stage::{self, facts, hero_tile, tile_of};
use z3_kit::things::{self, What};

const Y: u16 = 0x2;
const X: u16 = 0x200;
const L: u16 = 0x400;

const WAYS: [(i64, i64); 4] = [(0, 1), (0, -1), (1, 0), (-1, 0)];

/// What the hero does to go on over a tile.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Step {
    Walk,
    /// Pushes a door open.
    Push,
    Use(u8),
}

/// How the hero comes over a tile, if at all.
fn step_over(state: &GameState, place: TilePlace) -> Option<Step> {
    let (tile, look) = (state.land_tile(place)?, state.land_look(place)?);
    let with = |weapon: u8| GEAR.has(state, weapon).then_some(Step::Use(weapon));
    if let Some((number, works)) = dungeon::current(state) {
        let tiles = &works.tiles;
        if tiles.water.contains(&tile) {
            return with(hero::FROST_STAR);
        }
        if tile == tiles.cracked {
            return with(hero::QUAKE_HAMMER);
        }
        if tile == tiles.locked {
            return (state.number(kept::keys(number)) > 0).then_some(Step::Push);
        }
        if tile == tiles.great {
            return state.flag(kept::great_key(number)).then_some(Step::Push);
        }
        if tile == tiles.light {
            return state.flag(kept::fell(number)).then_some(Step::Walk);
        }
    } else {
        let tiles = &world::ISLAND.tiles;
        if tiles.water.contains(&tile) {
            return with(hero::FROST_STAR);
        }
        if tile == tiles.thorn {
            return with(hero::SUN_BOW);
        }
    }
    matches!(
        look.ground,
        Ground::Open | Ground::TallGrass | Ground::Bush | Ground::Soft
    )
    .then_some(Step::Walk)
}

/// The ways from here. Those over what has to be opened first are longer.
pub fn ways(state: &GameState) -> Ways {
    Ways::new(state, grid(state).size, |place| {
        let step = step_over(state, place)?;
        Some(if step == Step::Walk { 1 } else { 5 })
    })
}

fn grid(state: &GameState) -> &'static Grid {
    dungeon::current(state).map_or(&world::ISLAND.grid, |(_, works)| &works.grid)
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
    if turn % 8 < 2 { button } else { 0 }
}

/// Turns the hero one way, takes a weapon and uses it.
fn use_weapon(state: &GameState, weapon: u8, way: (i64, i64), turn: u64) -> u16 {
    if GEAR.chosen(state) != Some(weapon) {
        return tap(X, turn);
    }
    if stage::facing(state) != way {
        return toward(way);
    }
    if state.clock(fact::BUSY) > 0 {
        return 0;
    }
    tap(Y, turn)
}

fn go(state: &GameState, ways: &Ways, goal: TilePlace, turn: u64) -> u16 {
    if goal == ways.from {
        return pilot::step_to(state, goal, turn);
    }
    let next = ways.first_step(goal);
    let way = (next.0 - ways.from.0, next.1 - ways.from.1);
    match step_over(state, next) {
        Some(Step::Use(weapon)) => {
            // First to the middle of the tile, to hit the right one.
            let aside = pilot::step_to(state, ways.from, turn);
            let across = if way.0 == 0 { LEFT | RIGHT } else { UP | DOWN };
            if aside & across != 0 {
                return aside & across;
            }
            use_weapon(state, weapon, way, turn)
        }
        Some(Step::Push) => {
            let aside = pilot::step_to(state, ways.from, turn);
            let across = if way.0 == 0 { LEFT | RIGHT } else { UP | DOWN };
            if aside & across != 0 {
                aside & across
            } else {
                toward(way)
            }
        }
        _ => pilot::step_to(state, next, turn),
    }
}

/// The buttons to press now to win.
#[must_use]
pub fn autopilot(state: &GameState, turn: u64) -> u16 {
    if let Some(buttons) = pilot::read_on(state, turn) {
        return buttons;
    }
    let hearts = state.amount(Amount::MaxHealth);
    let low = state.amount(Amount::Health) * 5 < hearts * 2;
    if low && state.number(fact::POTIONS) > 0 {
        return tap(L, turn);
    }
    if let Some(buttons) = dodge(state) {
        return buttons;
    }
    let ways = ways(state);
    if let Some(buttons) = fight(state, &ways, turn) {
        return buttons;
    }
    let hurt = state.amount(Amount::Health) * 3 < hearts * 2;
    let wants =
        |what: What| matches!(what, What::BigHeart | What::Shard) || hurt && what == What::Heart;
    let finds = things::all(state).into_iter();
    let find = finds
        .filter(|(_, thing)| wants(thing.what))
        .map(|(_, thing)| tile_of(thing.dot()))
        .filter(|place| ways.far(*place).is_some_and(|far| far < 30))
        .min_by_key(|place| ways.far(*place));
    if let Some(place) = find {
        return go(state, &ways, place, turn);
    }
    match dungeon::current(state) {
        Some((number, works)) => explore(state, &ways, (number, works), turn),
        None => travel(state, &ways, turn),
    }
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

/// Something worth its coins in the village: where to stand, and what to do.
fn errand(state: &GameState) -> Option<(TilePlace, (i64, i64))> {
    let coins = state.amount(Amount::Money);
    world::errands(state)
        .into_iter()
        .find(|(price, ..)| coins >= *price)
        .map(|(_, place, way)| (place, way))
}

fn travel(state: &GameState, ways: &Ways, turn: u64) -> u16 {
    if state.flag(facts::WON) {
        return 0;
    }
    if let Some((place, way)) = errand(state) {
        if place != ways.from {
            return go(state, ways, place, turn);
        }
        let aside = pilot::step_to(state, place, turn) & (LEFT | RIGHT);
        if aside != 0 {
            return aside;
        }
        if stage::facing(state) != way {
            return toward(way);
        }
        return tap(A, turn);
    }
    let next = (0..2).find(|&number| !state.flag(kept::fell(number)));
    let door = world::door(next.unwrap_or(2));
    if ways.far(door).is_none() {
        return 0;
    }
    go(state, ways, door, turn)
}

/// Everyone awake whom the hero could fight, with their kind and place.
fn present(state: &GameState) -> Vec<(usize, u8, WidePlace)> {
    (0..16)
        .filter(|&slot| state.get_u8(at::SPRITE_STATE + slot) == 9)
        .map(|slot| {
            let kind = state.get_u8(at::SPRITE_TYPE + slot);
            (slot, kind, state.character_place(slot))
        })
        .filter(|(_, kind, _)| foes::counts(*kind))
        .collect()
}

fn same_room(state: &GameState, place: WidePlace) -> bool {
    dungeon::current(state).is_none_or(|(_, works)| {
        let own = works.plan.room_at(tile_of((place.0 + 8, place.1 + 8)));
        let hero = works.plan.room_at(hero_tile(state));
        own.zip(hero).is_some_and(|(own, hero)| own.at == hero.at)
    })
}

fn fight(state: &GameState, ways: &Ways, turn: u64) -> Option<u16> {
    let (x, y) = stage::middle(state);
    let outdoors = dungeon::current(state).is_none();
    let far = |(other_x, other_y): WidePlace| (other_x + 8 - x).abs().max((other_y + 8 - y).abs());
    let mut foes = present(state);
    foes.retain(|&(_, _, place)| same_room(state, place) && (!outdoors || far(place) < 48));
    let &(slot, kind, place) = foes.iter().min_by_key(|(_, _, place)| far(*place))?;
    let (across, down) = (place.0 + 8 - x, place.1 + 8 - y);
    let magic = state.amount(Amount::Magic);
    let way = if across.abs() > down.abs() {
        (across.signum(), 0)
    } else {
        (0, down.signum())
    };
    let in_line = across.abs().min(down.abs()) < foes::size(kind) + 2;
    if foes::is_masked(state, slot, kind) && GEAR.has(state, hero::QUAKE_HAMMER) {
        if far(place) < 52 && magic >= 8 {
            return Some(use_weapon(state, hero::QUAKE_HAMMER, way, turn));
        }
        if magic < 8 {
            // Out of its way until there is magic again.
            return Some(toward((-way.0, -way.1)) | toward((way.1, way.0)));
        }
    }
    let frozen = foes::is_frozen(state, slot);
    let shoots = if frozen || !in_line || magic < 3 {
        None
    } else if GEAR.has(state, hero::FROST_STAR) && foes::is_strong(kind) && far(place) < 90 {
        Some(hero::FROST_STAR)
    } else if GEAR.has(state, hero::SUN_BOW) && far(place) > 26 && magic > 12 {
        Some(hero::SUN_BOW)
    } else {
        None
    };
    if let Some(weapon) = shoots {
        return Some(use_weapon(state, weapon, way, turn));
    }
    let tile = tile_of((place.0 + 8, place.1 + 8));
    if ways.far(tile).is_none() && far(place) > 40 {
        // Over a pit or water: they come by themselves.
        return if outdoors {
            None
        } else {
            wait_for(state, ways, tile, turn)
        };
    }
    if far(place) > 44 {
        return Some(go(state, ways, tile, turn));
    }
    // The near edge of someone large is what counts.
    let edge = foes::size(kind) - 8;
    let near = |from: i64, to: i64| to + (from - to).clamp(-edge, edge);
    let place = (near(x - 8, place.0), near(y - 8, place.1));
    Some(pilot::fight(state, place, turn))
}

/// Goes as close as possible to a place out of reach.
fn wait_for(state: &GameState, ways: &Ways, (column, row): TilePlace, turn: u64) -> Option<u16> {
    let (_, works) = dungeon::current(state)?;
    let room = works.plan.room_at(ways.from)?;
    let near = works::places(room).filter_map(|(place, _)| Some((place, ways.far(place)?)));
    let (goal, _) = near
        .filter(|(_, far)| *far < 40)
        .min_by_key(|((x, y), far)| ((x - column).abs() + (y - row).abs(), *far, *x, *y))?;
    if goal == ways.from {
        return Some(if turn % 14 < 2 { B } else { 0 });
    }
    Some(go(state, ways, goal, turn))
}

/// Finds the next thing to do in a dungeon.
fn explore(state: &GameState, ways: &Ways, (number, works): (usize, &Works), turn: u64) -> u16 {
    let land = number as u64 + 1;
    let mut goals: Vec<(i64, TilePlace, Goal)> = Vec::new();
    let mut add = |place: TilePlace, goal: Goal, more: i64| {
        if let Some(far) = ways.far(place) {
            goals.push((far + more, place, goal));
        }
    };
    let done = state.flag(kept::fell(number));
    for room in works.plan.rooms {
        if let Some(chest) = works::chest_of(room)
            && state.land_tile(chest) == Some(works.tiles.chest)
        {
            for way in WAYS {
                let place = (chest.0 - way.0, chest.1 - way.1);
                add(place, Goal::Open(way), 0);
            }
        }
        if GEAR.has(state, hero::SUN_BOW) {
            for (place, way) in shots(state, works, room) {
                add(place, Goal::Light(way), 4);
            }
        }
        let solved = works::is_solved(state, land, works, room);
        let seen = state.flag(kept::seen(number, room.at));
        let here = works
            .plan
            .room_at(ways.from)
            .is_some_and(|own| own.at == room.at);
        let foes = !solved && works::has_foes(state, land, works, room);
        if foes || !seen && !here {
            // The ruler comes last.
            let last = places_of(room).any(|letter| b"MID".contains(&letter));
            let (left, top) = works::corner(room.at);
            let mut middle = (0..ROOM.0 * ROOM.1)
                .map(|place| (left + place % ROOM.0, top + place / ROOM.0))
                .filter(|place| ways.far(*place).is_some())
                .collect::<Vec<_>>();
            // Whoever is left may be anywhere, so look into the corners too.
            let (across, down) = if here {
                [(1, 1), (12, 8), (12, 1), (1, 8), (6, 5)][(turn / 200 % 5) as usize]
            } else {
                (6, 5)
            };
            middle.sort_by_key(|(x, y)| (x - left - across).abs() + (y - top - down).abs());
            if let Some(place) = middle.first() {
                add(
                    *place,
                    Goal::Visit,
                    if here {
                        -100
                    } else if last {
                        500
                    } else {
                        10
                    },
                );
            }
        }
    }
    if done && number < 2 {
        let light = places_with(state, works, works.tiles.light);
        if let Some(place) = light {
            add(place, Goal::Visit, 1000);
        }
    }
    goals.sort_by_key(|&(far, place, _)| (far, place));
    let Some(&(_, place, goal)) = goals.first() else {
        return 0;
    };
    if place != ways.from {
        return go(state, ways, place, turn);
    }
    match goal {
        Goal::Visit => pilot::step_to(state, place, turn),
        Goal::Open(way) => {
            let aside = pilot::step_to(state, place, turn);
            let across = if way.0 == 0 { LEFT | RIGHT } else { UP | DOWN };
            if aside & across != 0 {
                aside & across
            } else {
                toward(way) | tap(A, turn)
            }
        }
        Goal::Light(way) => {
            let aside = pilot::step_to(state, place, turn);
            if aside != 0 {
                aside
            } else {
                use_weapon(state, hero::SUN_BOW, way, turn)
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Goal {
    Visit,
    Open((i64, i64)),
    Light((i64, i64)),
}

fn places_of(room: &'static Room) -> impl Iterator<Item = u8> {
    works::places(room).map(|(_, letter)| letter)
}

fn places_with(state: &GameState, works: &Works, tile: u64) -> Option<TilePlace> {
    let mut all = works.plan.rooms.iter().flat_map(works::places);
    all.find(|(place, _)| state.land_tile(*place) == Some(tile))
        .map(|(place, _)| place)
}

/// Places in line with a cold brazier, and the way to shoot from there.
fn shots(state: &GameState, works: &Works, room: &'static Room) -> Vec<(TilePlace, (i64, i64))> {
    const FAR: i64 = 9;
    let cold =
        works::places(room).filter(|(place, _)| state.land_tile(*place) == Some(works.tiles.cold));
    let mut shots = Vec::new();
    for (brazier, _) in cold {
        for way in WAYS {
            for away in 1..=FAR {
                let place = (brazier.0 - way.0 * away, brazier.1 - way.1 * away);
                let Some(tile) = state.land_tile(place) else {
                    break;
                };
                let same = works
                    .plan
                    .room_at(place)
                    .is_some_and(|own| own.at == room.at);
                if !same || works.grid.stops_shots(tile) {
                    break;
                }
                shots.push((place, way));
            }
        }
    }
    shots
}
