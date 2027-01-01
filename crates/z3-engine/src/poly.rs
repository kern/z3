//! Polyhedral renderer port from `c/src/poly.c`.

use crate::fields::{self as at, Field};
use crate::game::Game;

/// The number that the stored cursor has for the first byte of the picture.
const FIRST_PIXEL: u16 = 0xe800;
const POLY_SIN_COS: [i8; 320] = [
    0, 2, 3, 5, 6, 8, 9, 11, 12, 14, 16, 17, 19, 20, 22, 23, 24, 26, 27, 29, 30, 32, 33, 34, 36,
    37, 38, 39, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 56, 57, 58, 59, 59,
    60, 60, 61, 61, 62, 62, 62, 63, 63, 63, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 63, 63, 63,
    62, 62, 62, 61, 61, 60, 60, 59, 59, 58, 57, 56, 56, 55, 54, 53, 52, 51, 50, 49, 48, 47, 46, 45,
    44, 43, 42, 41, 39, 38, 37, 36, 34, 33, 32, 30, 29, 27, 26, 24, 23, 22, 20, 19, 17, 16, 14, 12,
    11, 9, 8, 6, 5, 3, 2, 0, -2, -3, -5, -6, -8, -9, -11, -12, -14, -16, -17, -19, -20, -22, -23,
    -24, -26, -27, -29, -30, -32, -33, -34, -36, -37, -38, -39, -41, -42, -43, -44, -45, -46, -47,
    -48, -49, -50, -51, -52, -53, -54, -55, -56, -56, -57, -58, -59, -59, -60, -60, -61, -61, -62,
    -62, -62, -63, -63, -63, -64, -64, -64, -64, -64, -64, -64, -64, -64, -64, -64, -63, -63, -63,
    -62, -62, -62, -61, -61, -60, -60, -59, -59, -58, -57, -56, -56, -55, -54, -53, -52, -51, -50,
    -49, -48, -47, -46, -45, -44, -43, -42, -41, -39, -38, -37, -36, -34, -33, -32, -30, -29, -27,
    -26, -24, -23, -22, -20, -19, -17, -16, -14, -12, -11, -9, -8, -6, -5, -3, -2, 0, 2, 3, 5, 6,
    8, 9, 11, 12, 14, 16, 17, 19, 20, 22, 23, 24, 26, 27, 29, 30, 32, 33, 34, 36, 37, 38, 39, 41,
    42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 56, 57, 58, 59, 59, 60, 60, 61, 61,
    62, 62, 62, 63, 63, 63, 64, 64, 64, 64, 64,
];

#[derive(Clone, Copy)]
struct Vertex3 {
    x: i8,
    y: i8,
    z: i8,
}

const POLY0_VTX: [Vertex3; 6] = [
    Vertex3 { x: 0, y: 65, z: 0 },
    Vertex3 { x: 0, y: -65, z: 0 },
    Vertex3 { x: 0, y: 0, z: -40 },
    Vertex3 { x: -40, y: 0, z: 0 },
    Vertex3 { x: 0, y: 0, z: 40 },
    Vertex3 { x: 40, y: 0, z: 0 },
];
const POLY0_POLYS: [u8; 40] = [
    3, 0, 5, 2, 4, 3, 0, 2, 3, 1, 3, 0, 3, 4, 2, 3, 0, 4, 5, 3, 3, 1, 2, 5, 4, 3, 1, 3, 2, 1, 3, 1,
    4, 3, 2, 3, 1, 5, 4, 3,
];
const POLY1_VTX: [Vertex3; 6] = [
    Vertex3 { x: 0, y: 40, z: 10 },
    Vertex3 {
        x: 40,
        y: -40,
        z: 10,
    },
    Vertex3 {
        x: -40,
        y: -40,
        z: 10,
    },
    Vertex3 {
        x: 0,
        y: 40,
        z: -10,
    },
    Vertex3 {
        x: -40,
        y: -40,
        z: -10,
    },
    Vertex3 {
        x: 40,
        y: -40,
        z: -10,
    },
];
const POLY1_POLYS: [u8; 28] = [
    3, 0, 1, 2, 7, 3, 3, 4, 5, 6, 4, 0, 3, 5, 1, 5, 4, 1, 5, 4, 2, 4, 4, 3, 0, 2, 4, 3,
];

