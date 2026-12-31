//! Draws the game's layers into a picture of any size.

use z3_engine::artwork::{Depth, Origin, Placed};
use z3_engine::canvas::Canvas;
use z3_engine::fields as at;
use z3_engine::game::Game;
use z3_engine::game_state::GameState;
use z3_engine::land::{TILE_SIZE, TileLook};
use z3_engine::overworld::area_tile;
use z3_engine::reach::ORIGINAL_MOST;
use z3_engine::screen::{CHARACTER_PICTURES, Margins, SCENERY_PICTURES, TEXT_PICTURES};

use crate::lines::{LineState, Lines};

/// The part of the picture that the original shows.
pub const WIDTH: usize = 256;
pub const HEIGHT: usize = 224;

// Layers, in the order of their bits in a set of layers.
const FRONT: usize = 0;
const BACK: usize = 1;
const TEXT: usize = 2;
const CHARACTERS: usize = 4;
const BACKDROP: usize = 5;
/// Characters in the first four palettes, which are never mixed.
const SOLID_CHARACTERS: usize = 6;
/// The text layer repeats below this row of dots.
const TEXT_ROWS: i32 = 240;
const FIRST_MIXED_COLOR: u16 = 0xc0;

/// Layers from the nearest to the farthest, each with one of its priorities.
const ORDER: [(usize, u8); 10] = [
    (TEXT, 1),
    (CHARACTERS, 3),
    (FRONT, 1),
    (BACK, 1),
    (CHARACTERS, 2),
    (FRONT, 0),
    (BACK, 0),
    (CHARACTERS, 1),
    (CHARACTERS, 0),
    (TEXT, 0),
];
const FLAT_MAP_ORDER: [(usize, u8); 5] = [
    (CHARACTERS, 3),
    (CHARACTERS, 2),
    (CHARACTERS, 1),
    (FRONT, 0),
    (CHARACTERS, 0),
];

/// A finished picture: red, green and blue of each dot.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Picture {
    pub width: usize,
    pub dots: Vec<[u8; 3]>,
}

/// One dot of a layer: its color's number, 0 for none, and its priority.
#[derive(Clone, Copy, Debug, Default)]
struct Dot {
    color: u16,
    priority: u8,
}

/// Draws one picture after the other.
#[derive(Clone, Debug, Default)]
pub struct Painter {
    pub lines: Lines,
    pub state: LineState,
    /// How much more than the original's size to show, where there is more.
    pub margins: Margins,
    /// The four tiles of each outdoor block, for scenery farther away than the
    /// picture store reaches.
    pub blocks: Vec<u16>,
    picture: Picture,
}

/// The whole area the hero is in, and its blocks.
type Area<'a> = (&'a GameState, &'a [u16]);
/// Where the picture store has all scenery: this far from the original's picture.
const STORED: Margins = ORIGINAL_MOST;

/// The layers of one line, from the left margin on.
struct Line<'a> {
    canvas: &'a Canvas,
    state: &'a LineState,
    area: Option<Area<'a>>,
    layers: [Vec<Dot>; 5],
    left: i32,
}

type Rgb = [i32; 3];

impl Painter {
    #[must_use]
    pub fn new(margins: Margins) -> Self {
        Self {
            margins,
            ..Self::default()
        }
    }

    #[must_use]
    pub const fn picture(&self) -> &Picture {
        &self.picture
    }

