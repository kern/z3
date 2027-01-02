//! Pictures for the quests, drawn by the program itself.

use std::ops::{Range, RangeInclusive};
use std::sync::{Arc, LazyLock};

use crate::letters::LETTERS;
use z3_engine::drawing::artwork::Image;
use z3_engine::overworld::land::TILE_SIZE;

pub type Color = [u8; 3];
/// A dot of a picture: red, green and blue, and how solid it is.
pub type Dot = [u8; 4];

/// A dot that is not there.
pub const NOTHING: Dot = [0; 4];

/// Dots across and down a tile, half of them, and the last.
const TILE: i32 = TILE_SIZE as i32;
const HALF_TILE: i32 = TILE / 2;
const LAST: i32 = TILE - 1;

#[must_use]
pub const fn solid([red, green, blue]: Color) -> Dot {
    [red, green, blue, u8::MAX]
}

fn tile(dot: impl Fn(i32, i32) -> Dot) -> Arc<Image> {
    paint(TILE as usize, TILE as usize, dot)
}

/// How far a dot is from the middle of a square, in half dots.
const fn from_middle((x, y): (i32, i32), size: i32) -> (i32, i32) {
    (2 * x - (size - 1), 2 * y - (size - 1))
}

/// How far a dot of a tile is from the closest edge.
fn from_edge(x: i32, y: i32) -> i32 {
    x.min(LAST - x).min(y.min(LAST - y))
}

/// A tile has four studs, in the middle of its quarters.
const fn is_stud(x: i32, y: i32) -> bool {
    const APART: i32 = HALF_TILE;
    const FIRST: i32 = 3;
    x % APART == FIRST && y % APART == FIRST
}

/// Two boards on a tile, whose ends are not above each other.
const fn is_between_boards(x: i32, y: i32) -> bool {
    const HIGH: i32 = HALF_TILE;
    y % HIGH == 0 || (x + y / HIGH * HIGH) % TILE == 0
}

/// A picture from letters, each with its color. All others are see-through.
#[must_use]
pub fn draw(rows: &[&str], colors: &[(char, Color)]) -> Arc<Image> {
    let dot = |letter| {
        let color = colors.iter().find(|(name, _)| *name == letter);
        color.map_or(NOTHING, |(_, color)| solid(*color))
    };
    let dots = rows.iter().flat_map(|row| row.chars().map(dot)).collect();
    Arc::new(Image::new(rows[0].len(), dots))
}

/// A picture from a rule for each dot.
#[must_use]
pub fn paint(width: usize, height: usize, dot: impl Fn(i32, i32) -> Dot) -> Arc<Image> {
    let dots = (0..height as i32).flat_map(|y| (0..width as i32).map(move |x| (x, y)));
    Arc::new(Image::new(width, dots.map(|(x, y)| dot(x, y)).collect()))
}

/// The same scattered number for the same place.
#[must_use]
pub const fn scatter(x: i64, y: i64) -> u64 {
    // Numbers from SplitMix64 and XXH64, which mix well.
    const ACROSS: u64 = 0x9e37_79b9_7f4a_7c15;
    const DOWN: u64 = 0xc2b2_ae3d_27d4_eb4f;
    const AGAIN: u64 = 0xbf58_476d_1ce4_e5b9;
    const TURN: u32 = 31;
    const FIRST: u32 = 29;
    const LAST: u32 = 32;
    let mixed = x.cast_unsigned().wrapping_mul(ACROSS)
        ^ y.cast_unsigned().wrapping_mul(DOWN).rotate_left(TURN);
    let mixed = (mixed ^ (mixed >> FIRST)).wrapping_mul(AGAIN);
    mixed ^ (mixed >> LAST)
}

#[must_use]
pub fn shade(color: Color, change: i32) -> Dot {
    let part = |value: u8| (i32::from(value) + change).clamp(0, u8::MAX.into()) as u8;
    solid(color.map(part))
}

/// A tile with a grainy surface.
#[must_use]
pub fn grainy(color: Color, grain: u64, seed: i64) -> Arc<Image> {
    tile(|x, y| {
        let grain = scatter(i64::from(x) + seed * TILE_SIZE, i64::from(y)) % (grain + 1);
        shade(color, grain as i32)
    })
}

/// A tile with a round thing on it.
#[must_use]
pub fn round_on(ground: Color, thing: Color, radius: i32) -> Arc<Image> {
    const GRAINS: u64 = 14;
    /// It gets darker to the bottom right, and toward its edge.
    const SLOPE: i32 = 2;
    const ROUND: i32 = 12;
    tile(|x, y| {
        let (across, down) = from_middle((x, y), TILE);
        let distance = across * across + down * down;
        let grain = (scatter(i64::from(x), i64::from(y)) % GRAINS) as i32;
        if distance > (2 * radius).pow(2) {
            shade(ground, grain / 2)
        } else {
            shade(thing, grain - (across + down) * SLOPE - distance / ROUND)
        }
    })
}

/// Water, one of its four moments.
#[must_use]
pub fn water(color: Color, moment: i32) -> Arc<Image> {
    /// Rows from one wave to the next, and how it bends along a tile.
    const APART: i32 = 8;
    const BEND: [i32; 4] = [0, 1, 2, 1];
    const PART: i32 = TILE / BEND.len() as i32;
    const CREST: i32 = 34;
    const RIPPLE: i32 = -4;
    tile(|x, y| {
        let wave = (y + moment * 2 + BEND[(x / PART) as usize]).rem_euclid(APART);
        shade(color, if wave == 0 { CREST } else { (y & 1) * RIPPLE })
    })
}

const HERO_FRONT: [&str; 21] = [
    "................",
    ".....gggggg.....",
    "....gggggggg....",
    "...gggggggggg...",
    "...hhsssssshh...",
    "...hssssssssh...",
    "...hsbssssbsh...",
    "....ssssssss....",
    ".....ssssss.....",
    "....gggggggg....",
    "...gggggggggg...",
    "..gggggggggggg..",
    "..ggggggggggdg..",
    "..gg.gggggg.gg..",
    "..ss.dddddd.ss..",
    ".....gggggg.....",
    "....gggggggg....",
    "....gggggggg....",
    "....dddddddd....",
    ".....ss..ss.....",
    "....bbb..bbb....",
];
const HERO_BACK: [&str; 9] = [
    "................",
    ".....gggggg.....",
    "....gggggggg....",
    "...gggggggggg...",
    "...gggggggggg...",
    "...hggggggggh...",
    "...hhgggggghh...",
    "....hhhhhhhh....",
    ".....hhhhhh.....",
];
const HERO_SIDE: [&str; 21] = [
    "................",
    ".....ggggg......",
    "...ggggggggg....",
    "..ggggggggggg...",
    ".ggghhhsssss....",
    ".gg.hhssssss....",
    "....hhsssbss....",
    ".....ssssssss...",
    "......sssss.....",
    ".....ggggggg....",
    "....ggggggggg...",
    "....gggdgggg....",
    "....gggdgggg....",
    "....gggddgggs...",
    "....dddddddss...",
    ".....ggggggg....",
    "....ggggggggg...",
    "....ggggggggg...",
    "....ddddddddd...",
    "......ss.ss.....",
    ".....bbb.bbb....",
];
const HERO_COLORS: [(char, Color); 5] = [
    ('g', [58, 150, 74]),
    ('d', [38, 104, 56]),
    ('h', [150, 92, 40]),
    ('s', [244, 200, 154]),
    ('b', [96, 56, 40]),
];

fn mirror(image: &Image) -> Arc<Image> {
    let rows = (0..image.height()).flat_map(|row| image.row(row).iter().rev().copied());
    Arc::new(Image::new(image.width(), rows.collect()))
}

/// The hero lifts one foot, the other, or none.
fn step(image: &Image, step: usize) -> Arc<Image> {
    /// The rows of the ankles and the soles.
    const ANKLES: usize = 19;
    const SOLES: usize = 20;
    let mut rows: Vec<Vec<_>> = (0..image.height())
        .map(|row| image.row(row).to_vec())
        .collect();
    let half = image.width() / 2;
    let lifted = match step {
        1 => 0..half,
        2 => half..image.width(),
        _ => 0..0,
    };
    for x in lifted {
        rows[ANKLES][x] = rows[SOLES][x];
        rows[SOLES][x] = NOTHING;
    }
    Arc::new(Image::new(image.width(), rows.concat()))
}

