//! Walls, floors and pits of halls, joined at every angle.
//!
//! Each dot looks for the nearest dot on the other side of the edge. The side
//! that one is on says which way the bricks run, and how far away it is says
//! which part of the wall this is. So two walls meet in a clean diagonal at any
//! corner, whether it points into a room or out of it.

use std::sync::Arc;

use z3_engine::drawing::artwork::Image;

use crate::art::{self, Color, Dot};
use crate::sheet::{picture, pictures};
use crate::terrain::over;

const TILE: i64 = 16;

/// Some way from a tile, in tiles.
pub type Away = (i64, i64);

/// Where the nearest dot beyond an edge is, as the numbers of the wall
/// pictures have it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Side {
    Below,
    Above,
    Right,
    Left,
}

/// How wide the edge of something sunken is on each side, in dots.
#[derive(Clone, Copy, Debug)]
pub struct Lip {
    pub above: i64,
    pub below: i64,
    pub beside: i64,
    /// Whether it is a curb of the floor's trim, or shows the wall below.
    pub curb: bool,
}

impl Lip {
    pub const PIT: Self = Self {
        above: 15,
        below: 3,
        beside: 5,
        curb: false,
    };
    pub const WATER: Self = Self {
        above: 8,
        below: 6,
        beside: 6,
        curb: true,
    };
}

#[derive(Debug)]
pub struct Masonry {
    /// The top, then the near and the far part for each side.
    walls: Vec<Arc<Image>>,
    trims: Vec<Arc<Image>>,
    edge: Arc<Image>,
    pub floor: Arc<Image>,
}

/// The way across and down from a dot in a tile to another tile, in dots.
fn way((x, y): Away, (across, down): Away) -> Away {
    let part = |dot: i64, tile: i64| {
        let first = tile * TILE;
        let last = first + TILE - 1;
        if dot < first {
            first - dot
        } else {
            (last - dot).min(0)
        }
    };
    (part(x, across), part(y, down))
}

/// The nearest dot of all tiles for which `is_beyond` holds: how far it is,
/// and where. `measure` says how far a way is.
fn nearest(
    dot: Away,
    reach: i64,
    is_beyond: impl Fn(Away) -> bool,
    measure: impl Fn(Away) -> (i64, i64),
) -> Option<(i64, Side)> {
    let mut best: Option<(i64, Side)> = None;
    for down in -reach..=reach {
        for across in -reach..=reach {
            if !is_beyond((across, down)) {
                continue;
            }
            let way = way(dot, (across, down));
            let (far_across, far_down) = measure(way);
            let far = far_across.max(far_down);
            let upright = far_down >= far_across;
            let side = match (upright, if upright { way.1 } else { way.0 } > 0) {
                (true, true) => Side::Below,
                (true, false) => Side::Above,
                (false, true) => Side::Right,
                (false, false) => Side::Left,
            };
            if best.is_none_or(|(least, _)| far < least) {
                best = Some((far, side));
            }
        }
    }
    best
}

/// How many sides a tile has, each with pictures of its own.
const SIDES: usize = 4;

const fn plain((across, down): Away) -> (i64, i64) {
    (across.abs(), down.abs())
}

/// The dot of a picture for one side, so far behind its edge.
fn dot_of(image: &Image, side: Side, (x, y): Away, behind: i64) -> Dot {
    let (first, last) = (behind % TILE, TILE - 1 - behind % TILE);
    let (x, y) = match side {
        Side::Below => (x, last),
        Side::Above => (x, first),
        Side::Right => (last, y),
        Side::Left => (first, y),
    };
    image.row(y as usize)[x as usize]
}

fn paint(dot: impl Fn(Away) -> Dot) -> Arc<Image> {
    art::paint(TILE as usize, TILE as usize, |x, y| {
        dot((x.into(), y.into()))
    })
}