    /// Draws what the game showed last.
    pub fn draw(&mut self, canvas: &Canvas, game: &mut Game<'_>) -> &Picture {
        let wanted = self.margins;
        let shown = Margins::shown(game, wanted);
        let width = wanted.left + WIDTH + wanted.right;
        let height = wanted.top + HEIGHT + wanted.bottom;
        self.picture.width = width;
        self.picture.dots.clear();
        self.picture.dots.resize(width * height, [0; 3]);
        self.state.scroll = canvas.view.scroll;
        let off = canvas.view.brightness & 0x80 != 0;
        let outdoors = game.get_u8(at::MAIN_MODULE_INDEX) == 9 && !self.blocks.is_empty();
        let ground = GroundView::new(game, &wanted);
        let mut artwork = game.memory().artwork().to_vec();
        artwork.sort_by_key(|picture| picture.depth.order());
        for row in 0..height {
            let line = row as i32 - wanted.top as i32;
            if let Ok(line) = usize::try_from(line) {
                self.lines.apply(game, line, &mut self.state);
                split_text(game, line, &mut self.state);
            }
            if !off && line >= -(shown.top as i32) && line < (HEIGHT + shown.bottom) as i32 {
                let row = &mut self.picture.dots[row * width..][..width];
                let row = &mut row[wanted.left - shown.left..width - (wanted.right - shown.right)];
                let area = outdoors.then(|| (game.memory(), &self.blocks[..]));
                let state = &self.state;
                let ground = ground.as_ref();
                paint_line(
                    canvas,
                    state,
                    (area, ground),
                    &artwork,
                    (line, shown.left),
                    row,
                );
            }
        }
        self.lines.apply(game, height - wanted.top, &mut self.state);
        &self.picture
    }
}

/// The title's text layer has a lower part that moves on its own.
fn split_text(game: &mut Game<'_>, line: usize, state: &mut LineState) {
    const SPLIT: usize = 127;
    const ONCE: u8 = 0x80;
    let split = game.get_u8(at::SPLIT_LINE_FLAG);
    if line == SPLIT && split != 0 {
        state.scroll[TEXT] = (game.get_u16(at::SCENE_MARK_A), 0);
        if split & ONCE != 0 {
            game.set_u8(at::SPLIT_LINE_FLAG, 0);
        }
    }
}

