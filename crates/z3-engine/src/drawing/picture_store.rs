//! Pictures on their way from the asset file to the screen.

use crate::drawing::load_gfx::{convert_3_to_4, expand_pair};
use crate::fields as at;
use crate::fields::store::{Row, stored};
use crate::game::Game;
use core::ops::Range;
use std::borrow::Cow;

/// The size of a pack of 64 tiles as the asset file has it.
pub(crate) const PACK: usize = 0x600;

/// The pictures that are unpacked at the moment.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct PictureStore {
    /// The packs in use: four of the ground and four of the characters.
    pub(crate) packs: Row<u8, { PACK * 8 }>,
    /// Ready pictures of the hero's things and of tiles that move.
    pub(crate) moving: Row<u8, 0x3000>,
    /// Where packs are unpacked to. Maps of the land use it too.
    pub(crate) unpacked: Row<u8, { PACK * 4 }>,
    /// What is shown next: pictures, or tiles of a map.
    pub prepared: Row<u8, 0x2000>,
}

stored! { PictureStore, "picture store";
    BACKGROUND_PICTURES: packs, [u8; PACK * 8];
    ANIMATED_PICTURES + 0x1000: moving, [u8; 0x3000];
    UNPACKED_PICTURES: unpacked, [u8; PACK * 4];
    TILE_STAGING: prepared, [u8; 0x2000];
}

impl PictureStore {
    /// Where the text of a message begins in `prepared`.
    const TEXT: usize = 0x1200;

    /// Makes `count` unpacked tiles ready for the animation.
    pub(crate) fn keep(&mut self, target: usize, source: usize, count: usize) {
        let source = &self.unpacked.0[source..];
        convert_3_to_4(&mut self.moving.0[target..], source, count, false);
    }

    /// The same for pictures of `count` by 2 tiles, in the brighter colors.
    pub(crate) fn keep_pair(&mut self, target: usize, source: usize, count: usize) {
        let pictures = &self.unpacked.0[source..];
        expand_pair(&mut self.moving.0[target..], pictures, source, count);
    }

    /// Makes `count` unpacked tiles ready to be shown.
    pub(crate) fn prepare(&mut self, target: usize, source: usize, count: usize, high: bool) {
        let source = &self.unpacked.0[source..];
        convert_3_to_4(&mut self.prepared.0[target..], source, count, high);
    }

    /// The same for tiles of the packs in use.
    pub(crate) fn prepare_pack(&mut self, target: usize, pack: usize, count: usize, high: bool) {
        let source = &self.packs.0[pack * PACK..];
        convert_3_to_4(&mut self.prepared.0[target..], source, count, high);
    }

    /// Makes a ready picture the next one to be shown.
    pub(crate) fn prepare_moving(&mut self, target: usize, source: Range<usize>) {
        let pictures = &self.moving.0[source];
        self.prepared.0[target..][..pictures.len()].copy_from_slice(pictures);
    }

    /// Two bytes of `prepared` as a tile of a map, or as a row of a letter.
    #[must_use]
    pub(crate) fn tile(&self, place: usize) -> u16 {
        u16::from_le_bytes([self.prepared.0[place], self.prepared.0[place + 1]])
    }

    pub(crate) fn set_tile(&mut self, place: usize, tile: u16) {
        self.prepared.0[place..place + 2].copy_from_slice(&tile.to_le_bytes());
    }

    #[must_use]
    pub(crate) fn unpacked_word(&self, place: usize) -> u16 {
        u16::from_le_bytes([self.unpacked.0[place], self.unpacked.0[place + 1]])
    }

    pub(crate) fn set_unpacked_word(&mut self, place: usize, word: u16) {
        self.unpacked.0[place..place + 2].copy_from_slice(&word.to_le_bytes());
    }

    /// The message that is being written.
    #[must_use]
    pub(crate) fn text(&self) -> &[u8] {
        &self.prepared.0[Self::TEXT..]
    }

    pub(crate) fn text_mut(&mut self) -> &mut [u8] {
        &mut self.prepared.0[Self::TEXT..]
    }
}

impl Game<'_> {
    /// A picture by the number that the animation has for it.
    #[must_use]
    pub(crate) fn moving_picture(&self, cursor: u16, length: usize) -> Cow<'_, [u8]> {
        /// The numbers of the first picture, and of the memory around them.
        const FIRST: u16 = 0x9000;
        const AROUND: u16 = 0x8000;
        let ready = cursor.checked_sub(FIRST).map(usize::from);
        if let Some(picture) = ready.and_then(|start| {
            let moving = &self.picture_store().moving.0;
            moving.get(start..start + length)
        }) {
            return Cow::Borrowed(picture);
        }
        // Now and then a cursor is left from something else. The original then
        // shows what it finds there.
        let start = at::ANIMATED_PICTURES.unbounded().numbered(AROUND, cursor);
        (0..length)
            .map(|offset| self.get_u8(start + offset))
            .collect()
    }
}
