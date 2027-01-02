//! Draws the objects that a room is made of.

use super::names::*;
use super::shapes::{Single, Solid, Stretched, tiles};
use super::*;

/// Tiles in the column that a slope is made of.
const SLOPE_TILES: usize = 5;
/// Dots: a tile, half of a block, and what a pool is smaller than its water.
const TILE: u16 = 8;
const HALF_BLOCK: u16 = 16;
const SHORE: u16 = 24;
/// The quarters of something large that can be lifted or bombed, two tiles each.
const QUARTERS: [usize; 4] = [0, 2, DOWN * 2, DOWN * 2 + 2];

impl<'a, 'h, H: DungeonHooks> Dungeon<'a, 'h, H> {
    pub fn object_fill_nx1(&mut self, count: usize, tile: u16, dst: usize) {
        for i in 0..count {
            self.set_tile(dst + i, tile);
        }
    }

    pub fn object_draw_5x4(&mut self, src: &[u16], dst: usize) {
        self.room_draw_water_holding_object(BLOCK + 1, src, dst);
    }

    pub fn object_draw_4x2_both_bgs(&mut self, src: &[u16], destination: usize) {
        assert!(src.len() >= PATTERN);
        for row in 0..2 {
            for column in 0..BLOCK {
                let value = src[row * BLOCK + column];
                let offset = destination + xy(column, row);
                self.set_bg1(offset, value);
                self.set_bg2(offset, value);
            }
        }
    }

    pub fn object_chest_platform_helper(&mut self, src: &[u16], mut destination: usize) {
        /// Its parts are columns of three tiles: the first of each is for this row.
        const LEFT_MIDDLE: usize = TRIO;
        const LEFT_END: usize = TRIO * 2;
        const GAP: usize = TRIO * TRIO;
        const RIGHT_END: usize = GAP + TRIO;
        const RIGHT_MIDDLE: usize = RIGHT_END + TRIO;
        const RIGHT: usize = RIGHT_MIDDLE + TRIO;
        const GAP_WIDE: usize = 4;
        self.set_bg2(destination, src[0]);
        let width = usize::from(self.game.room().object_width.to_le_bytes()[0]);
        for _ in 0..width {
            self.set_bg2(destination + 1, src[LEFT_MIDDLE]);
            destination += 1;
        }
        self.set_bg2(destination + 1, src[LEFT_END]);
        destination += 2;
        for offset in 0..GAP_WIDE {
            self.set_bg2(destination + offset, src[GAP]);
        }
        destination += GAP_WIDE;
        self.set_bg2(destination, src[RIGHT_END]);
        for _ in 0..width {
            destination += 1;
            self.set_bg2(destination, src[RIGHT_MIDDLE]);
        }
        self.set_bg2(destination + 1, src[RIGHT]);
    }

    pub fn object_hole(&mut self, src: &[u16], destination: usize) {
        const LEAST: u8 = 4;
        const EDGES: usize = 6;
        self.object_size_a_to_a_plus15(LEAST);
        let width = usize::from(self.game.room().object_width);
        assert!(!src.is_empty());
        for row in 0..width {
            self.object_fill_nx1(width, src[0], destination + xy(0, row));
        }

        let edges = self.object_data::<EDGES>(tiles::HOLE_EDGES);
        let [left, top, right, bottom_left, bottom, bottom_right] = edges;
        let last_row = destination + xy(0, width - 1);
        self.set_tile(destination, left);
        self.object_fill_nx1(width - 2, top, destination + 1);
        self.set_tile(destination + width - 1, right);
        self.set_tile(last_row, bottom_left);
        self.object_fill_nx1(width - 2, bottom, last_row + 1);
        self.set_tile(last_row + width - 1, bottom_right);

        let sides = self.object_data::<2>(tiles::HOLE_SIDES);
        for row in 1..width - 1 {
            self.set_tile(destination + xy(0, row), sides[0]);
            self.set_tile(destination + xy(width - 1, row), sides[1]);
        }
    }

    pub fn room_draw_a_many_32x32_blocks(&mut self, count: usize, src: &[u16], dst: usize) {
        assert!(src.len() >= PATTERN);
        for block in 0..count {
            for row in 0..BLOCK {
                for column in 0..BLOCK {
                    self.set_tile(
                        dst + xy(block * BLOCK + column, row),
                        src[(row & 1) * BLOCK + column],
                    );
                }
            }
        }
    }

    pub fn room_draw_1x3_rightwards(&mut self, count: usize, src: &[u16], dst: usize) {
        assert!(src.len() >= count * TRIO);
        for column in 0..count {
            for row in 0..TRIO {
                self.set_tile(dst + xy(column, row), src[column * TRIO + row]);
            }
        }
    }

    pub fn object_table_helper(&mut self, src: &[u16], mut dst: usize) {
        assert!(src.len() >= BLOCK);
        let width = usize::from(self.game.room().object_width.to_le_bytes()[0]);
        self.set_tile(dst, src[0]);
        for _ in 0..width {
            self.set_tile(dst + 1, src[1]);
            self.set_tile(dst + 2, src[2]);
            dst += 2;
        }
        self.set_tile(dst + 1, src[TRIO]);
    }

    pub fn draw_water_thing(&mut self, dst: usize, src: &[u16]) {
        self.room_draw_water_holding_object(BLOCK, src, dst);
    }

    pub fn room_draw_4x4(&mut self, src: &[u16], dst: usize) {
        self.room_draw_object_nx4(BLOCK, src, dst);
    }

    pub fn room_draw_object_nx4(&mut self, count: usize, src: &[u16], dst: usize) {
        assert!(src.len() >= count * BLOCK);
        for column in 0..count {
            for row in 0..BLOCK {
                self.set_tile(dst + xy(column, row), src[column * BLOCK + row]);
            }
        }
    }

    pub fn object_draw_nx4_both_bgs(&mut self, count: usize, src: &[u16], destination: usize) {
        assert!(src.len() >= count * BLOCK);
        for column in 0..count {
            for row in 0..BLOCK {
                let value = src[column * BLOCK + row];
                let offset = destination + xy(column, row);
                self.set_bg1(offset, value);
                self.set_bg2(offset, value);
            }
        }
    }

    pub fn object_draw_nx3_both_bgs(&mut self, count: usize, src: &[u16], destination: usize) {
        assert!(src.len() >= count * TRIO);
        for column in 0..count {
            for row in 0..TRIO {
                let value = src[column * TRIO + row];
                let offset = destination + xy(column, row);
                self.set_bg1(offset, value);
                self.set_bg2(offset, value);
            }
        }
    }

    pub(super) fn write_both_bgs(&mut self, destination: u16, x: usize, y: usize, value: u16) {
        let offset = usize::from(destination.wrapping_add(xy(x, y) as u16));
        self.set_bg1(offset, value);
        self.set_bg2(offset, value);
    }

    /// Draws something as often as the object is long.
    fn repeat(&mut self, dst: usize, step: usize, mut draw: impl FnMut(&mut Self, usize)) {
        for n in 0..usize::from(self.game.room().object_width) {
            draw(self, dst + n * step);
        }
    }

    /// Tiles that do not come with the object.
    pub(super) fn tiles(&self, offset: usize) -> Vec<u16> {
        self.hooks.dungeon_object_data(offset / 2).to_vec()
    }

    /// Both sizes of what stretches two ways count from a least one.
    fn grow_object(&mut self, across: u16, down: u16) -> (u16, u16) {
        let room = self.game.room_mut();
        room.object_width = room.object_width.wrapping_add(across);
        room.object_height = room.object_height.wrapping_add(down);
        (room.object_width, room.object_height)
    }

    /// A thick rail: one side is always the same tile, and the other one has ends.
    fn draw_thick_rail(
        &mut self,
        source: &[u16],
        mut dst: usize,
        (along, aside): (usize, usize),
        is_turned: bool,
        end: u16,
    ) {
        const LENGTH: u8 = 10;
        const FIRST: usize = 1;
        const MIDDLE: usize = 3;
        const LAST: usize = 4;
        self.object_size_a_to_a_plus15(LENGTH);
        let (plain, dressed) = if is_turned { (0, aside) } else { (aside, 0) };
        let draws_end = |this: &mut Self, dst: usize, from: usize| {
            for n in 0..2 {
                this.set_tile(dst + plain + n * along, source[0]);
                this.set_tile(dst + dressed + n * along, source[from + n]);
            }
        };
        if self.tile(dst + dressed) & PICTURE != end {
            draws_end(self, dst, FIRST);
            dst += along * 2;
        }
        self.repeat(dst, along, |this, at| {
            this.set_tile(at + plain, source[0]);
            this.set_tile(at + dressed, source[MIDDLE]);
        });
        let length = usize::from(self.game.room().object_width);
        draws_end(self, dst + length * along, LAST);
    }

    /// A line with a first and a last tile. The first one stays if it is one of `ends`.
    fn draw_line(&mut self, source: &[u16], dst: usize, along: usize, ends: &[u16]) {
        if !ends.contains(&(self.tile(dst) & PICTURE)) {
            self.set_tile(dst, source[0]);
        }
        self.repeat(dst + along, along, |this, at| this.set_tile(at, source[1]));
        let length = usize::from(self.game.room().object_width);
        self.set_tile(dst + (length + 1) * along, source[2]);
    }

