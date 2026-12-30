//! The pictures that all quests show, by name.
//!
//! They come from three places, each before the next: a sprite sheet of the
//! player's own, the asset file extracted from the original, and drawings by
//! the program itself. So every quest works with any part of them.

use std::collections::HashMap;
use std::sync::{Arc, LazyLock, OnceLock};

use z3_engine::artwork::Image;

use crate::art;
use crate::original::{Original, poses, recipe};

/// The hero's part of a sheet: tiles as the original has them, 16 to a row.
pub const POSES: (usize, usize) = (128, 448);
/// The sword's part: two rows of twelve tiles.
pub const SWORD: (usize, usize) = (96, 16);
const SHEET_WIDTH: usize = 416;
const POSES_NAME: &str = "hero";
const SWORD_NAME: &str = "sword";

type Draw = fn() -> Vec<Arc<Image>>;

/// Pictures that belong together, such as the steps of a movement.
struct Group {
    name: &'static str,
    /// Several get numbers after the name, from 1.
    count: usize,
    /// The room for each on a sheet.
    size: (usize, usize),
    draw: Draw,
}

const TILE: (usize, usize) = (16, 16);

const fn group(name: &'static str, count: usize, size: (usize, usize), draw: Draw) -> Group {
    Group {
        name,
        count,
        size,
        draw,
    }
}

static GROUPS: [Group; 35] = [
    group("grass", 4, TILE, art::grass),
    group("flowers", 4, TILE, art::flowers),
    group("sand", 4, TILE, art::sand),
    group("deep", 4, TILE, || art::waters([28, 88, 168])),
    group("ripples", 4, TILE, || art::waters([28, 88, 168])),
    group("shallow", 4, TILE, || art::waters([76, 160, 200])),
    group("pond", 4, TILE, || art::waters([60, 130, 190])),
    group("bush", 1, TILE, || art::plant([36, 112, 48], 7)),
    group("stubble", 1, TILE, || art::plant([110, 150, 60], 4)),
    group("tree", 1, TILE, || art::plant([110, 72, 44], 4)),
    group("treetop", 1, TILE, art::treetop),
    group("rock", 1, TILE, art::rock),
    group("hedge", 1, TILE, art::hedge),
    group("gate", 1, TILE, art::gate),
    group("floor", 1, TILE, art::floor),
    group("wall", 1, TILE, art::wall),
    group("pit", 1, TILE, art::pit),
    group("bridge", 1, TILE, art::bridge),
    group("door", 1, TILE, art::door),
    group("clock", 1, TILE, art::clock),
    group("plate", 1, TILE, || art::plate([210, 90, 80], 40)),
    group("plate-down", 1, TILE, || art::plate([120, 60, 60], -30)),
    group("boards", 1, TILE, art::boards),
    group("timber", 1, TILE, art::timber),
    group("heart", 1, (8, 8), || vec![art::heart(true)]),
    group("no-heart", 1, (8, 8), || vec![art::heart(false)]),
    group("big-heart", 1, TILE, art::big_heart),
    group("pearl", 1, TILE, art::pearl),
    group("gear", 2, TILE, art::gears),
    group("crab", 2, (32, 16), art::crabs),
    group("slime", 2, (24, 16), || art::slime([90, 200, 120])),
    group("red-slime", 2, (24, 16), || art::slime([224, 96, 84])),
    group("queen", 2, (48, 48), art::queen),
    group("keeper", 1, (16, 24), || vec![z3_demo::art::keeper()]),
    group("onlooker", 1, (16, 24), || vec![z3_demo::art::onlooker()]),
];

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
    /// Without it, quests show the program's own drawing of the hero.
    pub hero: Option<Hero>,
}

static CHOSEN: OnceLock<Artwork> = OnceLock::new();

/// Chooses the pictures for all quests. Only possible before the first is
/// shown. Returns whether it was.
pub fn choose(artwork: Artwork) -> bool {
    // The Lamp Keeper has a room of its own drawing, which stays with it.
    let lamp = artwork.hero.is_none() || z3_demo::art::choose(lamp_pictures(&artwork));
    lamp && CHOSEN.set(artwork).is_ok()
}

/// The Lamp Keeper's pictures. Its room is laid out from tiles.
fn lamp_pictures(artwork: &Artwork) -> z3_demo::art::Pictures {
    let get = |name| artwork.get(name).expect("a picture of the list");
    let (boards, timber) = (get("boards"), get("timber"));
    let tile = |x: usize, y: usize, wall: bool| {
        let tile = if wall { &timber } else { &boards };
        tile.row(y % 16)[x % 16]
    };
    let room = |lit| Arc::new(z3_demo::art::room(lit, tile));
    z3_demo::art::Pictures {
        dark: room(false),
        lit: room(true),
        hero: None,
        keeper: get("keeper"),
        onlooker: get("onlooker"),
    }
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
    numbered.collect()
}

/// Colors in the original's format: five bits each, blue highest.
#[must_use]
pub fn colors_of(bytes: &[u8]) -> Vec<[u8; 4]> {
    let color = |&word: &[u8; 2]| {
        let word = u16::from_le_bytes(word);
        let part = |shift: u16| {
            let part = (word >> shift & 31) as u8;
            part << 3 | part >> 2
        };
        [part(0), part(5), part(10), 255]
    };
    bytes.as_chunks::<2>().0.iter().map(color).collect()
}

