//! Ground of many kinds, each of which can lie beside any other: deep water
//! and snow, sand and moss.
//!
//! A tile looks at the soil of its four corners. There is a tile for every
//! choice of them, in which the soils reach over each other in the order of
//! [`SOILS`]. The colors are laid over the chosen pictures, so that they fit the
//! rest.

use std::sync::Arc;

use z3_engine::drawing::artwork::Image;
use z3_engine::overworld::land::{Ground, TILE_SIZE, Tile};

use crate::art::{self, Color, Dot};
use crate::dice::smooth;
use crate::sheet::pictures;
use crate::terrain::Looks;

/// Those further down lie over those before them.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Soil {
    Deep,
    Shallow,
    Mud,
    Sand,
    Dirt,
    Grass,
    Moss,
    Stone,
    Snow,
}

pub const SOILS: [Soil; 9] = [
    Soil::Deep,
    Soil::Shallow,
    Soil::Mud,
    Soil::Sand,
    Soil::Dirt,
    Soil::Grass,
    Soil::Moss,
    Soil::Stone,
    Soil::Snow,
];

/// How a soil is shown.
struct Shown {
    /// The pictures it is like.
    like: &'static str,
    /// A color that is laid over them.
    color: Option<Color>,
    /// The color of its edge, over what lies below it.
    rim: Color,
}

const fn shown(like: &'static str, color: Option<Color>, rim: Color) -> Shown {
    Shown { like, color, rim }
}

/// In the order of [`SOILS`].
const SHOWN: [Shown; SOILS.len()] = [
    shown("deep", None, [56, 104, 168]),
    shown("shallow", None, [56, 104, 168]),
    shown("grass", Some([104, 100, 62]), [62, 60, 42]),
    shown("sand", Some([232, 206, 138]), [172, 136, 78]),
    shown("sand", None, [120, 92, 48]),
    shown("grass", None, [36, 84, 44]),
    shown("grass", Some([54, 128, 76]), [26, 70, 50]),
    shown("sand", Some([128, 120, 128]), [82, 76, 88]),
    shown("grass", Some([226, 236, 248]), [136, 160, 196]),
];

/// The corners of a tile.
const CORNERS: usize = 4;
/// Dots along each side of a tile.
const SIDE: usize = TILE_SIZE as usize;

impl Soil {
    const fn shown(self) -> &'static Shown {
        const ALL: &[Shown; SOILS.len()] = &SHOWN;
        &ALL[self as usize]
    }

    #[must_use]
    pub const fn is_water(self) -> bool {
        matches!(self, Self::Deep | Self::Shallow)
    }

    /// Its color on a map.
    pub(crate) const fn chart_color(self) -> Color {
        /// In the order of [`SOILS`].
        const COLORS: [Color; SOILS.len()] = [
            [44, 92, 168],
            [92, 156, 208],
            [112, 108, 70],
            [230, 206, 142],
            [190, 156, 96],
            [104, 168, 84],
            [52, 116, 70],
            [150, 142, 150],
            [232, 240, 250],
        ];
        COLORS[self as usize]
    }

    /// The engine's number of the ground in a quarter of a tile.
    const fn kind(self) -> u8 {
        const DEEP: u8 = 8;
        const SHALLOW: u8 = 9;
        match self {
            Self::Deep => DEEP,
            Self::Shallow => SHALLOW,
            _ => 0,
        }
    }

    const fn ground(self) -> Ground {
        match self {
            Self::Deep => Ground::DeepWater,
            Self::Shallow => Ground::ShallowWater,
            _ => Ground::Open,
        }
    }

    /// Its four pictures, or the one that it has.
    #[must_use]
    pub fn images(self) -> Vec<Arc<Image>> {
        let Shown { like, color, .. } = self.shown();
        let images = pictures(like).into_iter();
        images
            .map(|image| color.map_or_else(|| image.clone(), |color| dyed(&image, color)))
            .collect()
    }
}

fn brightness(dot: Dot) -> i32 {
    /// How bright red, green and blue look to an eye.
    const PARTS: [i32; 3] = [2, 5, 1];
    let parts = dot.into_iter().zip(PARTS);
    parts.map(|(own, part)| i32::from(own) * part).sum::<i32>() / PARTS.iter().sum::<i32>()
}

/// How solid a dot is, after its three colors.
const ALPHA: usize = 3;

/// The same picture in lighter and darker shades of one color. What is almost
/// black stays so.
#[must_use]
pub fn dyed(image: &Arc<Image>, color: Color) -> Arc<Image> {
    const LINE: i32 = 48;
    let (width, height) = (image.width() as i32, image.height() as i32);
    let dot = |x: i32, y: i32| image.row(y as usize)[x as usize];
    let seen = (0..height).flat_map(|y| (0..width).map(move |x| (x, y)));
    let lights = seen.map(|(x, y)| dot(x, y));
    let lights = lights.filter(|dot| dot[ALPHA] != 0 && brightness(*dot) > LINE);
    let (sum, count) = lights.fold((0, 0), |(sum, count), dot| {
        (sum + brightness(dot), count + 1)
    });
    let middle = (sum / count.max(1)).max(1);
    art::paint(image.width(), image.height(), |x, y| {
        let own = dot(x, y);
        let light = brightness(own);
        if own[ALPHA] == 0 || light <= LINE {
            return own;
        }
        let part = |part: u8| {
            (i32::from(part) * (light + middle) / (2 * middle)).min(i32::from(u8::MAX)) as u8
        };
        let [red, green, blue] = color;
        [part(red), part(green), part(blue), own[ALPHA]]
    })
}