fn paint_line(
    canvas: &Canvas,
    state: &LineState,
    (area, ground): (Option<Area<'_>>, Option<&GroundView>),
    // In order, from back to front.
    artwork: &[Placed],
    (line, left): (i32, usize),
    row: &mut [[u8; 3]],
) {
    let view = &canvas.view;
    let used = view.visible | view.blended;
    let mut layers = [const { Vec::new() }; 5];
    layers[CHARACTERS] = if used & 1 << CHARACTERS != 0 {
        characters(canvas, line, left as i32, row.len())
    } else {
        vec![Dot::default(); row.len()]
    };
    let layers = Line {
        canvas,
        state,
        area,
        left: left as i32,
        layers,
    }
    .with_scenery(line + 1, used, row.len());
    for (x, dot) in row.iter_mut().enumerate() {
        *dot = layers.dot(x);
    }
    if let Some(ground) = ground {
        ground.paint(&layers, line, row, Depth::Backdrop);
    }
    let front = artwork.partition_point(|picture| picture.depth != Depth::Front);
    let (artwork, front) = artwork.split_at(front);
    for picture in artwork {
        layers.paint_artwork(picture, i64::from(line), row);
    }
    if let Some(ground) = ground {
        ground.paint(&layers, line, row, Depth::Characters);
    }
    for picture in front {
        layers.paint_artwork(picture, i64::from(line), row);
    }
}

/// The tiles in the picture, when the hero is on a land.
struct GroundView {
    /// The first tile, across and down, from the corner of the land.
    first: (i64, i64),
    columns: usize,
    looks: Vec<&'static TileLook>,
    /// The wide place where the engine's places start.
    origin: (i64, i64),
    turn: usize,
}

impl GroundView {
    fn new(game: &Game<'_>, margins: &Margins) -> Option<Self> {
        const SHAKE: i64 = 8;
        let state = game.memory();
        state.current_land()?;
        let (x, y) = state.camera_place();
        let tile = |place: i64| place.div_euclid(TILE_SIZE);
        let first = (
            tile(x - margins.left as i64 - SHAKE),
            tile(y - margins.top as i64 - SHAKE),
        );
        let last = (
            tile(x + (WIDTH + margins.right) as i64 + SHAKE),
            tile(y + (HEIGHT + margins.bottom) as i64 + SHAKE),
        );
        let places = (first.1..=last.1).flat_map(|row| (first.0..=last.0).map(move |at| (at, row)));
        Some(Self {
            first,
            columns: (last.0 - first.0 + 1) as usize,
            looks: places
                .map(|place| state.land_look(place))
                .collect::<Option<_>>()?,
            origin: state.wide_place(0, 0),
            turn: usize::from(game.get_u8(at::FRAME_COUNTER)),
        })
    }

    /// The pictures under everyone, or those above.
    fn paint(&self, layers: &Line<'_>, line: i32, row: &mut [[u8; 3]], depth: Depth) {
        const SHOWN_FOR: usize = 16;
        let (scroll_x, scroll_y) = layers.state.scroll[BACK];
        let y = self.origin.1 + i64::from(scroll_y) + i64::from(line);
        let left = self.origin.0 + i64::from(scroll_x) - i64::from(layers.left);
        let across = (y.div_euclid(TILE_SIZE) - self.first.1) as usize * self.columns;
        for column in 0..row.len() {
            let x = left + column as i64;
            let tile = across + (x.div_euclid(TILE_SIZE) - self.first.0) as usize;
            let Some(look) = self.looks.get(tile) else {
                continue;
            };
            let image = if depth == Depth::Backdrop {
                let shown = self.turn / SHOWN_FOR % look.images.len().max(1);
                look.images.get(shown)
            } else {
                look.above.as_ref()
            };
            let Some(image) = image else {
                continue;
            };
            let dot = image.row(y.rem_euclid(TILE_SIZE) as usize)[x.rem_euclid(TILE_SIZE) as usize];
            layers.blend(dot, column, depth, row);
        }
    }
}

impl Line<'_> {
    /// `y` counts from 1: the first line of the scenery is never seen.
    fn with_scenery(mut self, y: i32, used: u8, width: usize) -> Self {
        let layers: &[usize] = match self.canvas.view.flat_map {
            Some(_) => &[FRONT],
            None => &[FRONT, BACK, TEXT],
        };
        for &layer in layers.iter().filter(|&&layer| used & 1 << layer != 0) {
            let size = i32::from(self.canvas.view.mosaic >> 4) + 1;
            let coarse = size > 1 && self.canvas.view.mosaic & 1 << layer != 0;
            let align = |at: i32| if coarse { at - at % size } else { at };
            let columns = (0..width as i32).map(|x| align(x - self.left));
            let dots = match self.canvas.view.flat_map {
                Some(center) => {
                    let y = if coarse { y - (y - 1) % size } else { y };
                    let row = FlatRow::new(center, self.state, y);
                    columns.map(|x| row.dot(self.canvas, x)).collect()
                }
                None => columns.map(|x| self.tile_dot(layer, x, align(y))).collect(),
            };
            self.layers[layer] = dots;
        }
        self
    }

    fn tile_dot(&self, layer: usize, x: i32, y: i32) -> Dot {
        // The text layer is as wide as the original's picture.
        let text_rows = 0..=TEXT_ROWS;
        if layer == TEXT && !((0..WIDTH as i32).contains(&x) && text_rows.contains(&y)) {
            return Dot::default();
        }
        let map = self.canvas.maps[layer];
        let (scroll_x, scroll_y) = self.state.scroll[layer];
        let far = (layer == BACK && !is_stored(x, y))
            .then_some(self.area)
            .flatten()
            .map(|(state, blocks)| {
                let x = scroll_x.wrapping_add_signed(x as i16);
                let y = scroll_y.wrapping_add_signed(y as i16);
                area_tile(state, blocks, x, y)
            });
        let x = (x + i32::from(scroll_x)) as usize & 0x1ff;
        let y = (y + i32::from(scroll_y)) as usize & 0x1ff;
        let mut cell = (map.start & 0xfc00) + (y >> 3 & 31) * 32 + (x >> 3 & 31);
        if map.large {
            cell += (x >> 8) * 0x400 + (y >> 8) * 0x800;
        }
        let tile = far.unwrap_or(self.canvas.pictures[cell & 0x7fff]);
        let (start, planes) = if layer == TEXT {
            (TEXT_PICTURES, 2)
        } else {
            (SCENERY_PICTURES, 4)
        };
        let row = if tile & 0x8000 != 0 { 7 - y % 8 } else { y % 8 };
        let column = if tile & 0x4000 != 0 { x % 8 } else { 7 - x % 8 };
        let picture = start + usize::from(tile & 0x3ff) * planes * 4 + row;
        let mut color = 0;
        for pair in 0..planes / 2 {
            let bits = self.canvas.pictures[(picture + pair * 8) & 0x7fff] >> column;
            color |= (bits & 1 | bits >> 7 & 2) << (pair * 2);
        }
        if color != 0 {
            color += (tile >> 10 & 7) << planes;
        }
        Dot {
            color,
            priority: u8::from(tile & 0x2000 != 0),
        }
    }

    fn windowed(&self, layer: usize, x: i32) -> bool {
        let rules = self.canvas.view.windows[layer / 2] >> (layer % 2 * 4);
        let inside = |window: usize| {
            let rule = rules >> (window * 2);
            let (first, last) = self.state.windows[window];
            let within = (i32::from(first)..=i32::from(last)).contains(&x);
            rule & 2 != 0 && within != (rule & 1 != 0)
        };
        inside(0) || inside(1)
    }

    /// The nearest dot of a set of layers, with its layer.
    fn nearest(&self, column: usize, shown: u8, windowed: u8) -> (usize, Rgb) {
        let order: &[_] = match self.canvas.view.flat_map {
            Some(_) => &FLAT_MAP_ORDER,
            None => &ORDER,
        };
        let x = column as i32 - self.left;
        let mut hidden = !shown;
        for layer in 0..5 {
            if windowed & !hidden & 1 << layer != 0 && self.windowed(layer, x) {
                hidden |= 1 << layer;
            }
        }
        for &(layer, priority) in order {
            if hidden & 1 << layer != 0 {
                continue;
            }
            let Some(dot) = self.layers[layer].get(column) else {
                continue;
            };
            if dot.color != 0 && dot.priority == priority {
                let solid = layer == CHARACTERS && dot.color < FIRST_MIXED_COLOR;
                let layer = if solid { SOLID_CHARACTERS } else { layer };
                return (layer, self.color(dot.color));
            }
        }
        (BACKDROP, self.color(0))
    }

    fn color(&self, number: u16) -> Rgb {
        let color = self.canvas.colors[usize::from(number)];
        [0, 5, 10].map(|shift| i32::from(color >> shift & 31))
    }

    fn dot(&self, column: usize) -> [u8; 3] {
        let view = &self.canvas.view;
        let (layer, mut color) = self.nearest(column, view.visible, view.windowed_visible);
        let in_window = self.windowed(BACKDROP, column as i32 - self.left);
        // Never, outside the window, inside it, or everywhere.
        let applies = |rule: u8| match rule & 3 {
            0 => false,
            1 => !in_window,
            2 => in_window,
            _ => true,
        };
        if applies(view.blend_control >> 6) {
            color = [0; 3];
        }
        let mixes = layer < SOLID_CHARACTERS && view.blend_mode & 1 << layer != 0;
        if mixes && !applies(view.blend_control >> 4) {
            const WITH_LAYERS: u8 = 2;
            const SUBTRACT: u8 = 0x80;
            const HALVE: u8 = 0x40;
            let other = if view.blend_control & WITH_LAYERS != 0 {
                let (layer, color) = self.nearest(column, view.blended, view.windowed_blended);
                (layer != BACKDROP).then_some(color)
            } else {
                None
            };
            let halve = view.blend_mode & HALVE != 0
                && (other.is_some() || view.blend_control & WITH_LAYERS == 0);
            let added = other.unwrap_or_else(|| self.tint());
            for (value, added) in color.iter_mut().zip(added) {
                if view.blend_mode & SUBTRACT != 0 {
                    *value -= added;
                } else {
                    *value += added;
                }
                if halve {
                    *value >>= 1;
                }
                *value = (*value).clamp(0, 31);
            }
        }
        color.map(|value| shade(value << 3 | value >> 2, view.brightness))
    }

    fn paint_artwork(&self, picture: &Placed, line: i64, row: &mut [[u8; 3]]) {
        let (scroll_x, scroll_y) = match picture.origin {
            Origin::Screen => (0, 0),
            Origin::World => self.state.scroll[BACK],
        };
        let line = line - picture.y + i64::from(scroll_y);
        if !(0..picture.image.height() as i64).contains(&line) {
            return;
        }
        let start = picture.x - i64::from(scroll_x) + i64::from(self.left);
        for (dot, x) in picture.image.row(line as usize).iter().zip(start..) {
            if let Ok(column) = usize::try_from(x) {
                self.blend(*dot, column, picture.depth, row);
            }
        }
    }

    /// Lays a dot of full color over the picture.
    fn blend(&self, dot: [u8; 4], column: usize, depth: Depth, row: &mut [[u8; 3]]) {
        let Some(under) = row.get_mut(column) else {
            return;
        };
        if dot[3] != 0 && self.uncovers(column, depth) {
            for (under, value) in under.iter_mut().zip(dot) {
                let (new, opacity) = (i32::from(value), i32::from(dot[3]));
                let new = i32::from(shade(new, self.canvas.view.brightness));
                *under = ((new * opacity + i32::from(*under) * (255 - opacity)) / 255) as u8;
            }
        }
    }

    /// Whether nothing at a dot lies in front of artwork.
    fn uncovers(&self, column: usize, depth: Depth) -> bool {
        const RAISED: [(usize, u8); 4] = [(TEXT, 1), (CHARACTERS, 3), (FRONT, 1), (BACK, 1)];
        let visible = self.canvas.view.visible;
        let shows = |layer: usize| visible & 1 << layer != 0;
        match depth {
            Depth::Front => true,
            Depth::Characters | Depth::Standing(_) => !RAISED.iter().any(|&(layer, priority)| {
                let dot = self.layers[layer].get(column);
                let covers = |dot: &Dot| dot.color != 0 && dot.priority == priority;
                shows(layer) && dot.is_some_and(covers)
            }),
            Depth::Backdrop => {
                (FRONT..=CHARACTERS).all(|layer| !shows(layer) || self.color_at(layer, column) == 0)
            }
        }
    }

    fn color_at(&self, layer: usize, column: usize) -> u16 {
        self.layers[layer].get(column).map_or(0, |dot| dot.color)
    }

    fn tint(&self) -> Rgb {
        let mut color = [0; 3];
        for tint in self.canvas.view.tints {
            for (primary, value) in color.iter_mut().enumerate() {
                if tint & 0x20 << primary != 0 {
                    *value = i32::from(tint & 31);
                }
            }
        }
        color
    }
}

