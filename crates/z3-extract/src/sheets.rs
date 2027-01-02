//! Pictures of all characters, sorted by who they are and not by where the ROM has
//! them. A tag of dots under each says which colors and which tiles it has, so that
//! the game's data can be made from changed pictures again.

use std::collections::BTreeMap;

use crate::assets::Assets;
use crate::colors::{
    CHARACTER_FLAGS, CHARACTER_SHEETS, GROUND_SHEETS, LAND_COLORS, ROOM_COLORS, SHEET_SETS,
};
use crate::entries::{ENTRIES, Entry, Seen};
use crate::rom::Rom;
use crate::tiles::{self, ACROSS, Color, SHEET, TILE, color};
use crate::{Folder, Result, ensure};

const PLANES: usize = 3;
/// How many rows of tiles are in a sheet.
const ROWS: usize = 4;
const HEIGHT: usize = ROWS * TILE;
/// The first sheets are not packed in the ROM.
const UNPACKED: usize = 12;
/// How many sheets show characters. The others are icons and letters.
const CHARACTERS: usize = 103;
/// The sheets of rooms in [`SHEET_SETS`] start here.
const ROOM_SETS: usize = 64;

/// Files are by the first letter of the numbers of characters. X has the others.
const FILES: &str = "0123456789ABCDEFX";

fn file(letter: char) -> String {
    format!("sprites/sprites_{letter}.png")
}

/// Width of a picture with text beside it.
const WIDTH: usize = 148;
/// The frame around the tiles.
const LEFT: usize = 1;
const RIGHT: usize = 137;
const BOTTOM: usize = 34;
const FRAME_HEIGHT: usize = 36;
const TITLE_HEIGHT: usize = 9;
/// The lower two rows of tiles start so many dots below the upper two.
const HALF: usize = 17;

/// Colors that no tile has, by their numbers and as they are in the file.
const TEXT: (u8, Color) = (251, [0xc0, 0xc0, 0xe0]);
const PALE_TEXT: (u8, Color) = (252, [0xc0; 3]);
const EMPTY: (u8, Color) = (253, [0xf0; 3]);
const LINE: (u8, Color) = (254, [0x40; 3]);
const BACK: (u8, Color) = (255, [0xe0; 3]);
/// Where nothing is.
const CLEAR: Color = [0x00, 0x80, 0x80];
/// Places for colors that are not used.
const OTHER_SET: Color = [0x00, 0xfe, 0x00];
const UNUSED: Color = [0xe0, 0x00, 0xe0];
/// Tiles that belong to nobody.
const NOBODY: Color = [0x00, 0xf0, 0x00];

/// Each set of colors has two halves of seven, after one that is clear.
const IN_HALF: usize = 7;

/// Some sheets use the second half of a set.
const fn is_second_half(sheet: usize) -> bool {
    matches!(sheet, 0x52 | 0x53 | 0x5a | 0x5b | 0x5c | 0x5e | 0x5f)
}

