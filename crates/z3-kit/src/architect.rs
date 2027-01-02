//! Draws dungeons by the rules of the original's.
//!
//! - Rooms are one to four cells large, and seldom a plain box: corners are
//!   cut, walls stand in the middle, and ways lead over pits and water.
//! - Ways are where they fit, not in the middle of each wall.
//! - Small keys open doors in any order. The dungeon's weapon lies behind one
//!   of them and a captain, the great key where only that weapon leads, and the
//!   ruler behind the great door.
//! - Whoever did the long way round opens a short one back: there are loops.
//! - A side room or two hold something that nobody needs.
//!
//! A quest says with a [`Recipe`] what is its own. The same seed always draws
//! the same dungeon, and each one is [proved](crate::proof) before anyone sees
//! it.

pub mod chambers;
mod furnish;

use std::collections::BTreeMap;

use crate::dice::Dice;
use crate::dungeon::{Cell, Dungeon, Link, ROOM, Role, Room, Treasure, Way, corner};
use crate::proof::{Pack, prove};
use crate::things::What;

/// A room of one cell that somebody drew by hand, with the letters of a
/// [dungeon](crate::dungeon). One with a `c` has something to do in it.
pub type Chamber = [&'static str; 10];

#[derive(Clone, Copy, Debug)]
pub struct Recipe {
    pub name: &'static str,
    /// What the names of its pictures begin with.
    pub prefix: &'static str,
    pub seed: u64,
    /// How many cells there are across and down.
    pub size: (i64, i64),
    /// How many rooms, without those of the rulers.
    pub rooms: usize,
    /// The weapon to find, and what it sends out.
    pub weapon: (u8, What),
    /// What the hero's weapons sent out before.
    pub had: &'static [What],
    /// What lies behind a cracked wall that the hero can only break later.
    pub secret: Option<Treasure>,
    /// Water or a pit.
    pub sunken: u8,
    /// Who lives there: a room gets one of these groups.
    pub groups: &'static [&'static str],
    /// Who guards the weapon.
    pub captains: &'static str,
    /// The rulers. Each but the first is behind the one before.
    pub rulers: &'static str,
    /// What is in rooms that hold nothing else, the best first.
    pub prizes: &'static [Treasure],
    pub chambers: &'static [Chamber],
}

const SIDES: [Cell; 4] = [(0, -1), (1, 0), (-1, 0), (0, 1)];

/// The forms of rooms, and how often they are tried.
const FORMS: [(&[Cell], i64); 8] = [
    (&[(0, 0)], 7),
    (&[(0, 0), (1, 0)], 4),
    (&[(0, 0), (0, 1)], 4),
    (&[(0, 0), (1, 0), (0, 1), (1, 1)], 2),
    (&[(0, 0), (1, 0), (0, 1)], 1),
    (&[(0, 0), (1, 0), (1, 1)], 1),
    (&[(0, 0), (0, 1), (1, 1)], 1),
    (&[(1, 0), (0, 1), (1, 1)], 1),
];

/// What a room has to be besides its place.
#[derive(Clone, Debug, Default)]
struct Wish {
    /// What the hero needs to get at the chest.
    needs: Option<What>,
    /// Whether something is to be done before the room counts as solved.
    task: bool,
}

#[derive(Debug)]
struct Draft<'a> {
    recipe: &'a Recipe,
    dice: Dice,
    rooms: Vec<Room>,
    wishes: Vec<Wish>,
    /// The first ones are those to each room but the entrance from the room
    /// that it was built on, in the order of the rooms.
    links: Vec<Link>,
    owners: BTreeMap<Cell, usize>,
}

impl Recipe {
    /// Draws the dungeon of this recipe: the best of a few.
    ///
    /// # Panics
    ///
    /// If nothing fits the recipe, which says so at the first try.
    #[must_use]
    pub fn draw(&self) -> Dungeon {
        const TRIES: u64 = 20_000;
        const CHOICE: usize = 6;
        /// The seeds of two recipes are so far apart.
        const APART: u64 = 1_000_003;
        let all = (0..TRIES).filter_map(|attempt| {
            let seed = self.seed.wrapping_mul(APART).wrapping_add(attempt);
            Draft::new(self, Dice::new(seed)).finish()
        });
        let best = all.take(CHOICE).max_by_key(charm);
        best.unwrap_or_else(|| panic!("{}: no dungeon fits this recipe", self.name))
    }
}