struct PolyConfig {
    num_vtx: u8,
    num_poly: u8,
    vtx_val: u16,
    polys_val: u16,
    vertex: &'static [Vertex3],
    poly: &'static [u8],
}

const POLY_CONFIGS: [PolyConfig; 2] = [
    PolyConfig {
        num_vtx: 6,
        num_poly: 8,
        vtx_val: 0xff98,
        polys_val: 0xffaa,
        vertex: &POLY0_VTX,
        poly: &POLY0_POLYS,
    },
    PolyConfig {
        num_vtx: 6,
        num_poly: 5,
        vtx_val: 0xffd2,
        polys_val: 0xffe4,
        vertex: &POLY1_VTX,
        poly: &POLY1_POLYS,
    },
];
const RASTER_COLORS: [u32; 16] = [
    0x00, 0xff, 0xff00, 0xffff, 0xff0000, 0xff00ff, 0xffff00, 0xffffff, 0xff000000, 0xff0000ff,
    0xff00ff00, 0xff00ffff, 0xffff0000, 0xffff00ff, 0xffffff00, 0xffffffff,
];
const LEFT_SIDE_MASK: [u16; 8] = [
    0xffff, 0x7f7f, 0x3f3f, 0x1f1f, 0x0f0f, 0x0707, 0x0303, 0x0101,
];
const RIGHT_SIDE_MASK: [u16; 8] = [
    0x8080, 0xc0c0, 0xe0e0, 0xf0f0, 0xf8f8, 0xfcfc, 0xfefe, 0xffff,
];

/// Runs one complete clear, transform, projection, and rasterization pass.
pub fn run_frame(game: &mut Game<'_>) {
    empty_bitmap_buffer(game);
    set_shape_pointer(game);
    set_rotation_matrix(game);
    operate_rotation(game);
    draw_polyhedron(game);
}

/// The original signed numerator / unsigned denominator fixed-point helper.
#[must_use]
pub fn divide(game: &mut Game<'_>, a: u16, b: u16) -> u16 {
    let negative = (a as i16) < 0;
    game.set_u16(at::POLY_TMP1, if negative { a.wrapping_neg() } else { a });
    game.set_u16(at::POLY_TMP0, b);
    while game.get_u16(at::POLY_TMP0) >= 256 {
        game.set_u16(at::POLY_TMP0, game.get_u16(at::POLY_TMP0) >> 1);
        game.set_u16(at::POLY_TMP1, game.get_u16(at::POLY_TMP1) >> 1);
    }
    let q = game.get_u16(at::POLY_TMP1) / game.get_u16(at::POLY_TMP0);
    if negative { q.wrapping_neg() } else { q }
}

pub fn set_shape_pointer(game: &mut Game<'_>) {
    game.set_u16(
        at::POLY_VAR1,
        u16::from(game.get_u8(at::POLY_CONFIG1))
            .wrapping_mul(2)
            .wrapping_add(0x80),
    );
    game.set_u16(
        at::POLY_TMP0,
        u16::from(game.get_u8(at::POLY_WHICH_MODEL)).wrapping_mul(2),
    );
    let config = &POLY_CONFIGS[usize::from(game.get_u8(at::POLY_WHICH_MODEL))];
    game.set_u8(at::POLY_CONFIG_NUM_VERTEX, config.num_vtx);
    game.set_u8(at::POLY_CONFIG_NUM_POLYS, config.num_poly);
    game.set_u16(at::POLY_FROMLUT_PTR2, config.vtx_val);
    game.set_u16(at::POLY_FROMLUT_PTR4, config.polys_val);
}

