//! Pictures for the quests, drawn by the program itself.

use std::sync::{Arc, LazyLock};

use crate::letters::LETTERS;
use z3_engine::drawing::artwork::Image;

pub type Color = [u8; 3];
/// A dot of a picture: red, green and blue, and how solid it is.
pub type Dot = [u8; 4];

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

/// [`SHADOW`] for someone as wide as a tile.
#[must_use]
pub fn shadow() -> Vec<Arc<Image>> {
    vec![paint(16, 8, |x, y| {
        let (x, y) = (2 * x - 15, (2 * y - 7) * 2);
        [0, 0, 0, if x * x + y * y < 210 { 80 } else { 0 }]
    })]
}

/// Small pictures for the engine's effects, where the original has its own.
#[must_use]
pub fn effects() -> Vec<Arc<Image>> {
    const LEAF: [&str; 8] = [
        "........", "....dd..", "...dlgd.", "..dlgd..", ".dlggd..", ".dggd...", "..dd....",
        "........",
    ];
    let round = |x: i32, y: i32, radius: i32| {
        let distance = (2 * x - 7).pow(2) + (2 * y - 7).pow(2);
        (radius * radius - distance, radius)
    };
    vec![paint(128, 128, |x, y| {
        let (number, x, y) = (y / 8 * 16 + x / 8, x % 8, y % 8);
        let puff = |radius: i32, color: Color| match round(x, y, radius) {
            (..=0, _) => [0; 4],
            (left, radius) if left < radius * 2 => shade(color, -70),
            _ => shade(color, 0),
        };
        let foam = [214, 236, 250];
        match number {
            0x59 => match LEAF[y as usize].as_bytes()[x as usize] {
                b'd' => [24, 74, 34, 255],
                b'l' => [120, 200, 90, 255],
                b'g' => [58, 146, 58, 255],
                _ => [0; 4],
            },
            // Half a shadow. The other half is the same turned around.
            0x6c => {
                let (x, y) = (2 * x - 15, (2 * y - 7) * 2);
                [0, 0, 0, if x * x + y * y < 210 { 80 } else { 0 }]
            }
            0x9b | 0xb8 | 0xb9 | 0xc0 => puff(3, foam),
            0xa8 | 0xa9 | 0xb4 | 0xb5 => puff(6, foam),
            0xac..=0xaf | 0xbc..=0xbf => puff(4, foam),
            0xd8..=0xda => {
                let row = 3 + (x + number) / 3 % 2;
                if y == row {
                    [214, 236, 250, 220]
                } else {
                    [0; 4]
                }
            }
            _ => [0; 4],
        }
    })]
}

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

pub(crate) const DEEP: Color = [28, 88, 168];
pub(crate) const SHALLOW: Color = [76, 150, 206];

/// A tile in one color.
#[must_use]
pub fn flat(color: Color) -> Arc<Image> {
    paint(16, 16, |_, _| shade(color, 0))
}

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

pub(crate) fn waters(color: Color, count: i32) -> Images {
    (0..count).map(|moment| water(color, moment % 3)).collect()
}

pub(crate) fn plant(color: Color, radius: i32) -> Images {
    vec![round_on(GREEN, color, radius)]
}

pub(crate) fn rock() -> Images {
    vec![round_on(GREEN, [130, 126, 136], 7)]
}

pub(crate) fn tall_grass() -> Images {
    vec![paint(16, 16, |x, y| {
        let blade = (x * 5 + y / 4 * 3) % 7;
        shade([64, 140, 62], [18, 6, -8, -22][(blade / 2) as usize])
    })]
}