/// No way is closer to the corner of a cell than this.
const CORNER: i64 = 2;
/// How far the way in is from the left and right corner of its cell.
const WAY_IN: (i64, i64) = (3, 5);
/// A key needs a task three times out of four.
const TASKS: (i64, i64) = (3, 4);
/// There is one way around for so many rooms, and it is open two times out of
/// three where it gives nothing away.
const ROOMS_A_LOOP: usize = 3;
const OPEN_LOOPS: (i64, i64) = (2, 3);

/// How much there is to see in a dungeon.
fn charm(plan: &Dungeon) -> usize {
    /// A way around is worth more than a large room, or something new in one.
    const LOOP: usize = 3;
    const LARGE: usize = 2;
    let loops = plan.links.len() + 1 - plan.rooms.len();
    let large = plan.rooms.iter().filter(|room| room.cells.len() > 1);
    let mut letters: Vec<u8> = plan
        .rooms
        .iter()
        .flat_map(|room| room.plan.clone())
        .collect();
    letters.sort_unstable();
    letters.dedup();
    loops * LOOP + large.count() * LARGE + letters.len()
}

impl<'a> Draft<'a> {
    const fn new(recipe: &'a Recipe, dice: Dice) -> Self {
        Self {
            recipe,
            dice,
            rooms: Vec::new(),
            wishes: Vec::new(),
            links: Vec::new(),
            owners: BTreeMap::new(),
        }
    }

    fn finish(mut self) -> Option<Dungeon> {
        let entrance = self.lay_out()?;
        self.close_and_fill()?;
        self.join_loops()?;
        for room in 0..self.rooms.len() {
            self.furnish(room, entrance)?;
        }
        let Recipe { name, prefix, .. } = *self.recipe;
        let plan = Dungeon {
            name,
            prefix,
            size: self.recipe.size,
            entrance,
            rooms: self.rooms,
            links: self.links,
        };
        let recipe = self.recipe;
        let (weapon, sends) = recipe.weapon;
        let teaches = |found| (found == weapon).then_some(sends);
        let left = prove(&plan, Pack::with(recipe.had), teaches).ok()?;
        (left.len() == usize::from(recipe.secret.is_some())).then_some(plan)
    }

    fn is_free(&self, cell: Cell) -> bool {
        let (wide, high) = self.recipe.size;
        (0..wide).contains(&cell.0)
            && (0..high).contains(&cell.1)
            && !self.owners.contains_key(&cell)
    }

    fn add(&mut self, cells: Vec<Cell>, role: Role) -> usize {
        let number = self.rooms.len();
        self.owners.extend(cells.iter().map(|cell| (*cell, number)));
        self.rooms.push(Room {
            cells,
            role,
            ..Room::default()
        });
        self.wishes.push(Wish::default());
        number
    }

    /// Some form of room that covers a cell, if it fits there.
    fn form_at(&mut self, cell: Cell) -> Option<Vec<Cell>> {
        let form = *self.dice.weigh(&FORMS)?;
        let own = *self.dice.pick(form)?;
        let cells = form
            .iter()
            .map(|one| (cell.0 + one.0 - own.0, cell.1 + one.1 - own.1));
        let cells: Vec<_> = cells.collect();
        cells
            .iter()
            .all(|cell| self.is_free(*cell))
            .then_some(cells)
    }

    /// A way somewhere along the border of two cells.
    fn link(&mut self, [from, to]: [usize; 2], cells: [Cell; 2], way: Way) {
        let upright = cells[0].0 == cells[1].0;
        let ruler = |room: usize| self.rooms[room].role == Role::Ruler;
        let along = match (upright, ruler(from) || ruler(to)) {
            (true, true) => ROOM.0 / 2 - 1,
            (true, false) => self.dice.between(CORNER, ROOM.0 - CORNER * 2),
            (false, _) => self.dice.between(CORNER, ROOM.1 - CORNER * 2),
        };
        self.links.push(Link {
            from,
            to,
            way,
            cells,
            along,
        });
    }