    /// Exact translation of `LoadType1ObjectSubtype1`.
    pub fn load_type1_object_subtype1(&mut self, index: u8, mut dst: usize, mut dsto: u16) {
        /// The least length of what does not begin with one.
        const SLOPE: u8 = 6;
        const THIN_RAIL: u8 = 2;
        const LONG_RAIL: u8 = 21;
        const CORNER: u8 = 4;
        const TRIM: u8 = 4;
        const EDGE: u8 = 8;
        /// Ends that a rail or an edge goes on from.
        const RAIL_ENDS: [u16; 2] = [0xe2, 0xe3];
        const EDGE_ENDS: [u16; 4] = [0x1db, 0x1a6, 0x1dd, 0x1fc];
        /// From one to the next, for what is not side by side.
        const SPACED: usize = BLOCK + 2;
        const FAR: usize = 14;
        const TORCHES_APART: usize = BLOCK * TRIO;

        let shape = Stretched::of(index);
        let mut source = self.tiles(OBJECT_SUBTYPE1_PARAMS[usize::from(index)].into());
        let width = |this: &Self| usize::from(this.game.room().object_width);
        match shape {
            Stretched::Unknown => panic!("invalid subtype-1 object {index:#04x}"),
            Stretched::Nothing => {}
            Stretched::Ceiling => {
                self.room_draw_get_object_size_1to15or32();
                self.repeat(dst, 2, |this, at| {
                    this.room_draw_rightwards_2x2(&source, at);
                });
            }
            Stretched::NorthWall => {
                self.room_draw_get_object_size_1to15or26();
                self.repeat(dst, 2, |this, at| {
                    this.room_draw_object_nx4(2, &source, at);
                });
            }
            Stretched::LowNorthWall => {
                self.room_draw_get_object_size_1to16();
                for _ in 0..width(self) {
                    for x in 0..2 {
                        for y in 0..BLOCK {
                            self.write_both_bgs(dsto, x, y, source[x * BLOCK + y]);
                        }
                    }
                    dsto = dsto.wrapping_add(2);
                }
            }
            Stretched::WallColumns | Stretched::Columns => {
                self.room_draw_get_object_size_1to16();
                self.repeat(dst, SPACED, |this, at| {
                    this.room_draw_object_nx4(2, &source, at);
                });
            }
            Stretched::WallPit => {
                self.room_draw_get_object_size_1to16();
                self.repeat(dst, 2, |this, at| {
                    this.room_draw_rightwards_2x2(&source, at);
                });
            }
            Stretched::SlopesUp => {
                self.object_size_a_to_a_plus15(SLOPE);
                for _ in 0..width(self) {
                    self.room_draw_draw_object_2x2_and1(&source, dst);
                    dst = dst.wrapping_add_signed(UP_RIGHT);
                }
            }
            Stretched::SlopesDown => {
                self.object_size_a_to_a_plus15(SLOPE);
                self.repeat(dst, DOWN_RIGHT, |this, at| {
                    this.room_draw_draw_object_2x2_and1(&source, at);
                });
            }
            Stretched::LowSlopesUp | Stretched::LowSlopesDown => {
                self.object_size_a_to_a_plus15(SLOPE);
                let step = if shape == Stretched::LowSlopesUp {
                    UP_RIGHT as i16
                } else {
                    DOWN_RIGHT as i16
                };
                for _ in 0..width(self) {
                    for (y, &tile) in source.iter().take(SLOPE_TILES).enumerate() {
                        self.write_both_bgs(dsto, 0, y, tile);
                    }
                    dsto = dsto.wrapping_add_signed(step);
                }
            }
            Stretched::Steps => {
                let count =
                    (self.game.room().object_width << 2 | self.game.room().object_height) * 2 + 1;
                self.game.room_mut().object_width = count;
                self.room_draw_1x3_rightwards(2, &source, dst);
                dst += 2;
                self.repeat(dst, 1, |this, at| {
                    this.room_draw_1x3_rightwards(1, &source[TRIO..], at);
                });
                self.room_draw_1x3_rightwards(1, &source[TRIO * 2..], dst + usize::from(count));
            }
            Stretched::ThinRail | Stretched::LongRail => {
                self.object_size_a_to_a_plus15(if shape == Stretched::ThinRail {
                    THIN_RAIL
                } else {
                    LONG_RAIL
                });
                self.draw_line(&source, dst, 1, &RAIL_ENDS[..1]);
            }
            Stretched::PitEdge => {
                self.room_draw_get_object_size_1to16();
                self.draw_line(&source, dst, 1, &EDGE_ENDS);
            }
            Stretched::UpperRail | Stretched::LowerRail => {
                let is_lower = shape == Stretched::LowerRail;
                self.draw_thick_rail(&source, dst, (1, DOWN), is_lower, RAIL_ENDS[0]);
            }
            Stretched::Carpet => {
                self.room_draw_get_object_size_1to16();
                self.repeat(dst, BLOCK, |this, at| this.room_draw_4x4(&source, at));
            }
            Stretched::CarpetTrim | Stretched::CaneRail => {
                self.object_size_a_to_a_plus15(if shape == Stretched::CarpetTrim {
                    TRIM
                } else {
                    THIN_RAIL
                });
                self.repeat(dst, 1, |this, at| this.set_tile(at, source[0]));
            }
            Stretched::Curtains => {
                self.room_draw_get_object_size_1to16();
                self.repeat(dst, SPACED, |this, at| this.room_draw_4x4(&source, at));
            }
            Stretched::Statues => {
                source = self.tiles(tiles::STATUE);
                self.room_draw_get_object_size_1to16();
                self.repeat(dst, BLOCK, |this, at| {
                    this.room_draw_1x3_rightwards(2, &source, at);
                });
            }
            Stretched::WallDecor => {
                self.room_draw_get_object_size_1to16();
                self.repeat(dst, BLOCK * 2, |this, at| {
                    this.room_draw_1x3_rightwards(BLOCK, &source, at);
                });
            }
            Stretched::Chairs => {
                source = self.tiles(tiles::CHAIRS);
                self.room_draw_get_object_size_1to16();
                self.repeat(dst, BLOCK, |this, at| {
                    this.room_draw_rightwards_2x2(&source, at);
                    this.room_draw_rightwards_2x2(&source[BLOCK..], at + DOWN * SPACED);
                });
            }
            Stretched::WallColumnTops => {
                self.room_draw_get_object_size_1to16();
                self.repeat(dst, FAR, |this, at| {
                    this.room_draw_rightwards_2x2(&source, at);
                });
            }
            Stretched::Waterfall => {
                self.room_draw_get_object_size_1to16();
                let count = self.game.room().object_width << 1;
                self.game.room_mut().object_width = count;
                self.room_draw_draw_object_2x2_and1(&source, dst);
                dst += 1;
                self.repeat(dst, 1, |this, at| {
                    this.room_draw_draw_object_2x2_and1(&source[SLOPE_TILES..], at);
                });
                self.room_draw_draw_object_2x2_and1(
                    &source[SLOPE_TILES * 2..],
                    dst + usize::from(count),
                );
            }
            Stretched::WaterfallTop | Stretched::Bar => {
                self.room_draw_get_object_size_1to16();
                let count = self.game.room().object_width << 1;
                self.game.room_mut().object_width = count;
                self.room_draw_rightward_bar_segment(&source, dst);
                dst += 1;
                self.repeat(dst, 1, |this, at| {
                    this.room_draw_rightward_bar_segment(&source[TRIO..], at);
                });
                self.room_draw_rightward_bar_segment(&source[TRIO * 2..], dst + usize::from(count));
            }
            Stretched::FloorTiles | Stretched::WallTorches => {
                self.room_draw_get_object_size_1to16();
                let step = if shape == Stretched::WallTorches {
                    TORCHES_APART
                } else {
                    BLOCK
                };
                self.room_draw_downwards_4x2_variable_spacing(step, &source, dst);
            }
            Stretched::Shelves => {
                self.room_draw_get_object_size_1to16();
                self.room_draw_object_nx4(1, &source, dst);
                dst += 1;
                self.repeat(dst, 2, |this, at| {
                    this.room_draw_object_nx4(2, &source[BLOCK..], at);
                });
                let end = dst + width(self) * 2;
                self.room_draw_rightward_shelf_end(&source[BLOCK * TRIO..], end);
            }
            Stretched::CannonHoles => {
                self.room_draw_get_object_size_1to16();
                let count = width(self);
                self.room_draw_1x3_rightwards(2, &source, dst);
                dst += 2;
                for _ in 1..count {
                    self.room_draw_1x3_rightwards(2, &source[TRIO * 2..], dst);
                    dst += 2;
                }
                self.room_draw_1x3_rightwards(2, &source[TRIO * 2 * 2..], dst);
            }
            Stretched::WideRail => {
                self.room_draw_get_object_size_1to16();
                let count = self.game.room().object_width + 1;
                self.game.room_mut().object_width = count;
                self.room_draw_1x3_rightwards(2, &source, dst);
                dst += 2;
                self.repeat(dst, 1, |this, at| {
                    this.room_draw_rightward_bar_segment(&source[TRIO * 2..], at);
                });
                self.room_draw_1x3_rightwards(2, &source[TRIO * TRIO..], dst + usize::from(count));
            }
            Stretched::Blocks => {
                self.room_draw_get_object_size_1to16();
                self.repeat(dst, BLOCK, |this, at| {
                    this.room_draw_rightwards_2x2(&source, at);
                });
            }
            Stretched::CeilingDown => {
                self.room_draw_get_object_size_1to15or32();
                self.repeat(dst, DOWN * 2, |this, at| {
                    this.room_draw_rightwards_2x2(&source, at);
                });
            }
            Stretched::WestWall => {
                self.room_draw_get_object_size_1to15or26();
                self.room_draw_downwards_4x2_variable_spacing(DOWN * 2, &source, dst);
            }
            Stretched::LowWestWall => {
                self.room_draw_get_object_size_1to16();
                for _ in 0..width(self) {
                    for y in 0..2 {
                        for x in 0..BLOCK {
                            self.write_both_bgs(dsto, x, y, source[y * BLOCK + x]);
                        }
                    }
                    dsto = dsto.wrapping_add(DOWN as u16 * 2);
                }
            }
            Stretched::WestWallColumns => {
                self.room_draw_get_object_size_1to16();
                self.room_draw_downwards_4x2_variable_spacing(DOWN * SPACED, &source, dst);
            }
            Stretched::PitDown => {
                self.room_draw_get_object_size_1to16();
                self.repeat(dst, DOWN * 2, |this, at| {
                    this.room_draw_rightwards_2x2(&source, at);
                });
            }
            Stretched::ThinRailDown | Stretched::LongRailDown => {
                self.object_size_a_to_a_plus15(if shape == Stretched::ThinRailDown {
                    THIN_RAIL
                } else {
                    LONG_RAIL
                });
                self.draw_line(&source, dst, DOWN, &RAIL_ENDS[1..]);
            }
            Stretched::EdgeDown => {
                self.room_draw_get_object_size_1to16();
                self.repeat(dst, DOWN, |this, at| this.set_tile(at, source[0]));
            }
            Stretched::LeftRail | Stretched::RightRail => {
                let is_right = shape == Stretched::RightRail;
                self.draw_thick_rail(&source, dst, (DOWN, 1), is_right, RAIL_ENDS[1]);
            }
            Stretched::CarpetDown => {
                self.room_draw_get_object_size_1to16();
                self.repeat(dst, DOWN * BLOCK, |this, at| {
                    this.room_draw_4x4(&source, at);
                });
            }
            Stretched::CarpetTrimDown | Stretched::JumpEdgeDown => {
                self.object_size_a_to_a_plus15(if shape == Stretched::CarpetTrimDown {
                    TRIM
                } else {
                    EDGE
                });
                self.repeat(dst, DOWN, |this, at| this.set_tile(at, source[0]));
            }
            Stretched::CurtainsDown => {
                self.room_draw_get_object_size_1to16();
                self.repeat(dst, DOWN * SPACED, |this, at| {
                    this.room_draw_4x4(&source, at);
                });
            }
            Stretched::ColumnsDown => {
                self.room_draw_get_object_size_1to16();
                self.repeat(dst, DOWN * SPACED, |this, at| {
                    this.room_draw_object_nx4(2, &source, at);
                });
            }
            Stretched::WallDecorDown => {
                self.room_draw_get_object_size_1to16();
                self.repeat(dst, DOWN * BLOCK * 2, |this, at| {
                    this.room_draw_object_nx4(TRIO, &source, at);
                });
            }
            Stretched::WallColumnTopsDown => {
                self.room_draw_get_object_size_1to16();
                self.repeat(dst, DOWN * FAR, |this, at| {
                    this.room_draw_rightwards_2x2(&source, at);
                });
            }
            Stretched::CaneRailDown => {
                self.room_draw_get_object_size_1to16();
                let count = self.game.room().object_width + 1;
                self.game.room_mut().object_width = count;
                self.repeat(dst, DOWN, |this, at| this.set_tile(at, source[0]));
            }
            Stretched::WallTorchesDown => {
                self.room_draw_get_object_size_1to16();
                self.repeat(dst, DOWN * TORCHES_APART, |this, at| {
                    this.room_draw_object_nx4(2, &source, at);
                });
            }
            Stretched::WallPicturesDown => {
                self.room_draw_get_object_size_1to16();
                self.repeat(dst, DOWN * SPACED, |this, at| {
                    this.room_draw_object_nx4(TRIO, &source, at);
                });
            }
            Stretched::CannonHolesDown => {
                self.room_draw_get_object_size_1to16();
                let count = width(self);
                self.object_draw_3x2(&source, dst);
                dst += DOWN * 2;
                for _ in 1..count {
                    self.object_draw_3x2(&source[TRIO * 2..], dst);
                    dst += DOWN * 2;
                }
                self.object_draw_3x2(&source[TRIO * 2 * 2..], dst);
            }
            Stretched::WideRailDown => {
                self.room_draw_get_object_size_1to16();
                self.room_draw_rightwards_2x2(&source, dst);
                dst += DOWN * 2;
                self.repeat(dst, DOWN, |this, at| {
                    this.set_tile(at, source[BLOCK]);
                    this.set_tile(at + 1, source[BLOCK + 1]);
                });
                let end = dst + width(self) * DOWN;
                self.room_draw_1x3_rightwards(2, &source[TRIO * 2..], end);
            }
            Stretched::BlocksDown => {
                self.room_draw_get_object_size_1to16();
                self.repeat(dst, DOWN * BLOCK, |this, at| {
                    this.room_draw_rightwards_2x2(&source, at);
                });
            }
            Stretched::StripDown => {
                self.object_size_a_to_a_plus15(THIN_RAIL);
                let count = self.game.room().object_width << 1;
                self.game.room_mut().object_width = count;
                self.set_tile(dst, source[0]);
                self.set_tile(dst + 1, source[1]);
                self.repeat(dst + DOWN, DOWN, |this, at| {
                    this.set_tile(at, source[2]);
                    this.set_tile(at + 1, source[2 + 1]);
                });
            }
            Stretched::PotsDown | Stretched::PegsDown | Stretched::Pots | Stretched::Pegs => {
                self.room_draw_get_object_size_1to16();
                let step = match shape {
                    Stretched::PotsDown | Stretched::PegsDown => DOWN * 2,
                    _ => 2,
                };
                for _ in 0..width(self) {
                    if matches!(shape, Stretched::PotsDown | Stretched::Pots) {
                        self.room_draw_single_pot(&source, dst, dsto);
                    } else {
                        self.room_draw_hammer_peg_single(&source, dst, dsto);
                    }
                    dst += step;
                    dsto = dsto.wrapping_add(step as u16);
                }
            }
            Stretched::CeilingNorthWest
            | Stretched::CeilingNorthEast
            | Stretched::CeilingSouthEast => {
                self.object_size_a_to_a_plus15(CORNER);
                let step = match shape {
                    Stretched::CeilingNorthWest => DOWN as isize,
                    Stretched::CeilingNorthEast => DOWN_RIGHT as isize,
                    _ => UP_RIGHT,
                };
                for count in (1..=width(self)).rev() {
                    self.object_fill_nx1(count, source[0], dst);
                    dst = dst.wrapping_add_signed(step);
                }
            }
            Stretched::CeilingSouthWest => {
                self.object_size_a_to_a_plus15(CORNER);
                for count in 1..=width(self) {
                    self.object_fill_nx1(count, source[0], dst);
                    dst += DOWN;
                }
            }
            Stretched::Hole => self.object_hole(&source, dst),
            Stretched::JumpEdge => {
                self.object_size_a_to_a_plus15(EDGE);
                self.object_fill_nx1(width(self), source[0], dst);
            }
            Stretched::Pillars => {
                source = self.tiles(tiles::PILLAR);
                self.room_draw_get_object_size_1to16();
                self.repeat(dst, 2, |this, at| {
                    this.room_draw_object_nx4(2, &source, at);
                });
            }
            Stretched::WideCeiling => {
                let rows = (usize::from(self.game.room().object_height) + 1) * BLOCK;
                let columns = (width(self) + 1) * BLOCK;
                for y in 0..rows {
                    for x in 0..columns {
                        self.set_tile(dst + xy(x, y), source[0]);
                    }
                }
            }
            Stretched::ChestPedestal => self.draw_chest_pedestal(&source, dst),
            Stretched::EdgeMask => {
                let (across, down) = self.grow_object(1, 1);
                for y in 0..usize::from(down) * TRIO {
                    for x in 0..usize::from(across) * TRIO {
                        self.set_tile(dst + xy(x, y), source[0]);
                    }
                }
                self.game.room_mut().object_height = 0;
            }
            Stretched::FloorOfFront | Stretched::FloorOfBack | Stretched::Floor => {
                if shape == Stretched::FloorOfFront {
                    source = self.tiles(self.game.room().second_floor_tiles.into());
                } else if shape == Stretched::FloorOfBack {
                    source = self.tiles(self.game.room().first_floor_tiles.into());
                }
                let (across, down) = self.grow_object(1, 1);
                for _ in 0..down {
                    self.room_draw_a_many_32x32_blocks(across.into(), &source, dst);
                    dst += DOWN * BLOCK;
                }
                self.game.room_mut().object_height = 0;
            }
            Stretched::MovingWallRight | Stretched::MovingWallLeft => {
                self.draw_moving_wall(shape == Stretched::MovingWallRight, dst, dsto);
            }
            Stretched::Pool => self.draw_pool(dst, dsto),
            Stretched::ShallowPool => self.draw_shallow_pool(dst, dsto),
            Stretched::ChestPlatform => {
                const LEAST: u16 = 5;
                if self.game.sequence().rows[0] == BACK_ROWS {
                    dsto |= ON_FRONT;
                }
                let object_width = self.game.room().object_width.wrapping_add(1);
                let object_height = self
                    .game
                    .room()
                    .object_height
                    .wrapping_mul(2)
                    .wrapping_add(LEAST);
                self.game.room_mut().object_width = object_width;
                self.game.room_mut().object_height = object_height;
                source = self.tiles(tiles::CHEST_PLATFORM);
                for _ in 0..object_height {
                    self.object_chest_platform_helper(&source, usize::from(dsto));
                    dsto = dsto.wrapping_add(DOWN as u16);
                }
                self.object_chest_platform_helper(&source[1..], usize::from(dsto));
                dsto = dsto.wrapping_add(DOWN as u16);
                self.object_chest_platform_helper(&source[2..], usize::from(dsto));
                self.game.room_mut().object_height = 0;
            }
            Stretched::Table => {
                let object_width = self.game.room().object_width.wrapping_add(1);
                let middle = self
                    .game
                    .room()
                    .object_height
                    .wrapping_mul(2)
                    .wrapping_add(1);
                self.game.room_mut().object_width = object_width;
                self.game.room_mut().object_height = middle;
                self.object_table_helper(&source, dst);
                dst += DOWN;
                for _ in 0..middle {
                    self.object_table_helper(&source[BLOCK..], dst);
                    dst += DOWN;
                }
                self.object_table_helper(&source[BLOCK * 2..], dst);
                dst += DOWN;
                self.object_table_helper(&source[BLOCK * TRIO..], dst);
                self.game.room_mut().object_height = 0;
            }
            Stretched::SpikeBlocks => {
                let (_, down) = self.grow_object(1, 1);
                for _ in 0..down {
                    self.repeat(dst, 2, |this, at| {
                        this.room_draw_rightwards_2x2(&source, at);
                    });
                    dst += DOWN * 2;
                }
                self.game.room_mut().object_height = 0;
            }
        }
    }