/// The hero by direction (up, down, left, right) and step.
pub static HERO: LazyLock<[[Arc<Image>; 3]; 4]> = LazyLock::new(|| {
    let mut back = HERO_FRONT;
    back[..HERO_BACK.len()].copy_from_slice(&HERO_BACK);
    let right = draw(&HERO_SIDE, &HERO_COLORS);
    let views = [
        draw(&back, &HERO_COLORS),
        draw(&HERO_FRONT, &HERO_COLORS),
        mirror(&right),
        right,
    ];
    views.map(|view| [0, 1, 2].map(|number| step(&view, number)))
});

pub const SWORD_ANGLES: usize = 16;
/// A sword that points in one of sixteen directions, clockwise from the
/// right, from the middle of a square of 48 dots.
pub static SWORD: LazyLock<Vec<Arc<Image>>> = LazyLock::new(|| {
    const SIZE: i32 = TILE * 3;
    /// How far from the hero its parts begin and end.
    const GRIP: f32 = 4.0;
    const GUARD: f32 = 7.0;
    const BLADE: f32 = 10.0;
    const TIP: f32 = 21.0;
    const POINT: f32 = 22.0;
    /// Half of how wide they are.
    const GUARD_WIDE: f32 = 3.5;
    const GRIP_WIDE: f32 = 1.5;
    const SHINE_WIDE: f32 = 0.8;
    const BLADE_WIDE: f32 = 1.9;
    const GOLD: Dot = [214, 160, 40, 255];
    const LEATHER: Dot = [120, 72, 40, 255];
    const SHINE: Dot = [250, 252, 255, 255];
    const STEEL: Dot = [168, 186, 214, 255];
    let sword = |number| {
        let angle = number as f32 * std::f32::consts::TAU / SWORD_ANGLES as f32;
        let middle = (SIZE - 1) as f32 / 2.0;
        paint(SIZE as usize, SIZE as usize, |x, y| {
            let (x, y) = (x as f32 - middle, y as f32 - middle);
            let along = x * angle.cos() + y * angle.sin();
            let beside = (y * angle.cos() - x * angle.sin()).abs();
            match along {
                GUARD..BLADE if beside < GUARD_WIDE => GOLD,
                GRIP..BLADE if beside < GRIP_WIDE => LEATHER,
                BLADE..POINT if beside < SHINE_WIDE => SHINE,
                BLADE..TIP if beside < BLADE_WIDE => STEEL,
                _ => NOTHING,
            }
        })
    };
    (0..SWORD_ANGLES).map(sword).collect()
});

/// A dot of a shadow, which is twice as wide as high. It reaches so far from
/// the middle: in half dots, times themselves.
const fn shadow_dot((x, y): (i32, i32), (width, height): (i32, i32), reach: i32) -> Dot {
    const DARK: u8 = 80;
    let (across, down) = (2 * x - (width - 1), (2 * y - (height - 1)) * 2);
    let is_dark = across * across + down * down < reach;
    [0, 0, 0, if is_dark { DARK } else { 0 }]
}

/// A dot of the shadow of someone as wide as a tile.
const fn wide_shadow(x: i32, y: i32) -> Dot {
    const REACH: i32 = 210;
    shadow_dot((x, y), (TILE, HALF_TILE), REACH)
}

/// A dark patch below someone.
pub static SHADOW: LazyLock<Arc<Image>> = LazyLock::new(|| {
    const SIZE: (i32, i32) = (14, 6);
    const REACH: i32 = 170;
    paint(SIZE.0 as usize, SIZE.1 as usize, |x, y| {
        shadow_dot((x, y), SIZE, REACH)
    })
});

/// [`SHADOW`] for someone as wide as a tile.
#[must_use]
pub fn shadow() -> Vec<Arc<Image>> {
    vec![paint(TILE as usize, HALF_TILE as usize, wide_shadow)]
}

/// Small pictures for the engine's effects, where the original has its own.
#[must_use]
pub fn effects() -> Vec<Arc<Image>> {
    /// Small pictures across the sheet, and the dots of each.
    const COLUMNS: i32 = 16;
    const SMALL: i32 = 8;
    const SIZE: usize = (COLUMNS * SMALL) as usize;
    const LEAF: [&str; 8] = [
        "........", "....dd..", "...dlgd.", "..dlgd..", ".dlggd..", ".dggd...", "..dd....",
        "........",
    ];
    const DARK: Dot = [24, 74, 34, 255];
    const LIGHT: Dot = [120, 200, 90, 255];
    const GREEN: Dot = [58, 146, 58, 255];
    const FOAM: Color = [214, 236, 250];
    /// The numbers that the original's small pictures have.
    const LEAVES: i32 = 0x59;
    const HALF_SHADOW: i32 = 0x6c;
    const SMALL_PUFFS: [i32; 4] = [0x9b, 0xb8, 0xb9, 0xc0];
    const LARGE_PUFFS: [i32; 4] = [0xa8, 0xa9, 0xb4, 0xb5];
    const PUFFS: [Range<i32>; 2] = [0xac..0xb0, 0xbc..0xc0];
    const WATER: Range<i32> = 0xd8..0xdb;
    const RIM: i32 = -70;
    /// How large puffs are, in half dots.
    const SMALLEST: i32 = 3;
    const MIDDLE: i32 = 4;
    const LARGEST: i32 = 6;
    /// The upper of two rows that a ripple is in, and how long it stays in one.
    const RIPPLE: i32 = 3;
    const LONG: i32 = 3;
    const RIPPLES: Dot = [214, 236, 250, 220];
    vec![paint(SIZE, SIZE, |x, y| {
        let (number, x, y) = (y / SMALL * COLUMNS + x / SMALL, x % SMALL, y % SMALL);
        let puff = |radius: i32| {
            let (across, down) = from_middle((x, y), SMALL);
            match radius * radius - across.pow(2) - down.pow(2) {
                ..=0 => NOTHING,
                left if left < radius * 2 => shade(FOAM, RIM),
                _ => solid(FOAM),
            }
        };
        match number {
            LEAVES => match LEAF[y as usize].as_bytes()[x as usize] {
                b'd' => DARK,
                b'l' => LIGHT,
                b'g' => GREEN,
                _ => NOTHING,
            },
            // Half a shadow. The other half is the same turned around.
            HALF_SHADOW => wide_shadow(x, y),
            _ if SMALL_PUFFS.contains(&number) => puff(SMALLEST),
            _ if LARGE_PUFFS.contains(&number) => puff(LARGEST),
            _ if PUFFS.iter().any(|few| few.contains(&number)) => puff(MIDDLE),
            _ if WATER.contains(&number) && y == RIPPLE + (x + number) / LONG % 2 => RIPPLES,
            _ => NOTHING,
        }
    })]
}

/// A blob of some size, flat or stretched.
#[must_use]
pub fn blob(width: i32, height: i32, color: Color) -> Arc<Image> {
    /// From here down it gets narrower again, and how flat that part is.
    const WIDEST: f32 = 0.7;
    const FLAT: f32 = 4.0;
    /// Where the eyes are and how large.
    const EYE: f32 = 0.35;
    const EYE_WIDE: f32 = 0.13;
    const EYE_TOP: f32 = 0.38;
    const EYE_BOTTOM: f32 = 0.62;
    const EYES: Dot = [20, 20, 40, 255];
    const RIM: f32 = 0.82;
    const DARK: i32 = -60;
    /// Where it is as light as its color, and how much lighter it gets above
    /// and to the left.
    const LEVEL: f32 = 0.55;
    const ABOVE: f32 = 90.0;
    const LEFT: f32 = 26.0;
    paint(width as usize, height as usize, |x, y| {
        let across = (2 * x + 1 - width) as f32 / width as f32;
        let down = (y + 1) as f32 / height as f32;
        // Round above, flatter below.
        let edge = across * across
            + if down < WIDEST {
                ((WIDEST - down) / WIDEST).powi(2)
            } else {
                (down - WIDEST).powi(2) * FLAT
            };
        let eye = (across.abs() - EYE).abs() < EYE_WIDE && (EYE_TOP..EYE_BOTTOM).contains(&down);
        match edge {
            1.0.. => NOTHING,
            _ if eye => EYES,
            RIM.. => shade(color, DARK),
            _ => shade(
                color,
                ((LEVEL - down) * ABOVE) as i32 - (across * LEFT) as i32,
            ),
        }
    })
}

#[must_use]
pub fn heart(full: bool) -> Arc<Image> {
    const OUTLINE: Color = [30, 16, 24];
    const FULL: Color = [226, 44, 60];
    const EMPTY: Color = [70, 60, 74];
    let color = if full { FULL } else { EMPTY };
    draw(
        &[
            ".oo.oo.", "offoffo", "offfffo", "offfffo", ".offfo.", "..ofo..", "...o...",
        ],
        &[('o', OUTLINE), ('f', color)],
    )
}