pub fn set_rotation_matrix(game: &mut Game<'_>) {
    let a = usize::from(game.get_u8(at::POLY_A));
    let b = usize::from(game.get_u8(at::POLY_B));
    game.set_i16(at::POLY_SIN_A, i16::from(POLY_SIN_COS[a]));
    game.set_i16(at::POLY_COS_A, i16::from(POLY_SIN_COS[a + 64]));
    game.set_i16(at::POLY_SIN_B, i16::from(POLY_SIN_COS[b]));
    game.set_i16(at::POLY_COS_B, i16::from(POLY_SIN_COS[b + 64]));
    let sin_a = i32::from(game.get_i16(at::POLY_SIN_A) as i8);
    let cos_a = i32::from(game.get_i16(at::POLY_COS_A) as i8);
    let sin_b = i32::from(game.get_i16(at::POLY_SIN_B));
    let cos_b = i32::from(game.get_i16(at::POLY_COS_B));
    game.set_u16(at::POLY_E0, (((sin_b * sin_a) >> 8) * 4) as u16);
    game.set_u16(at::POLY_E1, (((cos_b * cos_a) >> 8) * 4) as u16);
    game.set_u16(at::POLY_E2, (((cos_b * sin_a) >> 8) * 4) as u16);
    game.set_u16(at::POLY_E3, (((sin_b * cos_a) >> 8) * 4) as u16);
}

pub fn operate_rotation(game: &mut Game<'_>) {
    let config = &POLY_CONFIGS[usize::from(game.get_u8(at::POLY_WHICH_MODEL))];
    let mut i = usize::from(game.get_u8(at::POLY_CONFIG_NUM_VERTEX));
    do_loop(&mut i, |i| {
        let vertex = config.vertex[i];
        // The source walks the packed struct backwards and names z/y/x in reverse.
        game.set_i8(at::POLY_FROMLUT_X, vertex.z);
        game.set_i8(at::POLY_FROMLUT_Y, vertex.y);
        game.set_i8(at::POLY_FROMLUT_Z, vertex.x);
        rotate_point(game);
        project_point(game);
        game.set_u8(
            at::POLY_ARR_X + i,
            game.get_u8(at::POLY_BASE_X)
                .wrapping_add(game.get_u16(at::POLY_F0) as u8),
        );
        game.set_u8(
            at::POLY_ARR_Y + i,
            game.get_u8(at::POLY_BASE_Y)
                .wrapping_sub(game.get_u16(at::POLY_F1) as u8),
        );
    });
}

fn do_loop(i: &mut usize, mut body: impl FnMut(usize)) {
    loop {
        *i -= 1;
        body(*i);
        if *i == 0 {
            break;
        }
    }
}

pub fn rotate_point(game: &mut Game<'_>) {
    let x = i32::from(game.get_i8(at::POLY_FROMLUT_X));
    let y = i32::from(game.get_i8(at::POLY_FROMLUT_Y));
    let z = i32::from(game.get_i8(at::POLY_FROMLUT_Z));
    let sin_a = i32::from(game.get_i16(at::POLY_SIN_A));
    let cos_a = i32::from(game.get_i16(at::POLY_COS_A));
    let sin_b = i32::from(game.get_i16(at::POLY_SIN_B));
    let cos_b = i32::from(game.get_i16(at::POLY_COS_B));
    let e0 = i32::from(game.get_i16(at::POLY_E0));
    let e1 = i32::from(game.get_i16(at::POLY_E1));
    let e2 = i32::from(game.get_i16(at::POLY_E2));
    let e3 = i32::from(game.get_i16(at::POLY_E3));
    game.set_u16(at::POLY_F0, (cos_b * z - sin_b * x) as u16);
    game.set_u16(at::POLY_F1, (e0 * z + cos_a * y + e2 * x) as u16);
    game.set_u16(
        at::POLY_F2,
        (((e3 * z) >> 8) - ((sin_a * y) >> 8)
            + ((e1 * x) >> 8)
            + i32::from(game.get_u16(at::POLY_VAR1))) as u16,
    );
}

