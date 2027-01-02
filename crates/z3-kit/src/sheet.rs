//! The pictures that all quests show, by name.
//!
//! They come from three places, each before the next: a sprite sheet of the
//! player's own, the asset file extracted from the original, and drawings by
//! the program itself. So every quest works with any part of them.

use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, OnceLock};

use z3_engine::drawing::artwork::Image;

use crate::art::{self, Dot};
use crate::drawings::{self, Drawing};
use crate::original::{DUNGEONS, Original, poses, recipe};
use crate::poses::POSES as POSES_OF_ALL;

/// The hero's part of a sheet: tiles as the original has them, 16 to a row.
pub const POSES: (usize, usize) = (128, 448);
/// The sword's part: two rows of twelve tiles.
pub const SWORD: (usize, usize) = (96, 16);
/// Small pictures of eight dots that effects are made of, sixteen in a row.
pub const EFFECTS: (usize, usize) = (128, 128);
/// How many colors someone who is hit goes through, with their own first.
pub const FLASHES: usize = 8;
const SHEET_WIDTH: usize = 1080;
const POSES_NAME: &str = "hero";
const SWORD_NAME: &str = "sword";

/// The program's own drawing of a group.
enum Draw {
    Images(fn() -> Vec<Arc<Image>>),
    /// The same as another group in the colors of a dungeon.
    Dungeon(&'static str, usize),
    /// Someone from [`POSES_OF_ALL`].
    Being,
}

/// Pictures that belong together, such as the steps of a movement.
struct Group {
    name: Cow<'static, str>,
    /// Several get numbers after the name, from 1.
    count: usize,
    /// The room for each on a sheet.
    size: (usize, usize),
    /// Tiles always have the same size.
    is_tile: bool,
    draw: Draw,
}

const TILE: (usize, usize) = (16, 16);

const fn group(
    name: &'static str,
    count: usize,
    size: (usize, usize),
    draw: fn() -> Vec<Arc<Image>>,
) -> Group {
    Group {
        name: Cow::Borrowed(name),
        count,
        size,
        is_tile: false,
        draw: Draw::Images(draw),
    }
}

impl Group {
    fn names(&self) -> impl Iterator<Item = String> {
        (1..=self.count).map(|number| {
            if self.count == 1 {
                self.name.to_string()
            } else {
                format!("{}-{number}", self.name)
            }
        })
    }

