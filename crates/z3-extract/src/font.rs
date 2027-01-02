//! The letters of each language, with a mark above each that shows how wide it is.

use crate::languages::{Language, language};
use crate::pictures::icon_colors;
use crate::rom::Rom;
use crate::tiles::{self, ACROSS, TILE, color};
use crate::{Folder, Result, ensure};

const TILES: usize = 256;
const PLANES: usize = 2;
/// Letters have a dot between them.
const WIDTH: usize = ACROSS * (TILE + 1) - 1;
const HEIGHT: usize = TILES / ACROSS / 2 * (2 * TILE + 1);
/// The color of the mark.
const MARK: u8 = 255;
const PORTUGUESE: &str = "pt";

/// Where a tile is in the picture. Those of the lower halves are right below the
/// upper ones.
const fn start(tile: usize) -> usize {
    let row = tile / ACROSS;
    tile % ACROSS * (TILE + 1) + (row * TILE + row / 2) * WIDTH
}

/// The letter that an upper tile belongs to.
const fn letter(tile: usize) -> Option<usize> {
    let row = tile / ACROSS;
    if row.is_multiple_of(2) {
        Some(row / 2 * ACROSS + tile % ACROSS)
    } else {
        None
    }
}

/// The Portuguese translation has a list of which tiles each letter is made of, and
/// of how wide it is.
fn portuguese(rom: &Rom) -> (Vec<u8>, impl Fn(usize) -> usize) {
    let all = rom.bytes(0x8e_fc09, rom.language.widths.1 * 3);
    let widths = all
        .as_chunks::<3>()
        .0
        .iter()
        .map(|letter| letter[2])
        .collect();
    let tile = move |tile: usize| {
        let letter = tile % ACROSS + tile / ACROSS / 2 * ACROSS;
        let lower = tile / ACROSS % 2;
        all.get(letter * 3 + lower)
            .map_or(tile, |own| usize::from(*own))
    };
    (widths, tile)
}

pub fn take(rom: &Rom, folder: &Folder) -> Result {
    /// Letters are shown in these colors.
    const BASE: u8 = 6 * 16;
    const SPACE: [u8; 3] = [192; 3];
    const MARK_COLOR: [u8; 3] = [128; 3];
    let own = rom.language;
    let data = rom.bytes(own.font, TILES * PLANES * TILE);
    let is_portuguese = own.name == PORTUGUESE;
    let (moved_widths, moved) = portuguese(rom);
    let widths = if is_portuguese {
        moved_widths
    } else {
        rom.bytes(own.widths.0, own.widths.1)
    };
    let mut dots = vec![0; WIDTH * HEIGHT];
    for tile in 0..TILES {
        let from = if is_portuguese { moved(tile) } else { tile } * PLANES * TILE;
        tiles::draw(
            &data[from..],
            PLANES,
            &mut dots,
            start(tile) + WIDTH,
            WIDTH,
            BASE,
        );
        if let Some(width) = letter(tile).and_then(|letter| widths.get(letter)) {
            dots[start(tile) + usize::from(*width) - 1] = MARK;
        }
    }
    let mut colors = icon_colors(rom);
    colors.resize(usize::from(MARK) + 1, color(0));
    colors[0] = SPACE;
    colors[usize::from(MARK)] = MARK_COLOR;
    tiles::write(folder, &own.file("font", "png"), WIDTH, &dots, &colors)?;
    ensure!(
        is_portuguese || build(folder, language(own.name)?)? == [data, widths],
        "the letters do not come back as they were"
    );
    Ok(())
}

/// The tiles of all letters, and how wide each letter is.
pub fn build(folder: &Folder, language: &Language) -> Result<[Vec<u8>; 2]> {
    let dots = tiles::read(folder, &language.file("font", "png"), [WIDTH, HEIGHT])?;
    let data = (0..TILES).flat_map(|tile| tiles::pack(&dots, start(tile) + WIDTH, WIDTH, PLANES));
    let width = |tile: usize| {
        let row = &dots[start(tile)..][..TILE];
        row.iter()
            .position(|dot| *dot == MARK)
            .map_or(TILE, |place| place + 1) as u8
    };
    let widths = (0..TILES).filter(|tile| letter(*tile).is_some()).map(width);
    Ok([data.collect(), widths.take(language.widths.1).collect()])
}