pub fn project_point(game: &mut Game<'_>) {
    let f0 = divide(game, game.get_u16(at::POLY_F0), game.get_u16(at::POLY_F2));
    game.set_u16(at::POLY_F0, f0);
    let f1 = divide(game, game.get_u16(at::POLY_F1), game.get_u16(at::POLY_F2));
    game.set_u16(at::POLY_F1, f1);
}

pub fn draw_polyhedron(game: &mut Game<'_>) {
    let config = &POLY_CONFIGS[usize::from(game.get_u8(at::POLY_WHICH_MODEL))];
    let mut src = 0;
    loop {
        let count = config.poly[src];
        src += 1;
        game.set_u8(at::POLY_NUM_VERTEX_IN_POLY, count);
        game.set_u8(at::POLY_TMP0, count);
        game.set_u8(at::POLY_XY_COORDS, count.wrapping_mul(2));
        let mut i = 1usize;
        loop {
            let j = usize::from(config.poly[src]);
            src += 1;
            game.set_u8(at::POLY_XY_COORDS + i, game.get_u8(at::POLY_ARR_X + j));
            game.set_u8(at::POLY_XY_COORDS + i + 1, game.get_u8(at::POLY_ARR_Y + j));
            i += 2;
            let left = game.get_u8(at::POLY_TMP0).wrapping_sub(1);
            game.set_u8(at::POLY_TMP0, left);
            if left == 0 {
                break;
            }
        }
        game.set_u8(at::POLY_RASTER_COLOR_CONFIG, config.poly[src]);
        src += 1;
        if calculate_cross_product(game) > 0 {
            set_foreground_color(game);
            draw_face(game);
        }
        let left = game.get_u8(at::POLY_CONFIG_NUM_POLYS).wrapping_sub(1);
        game.set_u8(at::POLY_CONFIG_NUM_POLYS, left);
        if left == 0 {
            break;
        }
    }
}

pub fn set_foreground_color(game: &mut Game<'_>) {
    let t = if game.get_u8(at::POLY_WHICH_MODEL) != 0 {
        game.get_u8(at::POLY_CONFIG1) >> 5
    } else {
        0
    };
    let a = ((u32::from(game.get_u16(at::POLY_TMP0)) << (u32::from(t) + 1)) >> 8) as u8;
    set_color_mask(game, a.clamp(1, 7));
}

#[must_use]
pub fn calculate_cross_product(game: &mut Game<'_>) -> i16 {
    let a = i16::from(game.get_u8(at::POLY_XY_COORDS + 3))
        - i16::from(game.get_u8(at::POLY_XY_COORDS + 1));
    let rhs = game
        .get_u8(at::POLY_XY_COORDS + 6)
        .wrapping_sub(game.get_u8(at::POLY_XY_COORDS + 4)) as i8;
    let mut value = (i32::from(a) * i32::from(rhs)) as u16;
    let a = i16::from(game.get_u8(at::POLY_XY_COORDS + 5))
        - i16::from(game.get_u8(at::POLY_XY_COORDS + 3));
    let rhs = game
        .get_u8(at::POLY_XY_COORDS + 4)
        .wrapping_sub(game.get_u8(at::POLY_XY_COORDS + 2)) as i8;
    value = value.wrapping_sub((i32::from(a) * i32::from(rhs)) as u16);
    game.set_u16(at::POLY_TMP0, value);
    value as i16
}

pub fn set_color_mask(game: &mut Game<'_>, color: u8) {
    let value = RASTER_COLORS[usize::from(color)];
    game.set_u16(at::POLY_RASTER_COLOR0, value as u16);
    game.set_u16(at::POLY_RASTER_COLOR1, (value >> 16) as u16);
}

pub fn empty_bitmap_buffer(game: &mut Game<'_>) {
    game.bytes_at_mut(at::POLYHEDRAL_BUFFER, 0x800).fill(0);
}