    fn drawn(&self) -> Vec<Arc<Image>> {
        match self.draw {
            Draw::Images(draw) => draw(),
            Draw::Dungeon(name, tint) => {
                let like = GROUPS.iter().find(|group| group.name == name);
                let like = like.expect("a group to be like").drawn();
                like.iter().map(|image| tinted(image, tint)).collect()
            }
            Draw::Being => (0..self.count)
                .map(|step| art::being(&self.name, self.size, step as i32))
                .collect(),
        }
    }
}

/// Everything that quests show.
static GROUPS: LazyLock<Vec<Group>> = LazyLock::new(|| {
    /// What each dungeon has in its own colors.
    const INDOORS: [&str; 7] = [
        "floor", "wall", "trim", "pit-edge", "pillar", "chest", "plate",
    ];
    /// The colors in the program's own drawings.
    const TINTS: [usize; DUNGEONS.len()] = [2, 3, 7];
    let mut groups = Vec::from(OWN_GROUPS);
    for (number, group) in groups.iter_mut().enumerate() {
        group.is_tile = number < TILES;
    }
    let beings = POSES_OF_ALL.iter().map(|&(name, size, poses)| Group {
        draw: Draw::Being,
        ..group(name, poses.len(), size, Vec::new)
    });
    groups.extend(beings);
    for ((prefix, _), tint) in DUNGEONS.into_iter().zip(TINTS) {
        for name in INDOORS {
            let like = groups.iter().find(|group| group.name == name);
            let like = like.expect("a group to be like");
            groups.push(Group {
                name: Cow::Owned(format!("{prefix}{name}")),
                count: like.count,
                size: like.size,
                is_tile: like.size == TILE,
                draw: Draw::Dungeon(name, tint),
            });
        }
    }
    groups
});

const OWN_GROUPS: [Group; 86] = [
    group("grass", 4, TILE, art::grass),
    group("flowers", 4, TILE, art::flowers),
    group("sand", 4, TILE, art::sand),
    group("deep", 1, TILE, || vec![art::flat(art::DEEP)]),
    group("ripples", 6, TILE, || art::waters(art::DEEP, 6)),
    group("shallow", 4, TILE, || {
        std::iter::repeat_n(art::flat(art::SHALLOW), 4).collect()
    }),
    group("bank", 14, TILE, || borders(&Artwork::plain(), 0)),
    group("path", 28, TILE, || {
        let once = borders(&Artwork::plain(), 1);
        [once.clone(), once].concat()
    }),
    group("shoal", 14, TILE, || borders(&Artwork::plain(), 2)),
    group("tall", 1, TILE, art::tall_grass),
    group("tuft", 4, TILE, art::tufts),
    group("mown", 1, TILE, || art::plant([116, 164, 70], 5)),
    group("bush", 1, TILE, || art::plant([36, 112, 48], 7)),
    group("stubble", 1, TILE, || art::plant([110, 150, 60], 4)),
    group("rock", 1, TILE, art::rock),
    group("hedge", 11, TILE, art::hedge),
    group("gate", 1, TILE, art::gate),
    group("floor", 1, TILE, art::floor),
    group("wall", 9, TILE, art::walls),
    group("trim", 4, TILE, art::trims),
    group("pit", 1, TILE, art::pit),
    group("pit-edge", 1, TILE, art::pit_edge),
    group("bridge", 1, TILE, art::bridge),
    group("door", 1, TILE, art::door),
    group("clock", 1, TILE, art::clock),
    group("plate", 1, TILE, || art::plate([210, 90, 80], 40)),
    group("plate-down", 1, TILE, || art::plate([120, 60, 60], -30)),
    group("boards", 1, TILE, art::boards),
    group("timber", 1, TILE, art::timber),
    group("big-tree", 1, (64, 80), || {
        art::tree((64, 80), [44, 120, 56])
    }),
    group("round-tree", 1, (32, 32), || {
        art::tree((32, 32), [206, 120, 150])
    }),
    group("statue", 1, (32, 48), || {
        art::stone((32, 48), [150, 200, 176])
    }),
    group("stone", 1, (32, 32), || {
        art::stone((32, 32), [140, 190, 166])
    }),
    group("boulder", 1, (64, 48), || {
        art::stone((64, 48), [130, 180, 156])
    }),
    group("pillar", 1, (16, 32), || {
        art::stone((16, 32), [170, 166, 180])
    }),
    group("isle", 3, (192, 176), || art::isle((192, 176))),
    group("cape", 3, (304, 288), || art::isle((304, 288))),
    group("heart", 1, (8, 8), || vec![art::heart(true)]),
    group("no-heart", 1, (8, 8), || vec![art::heart(false)]),
    group("big-heart", 1, TILE, art::big_heart),
    group("pearl", 1, TILE, art::pearl),
    group("gear", 2, TILE, art::gears),
    group("crab", 2, (32, 16), art::crabs),
    group("slime", 2, (24, 16), || art::slime([90, 200, 120])),
    group("red-slime", 2, (24, 16), || art::slime([224, 96, 84])),
    group("queen", 2, (48, 48), art::queen),
    group("keeper", 1, (16, 24), || vec![art::keeper()]),
    group("onlooker", 1, (16, 24), || vec![art::onlooker()]),
    group("shadow", 1, (16, 8), art::shadow),
    group("platform", 1, (32, 32), art::platform),
    group("switch", 2, (16, 24), art::switches),
    group("chest", 2, TILE, art::chests),
    group("brazier", 4, TILE, art::brazier),
    group("cold-brazier", 1, TILE, art::cold_brazier),
    group("shutter", 1, TILE, art::shutter),
    group("great-door", 1, TILE, art::great_door),
    group("crack", 1, TILE, art::crack),
    group("ice", 1, TILE, art::ice),
    group("stairs", 1, TILE, art::stairs),
    group("sign", 1, TILE, art::sign),
    group("fence", 1, TILE, art::fence),
    group("red-house", 1, (96, 80), || {
        art::house((96, 80), [150, 70, 74])
    }),
    group("blue-house", 1, (96, 96), || {
        art::house((96, 96), [64, 100, 140])
    }),
    group("hut", 1, (64, 64), || art::house((64, 64), [130, 96, 60])),
    group("cave", 1, (160, 80), || {
        art::house((160, 80), [120, 92, 60])
    }),
    group("chapel", 1, (128, 96), || {
        art::house((128, 96), [120, 100, 160])
    }),
    group("temple", 1, (240, 176), || {
        art::house((240, 176), [150, 150, 110])
    }),
    group("glow", 1, (48, 48), art::glow),
    group("pine", 1, (32, 48), || drawings::PINE.images()),
    group("snowy-pine", 1, (32, 48), || drawings::SNOWY_PINE.images()),
    group("cactus", 1, (16, 32), || drawings::CACTUS.images()),
    group("small-cactus", 1, TILE, || drawings::SMALL_CACTUS.images()),
    group("dead-tree", 1, (32, 32), || drawings::DEAD_TREE.images()),
    group("mushroom", 1, TILE, || drawings::MUSHROOM.images()),
    group("reeds", 1, TILE, || drawings::REEDS.images()),
    group("bones", 1, TILE, || drawings::BONES.images()),
    group("ice-shard", 1, TILE, || drawings::ICE_SHARD.images()),
    group("bed", 1, TILE, || drawings::BED.images()),
    group("torch", 3, TILE, || {
        drawings::TORCH.iter().flat_map(Drawing::images).collect()
    }),
    group("log", 1, TILE, || drawings::LOG.images()),
    group("pebbles", 1, TILE, || drawings::PEBBLES.images()),
    group("ore", 1, TILE, || drawings::ORE.images()),
    group("fiber", 1, TILE, || drawings::FIBER.images()),
    group("axe", 1, TILE, || drawings::AXE.images()),
    group("pick", 1, TILE, || drawings::PICK.images()),
    group("effects", 1, EFFECTS, art::effects),
];

/// Two kinds of ground that meet: the group with their border, both kinds, and
/// a color between them.
const BORDERS: [(&str, &str, &str, Option<art::Color>); 3] = [
    ("bank", "grass-1", "shallow-1", Some([36, 74, 44])),
    ("path", "grass-1", "sand-1", Some([54, 116, 50])),
    ("shoal", "deep", "shallow-1", None),
];

/// Draws a border between tiles that are there already.
fn borders(pictures: &HashMap<String, Arc<Image>>, border: usize) -> Vec<Arc<Image>> {
    let (_, low, high, rim) = BORDERS[border];
    art::borders(&pictures[low], &pictures[high], rim)
}

/// The hero as the engine poses them.
#[derive(Clone, Debug)]
pub struct Hero {
    pub poses: Image,
    pub sword: Image,
}

/// Every picture, by name.
#[derive(Clone, Debug)]
pub struct Artwork {
    pictures: HashMap<String, Arc<Image>>,
    /// The original's characters in the colors it shows them hit with.
    flashes: HashMap<String, Vec<Arc<Image>>>,
    /// Without it, quests show the program's own drawing of the hero.
    pub hero: Option<Hero>,
}

static CHOSEN: OnceLock<Artwork> = OnceLock::new();

/// Chooses the pictures for all quests. Only possible before the first is
/// shown. Returns whether it was.
pub fn choose(artwork: Artwork) -> bool {
    CHOSEN.set(artwork).is_ok()
}

#[must_use]
pub fn chosen() -> &'static Artwork {
    CHOSEN.get_or_init(Artwork::drawn)
}