/// A picture without the ground that it was drawn on.
#[must_use]
pub fn cut_out(image: &Image, ground: &Image) -> Arc<Image> {
    art::paint(image.width(), image.height(), |x, y| {
        let (x, y) = (x as usize, y as usize);
        let own = image.row(y)[x];
        let below = ground.row(y % ground.height())[x % ground.width()];
        if own == below { Dot::default() } else { own }
    })
}

/// The tiles of all soils and of every border between them.
#[derive(Debug)]
pub struct Soils {
    plain: Vec<Vec<Tile>>,
    mixed: Vec<Tile>,
}

impl Soils {
    pub fn new(looks: &mut Looks) -> Self {
        let images = SOILS.map(Soil::images);
        let plain = SOILS.iter().zip(&images);
        let plain = plain.map(|(soil, images)| {
            let images = images.iter();
            images
                .map(|image| looks.still(soil.ground(), image.clone()))
                .collect()
        });
        let plain = plain.collect();
        let count = SOILS.len();
        let mixed = (0..count.pow(CORNERS as u32)).map(|number| {
            let corners =
                std::array::from_fn(|corner| SOILS[number / count.pow(corner as u32) % count]);
            if corners.iter().all(|soil| *soil == corners[0]) {
                return Tile::MAX;
            }
            let ground = if corners.iter().any(|soil| soil.is_water()) {
                Ground::Quarters(corners.map(Soil::kind))
            } else {
                Ground::Open
            };
            looks.still(ground, border(&images, corners))
        });
        Self {
            plain,
            mixed: mixed.collect(),
        }
    }

    /// The tile for the soil of four corners: above left and right, and below.
    #[must_use]
    pub fn tile(&self, corners: [Soil; CORNERS], chance: u64) -> Tile {
        if corners.iter().all(|soil| *soil == corners[0]) {
            return self.ground(corners[0], chance);
        }
        let number = corners.iter().rev();
        self.mixed[number.fold(0, |number, soil| number * SOILS.len() + *soil as usize)]
    }

    /// A tile of nothing but one soil.
    #[must_use]
    pub fn ground(&self, soil: Soil, chance: u64) -> Tile {
        let all = &self.plain[soil as usize];
        /// So many of 100 tiles show something, and the rest are plain.
        const DETAILS: u64 = 16;
        const OF: u64 = 100;
        let which = (chance / OF) as usize;
        if chance % OF < DETAILS {
            all[which % all.len()]
        } else {
            all[0]
        }
    }
}

/// How far up a dot of a tile is, if some corners are high.
fn height(x: i32, y: i32, is_high: [bool; CORNERS]) -> f64 {
    /// Small waves in the edge.
    const WAVES: [f64; 6] = [0.0, 1.0, 1.0, 0.0, -1.0, -1.0];
    const WAVE: f64 = 0.09;
    /// What [`ends`] is in the middle of a tile, or about that.
    const MIDDLE: f64 = 3200.0;
    let last = SIDE as i32 - 1;
    let [above_left, above_right, below_left, below_right] =
        is_high.map(|is_high| f64::from(u8::from(is_high)));
    let part = |place: i32| smooth(f64::from(2 * place + 1) / (2 * SIDE) as f64);
    let (across, down) = (part(x), part(y));
    let above = above_left * (1.0 - across) + above_right * across;
    let below = below_left * (1.0 - across) + below_right * across;
    // They end at the sides so that tiles fit together.
    let ends = f64::from(x * (last - x) * y * (last - y)) / MIDDLE;
    let wave = WAVES[(x + y) as usize % WAVES.len()] * WAVE * ends;
    above * (1.0 - down) + below * down + wave
}

fn border(images: &[Vec<Arc<Image>>; SOILS.len()], corners: [Soil; CORNERS]) -> Arc<Image> {
    let mut all = corners.to_vec();
    all.sort_unstable();
    all.dedup();
    /// From where on the edge of a soil is seen, and the soil itself.
    const EDGE: f64 = 0.4;
    const OWN: f64 = 0.54;
    art::paint(SIDE, SIDE, |x, y| {
        let dot = |soil: Soil| images[soil as usize][0].row(y as usize)[x as usize];
        let mut seen = dot(all[0]);
        for &soil in &all[1..] {
            match height(x, y, corners.map(|corner| corner >= soil)) {
                OWN.. => seen = dot(soil),
                EDGE..OWN => seen = art::shade(soil.shown().rim, 0),
                _ => {}
            }
        }
        seen
    })
}