/// Whether the picture store holds the scenery of a dot.
fn is_stored(x: i32, y: i32) -> bool {
    let across = -(STORED.left as i32)..(WIDTH + STORED.right) as i32;
    let down = 0..=(HEIGHT + STORED.bottom) as i32;
    across.contains(&x) && down.contains(&y)
}

fn shade(value: i32, brightness: u8) -> u8 {
    (value * i32::from(brightness & 15) / 15) as u8
}

/// The characters' dots on one line. The first one drawn at a place stays.
fn characters(canvas: &Canvas, line: i32, left: i32, width: usize) -> Vec<Dot> {
    const HIDDEN: u16 = 0xf0;
    const MOST_RIGHT: i32 = (WIDTH + ORIGINAL_MOST.right) as i32;
    let mut dots = vec![Dot::default(); width];
    let right = width as i32 - left;
    for (number, list) in canvas.cels.iter().enumerate() {
        let spots = canvas.spots.get(number);
        for (cel, words) in list[..0x100].as_chunks::<2>().0.iter().enumerate() {
            let [place, look] = *words;
            let more = list[0x100 + cel / 8] >> (cel % 8 * 2);
            let size = if more & 2 != 0 { 16 } else { 8 };
            let spot = spots.and_then(|spots| *spots.get(cel)?);
            let (x, top) = match spot {
                Some(spot) => spot,
                None if place >> 8 == HIDDEN => continue,
                None => {
                    let x = i32::from(place & 0xff | (more & 1) << 8);
                    let top = i32::from(place >> 8);
                    // Places beyond the margins are left of or above the picture.
                    let wraps = x >= right.clamp(WIDTH as i32, MOST_RIGHT);
                    let above = top > i32::from(HIDDEN);
                    (x - i32::from(wraps) * 0x200, top - i32::from(above) * 0x100)
                }
            };
            let mut row = line - top;
            if !(0..size).contains(&row) {
                continue;
            }
            if look & 0x8000 != 0 {
                row = size - 1 - row;
            }
            let priority = (look >> 12 & 3) as u8;
            let palette = 0x80 + (look >> 9 & 7) * 16;
            for column in (-left - x).max(0)..(right - x).min(size) {
                let dot = &mut dots[(x + column + left) as usize];
                if dot.color != 0 {
                    continue;
                }
                let column = if look & 0x4000 != 0 {
                    size - 1 - column
                } else {
                    column
                };
                let tile = (usize::from(look & 0xf0) + (row as usize >> 3 << 4)) & 0xff0
                    | (usize::from(look & 15) + (column as usize >> 3)) & 15;
                let start = CHARACTER_PICTURES + usize::from(look >> 8 & 1) * 0x1000;
                let picture = start + tile * 16 + row as usize % 8;
                let bits = |plane: usize| {
                    let word = canvas.pictures[(picture + plane) & 0x7fff] >> (7 - column % 8);
                    word & 1 | word >> 7 & 2
                };
                let color = bits(0) | bits(8) << 2;
                if color != 0 {
                    *dot = Dot {
                        color: palette + color,
                        priority,
                    };
                }
            }
        }
    }
    dots
}