/// A chosen picture.
///
/// # Panics
/// Panics if no picture has this name.
#[must_use]
pub fn picture(name: &str) -> Arc<Image> {
    let found = chosen().get(name);
    found.unwrap_or_else(|| panic!("there is no picture {name}"))
}

/// The chosen pictures of a group, in order.
#[must_use]
pub fn pictures(name: &str) -> Vec<Arc<Image>> {
    let numbered = (1..).map_while(|number| chosen().get(&format!("{name}-{number}")));
    let numbered: Vec<_> = numbered.collect();
    if numbered.is_empty() {
        vec![picture(name)]
    } else {
        numbered
    }
}

/// The pictures of a group, each in all the colors it has when hit.
#[must_use]
pub fn flashing(name: &str) -> Vec<[Arc<Image>; FLASHES]> {
    let step = |(number, own): (usize, Arc<Image>)| {
        let hit = chosen().flashes.get(&format!("{name}-{}", number + 1));
        let hit = hit.or_else(|| chosen().flashes.get(name));
        std::array::from_fn(|flash| match (flash, hit) {
            (0, _) => own.clone(),
            (_, Some(hit)) => hit[flash - 1].clone(),
            _ => tinted(&own, flash),
        })
    };
    pictures(name).into_iter().enumerate().map(step).collect()
}