/// The number of the first color after the clear one.
const fn first_color(sheet: usize) -> usize {
    if is_second_half(sheet) { TILE + 1 } else { 1 }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Where {
    Light,
    Dark,
    Rooms,
}

/// Some tiles of a sheet, in one set of colors.
#[derive(Debug)]
struct Picture {
    name: String,
    sheet: usize,
    /// Which of the four sheets that are used together this is.
    place: usize,
    used: [[bool; ACROSS]; ROWS],
    /// The set of colors, and the half of it.
    set: usize,
    half: usize,
    /// Which colors are in the set at this place, if they are not always the same.
    variant: Option<usize>,
    /// Whether the title and colors are those of the one before.
    goes_on: bool,
}

impl Picture {
    fn key(&self) -> (&str, usize, usize, Option<usize>) {
        (&self.name, self.set, self.half, self.variant)
    }

    /// What the tag says, with a sum that shows that nothing is broken.
    fn tag(&self) -> u64 {
        let variant = self.variant.unwrap_or_default();
        let id = self.set | self.sheet << 3 | usize::from(self.goes_on) << 10 | variant << 11;
        (id << 8 | sum(id)) as u64
    }

    fn colors_name(&self) -> String {
        let set = self.set;
        let variant = self.variant.map(|variant| match (self.half, set, variant) {
            (0, 1..=3, 0) => "LW".into(),
            (0, 1..=3, _) => "DW".into(),
            _ => variant.to_string(),
        });
        let half = if self.half == 1 { "R" } else { "" };
        match variant {
            Some(variant) => format!("{set}{half}-{variant}"),
            None => format!("{set}{half}"),
        }
    }
}

/// The last bits of each tag.
const TAG: u64 = 0x55;
const TAG_BITS: u32 = 9;
const fn sum(id: usize) -> usize {
    (id + 41) % 255
}

/// All pictures, in the order of [`ENTRIES`].
fn pictures() -> Vec<Picture> {
    let mut all = Vec::<Picture>::new();
    for entry in &ENTRIES {
        let sheets = |group: usize| SHEET_SETS[group].map(usize::from);
        let mut add = |suffix: &str, sheets: [usize; ROWS], place: Where, colors: usize| {
            for mut picture in pictures_of(entry, sheets, place, colors) {
                picture.name = format!("{}{suffix}", entry.name).replace(" - ", ": ");
                picture.goes_on = all.last().is_some_and(|last| last.key() == picture.key());
                all.push(picture);
            }
        };
        let (light, dark) = (Where::Light, Where::Dark);
        match entry.seen {
            Seen::Light((group, colors)) => add("", sheets(group), light, colors),
            Seen::Dark((group, colors)) => add("", sheets(group), dark, colors),
            Seen::Both(own, other) => {
                add(" - LW", sheets(own.0), light, own.1);
                add(" - DW", sheets(other.0), dark, other.1);
            }
            Seen::Rooms((group, colors)) => {
                add("", sheets(ROOM_SETS + group), Where::Rooms, colors)
            }
            Seen::Sheet((sheet, colors)) => add("", [sheet; ROWS], light, colors),
        }
    }
    all
}

/// One picture for each set of colors and each sheet.
fn pictures_of(entry: &Entry, sheets: [usize; ROWS], place: Where, colors: usize) -> Vec<Picture> {
    /// Stands for the usual colors. `o` does too: it marks what is not sure.
    const USUAL: char = 'x';
    let parts = || {
        (0..)
            .zip(entry.sheets)
            .filter_map(|(number, parts)| Some((number, parts?)))
    };
    let same = |letter: char| match letter.to_ascii_lowercase() {
        'o' => USUAL,
        letter => letter,
    };
    // The usual colors come last.
    let mut sets: Vec<char> = parts()
        .flat_map(|(_, parts)| parts.chars().map(same))
        .collect();
    sets.retain(|letter| !matches!(letter, '\n' | '.'));
    sets.sort_unstable();
    sets.dedup();
    let mut all = Vec::new();
    for own in sets {
        for (place_in_set, parts) in parts() {
            let mut used = [[false; ACROSS]; ROWS];
            for (row, letters) in used.iter_mut().zip(parts.lines()) {
                for (used, letter) in row.iter_mut().zip(letters.chars()) {
                    *used = same(letter) == own;
                }
            }
            if !used.as_flattened().contains(&true) {
                continue;
            }
            let sheet = sheets[place_in_set];
            let set = own.to_digit(10).or(entry.colors.map(u32::from));
            let set = set.map_or_else(|| usual_set(entry.name), |set| set as usize);
            let half = usize::from(is_second_half(sheet));
            all.push(Picture {
                name: String::new(),
                sheet,
                place: place_in_set,
                used,
                set,
                half,
                variant: variant(colors, place, set, half),
                goes_on: false,
            });
        }
    }
    all
}

/// The set that the flags of a character choose.
fn usual_set(name: &str) -> usize {
    /// For those that have no flags.
    const OTHER: u8 = 4;
    let number = usize::from_str_radix(&name[..2], 16).ok();
    let flags = number.and_then(|number| CHARACTER_FLAGS.get(number));
    usize::from(flags.map_or(OTHER, |flags| flags >> 1 & 7))
}

/// Which colors are in a set in some place.
fn variant(colors: usize, place: Where, set: usize, half: usize) -> Option<usize> {
    let is_dark = usize::from(place == Where::Dark);
    let (first, middle, last, first_right, last_right) = match place {
        Where::Rooms => {
            let [main, first, middle, last] = ROOM_COLORS[colors];
            (first, middle, last, main / 2 + 11, 10)
        }
        _ => {
            let [middle, last] = LAND_COLORS[colors];
            (
                1 + is_dark * 2,
                middle,
                last,
                7 + is_dark * 2,
                6 + is_dark * 2,
            )
        }
    };
    match (set, half) {
        (0, 0) => Some(first),
        (0, _) => Some(first_right),
        (1..=3, 0) => Some(is_dark),
        (5, 0) => Some(middle),
        (6, 0) => Some(last),
        (6, _) => Some(last_right),
        _ => None,
    }
}

/// The seven colors of a half of a set.
fn half_colors(rom: &Rom, set: usize, half: usize, variant: Option<usize>) -> Result<Vec<Color>> {
    /// With a higher number the colors of the first half are those of rooms.
    const MISC: usize = 11;
    let variant = variant.unwrap_or_default();
    let (table, place) = match (set, half) {
        (0, 0) => (0x9b_d39e, variant * IN_HALF),
        (0, _) if variant >= MISC => (0x9b_d734, (variant - MISC) * 90),
        (0, _) | (6, 1) => (0x9b_d446, variant * IN_HALF),
        (1..=4, _) => (0x9b_d218, variant * 60 + (set - 1) * 15 + half * 8),
        (5 | 6, 0) => (0x9b_d4e0, variant * IN_HALF),
        (7, _) => (0x9b_d308, 1 + half * 8),
        _ => return Err(format!("set {set} has no second half")),
    };
    let words = rom.words(table + place as u32 * 2, IN_HALF);
    Ok(words.into_iter().map(color).collect())
}

/// All colors of a picture, with those of lines and texts.
fn colors(rom: &Rom, picture: &Picture) -> Result<Vec<Color>> {
    let start = first_color(picture.sheet);
    let mut all = vec![OTHER_SET; start];
    all.extend(half_colors(
        rom,
        picture.set,
        picture.half,
        picture.variant,
    )?);
    all.resize(usize::from(u8::MAX) + 1, UNUSED);
    for clear in (0..SHEET).step_by(TILE) {
        all[clear] = CLEAR;
    }
    for (number, color) in [TEXT, PALE_TEXT, EMPTY, LINE, BACK] {
        all[usize::from(number)] = color;
    }
    Ok(all)
}

/// Letters of three by five dots.
struct Letters(Vec<u8>);

impl Letters {
    const WIDTH: usize = 3;
    const HEIGHT: usize = 6;
    const STEP: usize = Self::WIDTH + 1;
    const IN_ROW: usize = 32;
    const ROWS: usize = 4;

    fn load(folder: &Folder) -> Result<Self> {
        let size = [Self::IN_ROW * Self::STEP, Self::ROWS * Self::HEIGHT];
        tiles::read(folder, "3x5_font.png", size).map(Self)
    }

    fn write<T: Copy>(&self, dots: &mut [T], width: usize, [x, y]: [usize; 2], text: &str, ink: T) {
        for (number, letter) in text.bytes().map(usize::from).enumerate() {
            let pitch = Self::IN_ROW * Self::STEP;
            let from =
                letter % Self::IN_ROW * Self::STEP + letter / Self::IN_ROW * Self::HEIGHT * pitch;
            for row in 0..Self::HEIGHT {
                for column in 0..Self::WIDTH {
                    if self.0[from + row * pitch + column] == 0 {
                        dots[(y + row) * width + x + number * Self::STEP + column] = ink;
                    }
                }
            }
        }
    }
}

fn sheet_data(rom: &Rom, sheet: usize) -> Result<Vec<u8>> {
    const SIZE: usize = ROWS * ACROSS * PLANES * TILE;
    let address = CHARACTER_SHEETS[sheet];
    if sheet < UNPACKED {
        return Ok(rom.bytes(address, SIZE));
    }
    rom.unpack(address, false).map(|unpacked| unpacked.0)
}

/// Writes the pictures, and one of all sheets in the order of the ROM.
pub fn take(rom: &Rom, folder: &Folder) -> Result {
    let letters = Letters::load(folder)?;
    let pictures = pictures();
    let mut sheets = BTreeMap::new();
    for letter in FILES.chars() {
        let mut dots = Vec::new();
        for picture in &pictures {
            if picture.name.to_ascii_uppercase().starts_with(letter) {
                let colors = colors(rom, picture)?;
                let tiles = tiles::sheet(&sheet_data(rom, picture.sheet)?, PLANES, |_| {
                    first_color(picture.sheet) as u8 - 1
                });
                let drawn = draw(&letters, picture, &tiles);
                dots.extend(drawn.into_iter().map(|dot| colors[usize::from(dot)]));
                collect(
                    sheets.entry(picture.sheet).or_default(),
                    picture,
                    &tiles,
                    &colors,
                );
            }
        }
        if !dots.is_empty() {
            tiles::write_colors(folder, &file(letter), WIDTH, &dots)?;
        }
    }
    let mut dots = title(&letters, "AUTO GENERATED DO NOT EDIT");
    for (number, sheet) in &sheets {
        dots.extend(title(&letters, &format!("Sheet {number}")));
        dots.extend(sheet);
    }
    tiles::write_colors(folder, "sprites/all_sheets.png", SHEET, &dots)
}

fn title(letters: &Letters, text: &str) -> Vec<Color> {
    let mut dots = vec![EMPTY.1; SHEET * TILE];
    letters.write(&mut dots, SHEET, [1, 2], text, LINE.1);
    dots
}

/// Puts what a picture shows of a sheet into the picture of the whole sheet.
fn collect(sheet: &mut Vec<Color>, picture: &Picture, tiles: &[u8], colors: &[Color]) {
    sheet.resize(SHEET * HEIGHT, NOBODY);
    for (place, dot) in sheet.iter_mut().enumerate() {
        if picture.used[place / SHEET / TILE][place % SHEET / TILE] {
            *dot = colors[usize::from(tiles[place])];
        }
    }
}

/// Where a tile is in the frame.
const fn tile_place(column: usize, row: usize) -> usize {
    (row * TILE + 1 + row / 2) * WIDTH + column * TILE + 2 + column / 2
}

fn draw(letters: &Letters, picture: &Picture, tiles: &[u8]) -> Vec<u8> {
    /// Texts at the right start here.
    const SIDE: usize = WIDTH - 9;
    let mut dots = if picture.goes_on {
        Vec::new()
    } else {
        draw_title(letters, picture)
    };
    let mut frame = vec![BACK.0; WIDTH * FRAME_HEIGHT];
    for x in LEFT..=RIGHT {
        frame[x] = LINE.0;
        frame[BOTTOM * WIDTH + x] = LINE.0;
    }
    for y in 0..=BOTTOM {
        frame[y * WIDTH + LEFT] = LINE.0;
        frame[y * WIDTH + RIGHT] = LINE.0;
    }
    let tag = picture.tag() << TAG_BITS | TAG;
    for bit in (0..u64::BITS as usize).filter(|bit| tag >> bit & 1 != 0) {
        frame[(BOTTOM + 1) * WIDTH + RIGHT - bit] = EMPTY.0;
    }
    for (place, used) in picture.used.as_flattened().iter().enumerate() {
        let (column, row) = (place % ACROSS, place / ACROSS);
        for y in 0..TILE {
            let to = tile_place(column, row) + y * WIDTH;
            let from = (row * TILE + y) * SHEET + column * TILE;
            if *used {
                frame[to..to + TILE].copy_from_slice(&tiles[from..from + TILE]);
            } else {
                frame[to..to + TILE].fill(EMPTY.0);
            }
        }
    }
    // Where the game has these tiles in its memory for pictures.
    for half in 0..2 {
        let text = format!("{:X}x", picture.place * ROWS + half * 2);
        letters.write(&mut frame, WIDTH, [SIDE, 4 + half * HALF], &text, TEXT.0);
    }
    let [upper, lower] =
        [0, 2].map(|row| picture.used[row..row + 2].as_flattened().contains(&true));
    if !upper {
        frame.drain(WIDTH..HALF * WIDTH);
    } else if !lower {
        frame.drain((HALF + 1) * WIDTH..BOTTOM * WIDTH);
    }
    if picture.goes_on {
        let bottom = frame.len() / WIDTH - Letters::HEIGHT;
        let text = format!("{:02}", picture.sheet);
        letters.write(&mut frame, WIDTH, [SIDE, bottom], &text, PALE_TEXT.0);
    }
    dots.extend(frame);
    dots
}

/// Where the first color is shown in the title, and how far the next ones are.
const SWATCHES: usize = WIDTH - 46;
const SWATCH: usize = 5;

/// The name, the colors and the number of the sheet.
fn draw_title(letters: &Letters, picture: &Picture) -> Vec<u8> {
    const TOP: usize = 3;
    const LENGTH: usize = 22;
    let mut dots = vec![BACK.0; WIDTH * TITLE_HEIGHT];
    let name = picture.name.get(..LENGTH).unwrap_or(&picture.name);
    letters.write(&mut dots, WIDTH, [1, TOP], name, LINE.0);
    for number in 0..IN_HALF {
        for y in TOP..TOP + SWATCH {
            let start = y * WIDTH + SWATCHES + number * SWATCH;
            dots[start..start + SWATCH].fill((first_color(picture.sheet) + number) as u8);
        }
    }
    let sheet = format!("{:2}", picture.sheet);
    letters.write(&mut dots, WIDTH, [WIDTH - 9, TOP], &sheet, PALE_TEXT.0);
    let colors = picture.colors_name();
    let start = SWATCHES - colors.len() * Letters::STEP;
    letters.write(&mut dots, WIDTH, [start, TOP], &colors, PALE_TEXT.0);
    dots
}

/// Adds the sheets of characters and of the ground.
pub fn build(assets: &mut Assets, rom: &Rom, folder: &Folder, from_pictures: bool) -> Result {
    let drawn = if from_pictures {
        load(folder)?
    } else {
        BTreeMap::new()
    };
    let packed = |address: u32| -> Result<Vec<u8>> {
        let (_, length) = rom.unpack(address, false)?;
        Ok(rom.bytes(address, length))
    };
    let mut all = Vec::new();
    for (number, address) in CHARACTER_SHEETS.into_iter().enumerate() {
        all.push(if from_pictures && number < CHARACTERS {
            let dots = drawn
                .get(&number)
                .ok_or_else(|| format!("no picture has sheet {number}"))?;
            pack(dots)
        } else if number < UNPACKED {
            sheet_data(rom, number)?
        } else {
            packed(address)?
        });
    }
    assets.add_packed("kSprGfx", &all)?;
    let ground: Result<Vec<_>> = GROUND_SHEETS.into_iter().map(packed).collect();
    assets.add_packed("kBgGfx", &ground?)
}

fn pack(dots: &[Option<u8>]) -> Vec<u8> {
    /// What is in no picture. Its lower bits are zero.
    const MISSING: u8 = 0;
    let dots: Vec<_> = dots.iter().map(|dot| dot.unwrap_or(MISSING)).collect();
    let starts = (0..ROWS * ACROSS).map(|tile| tile / ACROSS * TILE * SHEET + tile % ACROSS * TILE);
    starts
        .flat_map(|start| tiles::pack(&dots, start, SHEET, PLANES))
        .collect()
}

type Sheets = BTreeMap<usize, Vec<Option<u8>>>;

/// Reads the sheets back from the pictures.
fn load(folder: &Folder) -> Result<Sheets> {
    let mut sheets = Sheets::new();
    for letter in FILES.chars() {
        let name = file(letter);
        let (width, dots) = tiles::read_colors(folder, &name)?;
        ensure!(width == WIDTH, "{name} has to be {WIDTH} dots wide");
        load_file(&mut sheets, &dots).map_err(|error| format!("{name}: {error}"))?;
    }
    Ok(sheets)
}

fn load_file(sheets: &mut Sheets, dots: &[Color]) -> Result {
    let mut colors: Option<BTreeMap<Color, u8>> = None;
    let mut at = 0;
    while let Some(tag_place) = next_tag(dots, at) {
        at = tag_place;
        let row = at / WIDTH;
        let (sheet, goes_on) = read_tag(dots, at).map_err(|error| format!("row {row}: {error}"))?;
        let (height, halves) = halves(dots, at).map_err(|error| format!("row {row}: {error}"))?;
        if !goes_on {
            // The title shows the colors.
            let above = (height + 3) * WIDTH + RIGHT - SWATCHES - 1;
            ensure!(at >= above, "row {row}: there is no title");
            let shown = (0..IN_HALF).map(|number| {
                (
                    dots[at - above + number * SWATCH],
                    (first_color(sheet) + number) as u8,
                )
            });
            colors = Some(shown.chain([(CLEAR, 0)]).collect());
        }
        let colors = colors
            .as_ref()
            .ok_or_else(|| format!("row {row}: there is no title"))?;
        let own = sheets
            .entry(sheet)
            .or_insert_with(|| vec![None; SHEET * HEIGHT]);
        for (half, start) in halves {
            for tile in 0..2 * ACROSS {
                let (column, row) = (tile % ACROSS, tile / ACROSS);
                let from = start + row * TILE * WIDTH + column * TILE + column / 2;
                let to = (half * 2 + row) * TILE * SHEET + column * TILE;
                load_tile(own, to, dots, from, colors)
                    .map_err(|error| format!("sheet {sheet}: {error}"))?;
            }
        }
    }
    Ok(())
}

/// Reads a tile, if it is not empty.
fn load_tile(
    sheet: &mut [Option<u8>],
    to: usize,
    dots: &[Color],
    from: usize,
    colors: &BTreeMap<Color, u8>,
) -> Result {
    let places = (0..TILE * TILE).map(|dot| (dot / TILE, dot % TILE));
    let dot = |(y, x): (usize, usize)| dots[from + y * WIDTH + x];
    if places.clone().all(|place| dot(place) == EMPTY.1) {
        return Ok(());
    }
    for (y, x) in places {
        let shown = dot((y, x));
        let color = *colors.get(&shown).ok_or_else(|| {
            let row = (from / WIDTH) + y;
            format!("the color {shown:02x?} in row {row} is none of its set")
        })?;
        let own = &mut sheet[to + y * SHEET + x];
        ensure!(
            own.is_none_or(|own| own == color),
            "two pictures show the same tile differently"
        );
        *own = Some(color);
    }
    Ok(())
}

/// Finds the last dot of the next tag: the right end of the lower line of a frame,
/// and the last bits of a tag below it.
fn next_tag(dots: &[Color], from: usize) -> Option<usize> {
    let last = dots.len().saturating_sub(2 * WIDTH);
    let step = if from == 0 { 1 } else { WIDTH };
    (from..last)
        .step_by(step)
        .map(|place| place + 2 * WIDTH)
        .find(|&place| {
            let bits = (0..u8::BITS as usize).map(|bit| (bit, dots[place - bit]));
            dots[place - WIDTH] == LINE.1 && dots[place - 2 * WIDTH] == LINE.1 && { bits }
                .all(|(bit, dot)| dot == if TAG >> bit & 1 == 1 { EMPTY.1 } else { BACK.1 })
        })
}

/// The number of the sheet, and whether the colors are those of the picture before.
fn read_tag(dots: &[Color], at: usize) -> Result<(usize, bool)> {
    let mut tag = 0_u64;
    ensure!(at >= u64::BITS as usize, "the tag is not whole");
    for dot in &dots[at + 1 - u64::BITS as usize..=at] {
        let bit = match *dot {
            dot if dot == EMPTY.1 => 1,
            dot if dot == BACK.1 => 0,
            _ => return Err("the tag is broken".into()),
        };
        tag = tag << 1 | bit;
    }
    let id = (tag >> TAG_BITS) as usize;
    ensure!(
        tag & ((1 << TAG_BITS) - 1) == TAG && sum(id >> 8) == id & 0xff,
        "the tag is broken"
    );
    Ok((id >> 8 >> 3 & 0x7f, id >> 8 >> 10 & 1 != 0))
}

/// How high the frame is, and where the tiles of each of its halves start.
fn halves(dots: &[Color], at: usize) -> Result<(usize, Vec<(usize, usize)>)> {
    /// A frame with one half, and one with both.
    const ONE: usize = BOTTOM - HALF + 2;
    const BOTH: usize = BOTTOM + 1;
    let line = |up: usize| at.checked_sub(up * WIDTH).map(|place| dots[place]);
    let height = (1..).take_while(|up| line(*up) == Some(LINE.1)).count();
    let start = |up: usize| at - up * WIDTH - (RIGHT - 2);
    // The line between the halves is left in above or below the one that is there.
    let is_open = |up: usize| dots[at - up * WIDTH - 1] == BACK.1;
    match height {
        ONE if is_open(2) => Ok((height, vec![(0, start(ONE - 1))])),
        ONE if is_open(ONE - 1) => Ok((height, vec![(1, start(ONE - 2))])),
        BOTH => Ok((
            height,
            vec![(0, start(BOTH - 1)), (1, start(BOTH - 1 - HALF))],
        )),
        _ => Err(format!(
            "the frame is {height} dots high, and not {ONE} or {BOTH}"
        )),
    }
}