/// Words in one color with a dark edge. Unknown letters leave a gap.
#[must_use]
pub fn words(text: &str, color: Color) -> Arc<Image> {
    const COLUMNS: usize = 5;
    const ROWS: i32 = 8;
    const COLON: [u8; COLUMNS] = [0, 0, 0x24, 0, 0];
    const SLASH: [u8; COLUMNS] = [0x60, 0x10, 0x08, 0x04, 0x03];
    const EDGE: Dot = [16, 14, 26, 255];
    let columns: Vec<u8> = text
        .chars()
        .flat_map(|letter| {
            let found = LETTERS.iter().find(|(name, _)| *name == letter);
            let columns = match letter {
                ':' => COLON,
                '/' => SLASH,
                _ => found.map_or([0; COLUMNS], |(_, columns)| *columns),
            };
            columns.into_iter().chain([0])
        })
        .collect();
    let on = |x: i32, y: i32| {
        let column = usize::try_from(x).ok().and_then(|x| columns.get(x));
        (0..ROWS).contains(&y) && column.is_some_and(|column| column >> y & 1 != 0)
    };
    paint(columns.len() + 2, ROWS as usize + 2, |x, y| {
        let near = (-1..=1).any(|down| (-1..=1).any(|across| on(x - 1 + across, y - 1 + down)));
        match (on(x - 1, y - 1), near) {
            (true, _) => solid(color),
            (_, true) => EDGE,
            _ => NOTHING,
        }
    })
}

const GREEN: Color = [96, 170, 78];
const SAND: Color = [222, 200, 140];
const STONE: Color = [150, 142, 160];
/// Lighter stone, for what is built.
const PALE: Color = [176, 168, 190];
const BRICK: Color = [84, 74, 104];
const BRASS: Dot = [224, 176, 72, 255];
/// What is at the bottom of a pit.
const DARKNESS: Dot = [14, 12, 30, 255];

pub(crate) const DEEP: Color = [28, 88, 168];
pub(crate) const SHALLOW: Color = [76, 150, 206];

/// A tile in one color.
#[must_use]
pub fn flat(color: Color) -> Arc<Image> {
    tile(|_, _| solid(color))
}

type Images = Vec<Arc<Image>>;

fn variants(draw: impl Fn(i64) -> Arc<Image>) -> Images {
    const FORMS: i64 = 4;
    (0..FORMS).map(draw).collect()
}

pub(crate) fn grass() -> Images {
    const GRAIN: u64 = 16;
    variants(|variant| grainy(GREEN, GRAIN, variant))
}

pub(crate) fn sand() -> Images {
    const GRAIN: u64 = 14;
    variants(|variant| grainy(SAND, GRAIN, variant))
}

pub(crate) fn flowers() -> Images {
    const PETALS: [Color; 4] = [
        [240, 220, 80],
        [236, 120, 140],
        [240, 240, 250],
        [160, 120, 230],
    ];
    PETALS.map(|petals| round_on(GREEN, petals, 2)).into()
}

pub(crate) fn waters(color: Color, count: i32) -> Images {
    const MOMENTS: i32 = 3;
    (0..count)
        .map(|moment| water(color, moment % MOMENTS))
        .collect()
}

pub(crate) fn plant(color: Color, radius: i32) -> Images {
    vec![round_on(GREEN, color, radius)]
}

pub(crate) fn rock() -> Images {
    const GRAY: Color = [130, 126, 136];
    const RADIUS: i32 = 7;
    vec![round_on(GREEN, GRAY, RADIUS)]
}

pub(crate) fn tall_grass() -> Images {
    const BLADES: Color = [64, 140, 62];
    /// How light each column of a blade is, which is two dots wide.
    const LIGHTS: [i32; 4] = [18, 6, -8, -22];
    const APART: i32 = LIGHTS.len() as i32 * 2 - 1;
    const SLANT: (i32, i32) = (5, 3);
    const LONG: i32 = 4;
    vec![tile(|x, y| {
        let blade = (x * SLANT.0 + y / LONG * SLANT.1) % APART;
        shade(BLADES, LIGHTS[(blade / 2) as usize])
    })]
}

/// Tall grass that reaches into each corner of a tile.
pub(crate) fn tufts() -> Images {
    let tall = &tall_grass()[0];
    let corner = |(right, below): (bool, bool)| {
        let grass = &grass()[0];
        tile(|x, y| {
            let across = if right { LAST - x } else { x };
            let down = if below { LAST - y } else { y };
            let image = if across + down < HALF_TILE {
                tall
            } else {
                grass
            };
            image.row(y as usize)[x as usize]
        })
    };
    [(false, false), (true, false), (false, true), (true, true)]
        .map(corner)
        .into()
}

/// The fourteen tiles in which `low` meets `high`, by the corners that are
/// high. The border between them can have a color.
#[must_use]
pub fn borders(low: &Image, high: &Image, rim: Option<Color>) -> Images {
    /// All ways in which four corners can be low or high, with the two that
    /// are no border.
    const WAYS: usize = 1 << 4;
    const MIDDLE: f64 = 0.5;
    const WAVES: [f64; 6] = [0.0, 1.0, 1.0, 0.0, -1.0, -1.0];
    const WAVE: f64 = 0.09;
    /// About what the product of the ways to all four sides is in the middle.
    const FAR_FROM_ENDS: f64 = 3200.0;
    /// How high the rim is, from and to.
    const RIM: Range<f64> = 0.4..0.54;
    /// The slope between two corners is flat at both: `part² (3 - 2 part)`.
    const SMOOTH: (f64, f64) = (3.0, 2.0);
    /// The corners' numbers.
    const ABOVE: (usize, usize) = (0, 1);
    const BELOW: (usize, usize) = (2, 3);
    let border = |corners: usize| {
        tile(|x, y| {
            let at = |corner: usize| f64::from(u8::from(corners >> corner & 1 != 0));
            let part = |place: i32| {
                let part = (f64::from(place) + MIDDLE) / f64::from(TILE);
                part * part * (SMOOTH.0 - SMOOTH.1 * part)
            };
            let (across, down) = (part(x), part(y));
            let between =
                |(left, right): (usize, usize)| at(left) * (1.0 - across) + at(right) * across;
            let (above, below) = (between(ABOVE), between(BELOW));
            // Small waves, which end at the sides so that tiles fit together.
            let ends = f64::from(x * (LAST - x) * y * (LAST - y)) / FAR_FROM_ENDS;
            let wave = WAVES[(x + y) as usize % WAVES.len()] * WAVE * ends;
            let height = above * (1.0 - down) + below * down + wave;
            let image = if height > MIDDLE { high } else { low };
            match rim {
                Some(rim) if RIM.contains(&height) => solid(rim),
                _ => image.row(y as usize)[x as usize],
            }
        })
    };
    (1..WAYS - 1).map(border).collect()
}

/// A hedge's parts: the upper row's left end, middle and right end, the same
/// for the lower row, the lower ends that go on below, a column, and the upper
/// ends that go on above.
pub(crate) fn hedge() -> Images {
    const PARTS: i32 = 11;
    /// The parts of the upper and the lower row.
    const UPPER: RangeInclusive<i32> = 0..=2;
    const LOWER: RangeInclusive<i32> = 3..=5;
    /// In the lower row, the trunks begin in this row and the grass in that.
    const TRUNKS: i32 = 5;
    const GRASS: i32 = 12;
    const TRUNK: Color = [46, 60, 56];
    const TRUNKS_APART: i32 = 4;
    const LIT: i32 = 30;
    const OUTLINE: Dot = [16, 40, 24, 255];
    const LEAVES: Color = [30, 84, 48];
    /// How dark the darkest leaf is, and how many lights there are from there.
    const DARKEST: i32 = -20;
    const LIGHTS: u64 = 60;
    let leaf = |x: i32, y: i32| {
        let leaf = scatter(i64::from(x / 2), i64::from(y / 2)) % LIGHTS;
        shade(LEAVES, leaf as i32 + DARKEST)
    };
    let part = |number: i32| {
        let grass = &grass()[0];
        tile(|x, y| {
            if LOWER.contains(&number) && y >= GRASS {
                grass.row(y as usize)[x as usize]
            } else if LOWER.contains(&number) && y >= TRUNKS {
                shade(TRUNK, if (x + y) % TRUNKS_APART == 0 { LIT } else { 0 })
            } else if UPPER.contains(&number) && y == 0 {
                OUTLINE
            } else {
                leaf(x, y)
            }
        })
    };
    (0..PARTS).map(part).collect()
}