    /// Puts rooms next to each other, from the way in to the rulers.
    fn lay_out(&mut self) -> Option<(Cell, i64)> {
        let (wide, high) = self.recipe.size;
        let start = (self.dice.between(0, wide - 1), high - 1);
        let cells = self.form_at(start)?;
        if cells.len() > 2 {
            return None;
        }
        self.add(cells, Role::Entrance);
        for _ in 0..300 {
            if self.rooms.len() == self.recipe.rooms {
                break;
            }
            // Mostly on from one of the last rooms, so that ways get long.
            let last = self.rooms.len() as i64 - 1;
            let first = if self.dice.comes_true(1, 2) {
                (last - 2).max(0)
            } else {
                0
            };
            let from = self.dice.between(first, last) as usize;
            let cells = self.rooms[from].cells.clone();
            let (&cell, &side) = (self.dice.pick(&cells)?, self.dice.pick(&SIDES)?);
            let next = (cell.0 + side.0, cell.1 + side.1);
            if !self.is_free(next) {
                continue;
            }
            if let Some(cells) = self.form_at(next) {
                let to = self.add(cells, Role::Common);
                self.link([from, to], [cell, next], Way::Open);
            }
        }
        if self.rooms.len() < self.recipe.rooms {
            return None;
        }
        self.place_rulers()?;
        Some((start, self.dice.between(WAY_IN.0, ROOM.0 - WAY_IN.1)))
    }

    /// The room that a room was built on.
    fn before(&self, room: usize) -> Option<usize> {
        Some(self.links.get(room.checked_sub(1)?)?.from)
    }

    /// The rooms on the way to one, itself first and the entrance last.
    fn way_to(&self, room: usize) -> impl Iterator<Item = usize> {
        std::iter::successors(Some(room), |room| self.before(*room))
    }

    /// The rulers live as far in as possible, each above the one before.
    fn place_rulers(&mut self) -> Option<()> {
        /// So many rooms are on the way to a ruler at least.
        const FEWEST: usize = 3;
        let count = self.recipe.rulers.len() as i64;
        let cells = self.owners.iter().map(|(cell, room)| (*cell, *room));
        let fit = cells.filter(|((column, row), room)| {
            *room != 0 && (1..=count).all(|up| self.is_free((*column, row - up)))
        });
        let (cell, room) = fit.max_by_key(|(_, room)| self.way_to(*room).count())?;
        if self.way_to(room).count() < FEWEST {
            return None;
        }
        let mut below = (cell, room);
        for number in 0..count {
            let above = (below.0.0, below.0.1 - 1);
            let ruler = self.add(vec![above], Role::Ruler);
            self.rooms[ruler].traps = true;
            self.wishes[ruler].task = true;
            let way = if number == 0 {
                Way::Great
            } else {
                Way::Shutter
            };
            self.link([below.1, ruler], [below.0, above], way);
            below = (above, ruler);
        }
        Some(())
    }

    fn is_end(&self, room: usize) -> bool {
        let rest = self.links.iter().skip(room);
        rest.clone().all(|link| link.from != room) && self.rooms[room].role == Role::Common
    }

    /// Decides what closes the ways, and what is in the chests.
    fn close_and_fill(&mut self) -> Option<()> {
        let recipe = self.recipe;
        let mut ends: Vec<_> = (1..self.rooms.len())
            .filter(|room| self.is_end(*room))
            .collect();
        self.dice.shuffle(&mut ends);
        // The captain wants a room without corners to hide in.
        let hall = |room: &usize| self.rooms[*room].cells.len() <= 2;
        let captain = ends.remove(ends.iter().position(hall)?);
        self.rooms[captain].role = Role::Captain;
        self.rooms[captain].traps = true;
        self.rooms[captain].holds = Some(Treasure::Weapon(recipe.weapon.0));
        self.wishes[captain].task = true;
        self.links[captain - 1].way = Way::Locked;

        let great = ends.pop()?;
        self.hide(great, Treasure::GreatKey, recipe.weapon.1)?;
        if let Some(secret) = recipe.secret {
            let small = ends
                .iter()
                .position(|room| self.rooms[*room].cells.len() == 1);
            let room = ends.remove(small?);
            self.rooms[room].holds = Some(secret);
            self.links[room - 1].way = Way::Cracked;
        }
        let mut prizes = recipe.prizes.iter();
        if let Some(room) = ends.pop() {
            let skills: Vec<_> = recipe.had.iter().chain([&recipe.weapon.1]).collect();
            let skill = **self.dice.pick(&skills)?;
            self.hide(room, *prizes.next()?, skill)?;
        }
        // One or two more doors, somewhere on the way.
        let open = |room: &usize| self.links[room - 1].way == Way::Open;
        let mut doors: Vec<_> = (1..self.rooms.len()).filter(open).collect();
        self.dice.shuffle(&mut doors);
        let more = self.dice.between(1, 2) as usize;
        for room in doors.into_iter().take(more) {
            self.links[room - 1].way = Way::Locked;
        }
        // Those at an end come first, where somebody would look for them.
        let empty = |room: &usize| {
            self.rooms[*room].holds.is_none() && self.rooms[*room].role == Role::Common
        };
        let mut rest: Vec<_> = (1..self.rooms.len()).filter(empty).collect();
        self.dice.shuffle(&mut rest);
        rest.sort_by_key(|room| !self.is_end(*room));
        let mut rest = rest.into_iter();
        let locks = self.links.iter().filter(|link| link.way == Way::Locked);
        for _ in 0..locks.count() {
            let room = rest.next()?;
            self.rooms[room].holds = Some(Treasure::Key);
            self.wishes[room].task = self.dice.comes_true(TASKS.0, TASKS.1);
        }
        self.rooms[rest.next()?].holds = Some(Treasure::Map);
        for (room, prize) in rest.zip(prizes) {
            self.rooms[room].holds = Some(*prize);
        }
        self.keys_suffice().then_some(())
    }