    fn draw_chest_pedestal(&mut self, source: &[u16], mut dst: usize) {
        /// Where the tiles of each part begin: corners of nine tiles, and what goes on
        /// between them.
        const CORNER: usize = TRIO * TRIO;
        const TOP: usize = CORNER;
        const TOP_RIGHT: usize = TOP + TRIO * 2;
        const LEFT: usize = TOP_RIGHT + CORNER;
        const MIDDLE: usize = LEFT + TRIO * 2;
        const RIGHT: usize = MIDDLE + BLOCK;
        const BOTTOM_LEFT: usize = RIGHT + TRIO * 2;
        const BOTTOM: usize = BOTTOM_LEFT + CORNER;
        const BOTTOM_RIGHT: usize = BOTTOM + TRIO * 2;
        let (across, down) = self.grow_object(BLOCK as u16, 1);
        let right = TRIO + usize::from(across) * 2;
        let edge = |this: &mut Self, dst: usize, corner: usize, middle: usize, end: usize| {
            this.room_draw_1x3_rightwards(TRIO, &source[corner..], dst);
            this.repeat(dst + TRIO, 2, |this, at| {
                this.room_draw_1x3_rightwards(2, &source[middle..], at);
            });
            this.room_draw_1x3_rightwards(TRIO, &source[end..], dst + right);
        };
        edge(self, dst, 0, TOP, TOP_RIGHT);
        dst += DOWN * TRIO;
        for _ in 0..down {
            self.object_draw_3x2(&source[LEFT..], dst);
            self.repeat(dst + TRIO, 2, |this, at| {
                this.room_draw_rightwards_2x2(&source[MIDDLE..], at);
            });
            self.object_draw_3x2(&source[RIGHT..], dst + right);
            dst += DOWN * 2;
        }
        edge(self, dst, BOTTOM_LEFT, BOTTOM, BOTTOM_RIGHT);
        let chest = self.tiles(tiles::CHEST_ON_PEDESTAL);
        let (across, down) = (usize::from(across), usize::from(down));
        self.room_draw_rightwards_2x2(&chest, dst + across + 2 - (down + 1) * DOWN);
    }