pub fn draw_face(game: &mut Game<'_>) {
    let mut n = usize::from(game.get_u8(at::POLY_XY_COORDS));
    let mut min_y = game.get_u8(at::POLY_XY_COORDS + n);
    let mut min_idx = n;
    loop {
        n = n.wrapping_sub(2);
        if n == 0 {
            break;
        }
        let y = game.get_u8(at::POLY_XY_COORDS + n);
        if y < min_y {
            min_y = y;
            min_idx = n;
        }
    }
    let row = ((u16::from(min_y & 0x38)) ^ if min_y & 0x20 != 0 { 0x24 } else { 0 }) << 6;
    game.set_u16(
        at::POLY_RASTER_DST_PTR,
        0xe800u16
            .wrapping_add(row)
            .wrapping_add(u16::from(min_y & 7) * 2),
    );
    game.set_u8(at::POLY_CUR_VERTEX_IDX0, min_idx as u8);
    game.set_u8(at::POLY_CUR_VERTEX_IDX1, min_idx as u8);
    game.set_u8(
        at::POLY_TOTAL_NUM_STEPS,
        game.get_u8(at::POLY_XY_COORDS) >> 1,
    );
    let y = game.get_u8(at::POLY_XY_COORDS + min_idx);
    let x = game.get_u8(at::POLY_XY_COORDS + min_idx - 1);
    game.set_u8(at::POLY_Y0_CUR, y);
    game.set_u8(at::POLY_Y1_CUR, y);
    game.set_u8(at::POLY_X0_CUR, x);
    game.set_u8(at::POLY_X1_CUR, x);
    if set_left(game) || set_right(game) {
        return;
    }
    loop {
        fill_line(game);
        let ptr = game.get_u16(at::POLY_RASTER_DST_PTR);
        if ptr as u8 != 0x0e {
            game.set_u16(at::POLY_RASTER_DST_PTR, ptr.wrapping_add(2));
        } else {
            let a = ((ptr >> 8) as u8).wrapping_add(2);
            game.set_u16(
                at::POLY_RASTER_DST_PTR,
                u16::from(a ^ if a & 8 != 0 { 0 } else { 0x19 }) << 8,
            );
        }
        if game.get_u8(at::POLY_Y0_CUR) == game.get_u8(at::POLY_Y0_TRIG) {
            game.set_u8(at::POLY_X0_CUR, game.get_u8(at::POLY_X0_TARGET));
            if set_left(game) {
                return;
            }
        }
        game.set_u8(
            at::POLY_Y0_CUR,
            game.get_u8(at::POLY_Y0_CUR).wrapping_add(1),
        );
        if game.get_u8(at::POLY_Y1_CUR) == game.get_u8(at::POLY_Y1_TRIG) {
            game.set_u8(at::POLY_X1_CUR, game.get_u8(at::POLY_X1_TARGET));
            if set_right(game) {
                return;
            }
        }
        game.set_u8(
            at::POLY_Y1_CUR,
            game.get_u8(at::POLY_Y1_CUR).wrapping_add(1),
        );
        game.set_u16(
            at::POLY_X0_FRAC,
            game.get_u16(at::POLY_X0_FRAC)
                .wrapping_add(game.get_u16(at::POLY_X0_STEP)),
        );
        game.set_u16(
            at::POLY_X1_FRAC,
            game.get_u16(at::POLY_X1_FRAC)
                .wrapping_add(game.get_u16(at::POLY_X1_STEP)),
        );
    }
}

