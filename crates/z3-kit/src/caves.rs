//! Caves: one room that nobody built, with something at its end.
//!
//! A [`Cave`] says what may be in it, and the same seed always digs the same
//! one. Everywhere inside can be reached on foot.

use std::collections::{BTreeMap, VecDeque};

use crate::dice::Dice;
use crate::dungeon::{Cell, Dungeon, ROOM, Role, Room, Treasure, corner};
use crate::meadow::near;

/// What a cave is like.
#[derive(Clone, Copy, Debug)]
pub struct Cave {
    /// What the names of its pictures begin with.
    pub prefix: &'static str,
    /// How many cells of a dungeon it takes, at least and at most.
    pub cells: [i64; 2],
    /// Who lives there, by their letters: one of these groups.
    pub groups: &'static [&'static str],
    /// What lies at its end is one of these.
    pub prizes: &'static [Treasure],
    /// Water or a pit, if there are any.
    pub sunken: Option<u8>,
    /// So many of 100 caves are dark.
    pub dark: i64,
}

type Place = (i64, i64);

const ROCK: u8 = b'#';
const FLOOR: u8 = b'.';
/// A chest that waits for someone, and one that appears when all are gone.
const CHESTS: [(u8, i64); 2] = [(b'C', 1), (b'c', 2)];
/// Left, right, up and down.
const SIDES: [Cell; 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

impl Cave {
    /// Digs the cave of a seed.
    ///
    /// # Panics
    /// Panics if there is no room for who lives there.
    #[must_use]
    pub fn dig(&self, name: &'static str, seed: u64) -> Dungeon {
        const TRIES: usize = 200;
        let mut dice = Dice::new(seed);
        let found = (0..TRIES).find_map(|_| self.attempt(name, &mut dice));
        found.unwrap_or_else(|| panic!("{name}: nobody fits into this cave"))
    }

    fn attempt(&self, name: &'static str, dice: &mut Dice) -> Option<Dungeon> {
        /// The way in is not at the very edge of its cell.
        const ASIDE: i64 = 3;
        let (cells, size) = self.form(dice);
        let lowest = cells.iter().filter(|cell| cell.1 == size.1 - 1);
        let first = **dice.pick(&lowest.collect::<Vec<_>>())?;
        let along = dice.between(ASIDE, ROOM.0 - ASIDE - 2);
        let mut room = Room {
            cells,
            role: Role::Entrance,
            holds: Some(*dice.pick(self.prizes)?),
            dark: dice.comes_true(self.dark, PERCENT),
            ..Room::default()
        };
        let [columns, rows] = room.bounds();
        let count = (columns.end - columns.start) * (rows.end - rows.start);
        room.plan = vec![ROCK; count as usize];
        let (left, top) = corner(first);
        let door = (left + along, top + ROOM.1 - 1);
        self.hollow_out(&mut room, door, dice);
        self.furnish(&mut room, door, dice)?;
        Some(Dungeon {
            name,
            prefix: self.prefix,
            size,
            entrance: (first, along),
            rooms: vec![room],
            links: Vec::new(),
        })
    }

    /// Cells that hang together, and how many there are across and down.
    fn form(&self, dice: &mut Dice) -> (Vec<Cell>, (i64, i64)) {
        let [fewest, most] = self.cells;
        let count = dice.between(fewest, most) as usize;
        let mut cells: Vec<Cell> = vec![(0, 0)];
        while cells.len() < count {
            let from = *dice.pick(&cells).expect("the first cell");
            let side = *dice.pick(&SIDES).expect("four sides");
            let next = (from.0 + side.0, from.1 + side.1);
            if !cells.contains(&next) {
                cells.push(next);
            }
        }
        let least = |part: fn(&Cell) -> i64| cells.iter().map(part).min().unwrap_or(0);
        let (left, top) = (least(|cell| cell.0), least(|cell| cell.1));
        for cell in &mut cells {
            *cell = (cell.0 - left, cell.1 - top);
        }
        let most = |part: fn(&Cell) -> i64| cells.iter().map(part).max().unwrap_or(0) + 1;
        let size = (most(|cell| cell.0), most(|cell| cell.1));
        (cells, size)
    }

    /// Rock falls by chance, and then holds where there is much of it.
    fn hollow_out(&self, room: &mut Room, door: Place, dice: &mut Dice) {
        /// So many of 100 tiles are rock at first.
        const ROCKS: i64 = 43;
        const TIMES: usize = 4;
        /// With more rocks around it than this, a tile becomes one.
        const MOST: usize = 4;
        /// The way in is open so far to both sides, and up.
        const ENTRY: i64 = 2;
        const LAKES: i64 = 3;
        let places: Vec<Place> = room.places().map(|(place, _)| place).collect();
        for &place in &places {
            if !dice.comes_true(ROCKS, PERCENT) {
                room.set(place, FLOOR);
            }
        }
        for _ in 0..TIMES {
            let rocks = |place: &Place| {
                let around = near(*place, 1).filter(|other| other != place);
                around.filter(|other| room.letter(*other) == ROCK).count()
            };
            let next: Vec<_> = places.iter().map(|place| (*place, rocks(place))).collect();
            for (place, rocks) in next {
                let letter = match rocks {
                    0..MOST => FLOOR,
                    MOST => room.letter(place),
                    _ => ROCK,
                };
                room.set(place, letter);
            }
        }
        for place in near(door, ENTRY).chain(near((door.0 + 1, door.1), ENTRY)) {
            room.set(place, FLOOR);
        }
        if let Some(sunken) = self.sunken {
            for _ in 0..dice.between(0, LAKES) {
                self.sink(room, door, sunken, dice);
            }
        }
        let inside = reached(room, door);
        for place in places {
            if room.letter(place) == FLOOR && !inside.contains_key(&place) {
                room.set(place, ROCK);
            }
        }
    }

    /// A round lake or pit, away from the way in.
    fn sink(&self, room: &mut Room, door: Place, sunken: u8, dice: &mut Dice) {
        const AWAY: u64 = 5;
        let floors: Vec<Place> = floors(room);
        let Some(&middle) = dice.pick(&floors) else {
            return;
        };
        for place in near(middle, 1) {
            let corner = place.0 != middle.0 && place.1 != middle.1;
            let is_far = steps(place, door) > AWAY;
            if is_far && room.letter(place) == FLOOR && !(corner && dice.comes_true(1, 2)) {
                room.set(place, sunken);
            }
        }
    }

    /// Puts in who lives there, and the chest as far from the door as can be.
    fn furnish(&self, room: &mut Room, door: Place, dice: &mut Dice) -> Option<()> {
        /// Nobody lives so close to the door.
        const AWAY: u64 = 6;
        /// A cave has at least one floor in so many tiles.
        const NARROWEST: usize = 3;
        let far = reached(room, door);
        if far.len() * NARROWEST < room.plan.len() {
            return None;
        }
        // At a wall, or it would be in the way.
        let is_clear = |place: &Place| {
            near(*place, 1)
                .filter(|near| far.contains_key(near))
                .count()
        };
        let (&end, _) = far
            .iter()
            .filter(|(place, _)| far.contains_key(&(place.0, place.1 + 1)))
            .max_by_key(|(place, far)| (**far, is_clear(place)))?;
        room.set(end, *dice.weigh(&CHESTS)?);
        let group = *dice.pick(self.groups)?;
        let mut free: Vec<Place> = floors(room);
        free.retain(|place| steps(*place, door) > AWAY && steps(*place, end) > 1);
        dice.shuffle(&mut free);
        for letter in group.bytes() {
            let place = free.pop()?;
            // Apart from each other.
            free.retain(|other| steps(*other, place) > 1);
            room.set(place, letter);
        }
        Some(())
    }
}

const PERCENT: i64 = 100;

const fn steps(one: Place, other: Place) -> u64 {
    let (across, down) = (one.0.abs_diff(other.0), one.1.abs_diff(other.1));
    if across > down { across } else { down }
}

fn floors(room: &Room) -> Vec<Place> {
    let floors = room.places().filter(|(_, letter)| *letter == FLOOR);
    floors.map(|(place, _)| place).collect()
}

/// Every floor that someone can walk to, and how far that is.
fn reached(room: &Room, from: Place) -> BTreeMap<Place, u64> {
    let mut far = BTreeMap::from([(from, 0)]);
    let mut waiting = VecDeque::from([from]);
    while let Some(place) = waiting.pop_front() {
        let next = far[&place] + 1;
        for (across, down) in SIDES {
            let beside = (place.0 + across, place.1 + down);
            if room.letter(beside) == FLOOR && !far.contains_key(&beside) {
                far.insert(beside, next);
                waiting.push_back(beside);
            }
        }
    }
    far
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_cave_has_a_way_to_its_chest() {
        let cave = Cave {
            prefix: "",
            cells: [1, 4],
            groups: &["kkk", "bb"],
            prizes: &[Treasure::Heart],
            sunken: Some(b'~'),
            dark: 30,
        };
        let mut all = std::collections::BTreeSet::new();
        for seed in 0..300 {
            let plan = cave.dig("Somewhere", seed);
            // Whoever lives there walks about.
            let mut room = plan.rooms[0].clone();
            let someone = |letter: u8| matches!(letter, b'k' | b'b');
            for letter in room.plan.iter_mut().filter(|letter| someone(**letter)) {
                *letter = FLOOR;
            }
            let (column, row) = plan.doorway();
            let far = reached(&room, (column, row - 1));
            assert!(
                far.contains_key(&(column + 1, row - 1)),
                "the way in of {seed}"
            );
            let chest = room.chest().expect("a chest");
            let beside = SIDES.map(|side| (chest.0 + side.0, chest.1 + side.1));
            assert!(beside.iter().any(|place| far.contains_key(place)), "{seed}");
            assert_eq!(plan, cave.dig("Somewhere", seed));
            all.insert(room.plan.clone());
        }
        assert!(all.len() > 290, "only {} are different", all.len());
    }
}