/// A round crown on a trunk, in a picture for so many tiles.
pub(crate) fn tree((width, height): (i32, i32), color: Color) -> Images {
    /// How much of the height is crown.
    const CROWN: (i32, i32) = (3, 4);
    /// Its leaves are in rings, and every third is lighter.
    const RINGS: f64 = 9.0;
    const EACH: i32 = 3;
    const LIGHTER: i32 = 14;
    const LOWER: f64 = 26.0;
    const RIM: f64 = 0.9;
    const DARK: i32 = -60;
    const BARK: Color = [116, 78, 44];
    const TRUNK: f64 = 0.3;
    const GRAIN: i32 = 5;
    const DARKER: i32 = -9;
    vec![paint(width as usize, height as usize, |x, y| {
        let crown = height * CROWN.0 / CROWN.1;
        let across = f64::from(2 * x + 1 - width) / f64::from(width);
        let down = f64::from(2 * y + 1 - crown) / f64::from(crown);
        let from_middle = across.hypot(down);
        let is_light = (from_middle * RINGS) as i32 % EACH == 0;
        let rings = if is_light { LIGHTER } else { 0 };
        let trunk = across.abs() < TRUNK + (f64::from(y - crown) / f64::from(height)).max(0.0);
        match from_middle {
            ..RIM => shade(color, rings - (down * LOWER) as i32),
            RIM..1.0 => shade(color, DARK),
            _ if y > crown / 2 && trunk && y < height - 1 => shade(BARK, (x % GRAIN) * DARKER),
            _ => NOTHING,
        }
    })]
}

/// A block of stone with cut corners and a dark foot.
pub(crate) fn stone((width, height): (i32, i32), color: Color) -> Images {
    /// The corners are cut off so far in, and lit up to there.
    const CUT: i32 = 6;
    const LIT: i32 = 11;
    const BORDER: i32 = 3;
    /// The foot begins so far down.
    const FOOT: (i32, i32) = (3, 4);
    const OUTLINE: i32 = -110;
    const LIGHT: i32 = 34;
    const DARK: i32 = -50;
    /// Streaks of the foot: how wide, and how much darker with each dot.
    const STREAK: i32 = 4;
    const DARKER: i32 = 5;
    /// Specks are on slanted lines so far apart.
    const SLANT: (i32, i32) = (3, 5);
    const APART: i32 = 17;
    const SPECK: i32 = -24;
    vec![paint(width as usize, height as usize, |x, y| {
        let side = x.min(width - 1 - x);
        let end = y.min(height - 1 - y);
        let foot = y > height * FOOT.0 / FOOT.1;
        let speck = (x * SLANT.0 + y * SLANT.1) % APART == 0;
        match (side + end, side.min(end)) {
            (..CUT, _) => NOTHING,
            (CUT, _) | (_, 0) => shade(color, OUTLINE),
            _ if foot => shade(color, DARK - x % STREAK * DARKER),
            (..LIT, _) | (_, 1..=BORDER) => shade(color, LIGHT),
            _ => shade(color, if speck { SPECK } else { 0 }),
        }
    })]
}

/// An island with cliffs all around it, in three moments.
pub(crate) fn isle((width, height): (i32, i32)) -> Images {
    const MOMENTS: i32 = 3;
    /// How far in the surf, the foam, the cliffs and the grass begin.
    const SURF: i32 = 6;
    const FOAM: i32 = 12;
    const CLIFF: i32 = 14;
    const GRASS: i32 = 44;
    /// The corners are cut by a part of the height, on a line this steep.
    const CUT: i32 = 4;
    const STEEP: (i32, i32) = (2, 3);
    const SCALLOPS: [i32; 6] = [0, 1, 2, 2, 1, 0];
    const WAVES_APART: i32 = 4;
    const WAVE: i32 = 50;
    const TROUGH: i32 = -24;
    const WHITE: Dot = [190, 226, 250, 255];
    const EARTH: Color = [122, 88, 50];
    /// Layers of the cliff: how high they are, and the lights of every other.
    const LAYER: i32 = 5;
    const DARK: i32 = -20;
    const LIGHTER: i32 = 26;
    let moment = |moment: i32| {
        let grass = &grass()[0];
        paint(width as usize, height as usize, |x, y| {
            let side = x.min(width - 1 - x);
            let end = y.min(height - 1 - y);
            let corner = (side + end - height / CUT) * STEEP.0 / STEEP.1;
            let inside = side.min(end).min(corner);
            let scallop = SCALLOPS[((x + y) / 2) as usize % SCALLOPS.len()];
            match inside + scallop {
                ..SURF => solid(DEEP),
                SURF..FOAM if (inside + moment) % WAVES_APART == 0 => shade(DEEP, WAVE),
                SURF..FOAM => shade(DEEP, TROUGH),
                FOAM..CLIFF => WHITE,
                CLIFF..GRASS => shade(EARTH, (inside / LAYER % 2) * LIGHTER + DARK),
                _ => grass.row((y % TILE) as usize)[(x % TILE) as usize],
            }
        })
    };
    (0..MOMENTS).map(moment).collect()
}

/// The walls of a hall. First comes the top. Then, for floor below, above, to
/// the right and to the left, the side near it, and then the rims behind.
pub(crate) fn walls() -> Images {
    /// Rows of bricks are so high, and a brick so long. Each row begins
    /// farther along, and is darker than the one above.
    const ROW: i32 = 4;
    const LONG: i32 = 12;
    const SHIFT: i32 = 5;
    const DARKER: i32 = -5;
    const SEAM: i32 = -34;
    /// The rim is so wide, and made of stones as long as a tile.
    const RIM: i32 = 8;
    const STONES: Color = [126, 114, 150];
    const GAP: i32 = -40;
    const TOP: Color = [112, 102, 134];
    const STUD: i32 = -24;
    let brick = |along: i32, away: i32| {
        let row = away / ROW;
        let seam = away % ROW == 0 || (along + row * SHIFT) % LONG == 0;
        shade(BRICK, if seam { SEAM } else { row * DARKER })
    };
    let rim = |along: i32, away: i32| match away {
        0..RIM => {
            let gap = along % TILE == 0 || away == RIM - 1;
            shade(STONES, if gap { GAP } else { 0 })
        }
        _ => brick(along, away - RIM),
    };
    // How far below the top each dot is, for each side.
    let sides = [
        |x: i32, y: i32| (x, y),
        |x: i32, y: i32| (x, LAST - y),
        |x: i32, y: i32| (y, x),
        |x: i32, y: i32| (y, LAST - x),
    ];
    let mut images = vec![tile(|x, y| {
        shade(TOP, if is_stud(x, y) { STUD } else { 0 })
    })];
    for part in [&brick as &dyn Fn(i32, i32) -> Dot, &rim] {
        images.extend(sides.map(|side| {
            tile(|x, y| {
                let (along, away) = side(x, y);
                part(along, away)
            })
        }));
    }
    images
}

/// Where the floor meets a wall above, below, to the left and to the right.
pub(crate) fn trims() -> Images {
    const WIDE: i32 = 3;
    const SHADOW: Dot = [50, 42, 60, 255];
    const EDGE: Dot = [90, 80, 104, 255];
    let trim = |away: fn(i32, i32) -> i32| {
        tile(|x, y| match away(x, y) {
            0..WIDE => SHADOW,
            WIDE => EDGE,
            _ => NOTHING,
        })
    };
    vec![
        trim(|_, y| y),
        trim(|_, y| LAST - y),
        trim(|x, _| x),
        trim(|x, _| LAST - x),
    ]
}

/// The edge of a pit below firm floor.
pub(crate) fn pit_edge() -> Images {
    /// The wall of the pit is seen down to here, and gets darker.
    const DEEP: i32 = 9;
    const DARKER: i32 = -8;
    const LONG: i32 = 8;
    const SEAM: i32 = -20;
    vec![tile(|x, y| match y {
        0 => solid(STONE),
        1..DEEP => {
            let seam = if x % LONG == 0 { SEAM } else { 0 };
            shade(BRICK, y * DARKER + seam)
        }
        _ => DARKNESS,
    })]
}

pub(crate) fn gate() -> Images {
    const WOOD: Color = [150, 104, 60];
    const BEHIND: Dot = [40, 70, 40, 255];
    /// Bars are so far apart and two dots wide. So are the beams across.
    const BARS: i32 = 5;
    const BEAMS: i32 = 4;
    const LIGHT: i32 = 20;
    vec![tile(|x, y| {
        if x % BARS < 2 || (y / 2) % BEAMS == 1 {
            shade(WOOD, LIGHT - (x % BARS) * LIGHT)
        } else {
            BEHIND
        }
    })]
}

