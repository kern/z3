//! What a room looks like: its outline, what is sunken or stands in it, who
//! lives there and where the chest is.

use std::collections::BTreeSet;

use z3_engine::overworld::land::TilePlace;

use super::{Cell, Draft, inner};
use crate::dice::Dice;
use crate::dungeon::{ROOM, Role, Room, corner};
use crate::things::What;

/// What the walls leave of a room.
#[derive(Clone, Copy, Debug)]
enum Outline {
    Box,
    /// Smaller than its cell. Its ways are longer for that.
    Small,
    /// Something is cut out of the corners.
    Notched,
    Round,
    /// A thick wall in the middle to go around.
    Ring,
    /// Walls from both sides in turn.
    Bends,
}

/// What is on the floor.
#[derive(Clone, Copy, Debug)]
enum Motif {
    Bare,
    Pillars,
    Pools,
    Trenches,
    /// Narrow ways over something sunken.
    Causeways,
    /// The middle is an island, with a way to it unless the hero has to make
    /// one.
    Moat,
}

const OUTLINES: [(Outline, i64); 4] = [
    (Outline::Box, 2),
    (Outline::Small, 3),
    (Outline::Notched, 3),
    (Outline::Round, 3),
];
const LARGE: [(Outline, i64); 5] = [
    (Outline::Box, 1),
    (Outline::Notched, 2),
    (Outline::Round, 2),
    (Outline::Ring, 3),
    (Outline::Bends, 3),
];
const MOTIFS: [(Motif, i64); 6] = [
    (Motif::Bare, 1),
    (Motif::Pillars, 2),
    (Motif::Pools, 3),
    (Motif::Trenches, 2),
    (Motif::Causeways, 2),
    (Motif::Moat, 2),
];