/// Tall grass that reaches into each corner of a tile.
pub(crate) fn tufts() -> Images {
    let tall = &tall_grass()[0];
    let corner = |(right, below): (bool, bool)| {
        let grass = &grass()[0];
        paint(16, 16, |x, y| {
            let across = if right { 15 - x } else { x };
            let down = if below { 15 - y } else { y };
            let image = if across + down < 8 { tall } else { grass };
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
    let tile = |corners: usize| {
        paint(16, 16, |x, y| {
            let at = |corner: usize| f64::from(u8::from(corners >> corner & 1 != 0));
            let part = |place: i32| {
                let part = (f64::from(place) + 0.5) / 16.0;
                part * part * (3.0 - 2.0 * part)
            };
            let (across, down) = (part(x), part(y));
            let above = at(0) * (1.0 - across) + at(1) * across;
            let below = at(2) * (1.0 - across) + at(3) * across;
            // Small waves, which end at the sides so that tiles fit together.
            let ends = f64::from(x * (15 - x) * y * (15 - y)) / 3200.0;
            let wave = f64::from([0, 1, 1, 0, -1, -1][((x + y) % 6) as usize]) * 0.09 * ends;
            let height = above * (1.0 - down) + below * down + wave;
            let image = if height > 0.5 { high } else { low };
            match rim {
                Some(rim) if (0.4..0.54).contains(&height) => shade(rim, 0),
                _ => image.row(y as usize)[x as usize],
            }
        })
    };
    (1..15).map(tile).collect()
}

/// A hedge's parts: the upper row's left end, middle and right end, the same
/// for the lower row, the lower ends that go on below, a column, and the upper
/// ends that go on above.
pub(crate) fn hedge() -> Images {
    let leaf = |x: i32, y: i32| {
        let leaf = scatter(i64::from(x / 2), i64::from(y / 2)) % 60;
        shade([30, 84, 48], leaf as i32 - 20)
    };
    let part = |number: i32| {
        let grass = &grass()[0];
        paint(16, 16, |x, y| match (number, y) {
            (3..=5, 12..) => grass.row(y as usize)[x as usize],
            (3..=5, 5..) => shade([46, 60, 56], if (x + y) % 4 == 0 { 30 } else { 0 }),
            (0..=2, 0) => [16, 40, 24, 255],
            _ => leaf(x, y),
        })
    };
    (0..11).map(part).collect()
}

/// A round crown on a trunk, in a picture for so many tiles.
pub(crate) fn tree((width, height): (i32, i32), color: Color) -> Images {
    vec![paint(width as usize, height as usize, |x, y| {
        let crown = height * 3 / 4;
        let across = f64::from(2 * x + 1 - width) / f64::from(width);
        let down = f64::from(2 * y + 1 - crown) / f64::from(crown);
        let from_middle = across.hypot(down);
        let rings = if (from_middle * 9.0) as i32 % 3 == 0 {
            14
        } else {
            0
        };
        let trunk = across.abs() < 0.3 + (f64::from(y - crown) / f64::from(height)).max(0.0);
        match from_middle {
            ..0.9 => shade(color, rings - (down * 26.0) as i32),
            0.9..1.0 => shade(color, -60),
            _ if y > crown / 2 && trunk && y < height - 1 => shade([116, 78, 44], (x % 5) * -9),
            _ => [0; 4],
        }
    })]
}

/// A block of stone with cut corners and a dark foot.
pub(crate) fn stone((width, height): (i32, i32), color: Color) -> Images {
    vec![paint(width as usize, height as usize, |x, y| {
        let side = x.min(width - 1 - x);
        let end = y.min(height - 1 - y);
        let foot = y > height * 3 / 4;
        match (side + end, side.min(end)) {
            (..6, _) => [0; 4],
            (6, _) | (_, 0) => shade(color, -110),
            _ if foot => shade(color, -50 - x % 4 * 5),
            (..11, _) | (_, 1..=3) => shade(color, 34),
            _ => shade(color, if (x * 3 + y * 5) % 17 == 0 { -24 } else { 0 }),
        }
    })]
}

/// An island with cliffs all around it, in three moments.
pub(crate) fn isle((width, height): (i32, i32)) -> Images {
    let moment = |moment: i32| {
        let grass = &grass()[0];
        paint(width as usize, height as usize, |x, y| {
            let side = x.min(width - 1 - x);
            let end = y.min(height - 1 - y);
            let inside = side.min(end).min((side + end - height / 4) * 2 / 3);
            let scallop = [0, 1, 2, 2, 1, 0][((x + y) / 2 % 6) as usize];
            match inside + scallop {
                ..6 => shade([28, 88, 168], 0),
                6..12 if (inside + moment) % 4 == 0 => shade([28, 88, 168], 50),
                6..12 => shade([28, 88, 168], -24),
                12..14 => [190, 226, 250, 255],
                14..44 => shade([122, 88, 50], (inside / 5 % 2) * 26 - 20),
                _ => grass.row(y as usize % 16)[x as usize % 16],
            }
        })
    };
    (0..3).map(moment).collect()
}

/// The walls of a hall. First comes the top. Then, for floor below, above, to
/// the right and to the left, the side near it, and then the rims behind.
pub(crate) fn walls() -> Images {
    const DARK: Color = [84, 74, 104];
    let brick = |along: i32, away: i32| {
        let row = away / 4;
        let seam = away % 4 == 0 || (along + row * 5) % 12 == 0;
        shade(DARK, if seam { -34 } else { row * -5 })
    };
    let rim = |along: i32, away: i32| match away {
        0..8 => shade(
            [126, 114, 150],
            if along % 16 == 0 || away == 7 { -40 } else { 0 },
        ),
        _ => brick(along, away - 8),
    };
    // How far below the top each dot is, for each side.
    let sides = [
        |x: i32, y: i32| (x, y),
        |x: i32, y: i32| (x, 15 - y),
        |x: i32, y: i32| (y, x),
        |x: i32, y: i32| (y, 15 - x),
    ];
    let mut images = vec![paint(16, 16, |x, y| {
        shade(
            [112, 102, 134],
            if x % 8 == 3 && y % 8 == 3 { -24 } else { 0 },
        )
    })];
    for part in [&brick as &dyn Fn(i32, i32) -> [u8; 4], &rim] {
        images.extend(sides.map(|side| {
            paint(16, 16, |x, y| {
                let (along, away) = side(x, y);
                part(along, away)
            })
        }));
    }
    images
}

/// Where the floor meets a wall above, below, to the left and to the right.
pub(crate) fn trims() -> Images {
    let trim = |away: fn(i32, i32) -> i32| {
        paint(16, 16, |x, y| match away(x, y) {
            0..3 => [50, 42, 60, 255],
            3 => [90, 80, 104, 255],
            _ => [0; 4],
        })
    };
    vec![
        trim(|_, y| y),
        trim(|_, y| 15 - y),
        trim(|x, _| x),
        trim(|x, _| 15 - x),
    ]
}

/// The edge of a pit below firm floor.
pub(crate) fn pit_edge() -> Images {
    vec![paint(16, 16, |x, y| match y {
        0 => [150, 142, 160, 255],
        1..9 => shade([84, 74, 104], -y * 8 - if x % 8 == 0 { 20 } else { 0 }),
        _ => [14, 12, 30, 255],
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

/// A round slab with a rim, to ride on.
pub(crate) fn platform() -> Images {
    vec![paint(32, 32, |x, y| {
        let (across, down) = (2 * x - 31, 2 * y - 31);
        match across * across + down * down {
            0..500 => shade([176, 168, 190], (x * 5 + y * 3) % 9),
            500..760 => [224, 176, 72, 255],
            760..960 => [96, 64, 32, 255],
            _ => [0; 4],
        }
    })]
}

/// A switch in the wall, and pulled out.
pub(crate) fn switches() -> Images {
    let switch = |out: i32| {
        paint(16, 24, move |x, y| {
            let is_box = (1..15).contains(&x) && y < 9;
            let is_rim = x == 1 || x == 14 || y == 0 || y == 8;
            let is_rod = (7..9).contains(&x) && y < 9 + out;
            let is_grip = (3..13).contains(&x) && (9 + out..13 + out).contains(&y);
            match (is_box, is_rod, is_grip) {
                (true, ..) if is_rim => [224, 176, 72, 255],
                (true, ..) => [40, 32, 48, 255],
                (_, true, _) => [150, 150, 170, 255],
                (.., true) => shade([200, 90, 70], (13 + out - y) * 8),
                _ => [0; 4],
            }
        })
    };
    vec![switch(0), switch(8)]
}

/// A picture with a rail on it, from its middle up, down, left and right.
#[must_use]
pub fn railed(image: &Image, ways: [bool; 4]) -> Arc<Image> {
    let [up, down, left, right] = ways;
    paint(16, 16, |x, y| {
        let (across, along) = ((2 * x - 15).abs(), (2 * y - 15).abs());
        let far = match () {
            () if across <= 5 && along <= 5 => across.max(along),
            () if across <= 5 && (y < 8 && up || y > 7 && down) => across,
            () if along <= 5 && (x < 8 && left || x > 7 && right) => along,
            () => return image.row(y as usize)[x as usize],
        };
        match far {
            ..=1 => [240, 208, 120, 255],
            2..=3 => [200, 150, 60, 255],
            _ => [80, 52, 30, 255],
        }
    })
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

fn over_floor(dot: impl Fn(i32, i32) -> [u8; 4]) -> Images {
    vec![paint(16, 16, |x, y| match dot(x, y) {
        [_, _, _, 0] => floor_dot(x, y),
        color => color,
    })]
}

pub(crate) fn chests() -> Images {
    let chest = |open: bool| {
        over_floor(move |x, y| match (x, y) {
            (1..15, 3..15) if x == 1 || x == 14 || y == 3 || y == 14 => [40, 24, 20, 255],
            (2..14, 5..8) if open => [24, 18, 30, 255],
            (7 | 8, 8..11) => [250, 214, 90, 255],
            (2..7 | 9..14, 9) => [214, 160, 60, 255],
            (2..14, 4..14) => shade([160, 92, 48], 20 - y * 3),
            _ => [0; 4],
        })
    };
    [chest(false), chest(true)].concat()
}

/// A bowl of stone with a fire in it.
pub(crate) fn brazier() -> Images {
    let burning = |step: i32| {
        paint(16, 16, |x, y| {
            const WIDE: [i32; 11] = [0, 2, 4, 5, 7, 9, 10, 11, 10, 7, 3];
            let sway = [0, 1, 0, -1][((step + y / 3) % 4) as usize];
            let sway = if y < 5 { sway } else { 0 };
            let across = (2 * (x - sway) - 15).abs();
            let top = [0, 1, 0, 1][step as usize];
            let wide = WIDE.get((y - top) as usize).map_or(-1, |wide| *wide);
            let rim = (2 * x - 15).abs();
            match (y, wide - across) {
                (_, 7..) => [255, 250, 206, 255],
                (_, 4..7) => [255, 208, 80, 255],
                (_, 0..4) => [236, 104, 36, 255],
                (8..10, _) if rim < 14 => shade([176, 170, 190], 30 - rim * 3),
                (10..13, _) if rim < 14 - (y - 9) * 2 => shade([128, 120, 146], 20 - rim * 4),
                (13..15, _) if rim < 8 => shade([96, 90, 114], -rim * 3),
                (8..15, _) if rim < 16 - (y - 9).max(0) * 2 => [30, 24, 38, 255],
                _ => [0; 4],
            }
        })
    };
    (0..4).map(burning).collect()
}

/// The same without the fire.
pub(crate) fn cold_brazier() -> Images {
    vec![paint(16, 16, |x, y| {
        let rim = (2 * x - 15).abs();
        match y {
            7 if rim < 12 => shade([176, 170, 190], 30 - rim * 3),
            8 if rim < 10 => [26, 20, 32, 255],
            8..10 if rim < 14 => shade([176, 170, 190], 30 - rim * 3),
            10..13 if rim < 14 - (y - 9) * 2 => shade([128, 120, 146], 20 - rim * 4),
            13..15 if rim < 8 => shade([96, 90, 114], -rim * 3),
            7..15 if rim < 16 - (y - 9).max(0) * 2 => [30, 24, 38, 255],
            _ => [0; 4],
        }
    })]
}

/// Bars that fall into a doorway.
pub(crate) fn shutter() -> Images {
    vec![paint(16, 16, |x, y| {
        let (bar, band) = (x % 5, y % 7);
        match (bar, band) {
            (0, 0) => [240, 240, 250, 255],
            (0..3, _) => shade([128, 130, 150], 50 - bar * 40),
            (_, 0..2) => shade([128, 130, 150], 10 - band * 40),
            _ => [16, 14, 26, 255],
        }
    })]
}

/// The door to a dungeon's ruler.
pub(crate) fn great_door() -> Images {
    vec![paint(16, 16, |x, y| {
        let (across, down) = ((2 * x - 15).abs(), 2 * y - 14);
        let eye = (across - 5).abs() < 3 && (-4..1).contains(&down);
        let edge = x == 0 || x == 15 || y == 0 || y == 15;
        match across * across + down * down {
            _ if edge => shade([220, 170, 70], if x == 0 || y == 0 { 30 } else { -50 }),
            _ if eye => [180, 30, 40, 255],
            0..95 => shade([232, 224, 200], -down * 3),
            _ => shade([110, 50, 58], -(y * 4)),
        }
    })]
}

/// Cracks, to lie on a wall.
pub(crate) fn crack() -> Images {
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
        &[('d', [16, 12, 24]), ('l', [170, 160, 190])],
    )]
}

pub(crate) fn ice() -> Images {
    vec![paint(16, 16, |x, y| {
        let streak = (x + y) % 11 == 0 && x % 7 > 1;
        let edge = x == 0 || y == 0 || x == 15 || y == 15;
        shade(
            [150, 206, 240],
            match (streak, edge) {
                (true, _) => 80,
                (_, true) => -34,
                _ => (x * 5 + y * 3) % 7,
            },
        )
    })]
}

pub(crate) fn stairs() -> Images {
    vec![paint(16, 16, |x, y| {
        let step = y / 4;
        match (x, y % 4) {
            (0 | 15, _) => [90, 84, 104, 255],
            (_, 0) => shade([190, 184, 204], -step * 34),
            _ => shade([130, 124, 146], -step * 34),
        }
    })]
}

pub(crate) fn sign() -> Images {
    let grass = grass()[0].clone();
    vec![paint(16, 16, |x, y| match (x, y) {
        (1..15, 2..11) if x == 1 || x == 14 || y == 2 || y == 10 => [60, 36, 22, 255],
        (3..13, 5 | 7) => [90, 56, 34, 255],
        (1..15, 2..11) => [190, 138, 80, 255],
        (7 | 8, 11..15) => [110, 70, 40, 255],
        _ => grass.row(y as usize)[x as usize],
    })]
}

pub(crate) fn fence() -> Images {
    let grass = grass()[0].clone();
    vec![paint(16, 16, |x, y| match (x % 8, y) {
        (1..6, 3..14) => shade([170, 120, 70], 30 - x % 8 * 14),
        (_, 6 | 7 | 11) => [110, 74, 44, 255],
        _ => grass.row(y as usize)[x as usize],
    })]
}

/// A building seen from its door, which is in the middle at the bottom.
pub(crate) fn house((width, height): (usize, usize), roof: Color) -> Images {
    let (wide, high) = (width as i32, height as i32);
    vec![paint(width, height, |x, y| {
        let front = high - high / 3;
        let from_side = x.min(wide - 1 - x);
        let door = (2 * x + 1 - wide).abs() < 24 && y >= high - 20;
        if (from_side < 3 && y < 3) || from_side < (4 - y).max(0) {
            [0; 4]
        } else if from_side == 0 || y == 0 || y == high - 1 || y == front {
            [30, 22, 26, 255]
        } else if door {
            [40, 28, 34, 255]
        } else if y < front {
            shade(
                roof,
                if (y + x / 8 % 2 * 3) % 6 == 0 {
                    -34
                } else {
                    16 - y / 4
                },
            )
        } else {
            shade(
                [206, 178, 130],
                if y % 8 == 0 || (x + y / 8 * 4) % 12 == 0 {
                    -40
                } else {
                    0
                },
            )
        }
    })]
}

/// Light that fades towards its edge.
pub(crate) fn glow() -> Images {
    vec![paint(48, 48, |x, y| {
        let far = ((2 * x - 47).pow(2) + (2 * y - 47).pow(2)) as f32;
        let light = 1.0 - far.sqrt() / 48.0;
        [255, 214, 130, (light.max(0.0) * 110.0) as u8]
    })]
}

/// Someone whom only their name, size and step are known of.
pub(crate) fn being(name: &str, (width, height): (usize, usize), step: i32) -> Arc<Image> {
    let seed = name
        .bytes()
        .fold(7, |seed, byte| seed * 31 + i64::from(byte));
    let part = |number: i64| 80 + (scatter(seed, number) % 150) as i32;
    let color = [part(1), part(2), part(3)].map(|part| part as u8);
    let (wide, high) = (width as i32, height as i32);
    match name {
        "coin" | "red-coin" | "jar" | "key" | "potion" => {
            let color = match name {
                "coin" => [90, 200, 90],
                "red-coin" | "potion" => [224, 70, 70],
                "key" => [240, 200, 80],
                _ => [120, 220, 120],
            };
            return paint(width, height, |x, y| {
                let across = (2 * x + 1 - wide).abs() * if name == "key" && y > 6 { 3 } else { 1 };
                let down = (2 * y + 1 - high).abs();
                match across * 2 + down {
                    ..12 => shade(color, 40 - y * 4),
                    12..15 => [30, 20, 30, 255],
                    _ => [0; 4],
                }
            });
        }
        // A slab of the floor, and the same while it spins.
        "loose-tile" => {
            return paint(width, height, |x, y| {
                let (across, down) = ((2 * x + 1 - wide).abs(), (2 * y + 1 - high).abs());
                let edge = if step == 0 {
                    across.max(down) + 2
                } else {
                    (across + down) * 7 / 8
                };
                match edge {
                    ..9 => shade([176, 168, 190], (wide - x - y) * 2),
                    9..13 => shade([176, 168, 190], if x + y < wide { 44 } else { -52 }),
                    13..16 => [40, 32, 52, 255],
                    _ => [0; 4],
                }
            });
        }
        _ => {}
    }
    let flies = matches!(name, "bat" | "firebat" | "moth");
    paint(width, height, |x, y| {
        let across = (2 * x + 1 - wide) as f32 / wide as f32;
        let down = (2 * y + 1 - high) as f32 / high as f32;
        // Wings beat and legs step.
        let phase = step % 3;
        let body = if flies { across * 4.0 } else { across * 1.25 };
        let head = body.powi(2) + ((down + 0.45) * 2.1).powi(2);
        let trunk = (body * 1.15).powi(2) + ((down - 0.3) * 1.7).powi(2);
        let wing = flies && (down + 0.3 * phase as f32 - 0.2).abs() < 0.5 - across.abs() * 0.4;
        let leg = !flies
            && down > 0.6
            && (across.abs() - 0.35).abs() < 0.16
            && (x < wide / 2) == (phase == 0);
        let eye = (body.abs() - 0.38).abs() < 0.14 && (down + 0.42).abs() < 0.1;
        match head.min(trunk) {
            _ if eye => [250, 240, 200, 255],
            ..0.72 => shade(color, 34 - (down * 40.0) as i32),
            0.72..1.0 => shade(color, -84),
            _ if wing || leg => shade(color, -30),
            _ => [0; 4],
        }
    })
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
    let rows = (0..image.height()).flat_map(|row| image.row(row).iter().copied());
    let dots = rows.map(|[red, green, blue, alpha]| {
        let light = (u16::from(red) + u16::from(green) * 2 + u16::from(blue)) / 4;
        let part = |least: u16| (least + light * (255 - least) / 255) as u8;
        [part(60), part(130), part(200), alpha]
    });
    Arc::new(Image::new(image.width(), dots.collect()))
}