fn floor_dot(x: i32, y: i32) -> Dot {
    const SEAM: i32 = -26;
    const SLANT: (i32, i32) = (7, 5);
    const LIGHTS: i32 = 9;
    let seam = x == 0 || y == 0;
    let light = (x * SLANT.0 + y * SLANT.1) % LIGHTS;
    shade(STONE, if seam { SEAM } else { light })
}

pub(crate) fn floor() -> Images {
    vec![tile(floor_dot)]
}

pub(crate) fn plate(color: Color, edge: i32) -> Images {
    const AROUND: i32 = 2;
    vec![tile(|x, y| match from_edge(x, y) {
        ..AROUND => floor_dot(x, y),
        AROUND => shade(color, edge),
        _ => solid(color),
    })]
}

pub(crate) fn pit() -> Images {
    const STAR: Dot = [70, 70, 120, 255];
    const STARS: u64 = 61;
    vec![tile(|x, y| {
        let star = scatter(i64::from(x), i64::from(y)).is_multiple_of(STARS);
        if star { STAR } else { DARKNESS }
    })]
}

pub(crate) fn bridge() -> Images {
    const WOOD: Color = [196, 150, 70];
    const PLANK: i32 = 5;
    const SEAM: i32 = -60;
    const GRAIN: i32 = 3;
    const LIGHTS: i32 = 11;
    vec![tile(|x, y| {
        let seam = y % PLANK == 0 || x == 0 || x == LAST;
        shade(WOOD, if seam { SEAM } else { (x * GRAIN) % LIGHTS })
    })]
}

/// A round slab with a rim, to ride on.
pub(crate) fn platform() -> Images {
    const SIZE: i32 = TILE * 2;
    /// How far the slab, its rim and its outline reach from the middle: in half
    /// dots, times themselves.
    const SLAB: i32 = 500;
    const RIM: i32 = 760;
    const OUTLINE: i32 = 960;
    const SLANT: (i32, i32) = (5, 3);
    const LIGHTS: i32 = 9;
    const DARK: Dot = [96, 64, 32, 255];
    vec![paint(SIZE as usize, SIZE as usize, |x, y| {
        let (across, down) = from_middle((x, y), SIZE);
        match across * across + down * down {
            0..SLAB => shade(PALE, (x * SLANT.0 + y * SLANT.1) % LIGHTS),
            SLAB..RIM => BRASS,
            RIM..OUTLINE => DARK,
            _ => NOTHING,
        }
    })]
}

/// A switch in the wall, and pulled out.
pub(crate) fn switches() -> Images {
    const HEIGHT: usize = 24;
    /// How far it comes out.
    const OUT: i32 = 8;
    /// The box in the wall, with a rim of a dot around it.
    const BOX: (Range<i32>, i32) = (1..15, 9);
    const ROD: Range<i32> = 7..9;
    const GRIP: Range<i32> = 3..13;
    const GRIP_HIGH: i32 = 4;
    const INSIDE: Dot = [40, 32, 48, 255];
    const IRON: Dot = [150, 150, 170, 255];
    const RED: Color = [200, 90, 70];
    const DARKER: i32 = 8;
    let switch = |out: i32| {
        paint(TILE as usize, HEIGHT, move |x, y| {
            let (wide, high) = BOX;
            let end = high + out;
            let is_box = wide.contains(&x) && y < high;
            let is_rim = x == wide.start || x == wide.end - 1 || y == 0 || y == high - 1;
            let is_rod = ROD.contains(&x) && y < end;
            let is_grip = GRIP.contains(&x) && (end..end + GRIP_HIGH).contains(&y);
            match (is_box, is_rod, is_grip) {
                (true, ..) if is_rim => BRASS,
                (true, ..) => INSIDE,
                (_, true, _) => IRON,
                (.., true) => shade(RED, (end + GRIP_HIGH - y) * DARKER),
                _ => NOTHING,
            }
        })
    };
    vec![switch(0), switch(OUT)]
}

/// Up, down, left and right.
const WAYS: usize = 4;

/// A picture with a rail on it, from its middle up, down, left and right.
#[must_use]
pub fn railed(image: &Image, ways: [bool; WAYS]) -> Arc<Image> {
    /// From the middle of the rail to its edge, in half dots, and how far the
    /// light and the metal reach.
    const EDGE: i32 = 5;
    const SHINE: i32 = 1;
    const METAL: i32 = 3;
    const LIGHT: Dot = [240, 208, 120, 255];
    const GOLD: Dot = [200, 150, 60, 255];
    const OUTLINE: Dot = [80, 52, 30, 255];
    let [up, down, left, right] = ways;
    let goes = |place: i32, before: bool, after: bool| {
        if place < HALF_TILE { before } else { after }
    };
    tile(|x, y| {
        let (across, along) = from_middle((x, y), TILE);
        let (across, along) = (across.abs(), along.abs());
        let far = match () {
            () if across <= EDGE && along <= EDGE => across.max(along),
            () if across <= EDGE && goes(y, up, down) => across,
            () if along <= EDGE && goes(x, left, right) => along,
            () => return image.row(y as usize)[x as usize],
        };
        if far <= SHINE {
            LIGHT
        } else if far <= METAL {
            GOLD
        } else {
            OUTLINE
        }
    })
}

pub(crate) fn door() -> Images {
    const WOOD: Color = [176, 120, 50];
    const BOLT: i32 = 60;
    const PLANK: i32 = 4;
    const DARKER: i32 = -8;
    vec![tile(|x, y| {
        let plank = (x % PLANK) * DARKER;
        shade(WOOD, if is_stud(x, y) { BOLT } else { plank })
    })]
}

pub(crate) fn clock() -> Images {
    /// How far its face and its rim reach from the middle: in half dots, times
    /// themselves.
    const FACE: i32 = 170;
    const RIM: i32 = 240;
    /// From where the long hand starts, and to where the short one goes.
    const LONG: i32 = 2;
    const SHORT: i32 = 12;
    const HANDS: Dot = [30, 20, 40, 255];
    const PAPER: Dot = [250, 240, 210, 255];
    const GOLD: Dot = [200, 150, 50, 255];
    vec![tile(|x, y| {
        let (across, down) = from_middle((x, y), TILE);
        let hand = x == HALF_TILE && (LONG..=HALF_TILE).contains(&y)
            || y == HALF_TILE && (HALF_TILE..SHORT).contains(&x);
        match across * across + down * down {
            _ if hand => HANDS,
            0..FACE => PAPER,
            FACE..RIM => GOLD,
            _ => floor_dot(x, y),
        }
    })]
}

pub(crate) fn big_heart() -> Images {
    let small = heart(true);
    vec![paint(small.width() * 2, small.height() * 2, |x, y| {
        small.row(y as usize / 2)[x as usize / 2]
    })]
}

pub(crate) fn pearl() -> Images {
    const SIZE: i32 = 12;
    /// How far it reaches from the middle: in half dots, times themselves.
    const EDGE: i32 = 125;
    const COLOR: Color = [214, 206, 236];
    const LIGHT: i32 = 40;
    const SLOPE: i32 = 3;
    vec![paint(SIZE as usize, SIZE as usize, |x, y| {
        let (across, down) = from_middle((x, y), SIZE);
        let shine = LIGHT - (across + down) * SLOPE;
        if across * across + down * down < EDGE {
            shade(COLOR, shine)
        } else {
            NOTHING
        }
    })]
}

pub(crate) fn gears() -> Images {
    const TEETH: f32 = 8.0;
    const OUTER: f32 = 7.5;
    const INNER: f32 = 5.5;
    const HOLE: f32 = 2.0;
    const GOLD: Color = [230, 180, 60];
    const SLOPE: f32 = -5.0;
    /// Half the way from one tooth to the next.
    const TURNED: f32 = 0.39;
    let gear = |turned: f32| {
        tile(|x, y| {
            let middle = LAST as f32 / 2.0;
            let (x, y) = (x as f32 - middle, y as f32 - middle);
            let tooth = ((y.atan2(x) + turned) * TEETH).sin() > 0.0;
            let edge = if tooth { OUTER } else { INNER };
            match x.hypot(y) {
                ..HOLE => NOTHING,
                distance if distance < edge => shade(GOLD, (y * SLOPE) as i32),
                _ => NOTHING,
            }
        })
    };
    vec![gear(0.0), gear(TURNED)]
}