/// A line across the map lying flat.
struct FlatRow {
    start: (i32, i32),
    step: i32,
}

impl FlatRow {
    fn new((center_x, center_y): (u16, u16), state: &LineState, y: i32) -> Self {
        // Places on the map have thirteen bits, the highest being the sign.
        let signed = |value: u16| i32::from((value << 3).cast_signed() >> 3);
        let (across, down) = (i32::from(state.scale.0), i32::from(state.scale.1));
        let (scroll_x, scroll_y) = state.scroll[FRONT];
        let from_center = |scroll: u16, center: u16| {
            let distance = signed(scroll) - signed(center);
            if distance & 0x2000 != 0 {
                distance | !0x3ff
            } else {
                distance & 0x3ff
            }
        };
        let whole = |value: i32| value & !63;
        let x = whole(across * from_center(scroll_x, center_x)) + (signed(center_x) << 8);
        let y = whole(down * y)
            + whole(down * from_center(scroll_y, center_y))
            + (signed(center_y) << 8);
        Self {
            start: (x, y),
            step: across,
        }
    }

    fn dot(&self, canvas: &Canvas, x: i32) -> Dot {
        const SIZE: i32 = 1024;
        let (x, y) = ((self.start.0 + self.step * x) >> 8, self.start.1 >> 8);
        let mut color = 0;
        if (0..SIZE).contains(&x) && (0..SIZE).contains(&y) {
            let (x, y) = (x as usize, y as usize);
            let tile = usize::from(canvas.pictures[y / 8 * 128 + x / 8] & 0xff);
            color = canvas.pictures[tile * 64 + y % 8 * 8 + x % 8] >> 8;
        }
        Dot { color, priority: 0 }
    }
}