pub fn fill_line(game: &mut Game<'_>) {
    let left = LEFT_SIDE_MASK[usize::from((game.get_u16(at::POLY_X0_FRAC) >> 8) & 7)];
    let right = RIGHT_SIDE_MASK[usize::from((game.get_u16(at::POLY_X1_FRAC) >> 8) & 7)];
    let tmp2 = ((game.get_u16(at::POLY_X0_FRAC) >> 8) & 0x38) as u8;
    game.set_u8(at::POLY_TMP2, tmp2);
    let right_offset = i16::from(((game.get_u16(at::POLY_X1_FRAC) >> 8) & 0x38) as u8);
    let mut ptr = at::POLYHEDRAL_BUFFER
        .numbered(FIRST_PIXEL, game.get_u16(at::POLY_RASTER_DST_PTR))
        + usize::from(right_offset as u16) * 4;
    let delta = right_offset - i16::from(tmp2);
    if delta == 0 {
        let mask = left & right;
        game.set_u16(at::POLY_TMP1, mask);
        masked_write(game, ptr, at::POLY_RASTER_COLOR0, mask);
        masked_write(game, ptr + 16, at::POLY_RASTER_COLOR1, mask);
        return;
    }
    if delta < 0 {
        return;
    }
    let mut n = delta >> 3;
    masked_write(game, ptr, at::POLY_RASTER_COLOR0, right);
    masked_write(game, ptr + 16, at::POLY_RASTER_COLOR1, right);
    ptr = ptr - 32;
    loop {
        n -= 1;
        if n == 0 {
            break;
        }
        game.set_u16(ptr, game.get_u16(at::POLY_RASTER_COLOR0));
        game.set_u16(ptr + 16, game.get_u16(at::POLY_RASTER_COLOR1));
        ptr = ptr - 32;
    }
    masked_write(game, ptr, at::POLY_RASTER_COLOR0, left);
    masked_write(game, ptr + 16, at::POLY_RASTER_COLOR1, left);
    game.set_u16(at::POLY_TMP1, left);
    game.set_u16(at::POLY_RASTER_NUMFULL, 0);
}

fn masked_write(game: &mut Game<'_>, address: Field, color_address: Field, mask: u16) {
    let old = game.get_u16(address);
    let color = game.get_u16(color_address);
    game.set_u16(address, old ^ ((old ^ color) & mask));
}

pub fn set_left(game: &mut Game<'_>) -> bool {
    set_edge(game, true)
}
pub fn set_right(game: &mut Game<'_>) -> bool {
    set_edge(game, false)
}