pub(crate) fn slime(color: Color) -> Images {
    const TALL: (i32, i32) = (16, 13);
    const WIDE: (i32, i32) = (18, 11);
    [TALL, WIDE]
        .map(|(width, height)| blob(width, height, color))
        .into()
}

pub(crate) fn queen() -> Images {
    const PURPLE: Color = [170, 90, 214];
    const TALL: (i32, i32) = (40, 34);
    const WIDE: (i32, i32) = (46, 29);
    [TALL, WIDE]
        .map(|(width, height)| blob(width, height, PURPLE))
        .into()
}

pub(crate) fn crabs() -> Images {
    const COLORS: [(char, Color); 4] = [
        ('r', [220, 84, 50]),
        ('o', [250, 160, 100]),
        ('w', [255, 255, 255]),
        ('b', [20, 20, 30]),
    ];
    let crab = |legs: [&str; 2]| {
        let rows = [
            "................",
            ".rr..........rr.",
            "rr.r........r.rr",
            "rrrr........rrrr",
            ".rr..w....w..rr.",
            "..r..b....b..r..",
            "...rrrrrrrrrr...",
            "..rrrrrrrrrrrr..",
            "..rrorrrrrrorr..",
            "..rrrroooorrrr..",
            legs[0],
            legs[1],
        ];
        draw(&rows, &COLORS)
    };
    vec![
        crab([".r.r.rrrrrr.r.r.", "r..r........r..r"]),
        crab(["..r.rrrrrrrr.r..", ".r.r........r.r."]),
    ]
}

/// Boards of a floor.
pub(crate) fn boards() -> Images {
    const WOOD: Color = [132, 90, 52];
    const SEAM: i32 = -50;
    const SLANT: (i32, i32) = (7, 13);
    const LIGHTS: i32 = 9;
    vec![tile(|x, y| {
        let light = (x * SLANT.0 + y * SLANT.1) % LIGHTS;
        shade(WOOD, if is_between_boards(x, y) { SEAM } else { light })
    })]
}

/// The wall of a room.
pub(crate) fn timber() -> Images {
    const WOOD: Color = [82, 80, 104];
    const SEAM: i32 = -38;
    vec![tile(|x, y| {
        shade(WOOD, if is_between_boards(x, y) { SEAM } else { 0 })
    })]
}

fn over_floor(dot: impl Fn(i32, i32) -> Dot) -> Images {
    vec![tile(|x, y| match dot(x, y) {
        [_, _, _, 0] => floor_dot(x, y),
        color => color,
    })]
}

pub(crate) fn chests() -> Images {
    const OUTLINE: Dot = [40, 24, 20, 255];
    const INSIDE: Dot = [24, 18, 30, 255];
    const LOCK: Dot = [250, 214, 90, 255];
    const BAND: Dot = [214, 160, 60, 255];
    const WOOD: Color = [160, 92, 48];
    const LIGHT: i32 = 20;
    const DARKER: i32 = 3;
    /// Its first and last column and row, and the rows of its parts.
    const LEFT: i32 = 1;
    const RIGHT: i32 = LAST - 1;
    const TOP: i32 = 3;
    const BOTTOM: i32 = LAST - 1;
    const OPENING: Range<i32> = 5..8;
    const LOCK_ROWS: Range<i32> = 8..11;
    const LOCK_COLUMNS: Range<i32> = 7..9;
    const BAND_ROW: i32 = 9;
    let chest = |open: bool| {
        over_floor(move |x, y| {
            if !(LEFT..=RIGHT).contains(&x) || !(TOP..=BOTTOM).contains(&y) {
                NOTHING
            } else if x == LEFT || x == RIGHT || y == TOP || y == BOTTOM {
                OUTLINE
            } else if open && OPENING.contains(&y) {
                INSIDE
            } else if LOCK_COLUMNS.contains(&x) && LOCK_ROWS.contains(&y) {
                LOCK
            } else if y == BAND_ROW {
                BAND
            } else {
                shade(WOOD, LIGHT - y * DARKER)
            }
        })
    };
    [chest(false), chest(true)].concat()
}

/// A bowl of stone on a foot.
mod bowl {
    use super::{Color, Dot, LAST, NOTHING, shade};

    /// The rows where its rim, its side, its foot and the floor begin.
    pub const TOP: i32 = 8;
    const SIDE: i32 = 10;
    const FOOT: i32 = 13;
    const BOTTOM: i32 = 15;
    /// Half of how wide they are, in half dots.
    const WIDE: i32 = 14;
    const FOOT_WIDE: i32 = 8;
    /// The side gets narrower below this row.
    const WIDEST: i32 = 9;
    const STONE: Color = [176, 170, 190];
    const DARK: Color = [128, 120, 146];
    const DARKEST: Color = [96, 90, 114];
    const OUTLINE: Dot = [30, 24, 38, 255];

    /// A dot of the rim, so far from the middle.
    pub fn rim(across: i32) -> Dot {
        const LIGHT: i32 = 30;
        const SLOPE: i32 = 3;
        shade(STONE, LIGHT - across * SLOPE)
    }

    pub fn dot(x: i32, y: i32) -> Dot {
        const LIGHT: i32 = 20;
        const SLOPE: i32 = 4;
        const FOOT_SLOPE: i32 = -3;
        let across = (2 * x - LAST).abs();
        let narrower = (y - WIDEST) * 2;
        match y {
            TOP..SIDE if across < WIDE => rim(across),
            SIDE..FOOT if across < WIDE - narrower => shade(DARK, LIGHT - across * SLOPE),
            FOOT..BOTTOM if across < FOOT_WIDE => shade(DARKEST, across * FOOT_SLOPE),
            ..BOTTOM if across < WIDE + 2 - narrower.max(0) => OUTLINE,
            _ => NOTHING,
        }
    }
}

/// A bowl of stone with a fire in it.
pub(crate) fn brazier() -> Images {
    /// How wide the flame is in each row, in half dots.
    const WIDE: [i32; 11] = [0, 2, 4, 5, 7, 9, 10, 11, 10, 7, 3];
    /// How its upper rows sway, and how much lower it is in each moment.
    const SWAYS: [i32; 4] = [0, 1, 0, -1];
    const SWAYING: i32 = 5;
    const TOGETHER: i32 = 3;
    const LOWER: [i32; 4] = [0, 1, 0, 1];
    /// From the edge of the flame inward.
    const WARM: i32 = 4;
    const HOT: i32 = 7;
    const WHITE: Dot = [255, 250, 206, 255];
    const YELLOW: Dot = [255, 208, 80, 255];
    const RED: Dot = [236, 104, 36, 255];
    let burning = |step: i32| {
        tile(|x, y| {
            let sway = SWAYS[(step + y / TOGETHER) as usize % SWAYS.len()];
            let sway = if y < SWAYING { sway } else { 0 };
            let across = (2 * (x - sway) - LAST).abs();
            let top = LOWER[step as usize];
            let wide = WIDE.get((y - top) as usize).map_or(-1, |wide| *wide);
            match wide - across {
                HOT.. => WHITE,
                WARM..HOT => YELLOW,
                0..WARM => RED,
                _ if y < bowl::TOP => NOTHING,
                _ => bowl::dot(x, y),
            }
        })
    };
    (0..LOWER.len() as i32).map(burning).collect()
}

/// The same without the fire.
pub(crate) fn cold_brazier() -> Images {
    /// Where the rim at the back and the ash are, and how wide.
    const BACK: i32 = bowl::TOP - 1;
    const BACK_WIDE: i32 = 12;
    const ASH_WIDE: i32 = 10;
    const ASH: Dot = [26, 20, 32, 255];
    vec![tile(|x, y| {
        let across = (2 * x - LAST).abs();
        match y {
            ..BACK => NOTHING,
            BACK if across < BACK_WIDE => bowl::rim(across),
            bowl::TOP if across < ASH_WIDE => ASH,
            _ => bowl::dot(x, y),
        }
    })]
}

/// Bars that fall into a doorway.
pub(crate) fn shutter() -> Images {
    const IRON: Color = [128, 130, 150];
    const SHINE: Dot = [240, 240, 250, 255];
    const BEHIND: Dot = [16, 14, 26, 255];
    const BARS: i32 = 5;
    const BAR: i32 = 3;
    const BANDS: i32 = 7;
    /// How light the first dot of each is, and how much darker the next are.
    const BAR_LIGHT: i32 = 50;
    const BAND_LIGHT: i32 = 10;
    const DARKER: i32 = 40;
    vec![tile(|x, y| match (x % BARS, y % BANDS) {
        (0, 0) => SHINE,
        (bar @ 0..BAR, _) => shade(IRON, BAR_LIGHT - bar * DARKER),
        (_, band @ 0..2) => shade(IRON, BAND_LIGHT - band * DARKER),
        _ => BEHIND,
    })]
}