const SIDES: [Cell; 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

/// A door of the room: its two inner tiles and the way in from there.
type Door = ([TilePlace; 2], Cell);

struct Canvas {
    room: Room,
    /// Where nothing may stand in the way.
    kept: BTreeSet<TilePlace>,
    sunken: u8,
}

impl Canvas {
    fn is_floor(&self, place: TilePlace) -> bool {
        self.room.letter(place) == b'.'
    }

    /// Changes what is floor in a block of tiles, mirrored in both ways if
    /// asked for. Ways in stay free.
    fn fill(&mut self, [columns, rows]: [(i64, i64); 2], mirrored: bool, letter: u8) {
        let [across, down] = self.room.bounds();
        for row in rows.0..=rows.1 {
            for column in columns.0..=columns.1 {
                let other = (
                    across.start + across.end - 1 - column,
                    down.start + down.end - 1 - row,
                );
                let all = [
                    (column, row),
                    (other.0, row),
                    (column, other.1),
                    (other.0, other.1),
                ];
                for place in all.into_iter().take(if mirrored { SIDES.len() } else { 1 }) {
                    if self.is_floor(place) && !self.kept.contains(&place) {
                        self.room.set(place, letter);
                    }
                }
            }
        }
    }

    /// The middle of the room, or of one of its cells if that is not in it.
    fn middle(&self) -> TilePlace {
        let [across, down] = self.room.bounds();
        let middle = (
            i64::midpoint(across.start, across.end),
            i64::midpoint(down.start, down.end),
        );
        if self.room.cells.len() != BENT {
            return middle;
        }
        // The cell between the two others of a bent room.
        let cells = &self.room.cells;
        let between = cells.iter().find(|one| {
            let near = |other: &&Cell| (one.0 - other.0).abs() + (one.1 - other.1).abs() == 1;
            cells.iter().filter(near).count() == 2
        });
        let (left, top) = corner(*between.unwrap_or(&cells[0]));
        (left + ROOM.0 / 2, top + ROOM.1 / 2)
    }

    /// Everywhere that the hero can walk to from a place.
    fn walk(&self, from: TilePlace, crosses: bool) -> BTreeSet<TilePlace> {
        let mut found = BTreeSet::new();
        let mut waiting = vec![from];
        while let Some(place) = waiting.pop() {
            let letter = self.room.letter(place);
            let free = match letter {
                b'#' | b' ' | b'P' | b'B' | b'L' | b'C' | b'c' => false,
                b'~' => crosses,
                _ => self.room.letter((place.0, place.1 - 1)) != b'P',
            };
            if free && found.insert(place) {
                waiting.extend(SIDES.map(|side| (place.0 + side.0, place.1 + side.1)));
            }
        }
        found
    }
}

/// A room of so many cells is bent around a corner.
const BENT: usize = 3;
/// Two rooms out of three that can be one of the quest's own are.
const CHAMBERS: (i64, i64) = (2, 3);
/// A room is the same as another if nine tiles of ten are.
const SAME: (usize, usize) = (9, 10);

/// Whether something comes true that does so many times out of so many.
fn often(dice: &mut Dice, (times, of): (i64, i64)) -> bool {
    dice.comes_true(times, of)
}

fn apart(one: TilePlace, other: TilePlace) -> i64 {
    (one.0 - other.0).abs().max((one.1 - other.1).abs())
}

fn beside(place: TilePlace) -> [TilePlace; SIDES.len()] {
    SIDES.map(|side| (place.0 + side.0, place.1 + side.1))
}

impl Draft<'_> {
    /// Draws one of the rooms, if that can be done so that the hero gets
    /// around in it.
    pub(super) fn furnish(&mut self, room: usize, entrance: (Cell, i64)) -> Option<()> {
        const TRIES: usize = 60;
        let links = self.links.iter();
        let links = links.filter(|link| link.from == room || link.to == room);
        let mut doors: Vec<Door> = links.map(|link| inner(link, room)).collect();
        if room == 0 {
            let (left, top) = corner(entrance.0);
            let bottom = top + ROOM.1 - 1;
            let inside = [0, 1].map(|side| (left + entrance.1 + side, bottom));
            doors.insert(0, (inside, (0, -1)));
        }
        let drawn = (0..TRIES).find_map(|_| self.sketch(room, &doors))?;
        self.rooms[room] = drawn;
        Some(())
    }

    fn sketch(&mut self, number: usize, doors: &[Door]) -> Option<Room> {
        let room = self.rooms[number].clone();
        let wish = self.wishes[number].clone();
        let [across, down] = room.bounds();
        let size = (across.end - across.start, down.end - down.start);
        let mut canvas = Canvas {
            room,
            kept: BTreeSet::new(),
            sunken: self.recipe.sunken,
        };
        canvas.room.plan = vec![b'#'; (size.0 * size.1) as usize];
        let all: Vec<_> = down
            .flat_map(|row| across.clone().map(move |column| (column, row)))
            .filter(|place| canvas.room.has(*place))
            .collect();
        for place in all {
            canvas.room.set(place, b'.');
        }
        let role = canvas.room.role;
        let fits = role == Role::Common && wish.needs.is_none() && canvas.room.cells.len() == 1;
        if fits && !self.recipe.chambers.is_empty() && often(&mut self.dice, CHAMBERS) {
            self.copy_chamber(&mut canvas, doors, wish.task)?;
        } else {
            if matches!(role, Role::Common | Role::Entrance) {
                self.cut(&mut canvas, wish.needs)?;
            }
            keep_ways(&mut canvas, doors)?;
            self.lay_floor(&mut canvas, doors, wish.needs)?;
            self.place_chest(&mut canvas, doors, wish.needs, wish.task)?;
            self.settle(
                &mut canvas,
                doors,
                wish.task && wish.needs != Some(What::Bolt),
            )?;
            self.light(&mut canvas, wish.needs);
        }
        check(&canvas, doors, wish.needs).then_some(canvas.room)
    }

    /// Takes one of the rooms that the quest brings along.
    fn copy_chamber(&mut self, canvas: &mut Canvas, doors: &[Door], task: bool) -> Option<()> {
        let chamber = self.dice.pick(self.recipe.chambers)?;
        let drawn: Vec<u8> = chamber.iter().flat_map(|row| row.bytes()).collect();
        let used = self.rooms.iter().any(|room| {
            let same = room
                .plan
                .iter()
                .zip(&drawn)
                .filter(|(one, other)| one == other);
            room.cells.len() == 1 && same.count() * SAME.1 > drawn.len() * SAME.0
        });
        let has_chest = drawn.iter().any(|letter| matches!(letter, b'C' | b'c'));
        let burns = drawn.contains(&b'B') && !self.recipe.had.contains(&What::Bolt);
        let idle = task && !drawn.contains(&b'c');
        if used || burns || idle || has_chest != canvas.room.holds.is_some() {
            return None;
        }
        canvas.room.plan = drawn;
        canvas.room.dark = canvas.room.plan.contains(&b'B');
        for &(inside, way) in doors {
            for place in inside {
                let next = (place.0 + way.0, place.1 + way.1);
                for place in [place, next] {
                    if matches!(canvas.room.letter(place), b'#' | b' ' | b'~' | b'P' | b'L') {
                        canvas.room.set(place, b'.');
                    }
                }
            }
        }
        Some(())
    }

    /// Gives a room its outline.
    fn cut(&mut self, canvas: &mut Canvas, needs: Option<What>) -> Option<()> {
        let [across, down] = canvas.room.bounds();
        let (left, top) = (across.start, down.start);
        let size = (across.end - left, down.end - top);
        let outline = match canvas.room.cells.len() {
            1 if needs == Some(What::Frost) => Outline::Box,
            1 => *self.dice.weigh(&OUTLINES)?,
            // Their form is enough.
            BENT => Outline::Box,
            _ if needs.is_some() => Outline::Notched,
            _ => *self.dice.weigh(&LARGE)?,
        };
        /// The thinnest and thickest walls, across and down.
        const WALLS: [(i64, i64); 2] = [(1, 3), (0, 2)];
        /// The largest notch, in a small room and in a large one.
        const NOTCH_WIDE: [i64; 2] = [4, 7];
        const NOTCH_HIGH: [i64; 2] = [3, 6];
        /// Notches are in all four corners two times out of three.
        const ALL_FOUR: (i64, i64) = (2, 3);
        const ROUND: (i64, i64) = (2, 3);
        /// From the walls to the block in the middle of a ring.
        const RING_ACROSS: (i64, i64) = (4, 6);
        const RING_DOWN: [i64; 2] = [3, 4];
        /// How thick a wall that the way bends around is, and the gap in it.
        const THICK: i64 = 4;
        const GAP: i64 = 4;
        let middle = canvas.middle();
        let is_wide = usize::from(size.0 > ROOM.0);
        let is_high = usize::from(size.1 > ROOM.1);
        match outline {
            Outline::Box => {}
            Outline::Small => {
                let edge: [i64; 2] = WALLS.map(|(least, most)| self.dice.between(least, most));
                canvas.fill(
                    [(left, left + edge[0] - 1), (top, top + size.1 - 1)],
                    true,
                    b'#',
                );
                canvas.fill(
                    [(left, left + size.0 - 1), (top, top + edge[1] - 1)],
                    true,
                    b'#',
                );
            }
            Outline::Notched => {
                let wide = self.dice.between(2, NOTCH_WIDE[is_wide]);
                let high = self.dice.between(2, NOTCH_HIGH[is_high]);
                let corner = [(left, left + wide - 1), (top, top + high - 1)];
                // All four corners, or those of one side.
                if often(&mut self.dice, ALL_FOUR) {
                    canvas.fill(corner, true, b'#');
                } else {
                    let right = (left + size.0 - wide, left + size.0 - 1);
                    canvas.fill(corner, false, b'#');
                    canvas.fill([right, corner[1]], false, b'#');
                }
            }
            Outline::Round => {
                let steps = self.dice.between(ROUND.0, ROUND.1);
                for step in 0..steps {
                    let wide = (steps - step) * 2 - 1;
                    let row = top + step;
                    canvas.fill([(left, left + wide - 1), (row, row)], true, b'#');
                }
            }
            Outline::Ring => {
                let margin = (
                    self.dice.between(RING_ACROSS.0, RING_ACROSS.1),
                    RING_DOWN[is_high],
                );
                let block = [
                    (left + margin.0, middle.0 - 1),
                    (top + margin.1, middle.1 - 1),
                ];
                canvas.fill(block, true, b'#');
            }
            Outline::Bends => {
                let first = self.dice.comes_true(1, 2);
                let (long, short) = if size.0 > size.1 {
                    size
                } else {
                    (size.1, size.0)
                };
                let walls = [1, 2];
                for (number, part) in walls.into_iter().enumerate() {
                    let at = long * part / (walls.len() as i64 + 1) - THICK / 2;
                    let from_start = first == (number == 0);
                    let side = if from_start {
                        (0, short - GAP - 1)
                    } else {
                        (GAP, short - 1)
                    };
                    let block = [(at, at + THICK - 1), side];
                    let [columns, rows] = if size.0 > size.1 {
                        block
                    } else {
                        [block[1], block[0]]
                    };
                    canvas.fill(
                        [
                            (left + columns.0, left + columns.1),
                            (top + rows.0, top + rows.1),
                        ],
                        false,
                        b'#',
                    );
                }
            }
        }
        Some(())
    }

    /// Puts something on the floor.
    fn lay_floor(
        &mut self,
        canvas: &mut Canvas,
        doors: &[Door],
        needs: Option<What>,
    ) -> Option<()> {
        let [across, down] = canvas.room.bounds();
        let (left, top) = (across.start, down.start);
        let size = (across.end - left, down.end - top);
        let middle = canvas.middle();
        let sunken = canvas.sunken;
        let motif = match (canvas.room.role, needs) {
            (Role::Ruler | Role::Captain, _) => {
                // Room to fight, and a pillar in each corner.
                for down in [0, size.1 - 2] {
                    canvas.fill([(left, left), (top + down, top + down)], false, b'P');
                    let right = left + size.0 - 1;
                    canvas.fill([(right, right), (top + down, top + down)], false, b'P');
                }
                return Some(());
            }
            (_, Some(What::Frost)) => Motif::Moat,
            _ => *self.dice.weigh(&MOTIFS)?,
        };
        /// Least and most of each, in tiles.
        const PILLARS_APART: (i64, i64) = (3, 5);
        const FIRST_PILLAR: [(i64, i64); 2] = [(1, 3), (1, 2)];
        const POOL: [(i64, i64); 2] = [(2, 3), (1, 2)];
        const WIDEST_POOL: i64 = 8;
        const HIGHEST_POOL: i64 = 5;
        const HUB: [(i64, i64); 2] = [(1, 3), (1, 2)];
        const MOAT_WIDE: (i64, i64) = (3, 4);
        let mut some = |(least, most): (i64, i64)| self.dice.between(least, most);
        match motif {
            Motif::Bare => {}
            Motif::Pillars => {
                let apart = some(PILLARS_APART);
                let rows = some(PILLARS_APART);
                let first: [i64; 2] = FIRST_PILLAR.map(&mut some);
                for row in (first[1]..size.1 / 2 - 1).step_by(rows as usize) {
                    for column in (first[0]..size.0 / 2 - 1).step_by(apart as usize) {
                        pillar(canvas, (left + column, top + row), size);
                    }
                }
            }
            Motif::Pools => {
                let [from_left, from_top] = POOL.map(&mut some);
                let (columns, rows) = ((size.0 / 2 - 2).max(2), (size.1 / 2 - 2).max(1));
                let wide = some((2, (columns - from_left + 1).clamp(2, WIDEST_POOL)));
                let high = some((2, (rows - from_top + 2).clamp(2, HIGHEST_POOL)));
                let pool = [
                    (left + from_left, left + from_left + wide - 1),
                    (top + from_top, top + from_top + high - 1),
                ];
                canvas.fill(pool, true, sunken);
            }
            Motif::Trenches => {
                let thick = some((1, 2));
                if self.dice.comes_true(1, 2) {
                    let columns = (left, left + thick);
                    canvas.fill([columns, (top, top + size.1 - 1)], true, sunken);
                } else {
                    let rows = (top, top + thick);
                    canvas.fill([(left, left + size.0 - 1), rows], true, sunken);
                }
            }
            Motif::Causeways => {
                let hub: [i64; 2] = HUB.map(&mut some);
                for row in middle.1 - hub[1]..=middle.1 + hub[1] {
                    canvas.kept.extend(
                        (middle.0 - hub[0]..=middle.0 + hub[0]).map(|column| (column, row)),
                    );
                }
                for &(inside, way) in doors {
                    causeway(canvas, inside[0], way, middle);
                }
                let whole = [(left, left + size.0 - 1), (top, top + size.1 - 1)];
                canvas.fill(whole, false, sunken);
            }
            Motif::Moat => {
                let bridge = needs != Some(What::Frost);
                let sunken = if bridge { sunken } else { b'~' };
                let (wide, high) = (some(MOAT_WIDE), 2);
                let inner = (1, if size.1 > ROOM.1 { 1 } else { 0 });
                let island: BTreeSet<_> = (middle.1 - 1 - inner.1..=middle.1 + inner.1)
                    .flat_map(|row| {
                        (middle.0 - inner.0..=middle.0 + inner.0).map(move |column| (column, row))
                    })
                    .collect();
                if !bridge && island.iter().any(|place| canvas.kept.contains(place)) {
                    return None;
                }
                canvas.kept.extend(island);
                if bridge {
                    let below = middle.1 + inner.1;
                    for row in below..=below + high + 1 {
                        canvas.kept.extend([(middle.0 - 1, row), (middle.0, row)]);
                    }
                }
                let moat = [
                    (middle.0 - inner.0 - wide + 1, middle.0 + inner.0 + wide - 1),
                    (middle.1 - 1 - inner.1 - high, middle.1 + inner.1 + high),
                ];
                canvas.fill(moat, false, sunken);
            }
        }
        Some(())
    }

    fn place_chest(
        &mut self,
        canvas: &mut Canvas,
        doors: &[Door],
        needs: Option<What>,
        task: bool,
    ) -> Option<()> {
        if canvas.room.holds.is_none() {
            return Some(());
        }
        /// It is in the middle one time out of three.
        const MIDDLE: (i64, i64) = (1, 3);
        let middle = canvas.middle();
        let place = if canvas.room.role == Role::Captain {
            (middle.0, middle.1 - 2)
        } else if needs == Some(What::Frost) {
            (middle.0, middle.1 - 1)
        } else if often(&mut self.dice, MIDDLE) && canvas.is_floor(middle) {
            middle
        } else {
            // Far from all ways in, and with a wall behind it.
            let found = canvas.walk(doors.first()?.0[0], false);
            let far = |place: &TilePlace| {
                let ways = doors.iter().map(|(inside, _)| apart(inside[0], *place));
                ways.min().unwrap_or(0)
            };
            let fit = found.iter().filter(|(column, row)| {
                let above = canvas.room.letter((*column, row - 1));
                !canvas.kept.contains(&(*column, *row)) && above == b'#'
            });
            *fit.max_by_key(|place| far(place))?
        };
        if !canvas.is_floor(place) {
            return None;
        }
        let waits = task || needs == Some(What::Bolt);
        canvas.room.set(place, if waits { b'c' } else { b'C' });
        Some(())
    }

    /// Lets someone live there, or asks for something else to do.
    fn settle(&mut self, canvas: &mut Canvas, doors: &[Door], task: bool) -> Option<()> {
        /// How often nobody is there, or plates are, or traps as well.
        const NOBODY: (i64, i64) = (1, 5);
        const PLATES: (i64, i64) = (1, 5);
        const TRAPS: (i64, i64) = (1, 4);
        /// Tiles between captains, and from every way in to whoever is there.
        const CAPTAINS_APART: i64 = 3;
        const FROM_DOORS: i64 = 3;
        let recipe = self.recipe;
        let role = canvas.room.role;
        let middle = canvas.middle();
        let group = match role {
            Role::Entrance if !task => return Some(()),
            Role::Captain => recipe.captains,
            Role::Ruler => {
                let before = self
                    .rooms
                    .iter()
                    .filter(|room| room.role == Role::Ruler && !room.plan.is_empty());
                let number = before.count();
                let (column, row) = (middle.0 - 1, middle.1 - 2);
                let letter = *recipe.rulers.as_bytes().get(number)?;
                canvas.room.set((column, row), letter);
                return Some(());
            }
            _ if !task && often(&mut self.dice, NOBODY) => return Some(()),
            _ => self.dice.pick(recipe.groups)?,
        };
        if role == Role::Captain {
            let count = group.len() as i64;
            for (number, letter) in group.bytes().enumerate() {
                let column = middle.0 - 1 + (2 * number as i64 + 1 - count) * CAPTAINS_APART;
                canvas.room.set((column, middle.1 + 1), letter);
            }
            return Some(());
        }
        // Plates to step on now and then, in place of a fight.
        let plates = canvas.room.holds.is_some() && task && often(&mut self.dice, PLATES);
        let group = if plates { "xxx" } else { group };
        let found = canvas.walk(doors.first()?.0[0], false);
        let free = found.iter().filter(|place| {
            let far = doors
                .iter()
                .all(|(inside, _)| apart(inside[0], **place) > FROM_DOORS);
            let chest = canvas.room.chest();
            far && canvas.is_floor(**place) && chest.is_none_or(|chest| apart(chest, **place) > 1)
        });
        let mut free: Vec<_> = free.copied().collect();
        self.dice.shuffle(&mut free);
        // Large rooms have room for more.
        let times = canvas.room.cells.len().div_ceil(2);
        let all = group.bytes().cycle().take(group.len() * times);
        let mut taken: Vec<TilePlace> = Vec::new();
        for letter in all {
            let place = free
                .iter()
                .find(|place| taken.iter().all(|other| apart(*other, **place) > 2));
            let place = *place?;
            taken.push(place);
            canvas.room.set(place, letter);
        }
        if !plates && canvas.room.cells.len() <= 2 && role == Role::Common {
            canvas.room.traps = often(&mut self.dice, TRAPS);
        }
        Some(())
    }

    /// Braziers that burn, or wait for it.
    fn light(&mut self, canvas: &mut Canvas, needs: Option<What>) {
        /// One room out of three has no lights.
        const WITHOUT: (i64, i64) = (1, 3);
        /// From the walls, across and down.
        const ACROSS: (i64, i64) = (2, 4);
        const DOWN: (i64, i64) = (1, 3);
        let [across, down] = canvas.room.bounds();
        let letter = if needs == Some(What::Bolt) {
            b'B'
        } else {
            b'L'
        };
        let wanted = if letter == b'B' { 2 } else { SIDES.len() };
        if letter == b'L' && canvas.room.role == Role::Common && often(&mut self.dice, WITHOUT) {
            return;
        }
        let edge = (
            self.dice.between(ACROSS.0, ACROSS.1),
            self.dice.between(DOWN.0, DOWN.1),
        );
        let (left, right) = (across.start + edge.0, across.end - 1 - edge.0);
        let (top, bottom) = (down.start + edge.1, down.end - 1 - edge.1);
        let all = [(left, top), (right, top), (left, bottom), (right, bottom)];
        for place in all.into_iter().take(wanted) {
            if canvas.is_floor(place) && !canvas.kept.contains(&place) {
                canvas.room.set(place, letter);
            }
        }
    }
}