/// A picture in other colors, as light and dark as before.
fn tinted(image: &Image, flash: usize) -> Arc<Image> {
    const TINTS: [[u32; 3]; FLASHES - 1] = [
        [255, 255, 255],
        [255, 150, 90],
        [120, 160, 255],
        [255, 240, 140],
        [255, 110, 110],
        [150, 255, 170],
        [220, 150, 255],
    ];
    const FULL: u32 = u8::MAX as u32;
    /// How light red, green and blue look, in tenths.
    const LIGHTS: [u32; 3] = [3, 5, 2];
    const TENTHS: u32 = 10;
    /// A flash is a third lighter.
    const LIGHTER: (u32, u32) = (4, 3);
    let tint = |&[red, green, blue, alpha]: &Dot| {
        let [by_red, by_green, by_blue] = LIGHTS;
        let light =
            u32::from(red) * by_red + u32::from(green) * by_green + u32::from(blue) * by_blue;
        let light = (light / TENTHS * LIGHTER.0 / LIGHTER.1).min(FULL);
        let [red, green, blue] = TINTS[flash - 1].map(|part| (part * light / FULL) as u8);
        [red, green, blue, alpha]
    };
    let rows = (0..image.height()).flat_map(|row| image.row(row).iter().map(tint));
    Arc::new(Image::new(image.width(), rows.collect()))
}

/// Colors in the original's format: five bits each, blue highest.
#[must_use]
pub fn colors_of(bytes: &[u8]) -> Vec<Dot> {
    const BITS: u16 = 5;
    const PART: u16 = (1 << BITS) - 1;
    /// Eight bits are the five, and the highest of them again.
    const HIGHER: u16 = 8 - BITS;
    const AGAIN: u16 = BITS - HIGHER;
    let color = |&word: &[u8; 2]| {
        let word = u16::from_le_bytes(word);
        let part = |number: u16| {
            let part = (word >> (number * BITS) & PART) as u8;
            part << HIGHER | part >> AGAIN
        };
        [part(0), part(1), part(2), u8::MAX]
    };
    bytes.as_chunks::<2>().0.iter().map(color).collect()
}

/// The left and top edge of a picture on a sheet, its width and its height.
type Spot = [usize; 4];

/// Everything on a sheet: its name, and its place as left, top, width, height.
fn places() -> &'static [(String, Spot)] {
    static PLACES: LazyLock<Vec<(String, Spot)>> = LazyLock::new(|| {
        let mut places = vec![
            (POSES_NAME.to_owned(), [0, 0, POSES.0, POSES.1]),
            (SWORD_NAME.to_owned(), [0, POSES.1, SWORD.0, SWORD.1]),
        ];
        /// Dots between the hero and the rest, and between two pictures.
        const ASIDE: usize = 16;
        const GAP: usize = 8;
        // The rest is in rows to the right of the hero.
        let left = POSES.0 + ASIDE;
        let (mut x, mut y, mut tallest) = (left, 0, 0);
        for group in GROUPS.iter() {
            let (width, height) = group.size;
            if x + (width + GAP) * group.count > SHEET_WIDTH {
                (x, y, tallest) = (left, y + tallest + GAP, 0);
            }
            for name in group.names() {
                places.push((name, [x, y, width, height]));
                x += width + GAP;
            }
            tallest = tallest.max(height);
        }
        places
    });
    &PLACES
}

/// Part of a picture. Outside of it everything is see-through.
fn cut(image: &Image, [left, top, width, height]: Spot) -> Image {
    let dots = (top..top + height).flat_map(|y| (left..left + width).map(move |x| (x, y)));
    let dot = |(x, y)| {
        if y < image.height() && x < image.width() {
            image.row(y)[x]
        } else {
            Dot::default()
        }
    };
    Image::new(width, dots.map(dot).collect())
}

pub(crate) fn is_empty(image: &Image) -> bool {
    (0..image.height()).all(|y| image.row(y).iter().all(|[.., alpha]| *alpha == 0))
}

fn resized(image: &Image, (width, height): (usize, usize)) -> Image {
    let row = |y: usize| {
        let row = image.row(y * image.height() / height);
        (0..width).map(move |x| row[x * image.width() / width])
    };
    Image::new(width, (0..height).flat_map(row).collect())
}

impl Artwork {
    /// The program's own drawings of the ground that borders are made from.
    fn plain() -> HashMap<String, Arc<Image>> {
        HashMap::from([
            ("grass-1".to_owned(), art::grass()[0].clone()),
            ("sand-1".to_owned(), art::sand()[0].clone()),
            ("deep".to_owned(), art::flat(art::DEEP)),
            ("shallow-1".to_owned(), art::flat(art::SHALLOW)),
        ])
    }