/// The door to a dungeon's ruler.
pub(crate) fn great_door() -> Images {
    const GOLD: Color = [220, 170, 70];
    const LIGHT: i32 = 30;
    const DARK: i32 = -50;
    /// The skull: how far it reaches from the middle, in half dots, times
    /// themselves, and its eyes.
    const SKULL: i32 = 95;
    const EYE: i32 = 5;
    const EYE_WIDE: i32 = 3;
    const EYE_ROWS: Range<i32> = -4..1;
    const RED: Dot = [180, 30, 40, 255];
    const BONE: Color = [232, 224, 200];
    const ROUND: i32 = -3;
    const WOOD: Color = [110, 50, 58];
    const DARKER: i32 = -4;
    vec![tile(|x, y| {
        let (across, down) = ((2 * x - LAST).abs(), 2 * y - (LAST - 1));
        let eye = (across - EYE).abs() < EYE_WIDE && EYE_ROWS.contains(&down);
        match across * across + down * down {
            _ if from_edge(x, y) == 0 => shade(GOLD, if x == 0 || y == 0 { LIGHT } else { DARK }),
            _ if eye => RED,
            0..SKULL => shade(BONE, down * ROUND),
            _ => shade(WOOD, y * DARKER),
        }
    })]
}

/// Cracks, to lie on a wall.
pub(crate) fn crack() -> Images {
    const DARK: Color = [16, 12, 24];
    const LIGHT: Color = [170, 160, 190];
    vec![draw(
        &[
            "......d.........",
            "......dl........",
            ".....dd.........",
            "....ddl...d.....",
            "....d.d..dd.....",
            "...dl..ddl......",
            "...d...dd.......",
            "..dd..dddl......",
            "..l...d.ddd.....",
            ".....dd...ddd...",
            ".....dl.....dd..",
            "....dd.......dl.",
            "....d.d.........",
            "...dl.dd........",
            "...d...dl.......",
            ".......d........",
        ],
        &[('d', DARK), ('l', LIGHT)],
    )]
}

pub(crate) fn ice() -> Images {
    const BLUE: Color = [150, 206, 240];
    /// Streaks are so far apart, and have gaps.
    const STREAKS: i32 = 11;
    const GAPS: i32 = 7;
    const SHINE: i32 = 80;
    const EDGE: i32 = -34;
    const SLANT: (i32, i32) = (5, 3);
    const LIGHTS: i32 = 7;
    vec![tile(|x, y| {
        let streak = (x + y) % STREAKS == 0 && x % GAPS > 1;
        let light = if streak {
            SHINE
        } else if from_edge(x, y) == 0 {
            EDGE
        } else {
            (x * SLANT.0 + y * SLANT.1) % LIGHTS
        };
        shade(BLUE, light)
    })]
}

pub(crate) fn stairs() -> Images {
    const HIGH: i32 = 4;
    const SIDES: Dot = [90, 84, 104, 255];
    const TREAD: Color = [190, 184, 204];
    const RISER: Color = [130, 124, 146];
    const DARKER: i32 = -34;
    vec![tile(|x, y| {
        let dark = y / HIGH * DARKER;
        match (x, y % HIGH) {
            (0 | LAST, _) => SIDES,
            (_, 0) => shade(TREAD, dark),
            _ => shade(RISER, dark),
        }
    })]
}

pub(crate) fn sign() -> Images {
    /// The board's first and last column and row, and its lines of writing.
    const LEFT: i32 = 1;
    const RIGHT: i32 = LAST - 1;
    const TOP: i32 = 2;
    const BOTTOM: i32 = 10;
    const LINES: [i32; 2] = [5, 7];
    const LINE: Range<i32> = 3..13;
    const POST: Range<i32> = 7..9;
    const OUTLINE: Dot = [60, 36, 22, 255];
    const INK: Dot = [90, 56, 34, 255];
    const BOARD: Dot = [190, 138, 80, 255];
    const WOOD: Dot = [110, 70, 40, 255];
    let grass = grass()[0].clone();
    vec![tile(|x, y| {
        let board = (LEFT..=RIGHT).contains(&x) && (TOP..=BOTTOM).contains(&y);
        if board && (x == LEFT || x == RIGHT || y == TOP || y == BOTTOM) {
            OUTLINE
        } else if LINES.contains(&y) && LINE.contains(&x) {
            INK
        } else if board {
            BOARD
        } else if POST.contains(&x) && (BOTTOM..LAST).contains(&y) {
            WOOD
        } else {
            grass.row(y as usize)[x as usize]
        }
    })]
}

pub(crate) fn fence() -> Images {
    const POSTS: i32 = 8;
    const POST: Range<i32> = 1..6;
    const HIGH: Range<i32> = 3..14;
    const RAILS: [i32; 3] = [6, 7, 11];
    const WOOD: Color = [170, 120, 70];
    const LIGHT: i32 = 30;
    const DARKER: i32 = 14;
    const RAIL: Dot = [110, 74, 44, 255];
    let grass = grass()[0].clone();
    vec![tile(|x, y| {
        let along = x % POSTS;
        if POST.contains(&along) && HIGH.contains(&y) {
            shade(WOOD, LIGHT - along * DARKER)
        } else if RAILS.contains(&y) {
            RAIL
        } else {
            grass.row(y as usize)[x as usize]
        }
    })]
}

/// A building seen from its door, which is in the middle at the bottom.
pub(crate) fn house((width, height): (usize, usize), roof: Color) -> Images {
    /// How much of the height is its front.
    const FRONT: i32 = 3;
    /// Its door, in half dots across and in dots down.
    const DOOR_WIDE: i32 = 24;
    const DOOR_HIGH: i32 = 20;
    /// What is missing at the upper corners: a square and a slant.
    const SQUARE: i32 = 3;
    const SLANT: i32 = 4;
    const OUTLINE: Dot = [30, 22, 26, 255];
    const INSIDE: Dot = [40, 28, 34, 255];
    /// Shingles: how wide and high, and how much higher every other is.
    const SHINGLE: (i32, i32) = (8, 6);
    const HIGHER: i32 = 3;
    const SHINGLE_SEAM: i32 = -34;
    const LIGHT: i32 = 16;
    const DARKER: i32 = 4;
    const WALL: Color = [206, 178, 130];
    const BRICK: (i32, i32) = (12, 8);
    const SHIFT: i32 = 4;
    const BRICK_SEAM: i32 = -40;
    let (wide, high) = (width as i32, height as i32);
    vec![paint(width, height, |x, y| {
        let front = high - high / FRONT;
        let from_side = x.min(wide - 1 - x);
        let door = (2 * x + 1 - wide).abs() < DOOR_WIDE && y >= high - DOOR_HIGH;
        if (from_side < SQUARE && y < SQUARE) || from_side < (SLANT - y).max(0) {
            NOTHING
        } else if from_side == 0 || y == 0 || y == high - 1 || y == front {
            OUTLINE
        } else if door {
            INSIDE
        } else if y < front {
            let seam = (y + x / SHINGLE.0 % 2 * HIGHER) % SHINGLE.1 == 0;
            let light = LIGHT - y / DARKER;
            shade(roof, if seam { SHINGLE_SEAM } else { light })
        } else {
            let along = x + y / BRICK.1 * SHIFT;
            let seam = y % BRICK.1 == 0 || along % BRICK.0 == 0;
            shade(WALL, if seam { BRICK_SEAM } else { 0 })
        }
    })]
}

/// Light that fades towards its edge.
pub(crate) fn glow() -> Images {
    const SIZE: i32 = 48;
    const WARM: Color = [255, 214, 130];
    const BRIGHT: f32 = 110.0;
    vec![paint(SIZE as usize, SIZE as usize, |x, y| {
        let (across, down) = from_middle((x, y), SIZE);
        let far = (across.pow(2) + down.pow(2)) as f32;
        let light = 1.0 - far.sqrt() / SIZE as f32;
        let [red, green, blue] = WARM;
        [red, green, blue, (light.max(0.0) * BRIGHT) as u8]
    })]
}

