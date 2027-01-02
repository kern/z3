//! The hero, and the icons above the world.

use crate::assets::Assets;
use crate::colors::CHARACTER_SHEETS;
use crate::rom::Rom;
use crate::tiles::{self, ACROSS, Color, SHEET, TILE, color};
use crate::{Folder, Result};

const HERO: &str = "linksprite.png";
const HERO_HEIGHT: usize = 448;
const HERO_PLANES: usize = 4;
const ICON_PLANES: usize = 2;

/// The hero's colors with the first clothes, sword and shield.
const HERO_COLORS: [u16; 16] = [
    0, 0x7fff, 0x237e, 0x11b7, 0x369e, 0x14a5, 0x1ff, 0x1078, 0x599d, 0x3647, 0x3b68, 0xa4a,
    0x12ef, 0x2a5c, 0x1571, 0x7a18,
];

pub fn take(rom: &Rom, folder: &Folder) -> Result {
    take_icons(rom, folder)?;
    let data = rom.bytes(0x10_8000, SHEET * HERO_HEIGHT * HERO_PLANES / TILE);
    let dots = tiles::sheet(&data, HERO_PLANES, |_| 0);
    tiles::write(folder, HERO, SHEET, &dots, &HERO_COLORS.map(color))
}

fn take_icons(rom: &Rom, folder: &Folder) -> Result {
    const SHEETS: [usize; 3] = [106, 107, 105];
    let usage = folder.read("palette_usage.bin")?;
    let mut dots = Vec::new();
    for (place, sheet) in SHEETS.into_iter().enumerate() {
        let (data, _) = rom.unpack(CHARACTER_SHEETS[sheet], false)?;
        let count = data.len() / (ICON_PLANES * TILE);
        // The first colors that the game shows an icon in.
        let first = |tile: usize| match usage[place * count + tile] {
            0 => 0,
            used => used.trailing_zeros() as u8 * ACROSS as u8,
        };
        dots.extend(tiles::sheet(&data, ICON_PLANES, first));
    }
    tiles::write(folder, "hud_icons.png", SHEET, &dots, &icon_colors(rom))
}

/// The colors of icons and letters. Of each 16 only three are used.
pub fn icon_colors(rom: &Rom) -> Vec<Color> {
    const SETS: usize = 8;
    const IN_SET: usize = 4;
    /// Red and blue: this should never be seen.
    const UNUSED: u16 = 0x7c1f;
    let words = rom.words(0x9b_d660, SETS * IN_SET);
    let of = |(set, place): (usize, usize)| match place {
        1..IN_SET => words[set * IN_SET + place],
        _ => UNUSED,
    };
    let all = (0..SETS).flat_map(|set| (0..ACROSS).map(move |place| (set, place)));
    all.map(|own| color(of(own))).collect()
}

pub fn build_hero(assets: &mut Assets, folder: &Folder) -> Result {
    let dots = tiles::read(folder, HERO, [SHEET, HERO_HEIGHT])?;
    let count = ACROSS * HERO_HEIGHT / TILE;
    let starts = (0..count).map(|tile| tile / ACROSS * TILE * SHEET + tile % ACROSS * TILE);
    let data = starts
        .flat_map(|start| tiles::pack(&dots, start, SHEET, HERO_PLANES))
        .collect();
    assets.add_bytes("kLinkGraphics", data)
}
