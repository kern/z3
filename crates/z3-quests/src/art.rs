//! Pictures for the quests, drawn by the program itself.

use std::sync::{Arc, LazyLock};

use z3_demo::letters::LETTERS;
use z3_engine::artwork::Image;

pub type Color = [u8; 3];

/// A picture from letters, each with its color. All others are see-through.
#[must_use]
pub fn draw(rows: &[&str], colors: &[(char, Color)]) -> Arc<Image> {
    let dot = |letter| {
        let color = colors.iter().find(|(name, _)| *name == letter);
        color.map_or([0; 4], |(_, [red, green, blue])| [*red, *green, *blue, 255])
    };
    let dots = rows.iter().flat_map(|row| row.chars().map(dot)).collect();
    Arc::new(Image::new(rows[0].len(), dots))
}

/// A picture from a rule for each dot.
#[must_use]
pub fn paint(width: usize, height: usize, dot: impl Fn(i32, i32) -> [u8; 4]) -> Arc<Image> {
    let dots = (0..height as i32).flat_map(|y| (0..width as i32).map(move |x| (x, y)));
    Arc::new(Image::new(width, dots.map(|(x, y)| dot(x, y)).collect()))
}

/// The same scattered number for the same place.
#[must_use]
pub const fn scatter(x: i64, y: i64) -> u64 {
    let mixed = x.cast_unsigned().wrapping_mul(0x9e37_79b9_7f4a_7c15)
        ^ y.cast_unsigned()
            .wrapping_mul(0xc2b2_ae3d_27d4_eb4f)
            .rotate_left(31);
    let mixed = (mixed ^ (mixed >> 29)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    mixed ^ (mixed >> 32)
}

#[must_use]
pub fn shade([red, green, blue]: Color, change: i32) -> [u8; 4] {
    let part = |value: u8| (i32::from(value) + change).clamp(0, 255) as u8;
    [part(red), part(green), part(blue), 255]
}

/// A tile with a grainy surface.
#[must_use]
pub fn grainy(color: Color, grain: u64, seed: i64) -> Arc<Image> {
    paint(16, 16, |x, y| {
        let grain = scatter(i64::from(x) + seed * 16, i64::from(y)) % (grain + 1);
        shade(color, grain as i32)
    })
}

/// A tile with a round thing on it.
#[must_use]
pub fn round_on(ground: Color, thing: Color, radius: i32) -> Arc<Image> {
    paint(16, 16, |x, y| {
        let (across, down) = (2 * x - 15, 2 * y - 15);
        let distance = across * across + down * down;
        let grain = (scatter(i64::from(x), i64::from(y)) % 14) as i32;
        if distance > 4 * radius * radius {
            shade(ground, grain / 2)
        } else {
            shade(thing, grain - (across + down) * 2 - distance / 12)
        }
    })
}

/// Water, one of its four moments.
#[must_use]
pub fn water(color: Color, moment: i32) -> Arc<Image> {
    paint(16, 16, |x, y| {
        let wave = (y + moment * 2 + [0, 1, 2, 1][(x / 4) as usize]).rem_euclid(8);
        shade(color, if wave == 0 { 34 } else { -(y & 1) * 4 })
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
        rows[19][x] = rows[20][x];
        rows[20][x] = [0; 4];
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
    let sword = |number| {
        let angle = number as f32 * std::f32::consts::TAU / SWORD_ANGLES as f32;
        paint(48, 48, |x, y| {
            let (x, y) = (x as f32 - 23.5, y as f32 - 23.5);
            let along = x * angle.cos() + y * angle.sin();
            let beside = (y * angle.cos() - x * angle.sin()).abs();
            match along {
                7.0..10.0 if beside < 3.5 => [214, 160, 40, 255],
                4.0..10.0 if beside < 1.5 => [120, 72, 40, 255],
                10.0..22.0 if beside < 0.8 => [250, 252, 255, 255],
                10.0..21.0 if beside < 1.9 => [168, 186, 214, 255],
                _ => [0; 4],
            }
        })
    };
    (0..SWORD_ANGLES).map(sword).collect()
});

/// A dark patch below someone.
pub static SHADOW: LazyLock<Arc<Image>> = LazyLock::new(|| {
    paint(14, 6, |x, y| {
        let (x, y) = (2 * x - 13, (2 * y - 5) * 2);
        [0, 0, 0, if x * x + y * y < 170 { 80 } else { 0 }]
    })
});

/// A blob of some size, flat or stretched.
#[must_use]
pub fn blob(width: i32, height: i32, color: Color) -> Arc<Image> {
    paint(width as usize, height as usize, |x, y| {
        let across = (2 * x + 1 - width) as f32 / width as f32;
        let down = (y + 1) as f32 / height as f32;
        // Round above, flatter below.
        let edge = across * across
            + if down < 0.7 {
                ((0.7 - down) / 0.7).powi(2)
            } else {
                (down - 0.7).powi(2) * 4.0
            };
        let eye = (across.abs() - 0.35).abs() < 0.13 && (0.38..0.62).contains(&down);
        match edge {
            1.0.. => [0; 4],
            _ if eye => [20, 20, 40, 255],
            0.82.. => shade(color, -60),
            _ => shade(
                color,
                ((0.55 - down) * 90.0) as i32 - (across * 26.0) as i32,
            ),
        }
    })
}

#[must_use]
pub fn heart(full: bool) -> Arc<Image> {
    let color = if full { [226, 44, 60] } else { [70, 60, 74] };
    draw(
        &[
            ".oo.oo.", "offoffo", "offfffo", "offfffo", ".offfo.", "..ofo..", "...o...",
        ],
        &[('o', [30, 16, 24]), ('f', color)],
    )
}

/// Words in one color with a dark edge. Unknown letters leave a gap.
#[must_use]
pub fn words(text: &str, color: Color) -> Arc<Image> {
    let columns: Vec<u8> = text
        .chars()
        .flat_map(|letter| {
            let found = LETTERS.iter().find(|(name, _)| *name == letter);
            let columns = match letter {
                ':' => [0, 0, 0x24, 0, 0],
                '/' => [0x60, 0x10, 0x08, 0x04, 0x03],
                _ => found.map_or([0; 5], |(_, columns)| *columns),
            };
            columns.into_iter().chain([0])
        })
        .collect();
    let on = |x: i32, y: i32| {
        let column = usize::try_from(x).ok().and_then(|x| columns.get(x));
        (0..8).contains(&y) && column.is_some_and(|column| column >> y & 1 != 0)
    };
    paint(columns.len() + 2, 10, |x, y| {
        let near = (-1..=1).any(|down| (-1..=1).any(|across| on(x - 1 + across, y - 1 + down)));
        match (on(x - 1, y - 1), near) {
            (true, _) => shade(color, 0),
            (_, true) => [16, 14, 26, 255],
            _ => [0; 4],
        }
    })
}

const GREEN: Color = [96, 170, 78];
const SAND: Color = [222, 200, 140];
const STONE: Color = [150, 142, 160];

type Images = Vec<Arc<Image>>;

fn variants(draw: impl Fn(i64) -> Arc<Image>) -> Images {
    (0..4).map(draw).collect()
}

pub(crate) fn grass() -> Images {
    variants(|variant| grainy(GREEN, 16, variant))
}

pub(crate) fn sand() -> Images {
    variants(|variant| grainy(SAND, 14, variant))
}

pub(crate) fn flowers() -> Images {
    let petals = [
        [240, 220, 80],
        [236, 120, 140],
        [240, 240, 250],
        [160, 120, 230],
    ];
    petals.map(|petals| round_on(GREEN, petals, 2)).into()
}

pub(crate) fn waters(color: Color) -> Images {
    (0..4).map(|moment| water(color, moment)).collect()
}

pub(crate) fn plant(color: Color, radius: i32) -> Images {
    vec![round_on(GREEN, color, radius)]
}

pub(crate) fn rock() -> Images {
    vec![round_on(SAND, [130, 126, 136], 7)]
}

pub(crate) fn treetop() -> Images {
    vec![paint(16, 16, |x, y| {
        let (across, down) = (2 * x - 15, 2 * y - 15);
        let grain = (scatter(i64::from(x), i64::from(y)) % 30) as i32;
        if across * across + down * down < 250 && (x + y * 3) % 7 != 0 {
            shade([44, 120, 56], grain - down * 2)
        } else {
            [0; 4]
        }
    })]
}

pub(crate) fn hedge() -> Images {
    vec![paint(16, 16, |x, y| {
        let leaf = scatter(i64::from(x / 2), i64::from(y / 2)) % 60;
        shade([30, 84, 48], leaf as i32 - 20)
    })]
}

pub(crate) fn gate() -> Images {
    vec![paint(16, 16, |x, y| {
        if x % 5 < 2 || (y / 2) % 4 == 1 {
            shade([150, 104, 60], 20 - (x % 5) * 20)
        } else {
            [40, 70, 40, 255]
        }
    })]
}

fn floor_dot(x: i32, y: i32) -> [u8; 4] {
    let seam = x == 0 || y == 0;
    shade(STONE, if seam { -26 } else { (x * 7 + y * 5) % 9 })
}

pub(crate) fn floor() -> Images {
    vec![paint(16, 16, floor_dot)]
}

pub(crate) fn plate(color: Color, edge: i32) -> Images {
    vec![paint(16, 16, |x, y| {
        let inside = (2..14).contains(&x) && (2..14).contains(&y);
        let border = x == 2 || y == 2 || x == 13 || y == 13;
        match (inside, border) {
            (true, true) => shade(color, edge),
            (true, false) => shade(color, 0),
            _ => floor_dot(x, y),
        }
    })]
}

pub(crate) fn wall() -> Images {
    vec![paint(16, 16, |x, y| {
        let row = y / 8;
        let seam = y % 8 == 0 || (x + row * 8) % 16 == 0;
        shade([84, 74, 104], if seam { -30 } else { 12 - y })
    })]
}

pub(crate) fn pit() -> Images {
    vec![paint(16, 16, |x, y| {
        let star = scatter(i64::from(x), i64::from(y)).is_multiple_of(61);
        if star {
            [70, 70, 120, 255]
        } else {
            [14, 12, 30, 255]
        }
    })]
}

pub(crate) fn bridge() -> Images {
    vec![paint(16, 16, |x, y| {
        let seam = y % 5 == 0 || x == 0 || x == 15;
        shade([196, 150, 70], if seam { -60 } else { (x * 3) % 11 })
    })]
}

pub(crate) fn door() -> Images {
    vec![paint(16, 16, |x, y| {
        let bolt = x % 8 == 3 && y % 8 == 3;
        shade([176, 120, 50], if bolt { 60 } else { -(x % 4) * 8 })
    })]
}

pub(crate) fn clock() -> Images {
    vec![paint(16, 16, |x, y| {
        let (across, down) = (2 * x - 15, 2 * y - 15);
        let hand = x == 8 && (2..9).contains(&y) || y == 8 && (8..12).contains(&x);
        match across * across + down * down {
            _ if hand => [30, 20, 40, 255],
            0..170 => [250, 240, 210, 255],
            170..240 => [200, 150, 50, 255],
            _ => floor_dot(x, y),
        }
    })]
}

pub(crate) fn big_heart() -> Images {
    let small = heart(true);
    vec![paint(14, 14, |x, y| {
        small.row(y as usize / 2)[x as usize / 2]
    })]
}

pub(crate) fn pearl() -> Images {
    vec![paint(12, 12, |x, y| {
        let (across, down) = (2 * x - 11, 2 * y - 11);
        let shine = 40 - (across + down) * 3;
        if across * across + down * down < 125 {
            shade([214, 206, 236], shine)
        } else {
            [0; 4]
        }
    })]
}

pub(crate) fn gears() -> Images {
    let gear = |turned: f32| {
        paint(16, 16, |x, y| {
            let (x, y) = (x as f32 - 7.5, y as f32 - 7.5);
            let edge = if ((y.atan2(x) + turned) * 8.0).sin() > 0.0 {
                7.5
            } else {
                5.5
            };
            match x.hypot(y) {
                ..2.0 => [0; 4],
                distance if distance < edge => shade([230, 180, 60], -(y * 5.0) as i32),
                _ => [0; 4],
            }
        })
    };
    vec![gear(0.0), gear(0.39)]
}

pub(crate) fn slime(color: Color) -> Images {
    vec![blob(16, 13, color), blob(18, 11, color)]
}

pub(crate) fn queen() -> Images {
    let color = [170, 90, 214];
    vec![blob(40, 34, color), blob(46, 29, color)]
}

pub(crate) fn crabs() -> Images {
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
        let colors = [
            ('r', [220, 84, 50]),
            ('o', [250, 160, 100]),
            ('w', [255, 255, 255]),
            ('b', [20, 20, 30]),
        ];
        draw(&rows, &colors)
    };
    vec![
        crab([".r.r.rrrrrr.r.r.", "r..r........r..r"]),
        crab(["..r.rrrrrrrr.r..", ".r.r........r.r."]),
    ]
}

/// Boards of a floor.
pub(crate) fn boards() -> Images {
    vec![paint(16, 16, |x, y| {
        let seam = y % 8 == 0 || (x + y / 8 * 8) % 16 == 0;
        shade([132, 90, 52], if seam { -50 } else { (x * 7 + y * 13) % 9 })
    })]
}

/// The wall of a room.
pub(crate) fn timber() -> Images {
    vec![paint(16, 16, |x, y| {
        let seam = y % 8 == 0 || (x + y / 8 * 8) % 16 == 0;
        shade([82, 80, 104], if seam { -38 } else { 0 })
    })]
}
