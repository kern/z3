//! The original console's picture chip as the engine's [`Screen`].

use crate::console::runtime::hdma_setup;
use z3_engine::drawing::reach::Spot;
use z3_engine::drawing::screen::{
    COLORS, CelList, Layer, LayerMap, LineEffect, PICTURE_WORDS, Screen, View,
};
use z3_snes::{dma::Dma, ppu::Ppu};

/// The original console's picture chip and line transfers as a [`Screen`].
pub struct ConsoleScreen<'a> {
    pub ppu: &'a mut Ppu,
    pub dma: &'a mut Dma,
}

impl Screen for ConsoleScreen<'_> {
    fn pictures(&self) -> &[u16; PICTURE_WORDS] {
        &self.ppu.vram
    }

    fn pictures_mut(&mut self) -> &mut [u16; PICTURE_WORDS] {
        &mut self.ppu.vram
    }

    fn set_layer_map(&mut self, layer: Layer, map: LayerMap) {
        let register = match layer {
            Layer::Front => 0x07,
            Layer::Back => 0x08,
            Layer::Text => 0x09,
        };
        let size = if map.large { 3 } else { 0 };
        self.ppu.write(register, (map.start >> 8) as u8 | size);
    }

    fn set_colors(&mut self, colors: &[u16; COLORS]) {
        self.ppu.cgram = *colors;
    }

    fn set_cels(&mut self, first: &CelList, others: Vec<CelList>) {
        self.ppu.oam = *first;
        self.ppu.extra_oam = others;
    }

    /// The console's own numbers are enough for every picture it can show.
    fn place_cels(&mut self, _spots: Vec<Vec<Option<Spot>>>) {}

    fn show(&mut self, view: &View) {
        let ppu = &mut *self.ppu;
        let [red, green, blue] = view.tints;
        let [scenery, text, sprites] = view.windows;
        for (register, value) in [
            (0x23, scenery),
            (0x24, text),
            (0x25, sprites),
            (0x30, view.blend_control),
            (0x31, view.blend_mode),
            (0x32, red),
            (0x32, green),
            (0x32, blue),
            (0x2c, view.visible),
            (0x2d, view.blended),
            (0x2e, view.windowed_visible),
            (0x2f, view.windowed_blended),
        ] {
            ppu.write(register, value);
        }
        let mut write_word = |register, value: u16| {
            for byte in value.to_le_bytes() {
                ppu.write(register, byte);
            }
        };
        for (register, (x, y)) in [0x0d, 0x0f, 0x11].into_iter().zip(view.scroll) {
            write_word(register, x);
            write_word(register + 1, y);
        }
        if let Some((x, y)) = view.flat_map {
            for (register, value) in [(0x1c, 0), (0x1d, 0), (0x1f, x), (0x20, y)] {
                write_word(register, value);
            }
        }
        ppu.write(0, view.brightness);
        ppu.write(6, view.mosaic);
        // The text layer lies in front of everything.
        ppu.write(5, if view.flat_map.is_some() { 7 } else { 9 });
        ppu.write(0x0b, 0x22);
        ppu.write(0x0c, 7);
    }

    fn reset_text_pictures(&mut self) {
        self.ppu.write(0x0c, 0);
    }

    fn set_line_effect(&mut self, effect: LineEffect) {
        const IRIS: u32 = 0x00_f2fb;
        const TILT: u8 = 0x42;
        let map = |table, bank| (table, table, TILT, 0x1b, 0x1e, bank);
        let (address6, address7, unit, register6, register7, bank) = match effect {
            LineEffect::Ripple => (IRIS, IRIS, 0x42, 0x0d, 0x0f, 0),
            LineEffect::Iris => (0, IRIS, 0x41, 0, 0x26, 0),
            LineEffect::IrisEverywhere => (IRIS, IRIS, 0x41, 0x26, 0x26, 0),
            LineEffect::PrayerLight => (0, 0x02_c80c, 0x41, 0, 0x26, 0),
            LineEffect::MapFromAfar => map(0x0a_bdcf, 10),
            LineEffect::MapUpClose => map(0x0a_bdd6, 10),
            LineEffect::MapTilting => map(0x0a_bddd, 0),
            LineEffect::StoryFrame => (0x0c_fa87, 0x0c_fa94, 1, 0x26, 0x28, 0),
            LineEffect::CreditsBackdrop => (0, 0x0e_bd53, 0x42, 0, 0x0f, 0),
        };
        hdma_setup(
            self.dma, address6, address7, unit, register6, register7, bank,
        );
    }
}

/// Per-line instructions of [`LineEffect`]s, at their addresses in the original.
pub(crate) const LINE_TABLES: [(u32, &[u8]); 5] = [
    (0x0c_fa87, &STORY_FRAME_LEFT),
    (0x0c_fa94, &STORY_FRAME_RIGHT),
    (0x0e_bd53, &CREDITS_BACKDROP),
    (0x0a_bddd, &MAP_TILTING),
    (0x02_c80c, &PRAYER_LIGHT),
];
const STORY_FRAME_LEFT: [u8; 13] = [
    0x20, 0xff, 0, 0x50, 0x18, 0xe0, 0x50, 0x18, 0xe0, 1, 0xff, 0, 0,
];

const STORY_FRAME_RIGHT: [u8; 10] = [0x48, 0xff, 0, 0x30, 0x30, 0xd8, 1, 0xff, 0, 0];

const CREDITS_BACKDROP: [u8; 19] = [
    0x52, 0, 6, 8, 0xe2, 0, 8, 2, 6, 5, 4, 6, 0x10, 6, 6, 0x81, 0xe2, 0, 0,
];

const MAP_TILTING: [u8; 7] = [0xf0, 0, 0x1b, 0xf0, 0xe0, 0x1b, 0];

const PRAYER_LIGHT: [u8; 7] = [0xf8, 0, 0x1b, 0xf8, 0xf0, 0x1b, 0];