impl Masonry {
    /// Takes the pictures whose names begin with `prefix`.
    #[must_use]
    pub fn new(prefix: &str) -> Self {
        let own = |name: &str| format!("{prefix}{name}");
        let black = art::flat(Color::default());
        let walls = pictures(&own("wall"));
        Self {
            walls: walls.iter().map(|image| over(image, &black)).collect(),
            trims: pictures(&own("trim")),
            edge: over(&picture(&own("pit-edge")), &black),
            floor: picture(&own("floor")),
        }
    }

    /// The top of walls far from any floor.
    #[must_use]
    pub fn top(&self) -> Arc<Image> {
        self.walls[0].clone()
    }

    /// The side of a wall, seen from below.
    #[must_use]
    pub fn face(&self) -> Arc<Image> {
        self.walls[1].clone()
    }

    /// A tile of a wall. `is_wall` says whether there is one some way from it.
    pub fn wall(&self, is_wall: impl Fn(Away) -> bool) -> Arc<Image> {
        paint(|(x, y)| {
            let found = nearest((x, y), 2, |away| !is_wall(away), plain);
            match found.map(|(far, side)| (far - 1, side)) {
                Some((behind @ 0..32, side)) => {
                    let image = &self.walls[1 + (behind / TILE) as usize * SIDES + side as usize];
                    dot_of(image, side, (x, y), behind)
                }
                _ => self.walls[0].row(y as usize)[x as usize],
            }
        })
    }

    /// A tile of the floor, with a trim along every wall.
    pub fn ground(&self, is_wall: impl Fn(Away) -> bool) -> Arc<Image> {
        let trims = paint(|dot| {
            let Some((far @ 1..=TILE, side)) = nearest(dot, 1, &is_wall, plain) else {
                return Dot::default();
            };
            dot_of(self.trim(side), side, dot, far - 1)
        });
        over(&trims, &self.floor)
    }

    /// The trims are in the order above, below, left, right.
    fn trim(&self, side: Side) -> &Image {
        const ABOVE: usize = 0;
        const BELOW: usize = 1;
        const LEFT: usize = 2;
        const RIGHT: usize = 3;
        &self.trims[match side {
            Side::Above => ABOVE,
            Side::Below => BELOW,
            Side::Left => LEFT,
            Side::Right => RIGHT,
        }]
    }

    /// A tile of something below the floor, such as a pit. `is_same` says
    /// whether that goes on some way from it.
    pub fn sunken(&self, inside: &Image, lip: Lip, is_same: impl Fn(Away) -> bool) -> Arc<Image> {
        const WHOLE: i64 = 256;
        const OUTLINE: Dot = [20, 14, 24, 255];
        /// How bright it is at the edge. It gets darker from there.
        const BRIGHTEST: i64 = WHOLE * 5 / 4;
        let measure = |(across, down): Away| {
            let high = if down < 0 { lip.above } else { lip.below };
            (across.abs() * WHOLE / lip.beside, down.abs() * WHOLE / high)
        };
        paint(|(x, y)| {
            let below = inside.row(y as usize)[x as usize];
            let Some((far, side)) = nearest((x, y), 1, |away| !is_same(away), measure) else {
                return below;
            };
            let size = match side {
                Side::Above => lip.above,
                Side::Below => lip.below,
                Side::Left | Side::Right => lip.beside,
            };
            let behind = far * size / WHOLE;
            if far > WHOLE {
                return below;
            }
            if lip.curb {
                // The trim is half a tile wide.
                let part = (behind - 1).max(0) * TILE / 2 / size;
                return dot_of(self.trim(side), side, (x, y), part);
            }
            if behind <= 1 && side != Side::Above || behind >= size {
                return OUTLINE;
            }
            let image = match side {
                Side::Above => &self.edge,
                _ => &self.walls[1 + side as usize],
            };
            let [red, green, blue, _] = dot_of(image, side, (x, y), behind);
            let light = BRIGHTEST - far / 2;
            let dim = |part: u8| {
                let part = i64::from(part) * light / WHOLE;
                part.min(u8::MAX.into()) as u8
            };
            [dim(red), dim(green), dim(blue), u8::MAX]
        })
    }
}
