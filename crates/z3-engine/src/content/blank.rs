//! Content for a quest that borrows nothing: every table of the engine is
//! there, with nothing in it.

use crate::content::asset_file::{ASSET_COUNT, pack_array};

use super::{END, pack_stream};

pub(super) const ROOM_COUNT: usize = 320;
const LAYOUTS: usize = 8;
const OVERLAYS: usize = 19;
const SPRITE_SHEET_COUNT: usize = 108;
/// Sprite sheets kept as they are.
const PLAIN_SHEETS: usize = 12;
const BACKGROUND_SHEET_COUNT: usize = 115;
const SCREENS: usize = 160;
const OUTDOOR_LISTS: usize = 432;
const SECRET_LISTS: usize = 128;
const DICTIONARY_WORDS: usize = 97;
const FONT_BYTES: usize = 4096;
const FONT_LETTERS: usize = 99;

/// The first tile whose kind of ground is in a table, where it is open floor.
const FREE_TILE: u16 = 0x140;

/// Tables with entries of one size, which start out as zeros.
const SIZES: [usize; ASSET_COUNT] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 640, 114, 266, 1064, 266, 266, 266, 266, 266, 266, 133, 133, 133,
    133, 133, 133, 133, 266, 133, 14, 56, 14, 14, 14, 14, 14, 14, 7, 7, 7, 7, 7, 7, 7, 14, 7, 7, 0,
    0, 0, 0, 0, 42, 1024, 396, 288, 96, 1728, 28672, 0, 0, 13308, 13308, 13308, 13308, 0, 0, 16384,
    4096, 1024, 12876, 30016, 256, 256, 256, 1989, 788, 320, 34, 917, 3600, 240, 150, 24, 24, 168,
    154, 336, 420, 840, 196, 192, 42, 128, 512, 0, 0, 0, 1503, 214, 0, 0, 0, 0, 0, 0, 0, 0, 192,
    128, 136, 256, 256, 96, 34, 34, 34, 34, 34, 34, 34, 34, 17, 17, 16, 258, 258, 129, 38, 38, 19,
    79, 158, 158, 158, 158, 158, 158, 158, 158, 158, 158, 79, 79, 32, 32, 32, 32, 32, 32, 32, 32,
    32, 16, 16, 16, 16, 16, 0, 0, 0, 0, 256, 256, 512, 3824,
];

fn repeat(bytes: &[u8], count: usize) -> Vec<u8> {
    bytes.repeat(count)
}

/// A table of the same place in the data for every entry.
fn all_at(place: u16, count: usize) -> Vec<u8> {
    repeat(&place.to_le_bytes(), count)
}

fn sheets(count: usize, small: usize, plain: usize) -> Vec<u8> {
    let sheets: Vec<_> = (0..count)
        .map(|sheet| match sheet {
            _ if sheet < plain => vec![0; 0x600],
            _ if sheet < small => pack_stream(&[0; 0x600]),
            _ => pack_stream(&[0; 0x800]),
        })
        .collect();
    pack_array(&sheets)
}

pub(super) fn payloads() -> Vec<Vec<u8>> {
    // The floor and the shape, then three layers without objects.
    let room = [&[0, 0][..], &END, &END, &END].concat();
    let no_words = [0u8; 0];
    let words = pack_array(&[no_words; DICTIONARY_WORDS]);
    let font = pack_array(&[vec![0; FONT_BYTES], vec![8; FONT_LETTERS]]);
    let screens = || pack_array(&vec![pack_stream(&[0; 256]); SCREENS]);
    let mut payloads: Vec<_> = SIZES.iter().map(|&size| vec![0; size]).collect();
    for (index, payload) in [
        (3, room.clone()),
        (4, all_at(0, ROOM_COUNT)),
        (5, all_at(6, ROOM_COUNT)),
        (6, vec![0; 14]),
        (7, all_at(0, ROOM_COUNT)),
        (8, repeat(&[0xff, 0x7f, 0], 168)),
        (46, room),
        (47, all_at(0, LAYOUTS)),
        (48, END.to_vec()),
        (49, all_at(0, OVERLAYS)),
        (
            50,
            [all_at(ROOM_COUNT as u16 * 2, ROOM_COUNT), END.to_vec()].concat(),
        ),
        (53, vec![0xff; SIZES[53]]),
        (54, vec![0xff; SIZES[54]]),
        (58, vec![0, 0xff]),
        (59, all_at(0, ROOM_COUNT)),
        (64, sheets(SPRITE_SHEET_COUNT, 103, PLAIN_SHEETS)),
        (65, sheets(BACKGROUND_SHEET_COUNT, 113, 0)),
        (
            94,
            pack_array(&[pack_array(&[words, pack_array(&[no_words])])]),
        ),
        (95, pack_array(&[font])),
        (96, pack_array(&[no_words])),
        (105, screens()),
        (106, screens()),
        (107, vec![1; SIZES[107]]),
        (157, all_at(0, SECRET_LISTS)),
        (69, all_at(FREE_TILE, SIZES[69] / 2)),
        (158, END.to_vec()),
        (159, all_at(0, OUTDOOR_LISTS)),
        (160, vec![0xff]),
    ] {
        payloads[index] = payload;
    }
    for payload in &mut payloads[99..=104] {
        *payload = vec![0xff];
    }
    payloads
}