    /// A wall that moves once a switch is pressed: the face, and the wall behind it.
    fn draw_moving_wall(&mut self, goes_right: bool, dst: usize, dsto: u16) {
        const LAST_SIZE: u16 = 3;
        if !self.room_draw_check_if_wall_is_moved() {
            return;
        }
        let room = self.game.room_mut();
        room.front_follows_floor = room.front_follows_floor.wrapping_add(1);
        let tall = usize::from(MOVING_WALL_SIZES0[usize::from(room.object_width & LAST_SIZE)]);
        let deep = usize::from(MOVING_WALL_SIZES1[usize::from(room.object_height & LAST_SIZE)]);
        room.wall_size = (room.object_height as u8).wrapping_mul(2);
        let wall = self.tiles(tiles::MOVING_WALL);
        if goes_right {
            self.moving_wall_fill_replacement_buffer(
                dsto.wrapping_sub(deep as u16).wrapping_sub(1),
            );
            self.draw_wall_inside(&wall, dst.wrapping_sub(deep), (deep, tall));
            let face = self.tiles(tiles::MOVING_WALL_RIGHT);
            self.draw_wall_face(&face, dst, tall);
        } else {
            self.moving_wall_fill_replacement_buffer(dsto.wrapping_add((TRIO + deep) as u16));
            let face = self.tiles(tiles::MOVING_WALL_LEFT);
            self.draw_wall_face(&face, dst, tall);
            self.draw_wall_inside(&wall, dst + TRIO, (deep, tall));
        }
    }

    fn draw_wall_inside(&mut self, wall: &[u16], dst: usize, (deep, tall): (usize, usize)) {
        let middle = tall * 2 + BLOCK;
        for column in dst..dst + deep {
            self.set_tile(column, wall[0]);
            for row in 1..=middle {
                self.set_tile(column + row * DOWN, wall[1]);
            }
            self.set_tile(column + (middle + 1) * DOWN, wall[2]);
        }
    }

    fn draw_wall_face(&mut self, face: &[u16], mut dst: usize, tall: usize) {
        const MIDDLE: usize = TRIO * TRIO;
        self.room_draw_1x3_rightwards(TRIO, face, dst);
        dst += DOWN * TRIO;
        for _ in 0..tall {
            self.object_draw_3x2(&face[MIDDLE..], dst);
            dst += DOWN * 2;
        }
        self.room_draw_1x3_rightwards(TRIO, &face[MIDDLE + TRIO * 2..], dst);
    }

    /// The middle of a pool that begins at a place, which the waves on it need.
    fn pool_middle(&self, dsto: u16, half: (u16, u16)) -> (u16, u16) {
        const ACROSS: u16 = DOWN as u16 - 1;
        let (column, row) = (dsto & ACROSS, dsto / DOWN as u16 % DOWN as u16);
        let corner = (self.game.room().corner_x, self.game.room().corner_y);
        (
            (column * TILE).wrapping_add(half.0).wrapping_add(corner.0),
            (row * TILE).wrapping_add(half.1).wrapping_add(corner.1),
        )
    }

    /// Stairs that were below the water are free now.
    fn stairs_come_out(&mut self) {
        self.game.room_mut().back_layer = 0;
        self.game.stairs_mut().dry_end = self.game.room().wet_stairs_up_north;
        self.game.stairs_mut().dry_ladders_end = self.game.room().active_ladders;
        let room = self.game.room_mut();
        room.active_ladders = 0;
        room.wet_stairs_up_north = 0;
        room.wet_stairs = room.wet_stairs_up_south;
        room.wet_stairs_up_south = 0;
    }

    fn draw_pool(&mut self, mut dst: usize, mut dsto: u16) {
        let (across, down) = self.grow_object(2, 2);
        let half = (across * HALF_BLOCK, down * HALF_BLOCK);
        let middle = self.pool_middle(dsto, half);
        let window = self.game.window_mut();
        window.pool_half_width = half.0;
        window.pool_half_height = half.1;
        window.pool_full_height = half.1.wrapping_sub(SHORE);
        (window.pool_x, window.pool_y) = middle;
        if self.game.room().progress & WATER_MOVED != 0 {
            self.game.room_mut().tags[0x1] = 0;
            self.stairs_come_out();
            dsto = dsto
                .wrapping_add((across - 1) * 2)
                .wrapping_add((down - 1) * 2 * DOWN as u16);
            let water = self.tiles(tiles::WATER_INLET);
            self.draw_water_thing(usize::from(dsto), &water);
        } else {
            let water = self.tiles(tiles::WATER);
            for _ in 0..down {
                self.room_draw_a_many_32x32_blocks(across.into(), &water, dst);
                dst += DOWN * BLOCK;
            }
            self.game.room_mut().object_height = 0;
        }
    }

    fn draw_shallow_pool(&mut self, mut dst: usize, dsto: u16) {
        let (across, down) = self.grow_object(2, 2);
        let half = (across * HALF_BLOCK, down * HALF_BLOCK);
        let middle = self.pool_middle(dsto, half);
        let window = self.game.window_mut();
        window.pool_half_width = half.0.wrapping_sub(SHORE);
        window.pool_full_height = half.1.wrapping_sub(TILE);
        window.pool_half_height = window.pool_full_height.wrapping_sub(SHORE);
        window.stream_length = 0;
        window.pool_x = middle.0;
        window.pool_y = middle.1.wrapping_sub(TILE);
        if self.game.room().progress & WATER_MOVED != 0 {
            self.game.room_mut().tags[0x1] = 0;
        } else {
            self.stairs_come_out();
        }
        let water = self.tiles(tiles::WATER);
        for _ in 0..down * 2 - 1 {
            self.repeat(dst, BLOCK, |this, at| this.object_draw_4x2(&water, at));
            dst += DOWN * 2;
        }
    }

    fn object_draw_4x2(&mut self, src: &[u16], dst: usize) {
        for y in 0..2 {
            for x in 0..BLOCK {
                self.set_tile(dst + xy(x, y), src[y * BLOCK + x]);
            }
        }
    }

    pub fn load_type1_object_subtype2(&mut self, index: u8, destination: usize, dsto: u16) {
        let source = self.tiles(OBJECT_SUBTYPE2_PARAMS[usize::from(index)].into());
        let on_both = usize::from(dsto);
        match Solid::of(index) {
            Solid::Unknown => panic!("invalid subtype-2 object {index:#04x}"),
            Solid::Block => self.room_draw_4x4(&source, destination),
            Solid::LowCorner => self.object_draw_nx4_both_bgs(BLOCK, &source, on_both),
            Solid::LowBendAcross => self.object_draw_nx4_both_bgs(TRIO, &source, on_both),
            Solid::LowBendDown => self.object_draw_nx3_both_bgs(BLOCK, &source, on_both),
            Solid::Small => self.room_draw_rightwards_2x2(&source, destination),
            Solid::Statue => self.room_draw_1x3_rightwards(2, &source, destination),
            Solid::StarSwitch => {
                let count = self.game.room().star_switches_end;
                let layer = self.object_layer();
                self.game.room_mut().star_switches[usize::from(count / 2)] = dsto | layer;
                self.game.room_mut().star_switches_end = count.wrapping_add(2);
                self.room_draw_rightwards_2x2(&source, destination);
            }
            Solid::LitTorch => {
                self.game.room_mut().lit_torches = self.game.room().lit_torches.wrapping_add(1);
                self.room_draw_rightwards_2x2(&source, destination);
            }
            Solid::Bed => self.object_draw_5x4(&source, destination),
            Solid::Dresser => self.room_draw_1x3_rightwards(BLOCK, &source, destination),
            Solid::Painting => {
                self.game.room_mut().object_width = 1;
                self.room_draw_downwards_4x2_variable_spacing(1, &source, destination);
            }
            Solid::Pew => self.room_draw_1x3_rightwards(TRIO * 2, &source, destination),
            Solid::StairsUp => {
                self.record_floor_stairs(StairKind::UpNorth, dsto, destination, tiles::STAIRS_UP);
            }
            Solid::StairsDown => {
                let kind = StairKind::DownSouth;
                self.record_floor_stairs(kind, dsto, destination, tiles::STAIRS_DOWN);
            }
            Solid::LayerStairs => {
                let old = self.game.room().inner_stairs_down_south;
                self.game.set_inner_place(usize::from(old / 2), dsto);
                let next = old.wrapping_add(2);
                let room = self.game.room_mut();
                room.inner_stairs_down_south = next;
                room.ladders = next;
                self.game.stairs_mut().dry_ladders_end = next;
                self.object_draw_nx4_both_bgs(BLOCK, &source, on_both);
            }
            Solid::DryStairs => self.record_non_submerged_stairs(&source, destination, dsto),
            Solid::WetStairs => {
                let tiles = self.tiles(tiles::WET_STAIRS);
                if self.is_drained() {
                    self.game.room_mut().back_layer = 0;
                    self.record_non_submerged_stairs(&tiles, destination, dsto);
                } else {
                    let old = self.game.room().wet_stairs_up_north;
                    self.game.set_inner_place(usize::from(old / 2), dsto);
                    let next = old.wrapping_add(2);
                    self.game.room_mut().wet_stairs_up_north = next;
                    self.game.room_mut().active_ladders = next;
                    self.room_draw_4x4(&tiles, destination);
                }
            }
            Solid::WetLadder => self.load_water_ladder(self.is_drained(), destination, dsto),
            Solid::DryLadder => self.load_water_ladder(true, destination, dsto),
            Solid::WaterGate => self.load_large_water_gate(&source, destination, dsto),
            Solid::DoorStairsUp => {
                let stairs = (StairKind::UpSpiral, tiles::DOOR_STAIRS_UP);
                self.load_wall_staircase(stairs, 0, destination, dsto);
            }
            Solid::DoorStairsDown => {
                let stairs = (StairKind::DownSpiral, tiles::DOOR_STAIRS_DOWN);
                self.load_wall_staircase(stairs, 0, destination, dsto);
            }
            Solid::LowDoorStairsUp => {
                let stairs = (StairKind::UpSpiralInFront, tiles::LOW_DOOR_STAIRS_UP);
                self.load_wall_staircase(stairs, Tiles::FRONT, destination, dsto);
            }
            Solid::LowDoorStairsDown => {
                let stairs = (StairKind::DownSpiralInFront, tiles::LOW_DOOR_STAIRS_DOWN);
                self.load_wall_staircase(stairs, Tiles::FRONT, destination, dsto);
            }
            Solid::ByTheQuest => {
                self.hooks
                    .draw_scene_object(&mut self.game, index, &source, destination, dsto);
            }
            Solid::Opening => {
                const WIDE: usize = 8;
                const TALL: usize = 7;
                let base = usize::from(dsto | self.object_layer());
                for column in 0..WIDE {
                    for row in 0..TALL {
                        self.set_bg2(base + xy(column, row), source[column * TALL + row]);
                    }
                }
            }
        }
    }