    /// Puts something where one of the hero's weapons has to lead.
    fn hide(&mut self, room: usize, treasure: Treasure, skill: What) -> Option<()> {
        self.rooms[room].holds = Some(treasure);
        match skill {
            What::Quake => self.links[room - 1].way = Way::Cracked,
            What::Bolt => {
                self.wishes[room].task = true;
                self.wishes[room].needs = Some(skill);
                self.rooms[room].dark = true;
            }
            What::Frost => self.wishes[room].needs = Some(skill),
            _ => return None,
        }
        Some(())
    }

    /// Whether the hero can open all doors in any order. This only looks at
    /// whole rooms, and throws most of what cannot be away before it is drawn.
    fn keys_suffice(&self) -> bool {
        let locks = (1..self.rooms.len()).filter(|room| self.links[room - 1].way == Way::Locked);
        let locks: Vec<usize> = locks.collect();
        let mut waiting = vec![0_u32];
        let mut known = vec![false; 1 << locks.len()];
        while let Some(opened) = waiting.pop() {
            if std::mem::replace(&mut known[opened as usize], true) {
                continue;
            }
            let is_opened = |room: &usize| {
                let lock = locks.iter().position(|lock| lock == room);
                lock.is_some_and(|lock| opened >> lock & 1 != 0)
            };
            let found = self.reached(is_opened);
            let keys = (0..found.len())
                .filter(|room| found[*room] && self.rooms[*room].holds == Some(Treasure::Key));
            if keys.count() <= opened.count_ones() as usize {
                if opened.count_ones() as usize == locks.len() {
                    continue;
                }
                return false;
            }
            for (lock, room) in locks.iter().enumerate() {
                let near = self.before(*room).is_some_and(|before| found[before]);
                if near && opened >> lock & 1 == 0 {
                    waiting.push(opened | 1 << lock);
                }
            }
        }
        true
    }

    /// The rooms that the hero can finish with some doors opened.
    fn reached(&self, is_opened: impl Fn(&usize) -> bool) -> Vec<bool> {
        let recipe = self.recipe;
        let mut found = vec![false; self.rooms.len()];
        let mut inside = found.clone();
        loop {
            let holds = |treasure: Treasure| {
                let mut rooms = self.rooms.iter().zip(&found);
                rooms.any(|(room, found)| *found && room.holds == Some(treasure))
            };
            let armed = holds(Treasure::Weapon(recipe.weapon.0));
            let can = |what| recipe.had.contains(&what) || armed && recipe.weapon.1 == what;
            let great = holds(Treasure::GreatKey);
            let before = found.clone();
            for room in 0..self.rooms.len() {
                inside[room] |= self.before(room).is_none_or(|before| {
                    inside[before]
                        && match self.links[room - 1].way {
                            Way::Open | Way::Shutter => true,
                            Way::Locked => is_opened(&room),
                            Way::Great => great,
                            Way::Cracked => can(What::Quake),
                        }
                });
                found[room] = inside[room] && self.wishes[room].needs.is_none_or(can);
            }
            if before == found {
                return found;
            }
        }
    }

