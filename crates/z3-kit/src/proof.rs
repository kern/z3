//! Proves that a dungeon can be won in whatever order the hero opens its
//! doors.
//!
//! This walks over the tiles of a plan as the hero would: takes what is in
//! the chests, and tries every order of spending the small keys.

use std::collections::BTreeSet;

use z3_engine::overworld::land::TilePlace;

use crate::dungeon::{Dungeon, Link, Room, Treasure, Way};
use crate::things::What;

/// What the hero has while looking for a way.
#[derive(Clone, Debug, Default, Eq, Ord, PartialEq, PartialOrd)]
pub struct Pack {
    /// What the hero's weapons send out, as far as it opens ways.
    pub burns: bool,
    pub freezes: bool,
    pub breaks: bool,
    pub keys: usize,
    pub great_key: bool,
    /// The rooms whose chests were opened, and the locked doors.
    pub chests: BTreeSet<usize>,
    pub doors: BTreeSet<usize>,
}

impl Pack {
    #[must_use]
    pub fn with(all: &[What]) -> Self {
        let mut pack = Self::default();
        for what in all {
            pack.learn(*what);
        }
        pack
    }

    pub const fn learn(&mut self, what: What) {
        match what {
            What::Bolt => self.burns = true,
            What::Frost => self.freezes = true,
            What::Quake => self.breaks = true,
            _ => {}
        }
    }
}

const SIDES: [(i64, i64); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

/// The places that the hero can come to.
#[derive(Debug)]
pub struct Found {
    size: (i64, i64),
    places: Vec<bool>,
}

impl Found {
    #[must_use]
    pub fn has(&self, (column, row): TilePlace) -> bool {
        let inside = (0..self.size.0).contains(&column) && (0..self.size.1).contains(&row);
        inside && self.places[(row * self.size.0 + column) as usize]
    }

    fn beside(&self, (column, row): TilePlace) -> bool {
        let mut sides = SIDES.iter();
        sides.any(|(across, down)| self.has((column + across, row + down)))
    }

    /// Whether the hero can be in a room.
    #[must_use]
    pub fn enters(&self, room: &Room) -> bool {
        room.places().any(|(place, _)| self.has(place))
    }
}

/// Whether the hero can do what a room wants to be solved.
fn can_solve(pack: &Pack, found: &Found, room: &Room) -> bool {
    found.enters(room)
        && room.places().all(|(place, letter)| match letter {
            b'B' => pack.burns,
            b'x' => found.has(place),
            _ => true,
        })
}

/// Every place the hero can come to without opening another locked door.
/// Takes what is in the chests on the way. `teaches` says what one of the
/// quest's weapons sends out.
pub fn explore(
    plan: &Dungeon,
    (size, letters): &((i64, i64), Vec<u8>),
    teaches: impl Fn(u8) -> Option<What>,
    pack: &mut Pack,
) -> Found {
    let mut solved: BTreeSet<usize> = BTreeSet::new();
    loop {
        let before = (pack.clone(), solved.clone());
        let is_open = |(number, link): (usize, &Link)| match link.way {
            Way::Open => true,
            Way::Shutter => solved.contains(&link.from),
            Way::Locked => pack.doors.contains(&number),
            Way::Great => pack.great_key,
            Way::Cracked => pack.breaks,
        };
        let shut = plan.links.iter().enumerate().filter(|one| !is_open(*one));
        let shut: BTreeSet<_> = shut.flat_map(|(_, link)| link.door()).collect();
        let mut found = Found {
            size: *size,
            places: vec![false; letters.len()],
        };
        let mut waiting = vec![plan.doorway()];
        while let Some((column, row)) = waiting.pop() {
            let inside = (0..size.0).contains(&column) && (0..size.1).contains(&row);
            if !inside || found.has((column, row)) || shut.contains(&(column, row)) {
                continue;
            }
            let at = (row * size.0 + column) as usize;
            let below_pillar = row > 0 && letters[at - size.0 as usize] == b'P';
            let free = match letters[at] {
                // A chest that appears must not close the only way.
                b'#' | b' ' | b'P' | b'B' | b'L' | b'C' | b'c' => false,
                b'~' => pack.freezes,
                _ => !below_pillar,
            };
            if free {
                found.places[at] = true;
                waiting.extend(SIDES.map(|(across, down)| (column + across, row + down)));
            }
        }
        for (number, room) in plan.rooms.iter().enumerate() {
            let solves = can_solve(pack, &found, room);
            if solves {
                solved.insert(number);
            }
            let Some((chest, treasure)) = room.chest().zip(room.holds) else {
                continue;
            };
            let hidden = room.letter(chest) == b'c';
            if hidden && !solves || !found.beside(chest) || !pack.chests.insert(number) {
                continue;
            }
            match treasure {
                Treasure::Key => pack.keys += 1,
                Treasure::GreatKey => pack.great_key = true,
                Treasure::Weapon(weapon) => {
                    if let Some(what) = teaches(weapon) {
                        pack.learn(what);
                    }
                }
                _ => {}
            }
        }
        if (&*pack, &solved) == (&before.0, &before.1) {
            return found;
        }
    }
}

/// The rooms that the hero cannot finish yet, in whatever order the keys are
/// used. An error says how the hero can get stuck.
pub fn prove(
    plan: &Dungeon,
    pack: Pack,
    teaches: impl Fn(u8) -> Option<What>,
) -> Result<BTreeSet<usize>, String> {
    let letters = plan.letters();
    let mut waiting = vec![pack];
    let mut known = BTreeSet::new();
    let mut left: Option<BTreeSet<usize>> = None;
    while let Some(mut pack) = waiting.pop() {
        let found = explore(plan, &letters, &teaches, &mut pack);
        if !known.insert(pack.clone()) {
            continue;
        }
        let locked = plan.links.iter().enumerate().filter(|(number, link)| {
            let is_near = || link.door().into_iter().any(|place| found.beside(place));
            link.way == Way::Locked && !pack.doors.contains(number) && is_near()
        });
        let next: Vec<_> = locked.map(|(number, _)| number).collect();
        if pack.keys > 0 && !next.is_empty() {
            for number in next {
                let mut with = pack.clone();
                with.keys -= 1;
                with.doors.insert(number);
                waiting.push(with);
            }
            continue;
        }
        let rooms = plan.rooms.iter().enumerate();
        let unfinished = rooms.filter(|(number, room)| {
            !can_solve(&pack, &found, room) || room.holds.is_some() && !pack.chests.contains(number)
        });
        let unfinished: BTreeSet<_> = unfinished.map(|(number, _)| number).collect();
        if left.as_ref().is_some_and(|left| *left != unfinished) {
            return Err(format!("keys can be wasted: {left:?} or {unfinished:?}"));
        }
        left = Some(unfinished);
    }
    left.ok_or_else(|| "nothing was tried".into())
}