/// Everything on a sheet: its name, and its place as left, top, width, height.
fn places() -> &'static [(String, [usize; 4])] {
    static PLACES: LazyLock<Vec<(String, [usize; 4])>> = LazyLock::new(|| {
        let mut places = vec![
            (POSES_NAME.to_owned(), [0, 0, POSES.0, POSES.1]),
            (SWORD_NAME.to_owned(), [0, POSES.1, SWORD.0, SWORD.1]),
        ];
        // The rest is in rows to the right of the hero.
        let left = POSES.0 + 16;
        let (mut x, mut y, mut tallest) = (left, 0, 0);
        for group in &GROUPS {
            let (width, height) = group.size;
            if x + (width + 8) * group.count > SHEET_WIDTH {
                (x, y, tallest) = (left, y + tallest + 8, 0);
            }
            for number in 1..=group.count {
                let name = if group.count == 1 {
                    group.name.to_owned()
                } else {
                    format!("{}-{number}", group.name)
                };
                places.push((name, [x, y, width, height]));
                x += width + 8;
            }
            tallest = tallest.max(height);
        }
        places
    });
    &PLACES
}

/// Part of a picture. Outside of it everything is see-through.
fn cut(image: &Image, [left, top, width, height]: [usize; 4]) -> Image {
    let dots = (top..top + height).flat_map(|y| (left..left + width).map(move |x| (x, y)));
    let dot = |(x, y)| {
        if y < image.height() && x < image.width() {
            image.row(y)[x]
        } else {
            [0; 4]
        }
    };
    Image::new(width, dots.map(dot).collect())
}

pub(crate) fn is_empty(image: &Image) -> bool {
    (0..image.height()).all(|y| image.row(y).iter().all(|dot| dot[3] == 0))
}

fn resized(image: &Image, (width, height): (usize, usize)) -> Image {
    let row = |y: usize| {
        let row = image.row(y * image.height() / height);
        (0..width).map(move |x| row[x * image.width() / width])
    };
    Image::new(width, (0..height).flat_map(row).collect())
}

impl Artwork {
    /// Only the program's own drawings.
    #[must_use]
    pub fn drawn() -> Self {
        let mut pictures = HashMap::new();
        for group in &GROUPS {
            for (number, image) in (1..).zip((group.draw)()) {
                let name = if group.count == 1 {
                    group.name.to_owned()
                } else {
                    format!("{}-{number}", group.name)
                };
                pictures.insert(name, image);
            }
        }
        Self {
            pictures,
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
            if let Some(recipe) = recipe(name) {
                artwork
                    .pictures
                    .insert(name.clone(), original.picture(recipe));
            }
        }
        // The original's small trees have no top of their own.
        let nothing = Image::new(TILE.0, vec![[0; 4]; TILE.0 * TILE.1]);
        artwork
            .pictures
            .insert("treetop".to_owned(), Arc::new(nothing));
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
                    let tile = GROUPS[..TILES].iter().any(|group| group.is(name));
                    let image = if tile { resized(&image, TILE) } else { image };
                    self.pictures.insert(name.clone(), Arc::new(image));
                }
            }
        }
        Ok(())
    }

    fn set_poses(&mut self, poses: Image) {
        let sword = self.hero.take().map_or_else(
            || Image::new(SWORD.0, vec![[0; 4]; SWORD.0 * SWORD.1]),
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
        use z3_engine::host::parse_link_graphics;
        let mut tiles = vec![0; POSES.0 * POSES.1 / 2];
        let (mut colors, mut gloves) = ([0; 150], [0; 4]);
        parse_link_graphics(file, &mut tiles, &mut colors, &mut gloves)
            .map_err(|error| format!("not a hero in the ZSPR format: {error:?}"))?;
        if colors == [0; 150] {
            return Err("this ZSPR file has no colors".to_owned());
        }
        self.set_poses(poses(&tiles, &colors).ok_or("this ZSPR file is incomplete")?);
        Ok(())
    }

    /// Everything on one sheet, and the map of it.
    #[must_use]
    pub fn to_sheet(&self) -> (Image, String) {
        use std::fmt::Write;
        let bottom = |(_, [_, top, _, height]): &(String, [usize; 4])| top + height;
        let height = places().iter().map(bottom).max().unwrap_or(0);
        let mut dots = vec![[0; 4]; SHEET_WIDTH * height];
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
const TILES: usize = 24;

impl Group {
    fn is(&self, name: &str) -> bool {
        let rest = name.strip_prefix(self.name);
        rest.is_some_and(|rest| {
            rest.is_empty()
                || rest
                    .strip_prefix('-')
                    .is_some_and(|n| n.parse::<u8>().is_ok())
        })
    }
}

fn read_map(map: &str) -> Result<Vec<(String, [usize; 4])>, String> {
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
        let place: [usize; 4] = place.ok_or(format!("{line:?} needs a name and four numbers"))?;
        if place[2] == 0 || place[3] == 0 || place.iter().any(|&number| number > 1 << 16) {
            return Err(format!("{line:?} has an impossible size"));
        }
        Ok((name.to_owned(), place))
    };
    lines.map(place).collect()
}