/// Makes way from each door to the first floor behind the walls.
fn keep_ways(canvas: &mut Canvas, doors: &[Door]) -> Option<()> {
    const LONGEST: i64 = 5;
    for &(inside, way) in doors {
        let pair = |step: i64| inside.map(|(x, y)| (x + way.0 * step, y + way.1 * step));
        let free =
            (0..=LONGEST).find(|step| pair(*step).iter().all(|place| canvas.is_floor(*place)))?;
        for place in (0..free + 2).flat_map(pair) {
            canvas.room.set(place, b'.');
            canvas.kept.insert(place);
        }
    }
    Some(())
}

/// Keeps a way two tiles wide from a door to a place.
fn causeway(canvas: &mut Canvas, from: TilePlace, way: Cell, to: TilePlace) {
    let mut keep = |(column, row): TilePlace| {
        canvas.kept.extend([
            (column, row),
            (column + 1, row),
            (column, row + 1),
            (column + 1, row + 1),
        ]);
    };
    let (mut column, mut row) = from;
    // Straight in first, and then to the side.
    let upright_first = way.0 == 0;
    for upright in [upright_first, !upright_first] {
        loop {
            keep((column, row));
            let step = if upright {
                (to.1 - row).signum()
            } else {
                (to.0 - column).signum()
            };
            if step == 0 {
                break;
            }
            if upright {
                row += step;
            } else {
                column += step;
            }
        }
    }
}