    /// Draws one of the [`BORDERS`] from the tiles as they are now.
    fn draw_border(&mut self, border: usize) {
        let images = borders(&self.pictures, border);
        let name = BORDERS[border].0;
        let count = GROUPS.iter().find(|group| group.name == name);
        let count = count.map_or(0, |group| group.count);
        for (number, image) in (1..=count).zip(images.iter().cycle()) {
            self.pictures
                .insert(format!("{name}-{number}"), image.clone());
        }
    }

    /// Only the program's own drawings.
    #[must_use]
    pub fn drawn() -> Self {
        let mut pictures = HashMap::new();
        for group in GROUPS.iter() {
            pictures.extend(group.names().zip(group.drawn()));
        }
        Self {
            pictures,
            flashes: HashMap::new(),
            hero: None,
        }
    }

    /// The original's pictures, from the asset file extracted from it.
    ///
    /// # Errors
    /// Says why the file cannot be used.
    pub fn extracted(file: &[u8]) -> Result<Self, String> {
        let original = Original::new(file)?;
        let mut artwork = Self::drawn();
        // Other quests' files are read the same way but have no such pictures.
        let hero = original.hero();
        artwork.hero = Some(hero.ok_or("this file is not from the original")?);
        for (name, _) in places() {
            if let Some(image) = original.outdoors(name) {
                artwork.pictures.insert(name.clone(), image);
            } else if let Some(recipe) = recipe(name) {
                artwork
                    .pictures
                    .insert(name.clone(), original.picture(recipe));
                let hit = (1..FLASHES).map(|flash| original.picture(recipe.flashing(flash)));
                artwork.flashes.insert(name.clone(), hit.collect());
            }
        }
        for (name, size, poses) in POSES_OF_ALL {
            let group = GROUPS.iter().find(|group| group.name == name);
            let names = group.expect("a group for everyone").names();
            for (name, pose) in names.zip(poses) {
                let mut flashes = (0..FLASHES).map(|flash| original.pose(pose, size, flash));
                let own = flashes.next().expect("their own colors");
                artwork.flashes.insert(name.clone(), flashes.collect());
                artwork.pictures.insert(name, own);
            }
        }
        let effects = Arc::new(original.effects());
        artwork.pictures.insert("effects".to_owned(), effects);
        // The original has this border only for some corners.
        artwork.draw_border(2);
        Ok(artwork)
    }

    #[must_use]
    pub fn get(&self, name: &str) -> Option<Arc<Image>> {
        self.pictures.get(name).cloned()
    }

    /// Takes everything that a sheet has. What it leaves empty stays as it
    /// was. `map` says where the pictures are, one to a line: name, left, top,
    /// width and height. Without it they are where [`Self::to_sheet`] puts
    /// them.
    ///
    /// # Errors
    /// Says what is wrong with the map.
    pub fn use_sheet(&mut self, sheet: &Image, map: Option<&str>) -> Result<(), String> {
        let own;
        let places = match map {
            Some(map) => {
                own = read_map(map)?;
                &own
            }
            None => places(),
        };
        let mut changed = Vec::new();
        for (name, place) in places {
            let [left, top, width, height] = *place;
            if left + width > sheet.width() || top + height > sheet.height() {
                if map.is_some() {
                    return Err(format!("{name} is not inside the picture"));
                }
                continue;
            }
            let image = cut(sheet, *place);
            if is_empty(&image) {
                continue;
            }
            match name.as_str() {
                POSES_NAME => self.set_poses(resized(&image, POSES)),
                SWORD_NAME => {
                    if let Some(hero) = &mut self.hero {
                        hero.sword = resized(&image, SWORD);
                    }
                }
                _ => {
                    let tile = GROUPS.iter().any(|group| group.is_tile && group.is(name));
                    let image = if tile {
                        resized(&image, TILE)
                    } else if name == "effects" {
                        resized(&image, EFFECTS)
                    } else {
                        image
                    };
                    if self.get(name).is_none_or(|before| *before != image) {
                        self.flashes.remove(name);
                        changed.push(name.as_str());
                    }
                    self.pictures.insert(name.clone(), Arc::new(image));
                }
            }
        }
        // New ground gets new borders, unless the sheet has its own.
        for (number, (name, low, high, _)) in BORDERS.into_iter().enumerate() {
            let own = GROUPS.iter().find(|group| group.name == name);
            let own = own.is_some_and(|own| changed.iter().any(|name| own.is(name)));
            if !own && (changed.contains(&low) || changed.contains(&high)) {
                self.draw_border(number);
            }
        }
        Ok(())
    }