    /// Whether this is a room with water that nobody has let out yet.
    fn is_drained(&self) -> bool {
        let room = usize::from(self.game.room().number);
        self.game.room().tags[0x1] == DRAINS && self.game.history().room(room) & DRAINED == 0
    }

    /// Exact translation of `LoadType1ObjectSubtype3`.
    pub fn load_type1_object_subtype3(&mut self, index: u8, dst: usize, dsto: u16) {
        /// Rows of water that fall, with a little water or with much.
        const CLOSED_FACE: usize = 3;
        const WATERFALL: usize = 5;
        const LONG_WATERFALL: usize = 7;
        /// Blocks in the slime of its mother.
        const SLIME: usize = 5;
        const SHELL_WIDE: usize = 10;
        const WINDOWS_WIDE: usize = 6;

        let mut source = self.tiles(OBJECT_SUBTYPE3_PARAMS[usize::from(index)].into());
        match Single::of(index) {
            Single::Unknown => panic!("invalid subtype-3 object {index:#04x}"),
            Single::WaterFace => {
                let room = usize::from(self.game.room().number);
                let open = if self.game.room().tags[0x1] == DRAINS {
                    self.game.history().room(room) & DRAINED != 0
                } else {
                    self.game.room().tags[0x1] == FILLS
                        && self.game.room().progress & WATER_MOVED != 0
                };
                if open {
                    source = self.tiles(tiles::WATERFALL);
                    self.room_draw_water_holding_object(WATERFALL, &source, dst);
                } else {
                    self.game.room_mut().water_basin = dsto.wrapping_mul(2);
                    self.room_draw_water_holding_object(CLOSED_FACE, &source, dst);
                }
            }
            Single::Waterfall => {
                source = self.tiles(tiles::WATERFALL);
                self.room_draw_water_holding_object(WATERFALL, &source, dst);
            }
            Single::LongWaterfall => {
                self.room_draw_water_holding_object(LONG_WATERFALL, &source, dst);
            }
            Single::CaneBlock => {
                self.game.room_mut().has_rails = self.game.room().has_rails.wrapping_add(1);
                self.set_tile(dst, source[0]);
            }
            Single::CaneNode => self.set_tile(dst, source[0]),
            Single::PrisonCell => self.load_subtype3_prison_cell(dsto),
            Single::Small => self.room_draw_rightwards_2x2(&source, dst),
            Single::MoneyFloor => {
                /// Three rows of three coins, which are two tiles tall.
                const ROWS: [usize; 3] = [0, 3, 6];
                if self.game.room().progress & SOLVED != 0 {
                    return;
                }
                source = self.tiles(tiles::MONEY);
                let base = usize::from(dsto | self.object_layer());
                for column in 0..ROWS.len() {
                    for row in ROWS {
                        self.set_bg2(base + xy(column * 2, row), source[0]);
                        self.set_bg2(base + xy(column * 2, row + 1), source[1]);
                    }
                }
            }
            Single::Wide | Single::OpenBigChest => {
                self.room_draw_1x3_rightwards(BLOCK, &source, dst);
            }
            Single::IceShell => {
                if self.game.room().progress & RULER_GONE == 0 {
                    source = self.tiles(tiles::ICE_SHELL);
                    self.room_draw_some_big_decors(SHELL_WIDE, &source, usize::from(dsto));
                }
            }
            Single::Peg => self.room_draw_hammer_peg_single(&source, dst, dsto),
            Single::CellLock => {
                let count = self.game.room().big_locks_end;
                let slot = usize::from(count >> 1);
                self.game.room_mut().big_locks_end = count.wrapping_add(2);
                if self.game.room().progress & CHEST_OPEN_MASKS[slot] == 0 {
                    self.game.room_mut().chest_places[slot] = dsto.wrapping_mul(2);
                    source = self.tiles(tiles::CELL_LOCK);
                    self.room_draw_rightwards_2x2(&source, dst);
                } else {
                    self.game.room_mut().chest_places[slot] = 0;
                }
            }
            Single::Chest => self.load_subtype3_chest(dst, dsto),
            Single::StepsUp => {
                let end = self.game.stairs().steps_end;
                self.game.set_inner_place(usize::from(end / 2), dsto);
                self.game.stairs_mut().steps_end = end.wrapping_add(2);
                self.draw_subtype3_stair_both_bgs(&source, dsto);
            }
            Single::StepsDown => {
                let stairs = self.game.stairs_mut();
                let end = stairs.steps_down_end;
                stairs.step_places[usize::from(end / 2)] = dsto;
                stairs.steps_down_end = end.wrapping_add(2);
                self.draw_subtype3_stair_both_bgs(&source, dsto);
            }
            Single::WetStairs => self.load_subtype3_wet_stairs(&source, dst, dsto),
            Single::StairsUpNorth => {
                self.load_subtype3_stairs(StairKind::UpStraightNorth, &source, dst, dsto);
            }
            Single::StairsDownNorth => {
                self.load_subtype3_stairs(StairKind::DownStraightNorth, &source, dst, dsto);
            }
            Single::StairsUpSouth => {
                self.load_subtype3_stairs(StairKind::UpStraightSouth, &source, dst, dsto);
            }
            Single::StairsDownSouth => {
                self.load_subtype3_stairs(StairKind::DownStraightSouth, &source, dst, dsto);
            }
            Single::LowStairsUpNorth => {
                self.load_subtype3_lower_stairs(StairKind::UpStraightNorth, false, &source, dsto);
            }
            Single::LowStairsDownNorth => {
                self.load_subtype3_lower_stairs(StairKind::DownStraightNorth, false, &source, dsto);
            }
            Single::LowStairsUpSouth => {
                self.load_subtype3_lower_stairs(StairKind::UpStraightSouth, true, &source, dsto);
            }
            Single::LowStairsDownSouth => {
                self.load_subtype3_lower_stairs(StairKind::DownStraightSouth, true, &source, dsto);
            }
            Single::LampLight => {
                for (place, light) in tiles::LAMP_LIGHTS {
                    self.room_draw_single_lamp_cone(place, light);
                }
            }
            Single::Stone => self.draw_big_gray_segment(movable::STONE, &source, dst, dsto),
            Single::LargeStone => {
                for (part, tiles) in tiles::LARGE_STONE.into_iter().enumerate() {
                    source = self.tiles(tiles);
                    self.draw_big_gray_segment(
                        movable::LARGE_STONE[part],
                        &source,
                        dst + QUARTERS[part],
                        dsto.wrapping_add(QUARTERS[part] as u16),
                    );
                }
            }
            Single::ByTheQuest => {
                self.hooks
                    .draw_scene_object(&mut self.game, index, &source, dst, dsto);
            }
            Single::Pot => self.room_draw_single_pot(&source, dst, dsto),
            Single::HeavyStone => {
                self.draw_big_gray_segment(movable::HEAVY_STONE, &source, dst, dsto);
            }
            Single::BigChest => {
                /// The bit of a chest's place that says it is a large one.
                const IS_LARGE: u16 = 0x8000;
                let count = self.game.room().chests_end;
                let slot = usize::from(count >> 1);
                let layer = self.object_layer() * 2;
                self.game.room_mut().chest_places[slot] = dsto.wrapping_mul(2) | IS_LARGE | layer;
                let open = self.game.room().progress & CHEST_OPEN_MASKS[slot] != 0;
                if open {
                    self.game.room_mut().chest_places[slot] = 0;
                }
                let next = count.wrapping_add(2);
                self.game.room_mut().chests_end = next;
                self.game.room_mut().big_locks_end = next;
                source = self.tiles(if open {
                    tiles::OPEN_BIG_CHEST
                } else {
                    tiles::BIG_CHEST
                });
                self.room_draw_1x3_rightwards(BLOCK, &source, dst);
            }
            Single::SunkenStairs => {
                /// How the water above them blends with the room.
                const SEE_THROUGH: u8 = 0x62;
                if self.is_drained() {
                    self.game.room_mut().back_layer = 0;
                    self.load_subtype3_wet_stairs(&source, dst, dsto);
                } else {
                    if self.game.room().tags[0x1] == DRAINS {
                        self.game.display_mut().blend_control = 2;
                        self.game.display_mut().blend_mode = SEE_THROUGH;
                    }
                    let count = self.game.room().wet_stairs_up_south;
                    self.game.stairs_mut().step_places[usize::from(count / 2)] = dsto;
                    self.game.room_mut().wet_stairs_up_south = count.wrapping_add(2);
                    self.room_draw_4x4(&source, dst);
                }
            }
            Single::PipeMouth => {
                self.room_draw_1x3_rightwards(BLOCK, &source, dst);
                self.room_draw_1x3_rightwards(BLOCK, &source[BLOCK * TRIO..], dst + DOWN * TRIO);
            }
            Single::WidePipeMouth => self.room_draw_object_nx4(TRIO * 2, &source, dst),
            Single::BombFloor => self.room_draw_bombable_floor(&source, dst, dsto),
            Single::Block => self.room_draw_4x4(&source, dst),
            Single::LongShelf => self.room_draw_1x3_rightwards(BLOCK * 2, &source, dst),
            Single::WindowWall => {
                source = self.tiles(tiles::WINDOW_WALL);
                self.room_draw_some_big_decors(WINDOWS_WIDE, &source, usize::from(dsto));
            }
            Single::Forge => self.room_draw_1x3_rightwards(TRIO * 2, &source, dst),
            Single::Trough => {
                for row in 0..=BLOCK {
                    let part = match row {
                        0 => 0,
                        BLOCK => TRIO * 2,
                        _ => TRIO,
                    };
                    for column in 0..TRIO {
                        self.set_tile(dst + xy(column, row), source[part + column]);
                    }
                }
            }
            Single::Plate => self.room_draw_water_holding_object(2, &source, dst),
            Single::WarpDoor => {
                self.room_draw_1x3_rightwards(TRIO, &source, dst);
                self.room_draw_1x3_rightwards(TRIO, &source[TRIO * TRIO..], dst + DOWN * TRIO);
            }
            Single::Arch => self.load_subtype3_large_bg1_object(dsto),
            Single::CrackedWall => self.room_draw_object_nx4(TRIO, &source, dst),
            Single::WindowLight => {
                self.room_draw_4x4(&source, dst);
                for (part, tiles) in tiles::WINDOW_LIGHT.into_iter().enumerate() {
                    source = self.tiles(tiles);
                    self.room_draw_4x4(&source, dst + xy(0, 2 + part * BLOCK));
                }
            }
            Single::FloorLight => {
                if self.game.quest().light_falls_from_above(self.game.memory()) {
                    self.object_draw_8x8(&source, dst);
                }
            }
            Single::TurtleShell => {
                if self.game.room().progress & RULER_GONE == 0 {
                    self.room_draw_some_big_decors(SHELL_WIDE, &source, usize::from(dsto));
                }
            }
            Single::PitEverywhere => {
                source = self.tiles(tiles::PIT);
                self.room_draw_floor_chunks(&source);
            }
            Single::RulersDoor => self.object_draw_8x8(&source, dst),
            Single::Emblem => {
                /// Two more blocks below the first, half a block to each side.
                const BELOW: usize = DOWN * BLOCK;
                self.room_draw_4x4(&source, dst);
                self.room_draw_4x4(&source[BLOCK * BLOCK..], dst + BELOW - 2);
                self.room_draw_4x4(&source[BLOCK * BLOCK..], dst + BELOW + 2);
            }
            Single::Slime => {
                self.room_draw_a_many_32x32_blocks(SLIME, &source, dst);
                self.room_draw_a_many_32x32_blocks(SLIME, &source, dst + DOWN * BLOCK);
            }
        }
    }