/// A small thing that glitters. A key is thin below its head.
fn gem((width, height): (usize, usize), color: Color, is_key: bool) -> Arc<Image> {
    const HEAD: i32 = 6;
    const THIN: i32 = 3;
    /// How far it and its outline reach.
    const INSIDE: i32 = 12;
    const EDGE: i32 = 15;
    const OUTLINE: Dot = [30, 20, 30, 255];
    const LIGHT: i32 = 40;
    const DARKER: i32 = 4;
    let (wide, high) = (width as i32, height as i32);
    paint(width, height, |x, y| {
        let thin = if is_key && y > HEAD { THIN } else { 1 };
        let across = (2 * x + 1 - wide).abs() * thin;
        let down = (2 * y + 1 - high).abs();
        match across * 2 + down {
            ..INSIDE => shade(color, LIGHT - y * DARKER),
            INSIDE..EDGE => OUTLINE,
            _ => NOTHING,
        }
    })
}

/// A slab of the floor, and the same while it spins.
fn slab((width, height): (usize, usize), spins: bool) -> Arc<Image> {
    /// How far its face, its side and its outline reach.
    const FACE: i32 = 9;
    const SIDE: i32 = 13;
    const EDGE: i32 = 16;
    const OUTLINE: Dot = [40, 32, 52, 255];
    const LIGHT: i32 = 44;
    const DARK: i32 = -52;
    /// On its corner it is a little smaller.
    const SMALLER: (i32, i32) = (7, 8);
    let (wide, high) = (width as i32, height as i32);
    paint(width, height, |x, y| {
        let (across, down) = ((2 * x + 1 - wide).abs(), (2 * y + 1 - high).abs());
        let edge = if spins {
            (across + down) * SMALLER.0 / SMALLER.1
        } else {
            across.max(down) + 2
        };
        match edge {
            ..FACE => shade(PALE, (wide - x - y) * 2),
            FACE..SIDE => shade(PALE, if x + y < wide { LIGHT } else { DARK }),
            SIDE..EDGE => OUTLINE,
            _ => NOTHING,
        }
    })
}

/// Someone with a head, a trunk, eyes, and wings or legs. Their name says in
/// which color.
fn creature(name: &str, (width, height): (usize, usize), step: i32) -> Arc<Image> {
    const FIRST: i64 = 7;
    const TIMES: i64 = 31;
    const DARKEST: u64 = 80;
    const COLORS: u64 = 150;
    /// A row of chances for each of red, green and blue.
    const ROWS: [i64; 3] = [1, 2, 3];
    const PHASES: i32 = 3;
    /// Their shapes, where 1 is half of their picture: how thin and flat each
    /// part is, and where its middle is.
    const THIN: f32 = 1.25;
    const THIN_BETWEEN_WINGS: f32 = 4.0;
    const HEAD: (f32, f32) = (2.1, -0.45);
    const TRUNK: (f32, f32) = (1.7, 0.3);
    const TRUNK_THIN: f32 = 1.15;
    const WING_HIGH: f32 = 0.5;
    const WING_SLOPE: f32 = 0.4;
    const WING: f32 = 0.2;
    const WING_BEAT: f32 = 0.3;
    const LEGS: f32 = 0.6;
    const LEG: (f32, f32) = (0.35, 0.16);
    const EYE: (f32, f32) = (0.38, 0.14);
    const EYE_DOWN: (f32, f32) = (-0.42, 0.1);
    const RIM: f32 = 0.72;
    const EYES: Dot = [250, 240, 200, 255];
    const LIGHT: i32 = 34;
    const SLOPE: f32 = 40.0;
    const RIM_DARK: i32 = -84;
    const LIMB_DARK: i32 = -30;
    let seed = name
        .bytes()
        .fold(FIRST, |seed, byte| seed * TIMES + i64::from(byte));
    let color = ROWS.map(|row| (DARKEST + scatter(seed, row) % COLORS) as u8);
    let (wide, high) = (width as i32, height as i32);
    let flies = matches!(name, "bat" | "firebat" | "moth");
    paint(width, height, |x, y| {
        let across = (2 * x + 1 - wide) as f32 / wide as f32;
        let down = (2 * y + 1 - high) as f32 / high as f32;
        // Wings beat and legs step.
        let phase = step % PHASES;
        let thin = if flies { THIN_BETWEEN_WINGS } else { THIN };
        let body = across * thin;
        let head = body.powi(2) + ((down - HEAD.1) * HEAD.0).powi(2);
        let trunk = (body * TRUNK_THIN).powi(2) + ((down - TRUNK.1) * TRUNK.0).powi(2);
        let wing = flies
            && (down + WING_BEAT * phase as f32 - WING).abs()
                < WING_HIGH - across.abs() * WING_SLOPE;
        let leg = !flies
            && down > LEGS
            && (across.abs() - LEG.0).abs() < LEG.1
            && (x < wide / 2) == (phase == 0);
        let eye = (body.abs() - EYE.0).abs() < EYE.1 && (down - EYE_DOWN.0).abs() < EYE_DOWN.1;
        match head.min(trunk) {
            _ if eye => EYES,
            ..RIM => shade(color, LIGHT - (down * SLOPE) as i32),
            RIM..1.0 => shade(color, RIM_DARK),
            _ if wing || leg => shade(color, LIMB_DARK),
            _ => NOTHING,
        }
    })
}

/// Someone whom only their name, size and step are known of.
pub(crate) fn being(name: &str, size: (usize, usize), step: i32) -> Arc<Image> {
    const GREEN: Color = [90, 200, 90];
    const RED: Color = [224, 70, 70];
    const GOLD: Color = [240, 200, 80];
    const LIGHT_GREEN: Color = [120, 220, 120];
    match name {
        "coin" => gem(size, GREEN, false),
        "red-coin" | "potion" => gem(size, RED, false),
        "key" => gem(size, GOLD, true),
        "jar" => gem(size, LIGHT_GREEN, false),
        "loose-tile" => slab(size, step != 0),
        _ => creature(name, size, step),
    }
}

/// Colors of the letters in [`PERSON`]. Any other is see-through.
pub const WANDERER: [(char, Color); 4] = [
    ('h', [92, 56, 28]),
    ('s', [240, 196, 150]),
    ('c', [40, 120, 88]),
    ('b', [60, 44, 40]),
];
const KEEPER: [(char, Color); 4] = [
    ('h', [226, 226, 232]),
    ('s', [226, 178, 134]),
    ('c', [120, 60, 140]),
    ('b', [58, 36, 76]),
];
const ONLOOKER: [(char, Color); 4] = [
    ('h', [44, 40, 60]),
    ('s', [206, 156, 118]),
    ('c', [176, 112, 52]),
    ('b', [72, 50, 40]),
];
const PERSON: [&str; 24] = [
    "................",
    ".....hhhhhh.....",
    "....hhhhhhhh....",
    "...hhhhhhhhhh...",
    "...hhsssssshh...",
    "...hssssssssh...",
    "...hsbssssbsh...",
    "....ssssssss....",
    "....ssssssss....",
    ".....ssssss.....",
    "....cccccccc....",
    "...cccccccccc...",
    "..cccccccccccc..",
    "..cccccccccccc..",
    "..cc.cccccc.cc..",
    "..ss.cccccc.ss..",
    ".....bbbbbb.....",
    ".....cccccc.....",
    "....cccccccc....",
    "....cccccccc....",
    "....cccccccc....",
    ".....bb..bb.....",
    "....bbb..bbb....",
    "................",
];

/// Someone who stands and looks at the viewer, in some colors.
#[must_use]
pub fn person(colors: &[(char, Color)]) -> Arc<Image> {
    draw(&PERSON, colors)
}

#[must_use]
pub fn keeper() -> Arc<Image> {
    person(&KEEPER)
}

#[must_use]
pub fn onlooker() -> Arc<Image> {
    person(&ONLOOKER)
}

/// A picture looking the other way.
#[must_use]
pub fn turned(image: &Image) -> Arc<Image> {
    let rows = (0..image.height()).flat_map(|row| image.row(row).iter().rev().copied());
    Arc::new(Image::new(image.width(), rows.collect()))
}

/// A picture in the colors of ice.
#[must_use]
pub fn frozen(image: &Image) -> Arc<Image> {
    const FULL: u16 = u8::MAX as u16;
    /// How much red, green and blue even the darkest dot has.
    const LEAST: [u16; 3] = [60, 130, 200];
    /// Green counts twice, so that there are so many parts.
    const PARTS: u16 = 4;
    let rows = (0..image.height()).flat_map(|row| image.row(row).iter().copied());
    let dots = rows.map(|[red, green, blue, alpha]| {
        let light = (u16::from(red) + u16::from(green) * 2 + u16::from(blue)) / PARTS;
        let [red, green, blue] = LEAST.map(|least| (least + light * (FULL - least) / FULL) as u8);
        [red, green, blue, alpha]
    });
    Arc::new(Image::new(image.width(), dots.collect()))
}