    fn set_poses(&mut self, poses: Image) {
        let sword = self.hero.take().map_or_else(
            || Image::new(SWORD.0, vec![Dot::default(); SWORD.0 * SWORD.1]),
            |hero| hero.sword,
        );
        self.hero = Some(Hero { poses, sword });
    }

    /// Changes only the hero: a picture laid out like the hero's part of a
    /// sheet, or a file in the ZSPR format that many heroes are shared in.
    ///
    /// # Errors
    /// Says what is wrong with the file.
    pub fn use_zspr(&mut self, file: &[u8]) -> Result<(), String> {
        use z3_engine::hero::hero_file::parse_link_graphics;
        const NO_COLORS: [u8; 150] = [0; 150];
        const NO_GLOVES: [u8; 4] = [0; 4];
        let mut tiles = vec![0; POSES.0 * POSES.1 / 2];
        let (mut colors, mut gloves) = (NO_COLORS, NO_GLOVES);
        parse_link_graphics(file, &mut tiles, &mut colors, &mut gloves)
            .map_err(|error| format!("not a hero in the ZSPR format: {error:?}"))?;
        if colors == NO_COLORS {
            return Err("this ZSPR file has no colors".to_owned());
        }
        self.set_poses(poses(&tiles, &colors).ok_or("this ZSPR file is incomplete")?);
        Ok(())
    }

    /// Everything on one sheet, and the map of it.
    #[must_use]
    pub fn to_sheet(&self) -> (Image, String) {
        use std::fmt::Write;
        let bottom = |(_, [_, top, _, height]): &(String, Spot)| top + height;
        let height = places().iter().map(bottom).max().unwrap_or(0);
        let mut dots = vec![Dot::default(); SHEET_WIDTH * height];
        let mut map = String::from("# name left top width height\n");
        for (name, [left, top, width, height]) in places() {
            let image = match (name.as_str(), &self.hero) {
                (POSES_NAME, Some(hero)) => Some(&hero.poses),
                (SWORD_NAME, Some(hero)) => Some(&hero.sword),
                _ => self.pictures.get(name).map(|image| &**image),
            };
            writeln!(map, "{name} {left} {top} {width} {height}").expect("a string");
            let Some(image) = image else {
                continue;
            };
            // Everyone stands in the middle of the bottom of their place.
            let x = left + width.saturating_sub(image.width()) / 2;
            let y = top + height.saturating_sub(image.height());
            for row in 0..image.height().min(*height) {
                let start = (y + row) * SHEET_WIDTH + x;
                let own = &image.row(row)[..image.width().min(*width)];
                dots[start..start + own.len()].copy_from_slice(own);
            }
        }
        (Image::new(SHEET_WIDTH, dots), map)
    }
}

/// So many of the groups are tiles, which always have the same size.
const TILES: usize = 29;

impl Group {
    fn is(&self, name: &str) -> bool {
        let rest = name.strip_prefix(&*self.name);
        rest.is_some_and(|rest| {
            rest.is_empty()
                || rest
                    .strip_prefix('-')
                    .is_some_and(|n| n.parse::<u8>().is_ok())
        })
    }
}

fn read_map(map: &str) -> Result<Vec<(String, Spot)>, String> {
    const LARGEST: usize = 1 << 16;
    let lines = map.lines().map(str::trim);
    let lines = lines.filter(|line| !line.is_empty() && !line.starts_with('#'));
    let place = |line: &str| {
        let mut words = line.split_whitespace();
        let name = words.next().unwrap_or_default();
        if !places().iter().any(|(known, _)| known == name) {
            return Err(format!("there is no picture named {name}"));
        }
        let numbers: Result<Vec<usize>, _> = words.map(str::parse).collect();
        let place = numbers.ok().and_then(|numbers| numbers.try_into().ok());
        let place: Spot = place.ok_or(format!("{line:?} needs a name and four numbers"))?;
        let [_, _, width, height] = place;
        if width == 0 || height == 0 || place.iter().any(|&number| number > LARGEST) {
            return Err(format!("{line:?} has an impossible size"));
        }
        Ok((name.to_owned(), place))
    };
    lines.map(place).collect()
}