fn set_edge(game: &mut Game<'_>, left: bool) -> bool {
    let (idx_addr, x_cur_addr, y_cur_addr, x_target_addr, y_trig_addr, frac_addr, step_addr) =
        if left {
            (
                at::POLY_CUR_VERTEX_IDX0,
                at::POLY_X0_CUR,
                at::POLY_Y0_CUR,
                at::POLY_X0_TARGET,
                at::POLY_Y0_TRIG,
                at::POLY_X0_FRAC,
                at::POLY_X0_STEP,
            )
        } else {
            (
                at::POLY_CUR_VERTEX_IDX1,
                at::POLY_X1_CUR,
                at::POLY_Y1_CUR,
                at::POLY_X1_TARGET,
                at::POLY_Y1_TRIG,
                at::POLY_X1_FRAC,
                at::POLY_X1_STEP,
            )
        };
    let i = loop {
        let steps = game.get_u8(at::POLY_TOTAL_NUM_STEPS).wrapping_sub(1);
        game.set_u8(at::POLY_TOTAL_NUM_STEPS, steps);
        if (steps as i8) < 0 {
            return true;
        }
        let mut i = usize::from(game.get_u8(idx_addr));
        if left {
            i = i.wrapping_sub(2);
            if i == 0 {
                i = usize::from(game.get_u8(at::POLY_XY_COORDS));
            }
        } else {
            if i == usize::from(game.get_u8(at::POLY_XY_COORDS)) {
                i = 0;
            }
            i += 2;
        }
        let y = game.get_u8(at::POLY_XY_COORDS + i);
        if y < game.get_u8(y_cur_addr) {
            return true;
        }
        if y != game.get_u8(y_cur_addr) {
            break i;
        }
        game.set_u8(x_cur_addr, game.get_u8(at::POLY_XY_COORDS + i - 1));
        game.set_u8(idx_addr, i as u8);
    };
    game.set_u8(y_trig_addr, game.get_u8(at::POLY_XY_COORDS + i));
    game.set_u8(x_target_addr, game.get_u8(at::POLY_XY_COORDS + i - 1));
    game.set_u8(idx_addr, i as u8);
    let signed_delta = i16::from(game.get_u8(x_target_addr)) - i16::from(game.get_u8(x_cur_addr));
    let magnitude = signed_delta.unsigned_abs();
    let dy = game
        .get_u8(y_trig_addr)
        .wrapping_sub(game.get_u8(y_cur_addr));
    let step = ((magnitude & 0xff) << 8) / u16::from(dy);
    game.set_u16(frac_addr, (u16::from(game.get_u8(x_cur_addr)) << 8) | 0x80);
    game.set_u16(
        step_addr,
        if signed_delta < 0 {
            step.wrapping_neg()
        } else {
            step
        },
    );
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game_state::GameState;

    #[test]
    fn divide_preserves_signed_result_and_scales_large_denominators() {
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        assert_eq!(divide(&mut game, 1000, 10), 100);
        assert_eq!(divide(&mut game, (-1000i16) as u16, 10), (-100i16) as u16);
        assert_eq!(divide(&mut game, 0x7000, 0x0200), 56);
        assert_eq!(game.get_u16(at::POLY_TMP0), 0x0080);
        assert_eq!(game.get_u16(at::POLY_TMP1), 0x1c00);
    }

    #[test]
    fn fill_line_writes_masked_edges_and_full_middle_tile() {
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        game.set_u16(at::POLY_RASTER_DST_PTR, FIRST_PIXEL);
        game.set_u16(at::POLY_X0_FRAC, 1 << 8);
        game.set_u16(at::POLY_X1_FRAC, 18 << 8);
        game.set_u16(at::POLY_RASTER_COLOR0, 0xffff);
        game.set_u16(at::POLY_RASTER_COLOR1, 0x00ff);
        fill_line(&mut game);
        assert_eq!(game.get_u16(at::POLYHEDRAL_BUFFER), 0x7f7f);
        assert_eq!(game.get_u16(at::POLYHEDRAL_BUFFER + 0x20), 0xffff);
        assert_eq!(game.get_u16(at::POLYHEDRAL_BUFFER + 0x40), 0xe0e0);
        assert_eq!(game.get_u16(at::POLYHEDRAL_BUFFER + 0x10), 0x007f);
        assert_eq!(game.get_u16(at::POLYHEDRAL_BUFFER + 0x30), 0x00ff);
        assert_eq!(game.get_u16(at::POLYHEDRAL_BUFFER + 0x50), 0x00e0);
    }

    #[test]
    fn frame_rasterizes_model_zero_and_clears_stale_bitmap_data() {
        let mut bytes = GameState::filled(0xaa);
        let mut game = Game::new(&mut bytes);
        game.set_u8(at::POLY_CONFIG1, 0);
        game.set_u8(at::POLY_WHICH_MODEL, 0);
        game.set_u8(at::POLY_A, 0);
        game.set_u8(at::POLY_B, 0);
        game.set_u8(at::POLY_BASE_X, 64);
        game.set_u8(at::POLY_BASE_Y, 64);
        run_frame(&mut game);
        let signature = game
            .bytes_at(at::POLYHEDRAL_BUFFER, 0x800)
            .iter()
            .fold((0usize, 0u32), |(count, sum), &byte| {
                (count + usize::from(byte != 0), sum + u32::from(byte))
            });
        assert_eq!(signature, (240, 56_648));
        assert!(
            game.bytes_at(at::POLYHEDRAL_BUFFER, 0x800)
                .iter()
                .any(|&byte| byte != 0)
        );
        assert!(game.bytes_at(at::POLYHEDRAL_BUFFER, 0x800).contains(&0));
        assert_eq!(game.get_u8(at::POLY_CONFIG_NUM_POLYS), 0);
        assert_eq!(game.bytes_at(at::POLY_ARR_X, 6), &[64, 64, 64, 44, 64, 84]);
    }
}