/// Four pillars, mirrored. Each needs the tile below it.
fn pillar(canvas: &mut Canvas, (column, row): TilePlace, size: (i64, i64)) {
    let [across, down] = canvas.room.bounds();
    let (right, below) = (
        across.start + across.end - 1 - column,
        down.start + size.1 - 2 - (row - down.start),
    );
    for place in [(column, row), (right, row), (column, below), (right, below)] {
        let foot = (place.0, place.1 + 1);
        let free = |place| canvas.is_floor(place) && !canvas.kept.contains(&place);
        if free(place) && free(foot) {
            canvas.room.set(place, b'P');
        }
    }
}

/// Whether the hero gets from every door to every other, to the chest and to
/// whatever there is to do.
fn check(canvas: &Canvas, doors: &[Door], needs: Option<What>) -> bool {
    const SHOT: i64 = 8;
    let room = &canvas.room;
    let Some((first, _)) = doors.first() else {
        return false;
    };
    let found = canvas.walk(first[0], false);
    let near = |found: &BTreeSet<TilePlace>, place| {
        beside(place).iter().any(|place| found.contains(place))
    };
    let meets = doors
        .iter()
        .all(|(inside, _)| inside.iter().all(|place| found.contains(place)));
    let chest = room.chest().is_none_or(|chest| {
        if needs == Some(What::Frost) {
            !near(&found, chest) && near(&canvas.walk(first[0], true), chest)
        } else {
            near(&found, chest)
        }
    });
    let braziers = room.places().filter(|(_, letter)| *letter == b'B');
    let braziers: Vec<_> = braziers.map(|(place, _)| place).collect();
    let lit = braziers.iter().all(|brazier| {
        SIDES.iter().any(|side| {
            let line = (1..=SHOT).map(|far| (brazier.0 + side.0 * far, brazier.1 + side.1 * far));
            let mut line = line.take_while(|place| {
                let blocks = matches!(room.letter(*place), b'#' | b'P' | b'B' | b'L' | b'C');
                !blocks && room.letter((place.0, place.1 - 1)) != b'P'
            });
            line.any(|place| found.contains(&place))
        })
    });
    let wanted = needs != Some(What::Bolt) || braziers.len() >= 2;
    let alive = room
        .places()
        .filter(|(_, letter)| letter.is_ascii_alphabetic() && !b"BPLCc".contains(letter));
    // Those who fly may be over a pit in a room that was drawn by hand.
    let plates = alive.filter(|(_, letter)| *letter == b'x');
    // Something has to be left of the floor.
    const FLOOR: i64 = 5;
    let floor = found.len() as i64 * FLOOR >= ROOM.0 * ROOM.1;
    let mut plates = plates.map(|(place, _)| place);
    meets && chest && lit && wanted && floor && plates.all(|place| found.contains(&place))
}