    fn load_subtype3_stairs(&mut self, kind: StairKind, source: &[u16], dst: usize, dsto: u16) {
        self.game.stairs_mut().record(kind, dsto);
        self.room_draw_4x4(source, dst);
    }

    pub(super) fn load_subtype3_prison_cell(&mut self, dsto: u16) {
        /// The places of both windows, which are mirrored, and how wide the cell is.
        const WINDOWS: [(usize, u16); 2] = [(2, 0), (9, MIRRORED)];
        const WINDOW: usize = 5;
        const WIDE: usize = 16;
        const PILLARS: [usize; 4] = [1, 7, 8, 14];
        const TILES: usize = 6;
        let [corner, top, bars, side, sill, below] = self.object_data::<TILES>(tiles::PRISON_CELL);
        let base = usize::from(dsto | self.object_layer());
        for (first, mirrored) in WINDOWS {
            for column in first..first + WINDOW {
                self.set_bg2(base + column, top);
                for (row, tile) in [bars, sill, below].into_iter().enumerate() {
                    self.set_bg2(base + xy(column, row + 1), tile | mirrored);
                }
            }
        }
        self.set_bg2(base, corner);
        self.set_bg2(base + WIDE - 1, corner | MIRRORED);
        for column in PILLARS {
            self.set_bg2(base + column, top);
        }
        self.set_bg2(base + xy(1, 2), side);
        self.set_bg2(base + xy(WIDE - 2, 2), side | MIRRORED);
    }

    pub(super) fn load_subtype3_chest(&mut self, dst: usize, dsto: u16) {
        if self.game.quest().is_credits(self.game.scene().module) {
            return;
        }
        let count = self.game.room().chests_end.wrapping_add(2);
        let slot = usize::from(self.game.room().chests_end >> 1);
        self.game.room_mut().chests_end = count;
        self.game.room_mut().big_locks_end = count;
        let tag_matches = |tag: u8| SHOWS_CHEST.contains(&tag) || SHOWS_CHEST_LATER.contains(&tag);
        let tag_index = if tag_matches(self.game.room().tags[0]) {
            Some(0usize)
        } else if tag_matches(self.game.room().tags[0x1]) {
            Some(1usize)
        } else {
            None
        };
        let layer = self.object_layer();
        self.game.room_mut().chest_places[slot] = (dsto | layer).wrapping_mul(2);
        if self.game.room().progress & CHEST_OPEN_MASKS[slot] == 0 {
            if let Some(tag) = tag_index {
                if self.game.room().progress & CHEST_OPEN_MASKS[tag] == 0 {
                    return;
                }
                self.game.room_mut().tags[tag] = 0;
            }
            let source = self.object_data::<BLOCK>(tiles::CHEST);
            self.room_draw_rightwards_2x2(&source, dst);
        } else {
            self.game.room_mut().chest_places[slot] = 0;
            if let Some(tag) = tag_index {
                self.game.room_mut().tags[tag] = 0;
            }
            let source = self.object_data::<BLOCK>(tiles::OPEN_CHEST);
            self.room_draw_rightwards_2x2(&source, dst);
        }
    }

    pub(super) fn draw_subtype3_stair_both_bgs(&mut self, source: &[u16], dsto: u16) {
        for column in 0..BLOCK {
            for row in 0..BLOCK {
                self.write_both_bgs(dsto, column, row, source[column * BLOCK + row]);
            }
        }
    }

    /// The bit that says an object is drawn on the front layer.
    pub(super) fn object_layer(&self) -> u16 {
        if self.game.sequence().rows[0] == BACK_ROWS {
            ON_FRONT
        } else {
            0
        }
    }

    pub(super) fn load_subtype3_wet_stairs(&mut self, source: &[u16], dst: usize, dsto: u16) {
        let count = self.game.room().wet_stairs;
        self.game.stairs_mut().step_places[usize::from(count / 2)] = dsto;
        self.game.room_mut().wet_stairs = count.wrapping_add(2);
        self.room_draw_4x4(source, dst);
    }

    pub(super) fn load_subtype3_lower_stairs(
        &mut self,
        kind: StairKind,
        down: bool,
        source: &[u16],
        dsto: u16,
    ) {
        /// Who goes up or down is in front of a whole block next to the stairs.
        const AWAY: u16 = (DOWN * BLOCK) as u16;
        let layer = self.object_layer();
        self.game.stairs_mut().record(kind, dsto | layer);
        for column in 0..BLOCK {
            if down {
                for row in 0..TRIO {
                    self.set_bg1(
                        usize::from(dsto) + xy(column, row),
                        source[column * BLOCK + row],
                    );
                }
                let value = source[column * BLOCK + TRIO];
                self.set_bg1(usize::from(dsto) + xy(column, TRIO), value);
                self.set_bg2(usize::from(dsto) + xy(column, TRIO), value);
            } else {
                let value = source[column * BLOCK];
                self.set_bg1(usize::from(dsto) + column, value);
                self.set_bg2(usize::from(dsto) + column, value);
                for row in 1..BLOCK {
                    self.set_bg1(
                        usize::from(dsto) + xy(column, row),
                        source[column * BLOCK + row],
                    );
                }
            }
        }
        let priority_base = if down {
            dsto.wrapping_add(AWAY)
        } else {
            dsto.wrapping_sub(AWAY)
        };
        for row in 0..BLOCK {
            self.raise_tile(usize::from(priority_base.wrapping_add((row * DOWN) as u16)));
        }
    }

    pub(super) fn load_subtype3_large_bg1_object(&mut self, dsto: u16) {
        const WIDE: usize = 22;
        const TALL: usize = 11;
        const TRIM_AT: usize = 9;
        let source = self.object_data::<{ WIDE * TALL }>(tiles::ARCH);
        let base = usize::from(dsto);
        for column in 0..WIDE {
            for row in 0..TALL {
                self.set_bg1(base + xy(column, row), source[column * TALL + row]);
            }
        }
        let trim = self.object_data::<{ TRIO * 2 }>(tiles::ARCH_TRIM);
        for column in 0..TRIO {
            self.set_bg1(base + xy(TRIM_AT + column, TALL), trim[column]);
            self.set_bg1(base + xy(TRIM_AT + column, TALL + 1), trim[column + TRIO]);
        }
    }

    pub(super) fn record_floor_stairs(
        &mut self,
        kind: StairKind,
        dsto: u16,
        dst: usize,
        src: usize,
    ) {
        let layer = self.object_layer();
        self.game.stairs_mut().record(kind, dsto | layer);
        let tiles = self.tiles(src);
        self.room_draw_4x4(&tiles, dst);
    }

    pub(super) fn record_non_submerged_stairs(&mut self, source: &[u16], dst: usize, dsto: u16) {
        let old = self.game.stairs().dry_end;
        self.game.set_inner_place(usize::from(old / 2), dsto);
        let next = old.wrapping_add(2);
        let stairs = self.game.stairs_mut();
        stairs.dry_end = next;
        stairs.dry_ladders_end = next;
        self.game.set_u16(at::DUNG_NUM_WATER_LADDERS, next);
        self.room_draw_4x4(source, dst);
    }