    /// The links on the way to a room that are closed at first.
    fn gates(&self, room: usize) -> Vec<usize> {
        let links = self.way_to(room).filter_map(|room| room.checked_sub(1));
        let shut = links.filter(|link| self.links[*link].way != Way::Open);
        shut.collect()
    }

    /// Joins neighbours that had no way between them, where that leads nobody
    /// past a closed door: openly between rooms behind the same doors, and by a
    /// shutter that opens from the far side otherwise.
    fn join_loops(&mut self) -> Option<()> {
        const FEWEST: usize = 2;
        let mut pairs: BTreeMap<[usize; 2], Vec<[Cell; 2]>> = BTreeMap::new();
        for (&cell, &room) in &self.owners {
            for side in [(1, 0), (0, 1)] {
                let next = (cell.0 + side.0, cell.1 + side.1);
                let Some(&other) = self.owners.get(&next) else {
                    continue;
                };
                let (pair, cells) = if room < other {
                    ([room, other], [cell, next])
                } else {
                    ([other, room], [next, cell])
                };
                let common = |room: usize| self.rooms[room].role != Role::Ruler;
                let linked = |link: &Link| [link.from, link.to] == pair;
                if room != other && common(room) && common(other) && !self.links.iter().any(linked)
                {
                    pairs.entry(pair).or_default().push(cells);
                }
            }
        }
        let mut pairs: Vec<_> = pairs.into_iter().collect();
        self.dice.shuffle(&mut pairs);
        let most = (self.rooms.len() / ROOMS_A_LOOP).max(FEWEST);
        let mut made = 0;
        for ([one, other], borders) in pairs {
            if made == most {
                break;
            }
            let (near, far) = (self.gates(one), self.gates(other));
            let within = |few: &[usize], many: &[usize]| few.iter().all(|gate| many.contains(gate));
            let cells = *self.dice.pick(&borders)?;
            let turned = [cells[1], cells[0]];
            let same = near.len() == far.len() && within(&near, &far);
            if same && self.dice.comes_true(OPEN_LOOPS.0, OPEN_LOOPS.1) {
                self.link([one, other], cells, Way::Open);
            } else if within(&near, &far) {
                self.wishes[other].task = true;
                self.link([other, one], turned, Way::Shutter);
            } else if within(&far, &near) {
                self.wishes[one].task = true;
                self.link([one, other], cells, Way::Shutter);
            } else {
                continue;
            }
            made += 1;
        }
        (made >= FEWEST).then_some(())
    }
}