    pub(super) fn load_water_ladder(&mut self, inactive: bool, dst: usize, dsto: u16) {
        let tiles = self.tiles(tiles::LADDER);
        if inactive {
            let old = self.game.room().ladders;
            self.game.set_inner_place(usize::from(old / 2), dsto);
            let next = old.wrapping_add(2);
            self.game.room_mut().ladders = next;
            self.game.stairs_mut().dry_ladders_end = next;
            self.object_draw_4x2_both_bgs(&tiles, usize::from(dsto));
        } else {
            let old = self.game.room().active_ladders;
            self.game.set_inner_place(usize::from(old / 2), dsto);
            self.game.room_mut().active_ladders = old.wrapping_add(2);
            self.game.room_mut().object_width = 1;
            self.room_draw_downwards_4x2_variable_spacing(1, &tiles, dst);
        }
    }

    pub(super) fn load_large_water_gate(&mut self, source: &[u16], dst: usize, dsto: u16) {
        const WIDE: usize = 10;
        const IS_SHUT: u8 = 0xf;
        if self.game.room().progress & WATER_MOVED == 0 {
            self.room_draw_object_nx4(WIDE, source, dst);
            self.game.room_mut().water_gate_step = IS_SHUT;
            self.game.room_mut().water_gate = dsto.wrapping_mul(2);
        } else {
            let tiles = self.tiles(tiles::OPEN_WATER_GATE);
            self.room_draw_object_nx4(WIDE, &tiles, dst);
            let read_at = self.game.room().read_at;
            self.room_tag_operate_water_flooring();
            self.game.room_mut().read_at = read_at;
        }
    }

    /// Stairs in a doorway. `first` is where the layer begins that is seen before
    /// whoever walks there.
    pub(super) fn load_wall_staircase(
        &mut self,
        (kind, src): (StairKind, usize),
        first: usize,
        dst: usize,
        dsto: u16,
    ) {
        let layer = self.object_layer();
        self.game
            .stairs_mut()
            .record(kind, dsto.wrapping_sub(DOWN as u16) | layer);
        let tiles = self.tiles(src);
        self.room_draw_1x3_rightwards(BLOCK, &tiles, dst);
        for p in [dsto.wrapping_sub(1), dsto.wrapping_add(BLOCK as u16)] {
            self.raise_tile(first + usize::from(p));
        }
    }

    pub fn room_draw_rightwards_2x2(&mut self, src: &[u16], dst: usize) {
        assert!(src.len() >= BLOCK);
        self.set_tile(dst + xy(0, 0), src[0]);
        self.set_tile(dst + xy(0, 1), src[1]);
        self.set_tile(dst + xy(1, 0), src[2]);
        self.set_tile(dst + xy(1, 1), src[2 + 1]);
    }

    pub fn object_draw_3x2(&mut self, src: &[u16], dst: usize) {
        assert!(src.len() >= TRIO * 2);
        for row in 0..2 {
            for column in 0..TRIO {
                self.set_tile(dst + xy(column, row), src[row * TRIO + column]);
            }
        }
    }

    pub fn room_draw_water_holding_object(&mut self, count: usize, src: &[u16], dst: usize) {
        assert!(src.len() >= count * BLOCK);
        for row in 0..count {
            for column in 0..BLOCK {
                self.set_tile(dst + xy(column, row), src[row * BLOCK + column]);
            }
        }
    }

    pub fn room_draw_some_big_decors(&mut self, width: usize, src: &[u16], destination: usize) {
        const TALL: usize = 8;
        assert!(src.len() >= width * TALL);
        let destination = destination | usize::from(self.object_layer());
        for row in 0..TALL {
            for column in 0..width {
                self.set_bg2(destination + xy(column, row), src[row * width + column]);
            }
        }
    }

    pub fn object_draw_8x8(&mut self, src: &[u16], dst: usize) {
        let corners = [xy(0, 0), xy(BLOCK, 0), xy(0, BLOCK), xy(BLOCK, BLOCK)];
        for (tiles, corner) in src.as_chunks::<{ BLOCK * BLOCK }>().0.iter().zip(corners) {
            self.room_draw_4x4(tiles, dst + corner);
        }
    }

    pub fn room_draw_floor_chunks(&mut self, src: &[u16]) {
        assert!(src.len() >= PATTERN);
        /// Blocks along each side of a quadrant.
        const QUADRANT: usize = 8;
        for quadrant in DUNGEON_QUADRANT_OFFSETS {
            let mut destination = self.dsto_ptr(quadrant / 2);
            for _ in 0..QUADRANT {
                self.room_draw_a_many_32x32_blocks(QUADRANT, src, destination);
                destination += xy(0, BLOCK);
            }
        }
    }

    pub fn room_draw_draw_floors(&mut self, level_data: &[u8]) {
        /// Both kinds of floor are in one byte. Each has sixteen bytes of tiles.
        const BACK: u8 = 0xf0;
        const FRONT: u8 = 0x0f;
        const FLOOR: u8 = 16;
        let offset = usize::from(self.game.room().read_at);
        assert!(offset < level_data.len());
        self.game
            .sequence_mut()
            .overwrite(&DUNGEON_DRAW_OBJECT_OFFSETS_BG2);
        let floor_types = level_data[offset];
        self.game.room_mut().read_at = self.game.room().read_at.wrapping_add(1);
        let floor1 = floor_types & BACK;
        self.game.room_mut().first_floor_tiles = u16::from(floor1);
        let source = self.hooks.dungeon_object_data(usize::from(floor1) / 2);
        assert!(source.len() >= PATTERN);
        let mut tiles = [0u16; PATTERN];
        tiles.copy_from_slice(&source[..PATTERN]);
        self.room_draw_floor_chunks(&tiles);

        self.game
            .sequence_mut()
            .overwrite(&DUNGEON_DRAW_OBJECT_OFFSETS_BG1);
        let floor2 = (floor_types & FRONT) * FLOOR;
        self.game.room_mut().second_floor_tiles = u16::from(floor2);
        let source = self.hooks.dungeon_object_data(usize::from(floor2) / 2);
        assert!(source.len() >= PATTERN);
        tiles.copy_from_slice(&source[..PATTERN]);
        self.room_draw_floor_chunks(&tiles);
    }

    /// Draws one of the three object streams in a room-layout record, followed
    /// by its door stream.  The cursor at `$BA` deliberately has the same
    /// slightly unusual ownership as the original parser.
    pub fn room_draw_draw_all_objects(&mut self, level_data: &[u8]) {
        /// After the objects come doors, or nothing.
        const DOORS: u16 = 0xfff0;
        const END: u16 = 0xffff;
        loop {
            self.game.room_mut().object_width = 0;
            self.game.room_mut().object_height = 0;
            let offset = usize::from(self.game.room().read_at);
            assert!(offset + 1 < level_data.len());
            let descriptor = u16::from_le_bytes([level_data[offset], level_data[offset + 1]]);
            if descriptor == END {
                return;
            }
            if descriptor == DOORS {
                break;
            }
            self.room_data_draw_object(descriptor, level_data);
        }
        loop {
            self.game.room_mut().read_at = self.game.room().read_at.wrapping_add(2);
            let offset = usize::from(self.game.room().read_at);
            assert!(offset + 1 < level_data.len());
            let descriptor = u16::from_le_bytes([level_data[offset], level_data[offset + 1]]);
            if descriptor == END {
                return;
            }
            self.room_data_draw_object_door(descriptor);
        }
    }

    pub fn room_data_draw_object(&mut self, descriptor: u16, level_data: &[u8]) {
        /// An object has three bytes. Most begin with a place and two bits of each size;
        /// those that have one size have this mark there.
        const LONG: u16 = 3;
        const HAS_ONE_SIZE: u16 = 0xfc;
        /// From this kind on they are single things, whose kind has more bits.
        const SINGLE_THINGS: u8 = 0xf8;
        let offset = usize::from(self.game.room().read_at);
        assert!(offset + 2 < level_data.len());
        let kind = level_data[offset + 2];
        let [first, second] = descriptor.to_le_bytes();
        self.game.room_mut().read_at = (offset as u16).wrapping_add(LONG);
        if descriptor & HAS_ONE_SIZE != HAS_ONE_SIZE {
            const SIZES: u8 = 4;
            let (across, down) = (first % SIZES, second % SIZES);
            self.game.room_mut().object_width = across.into();
            self.game.room_mut().object_height = down.into();
            let destination = xy((first / SIZES).into(), (second / SIZES).into()) as u16;
            if kind < SINGLE_THINGS {
                self.load_type1_object_subtype1(kind, self.dsto_ptr(destination), destination);
            } else {
                let index = (kind - SINGLE_THINGS) * SIZES * SIZES + down * SIZES + across;
                self.load_type1_object_subtype3(index, self.dsto_ptr(destination), destination);
            }
        } else {
            /// The place is spread over all three bytes: six bits across, six bits down.
            const LOW_TWO: u8 = 3;
            const NIBBLE: u8 = 16;
            const KINDS: u8 = 64;
            let x = (first & LOW_TWO) * NIBBLE + second / NIBBLE;
            let y = (second % NIBBLE) * (KINDS / NIBBLE) + kind / KINDS;
            let destination = xy(x.into(), y.into()) as u16;
            let index = kind % KINDS;
            self.load_type1_object_subtype2(index, self.dsto_ptr(destination), destination);
        }
    }

    #[must_use]
    pub fn room_draw_check_if_wall_is_moved(&mut self) -> bool {
        /// What a room does whose walls move.
        const MOVES_WALLS: core::ops::Range<u8> = tag::WALL_GOES_EAST..tag::PLATE_BURSTS_WALL;
        self.game.room_mut().floor_fraction[0] = 0;
        self.game.room_mut().floor_fraction[0x1] = 0;
        self.game.room_mut().floor_moves = 0;
        let tag_index = if MOVES_WALLS.contains(&self.game.room().tags[0]) {
            Some(0usize)
        } else if MOVES_WALLS.contains(&self.game.room().tags[0x1]) {
            Some(1usize)
        } else {
            None
        };
        if let Some(index) = tag_index
            && self.game.room().progress & (SOLVED >> index) != 0
        {
            self.game.room_mut().collision = 0;
            self.game.room_mut().tags[index] = 0;
            self.game.room_mut().back_layer = 0;
            return false;
        }
        true
    }