/// The two tiles just inside a room at one of its ways, and the way in.
fn inner(link: &Link, room: usize) -> ([(i64, i64); 2], Cell) {
    let [own, other] = if link.from == room {
        link.cells
    } else {
        [link.cells[1], link.cells[0]]
    };
    let (left, top) = corner(own);
    let (right, bottom) = (left + ROOM.0 - 1, top + ROOM.1 - 1);
    let along = link.along;
    match (other.0 - own.0, other.1 - own.1) {
        (0, 1) => (
            [(left + along, bottom), (left + along + 1, bottom)],
            (0, -1),
        ),
        (0, _) => ([(left + along, top), (left + along + 1, top)], (0, 1)),
        (1, _) => ([(right, top + along), (right, top + along + 1)], (-1, 0)),
        _ => ([(left, top + along), (left, top + along + 1)], (1, 0)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: Recipe = Recipe {
        name: "Somewhere",
        prefix: "",
        seed: 0,
        size: (4, 4),
        rooms: 9,
        weapon: (0, What::Bolt),
        had: &[],
        secret: Some(Treasure::Heart),
        sunken: b' ',
        groups: &["kkk", "bb", "ee"],
        captains: "O",
        rulers: "M",
        prizes: &[Treasure::Coins(20), Treasure::Potion],
        chambers: &[],
    };

    fn recipes(seed: u64) -> [Recipe; 3] {
        [
            Recipe { seed, ..BASE },
            Recipe {
                seed,
                weapon: (1, What::Frost),
                had: &[What::Bolt],
                secret: None,
                sunken: b'~',
                ..BASE
            },
            Recipe {
                seed,
                size: (5, 4),
                rooms: 10,
                weapon: (2, What::Quake),
                had: &[What::Bolt, What::Frost],
                secret: None,
                rulers: "DK",
                ..BASE
            },
        ]
    }

    /// Whatever the seed, all there is to a good dungeon is there.
    #[test]
    fn every_seed_makes_a_dungeon() {
        for recipe in (0..12).flat_map(recipes) {
            let plan = recipe.draw();
            assert_eq!(plan, recipe.draw(), "the same seed, the same dungeon");
            let holds = |treasure| {
                let rooms = plan.rooms.iter();
                rooms.filter(|room| room.holds == Some(treasure)).count()
            };
            let ways = |way| plan.links.iter().filter(|link| link.way == way).count();
            assert_eq!(holds(Treasure::Weapon(recipe.weapon.0)), 1);
            assert_eq!((holds(Treasure::GreatKey), ways(Way::Great)), (1, 1));
            assert_eq!(holds(Treasure::Map), 1);
            assert!(ways(Way::Locked) >= 2);
            assert_eq!(holds(Treasure::Key), ways(Way::Locked));
            assert!(plan.links.len() > plan.rooms.len(), "two loops");
            assert!(plan.rooms.iter().any(|room| room.cells.len() > 1));
            for room in &plan.rooms {
                assert_eq!(room.holds.is_some(), room.chest().is_some());
            }
        }
    }

    /// Nobody gets to the ruler without the dungeon's weapon.
    #[test]
    fn the_weapon_is_needed() {
        for recipe in (0..12).flat_map(recipes) {
            let plan = recipe.draw();
            let left = prove(&plan, Pack::with(recipe.had), |_| None).expect("no dead end");
            let rulers = plan.rooms.iter().enumerate();
            let mut rulers = rulers.filter(|(_, room)| room.role == Role::Ruler);
            assert!(rulers.all(|(number, _)| left.contains(&number)));
        }
    }

    /// A chest that appears in a passage would close it behind the hero, so
    /// the proof takes its place for blocked from the start.
    #[test]
    fn no_chest_appears_in_the_only_way() {
        let wide = ROOM.0 as usize;
        let mut plan = vec![b'#'; wide * ROOM.1 as usize];
        // From the door up to a hall, through a passage one tile wide.
        for row in 0..ROOM.1 as usize {
            let columns = if row < 4 { 2..12 } else { 6..7 };
            plan[row * wide + columns.start..row * wide + columns.end].fill(b'.');
        }
        let hall = |chest: usize| {
            let mut plan = plan.clone();
            plan[chest] = b'c';
            plan[wide + 9] = b'x';
            Dungeon {
                name: "",
                prefix: "",
                size: (1, 1),
                entrance: ((0, 0), 6),
                rooms: vec![Room {
                    cells: vec![(0, 0)],
                    holds: Some(Treasure::Potion),
                    plan,
                    ..Room::default()
                }],
                links: Vec::new(),
            }
        };
        let left = |plan| prove(&plan, Pack::default(), |_| None).expect("no keys");
        assert!(left(hall(wide + 3)).is_empty());
        assert_eq!(left(hall(wide * 6 + 6)), [0].into());
    }

    /// The proof finds a way to waste a key: of two doors, one leads to the
    /// key for the other, and that one to nothing.
    #[test]
    fn a_wasted_key_is_found() {
        let cell = |column: i64, holds: Option<Treasure>| {
            let mut plan = vec![b'.'; (ROOM.0 * ROOM.1) as usize];
            if holds.is_some() {
                plan[75] = b'C';
            }
            Room {
                cells: vec![(column, 0)],
                holds,
                plan,
                ..Room::default()
            }
        };
        let link = |from: usize, to: usize| Link {
            from,
            to,
            way: Way::Locked,
            cells: [(from as i64, 0), (to as i64, 0)],
            along: 4,
        };
        let key = Some(Treasure::Key);
        let mut plan = Dungeon {
            name: "",
            prefix: "",
            size: (3, 1),
            entrance: ((1, 0), 6),
            rooms: vec![cell(0, None), cell(1, key), cell(2, key)],
            links: vec![link(1, 0), link(1, 2)],
        };
        assert!(prove(&plan, Pack::default(), |_| None).is_err());
        plan.links[0].way = Way::Open;
        assert_eq!(prove(&plan, Pack::default(), |_| None), Ok([].into()));
    }
}