    pub fn moving_wall_fill_replacement_buffer(&mut self, destination: u16) {
        /// The tile behind the wall, and the place in a screen that is next to another.
        const FLOOR: u16 = 0x1ec;
        const ACROSS: u16 = 0x1f;
        const NEXT_SCREEN: u16 = 0x20;
        const SCREEN: u16 = 0x400;
        self.game.room_mut().behind_wall[..DOWN].fill(FLOOR);
        let screen = if destination & NEXT_SCREEN != 0 {
            SCREEN
        } else {
            0
        };
        self.game.room_mut().wall_target = (destination & ACROSS) | screen | ON_FRONT;
    }

    pub fn room_draw_single_lamp_cone(&mut self, destination_x2: u16, source_byte_offset: usize) {
        const WIDE: usize = 12;
        let tiles = self.object_data::<{ WIDE * WIDE }>(source_byte_offset);
        let destination = usize::from(destination_x2) / 2;
        for row in 0..WIDE {
            for column in 0..WIDE {
                self.set_bg1(destination + xy(column, row), tiles[row * WIDE + column]);
            }
        }
    }

    pub fn room_draw_downwards_4x2_variable_spacing(
        &mut self,
        increment_words: usize,
        src: &[u16],
        mut destination: usize,
    ) {
        assert!(src.len() >= PATTERN);
        let count = self.game.room().object_width;
        for _ in 0..count {
            for row in 0..2 {
                for column in 0..BLOCK {
                    self.set_tile(destination + xy(column, row), src[row * BLOCK + column]);
                }
            }
            destination += increment_words;
        }
    }

    pub fn room_draw_draw_object_2x2_and1(&mut self, src: &[u16], destination: usize) -> usize {
        assert!(src.len() >= SLOPE_TILES);
        for (row, &tile) in src[..SLOPE_TILES].iter().enumerate() {
            self.set_tile(destination + xy(0, row), tile);
        }
        destination
    }

    pub fn room_draw_rightward_shelf_end(&mut self, src: &[u16], destination: usize) -> usize {
        assert!(src.len() >= BLOCK);
        for (row, &tile) in src[..BLOCK].iter().enumerate() {
            self.set_tile(destination + xy(0, row), tile);
        }
        destination
    }

    pub fn room_draw_rightward_bar_segment(&mut self, src: &[u16], destination: usize) -> usize {
        assert!(src.len() >= TRIO);
        for (row, &tile) in src[..TRIO].iter().enumerate() {
            self.set_tile(destination + xy(0, row), tile);
        }
        destination
    }

    pub fn object_bombable_floor_helper(
        &mut self,
        state: u16,
        src: &[u16],
        src_below: &[u16],
        destination: usize,
        destination_offset: u16,
    ) {
        assert!(src.len() >= BLOCK && src_below.len() >= BLOCK);
        let index = usize::from(self.game.room().objects_end >> 1);
        self.game.movables_mut().states[index] = state;
        self.game.room_mut().objects_end = self.game.room().objects_end.wrapping_add(2);
        self.game.movables_mut().sources[index] = self.game.room().read_at;
        self.game.movables_mut().places[index] =
            destination_offset.wrapping_mul(2) | (self.object_layer() * 2);
        let below = std::array::from_fn(|i| src_below[i]);
        self.game.movables_mut().set_tiles_below(index, below);
        self.room_draw_rightwards_2x2(src, destination);
    }

    pub fn draw_big_gray_segment(
        &mut self,
        state: u16,
        src: &[u16],
        destination: usize,
        destination_offset: u16,
    ) {
        assert!(src.len() >= BLOCK);
        let index = usize::from(self.game.room().objects_end >> 1);
        self.game.movables_mut().states[index] = state;
        self.game.room_mut().objects_end = self.game.room().objects_end.wrapping_add(2);
        self.game.movables_mut().sources[index] = self.game.room().read_at;
        self.game.movables_mut().places[index] =
            destination_offset.wrapping_mul(2) | (self.object_layer() * 2);
        let below = TWO_BY_TWO.map(|at| self.tile(destination + at));
        self.game.movables_mut().set_tiles_below(index, below);
        self.room_draw_rightwards_2x2(src, destination);
    }

    pub fn room_draw_single_pot(
        &mut self,
        src: &[u16],
        destination: usize,
        destination_offset: u16,
    ) {
        let index = usize::from(self.game.room().objects_end >> 1);
        self.game.room_mut().objects_end = self.game.room().objects_end.wrapping_add(2);
        self.game.movables_mut().states[index] = movable::POT;
        self.game.movables_mut().sources[index] = self.game.room().read_at;
        self.game.movables_mut().places[index] =
            destination_offset.wrapping_mul(2) | (self.object_layer() * 2);
        self.game
            .movables_mut()
            .set_tiles_below(index, movable::BELOW_POT);
        if self.game.world_state().world != 0 {
            let dark = self.object_data::<BLOCK>(tiles::DARK_POT);
            self.room_draw_rightwards_2x2(&dark, destination);
        } else {
            self.room_draw_rightwards_2x2(src, destination);
        }
    }

    pub fn room_draw_hammer_peg_single(
        &mut self,
        src: &[u16],
        destination: usize,
        destination_offset: u16,
    ) {
        let index = usize::from(self.game.room().objects_end >> 1);
        self.game.room_mut().objects_end = self.game.room().objects_end.wrapping_add(2);
        self.game.movables_mut().states[index] = movable::PEG;
        self.game.movables_mut().sources[index] = self.game.room().read_at;
        self.game.movables_mut().places[index] =
            destination_offset.wrapping_mul(2) | (self.object_layer() * 2);
        self.game
            .movables_mut()
            .set_tiles_below(index, movable::LOW_PEG);
        self.room_draw_rightwards_2x2(src, destination);
    }

    pub fn draw_objects_pushable_block(&mut self, destination_x2: u16, object_slot: u16) {
        let index = usize::from(self.game.room().objects_end >> 1);
        self.game.room_mut().objects_end = self.game.room().objects_end.wrapping_add(2);
        self.game.movables_mut().states[index] = 0;
        self.game.movables_mut().sources[index] = object_slot;
        self.game.movables_mut().places[index] = destination_x2;
        let destination = self.dsto_ptr((destination_x2 >> 1) & PLACE);
        let below = TWO_BY_TWO.map(|at| self.tile(destination + at));
        self.game.movables_mut().set_tiles_below(index, below);
        let source = self.object_data::<BLOCK>(tiles::PUSHED_BLOCK);
        self.room_draw_rightwards_2x2(&source, destination);
    }

    pub fn draw_objects_lightable_torch(&mut self, destination_x2: u16, object_slot: u16) {
        let index = usize::from(self.game.room().torches_end >> 1);
        self.game.room_mut().torches_end = self.game.room().torches_end.wrapping_add(2);
        self.game.movables_mut().places[index] = destination_x2;
        self.game.movables_mut().sources[index] = object_slot;
        /// The bit of a torch's place that says it burns, and how many make a room as
        /// bright as it gets.
        const BURNS: u16 = 0x8000;
        const BRIGHTEST: u8 = 3;
        let mut source_offset = tiles::TORCH;
        if destination_x2 & BURNS != 0 {
            source_offset = tiles::LIT_TORCH;
            if self.game.room().lit_torches < BRIGHTEST {
                self.game.room_mut().lit_torches = self.game.room().lit_torches.wrapping_add(1);
            }
        }
        let source = self.object_data::<BLOCK>(source_offset);
        let destination = self.dsto_ptr((destination_x2 >> 1) & PLACE);
        self.room_draw_rightwards_2x2(&source, destination);
    }

    pub fn room_draw_bombable_floor(
        &mut self,
        _src: &[u16],
        destination: usize,
        destination_offset: u16,
    ) {
        if let Some(bombed) = self.game.quest().bombed_floor_flag(self.game.room().number)
            && self.game.room().progress & bombed != 0
        {
            self.game.room_mut().object_width = 0;
            self.game.room_mut().object_height = 0;
            let hole = self.object_data::<1>(tiles::HOLE);
            self.object_hole(&hole, destination);
            return;
        }
        let source = self.object_data::<{ BLOCK * BLOCK }>(tiles::BOMB_FLOOR);
        let below = self.object_data::<{ BLOCK * BLOCK }>(tiles::BELOW_BOMB_FLOOR);
        for (part, offset) in QUARTERS.into_iter().enumerate() {
            let quarter = part * BLOCK..(part + 1) * BLOCK;
            self.object_bombable_floor_helper(
                movable::BOMB_FLOOR[part],
                &source[quarter.clone()],
                &below[quarter],
                destination + offset,
                destination_offset.wrapping_add(offset as u16),
            );
        }
    }

    pub fn room_draw_16x16_single(&mut self, index_x2: u8) {
        let index = usize::from(index_x2 >> 1);
        let position = (self.game.movables().places[index] / 2) & PLACE;
        let tiles = self.game.movables().tiles_below(index);
        let attribute = self
            .hooks
            .dungeon_tile_attribute(&self.game, usize::from(tiles[2 + 1] & PICTURE));
        self.dungeon_store_2x2(position, tiles, attribute);
    }

    pub fn room_draw_get_object_size_1to16(&mut self) {
        let size =
            (self.game.room().object_width << 2 | self.game.room().object_height).wrapping_add(1);
        self.game.room_mut().object_width = size;
        self.game.room_mut().object_height = 0;
    }

    pub fn object_size_a_to_a_plus15(&mut self, addend: u8) {
        let size = (self.game.room().object_width << 2 | self.game.room().object_height)
            .wrapping_add(u16::from(addend));
        self.game.room_mut().object_width = size;
        self.game.room_mut().object_height = 0;
    }

    pub fn room_draw_get_object_size_1to15or26(&mut self) {
        const LONGEST: u16 = 26;
        let size = self.game.room().object_width << 2 | self.game.room().object_height;
        self.game.room_mut().object_width = if size == 0 { LONGEST } else { size };
    }

    pub fn room_draw_get_object_size_1to15or32(&mut self) {
        const LONGEST: u16 = 32;
        let size = self.game.room().object_width << 2 | self.game.room().object_height;
        self.game.room_mut().object_width = if size == 0 { LONGEST } else { size };
    }
}
