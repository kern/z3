//! Polyhedral renderer port from `c/src/poly.c`.

use crate::fields::{self as at, Field};
use crate::game::Game;
use crate::solid::{Edge, Solid};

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
    set_shape_pointer(game.solid_mut());
    set_rotation_matrix(game.solid_mut());
    operate_rotation(game.solid_mut());
    draw_polyhedron(game);
}

/// The original signed numerator / unsigned denominator fixed-point helper.
#[must_use]
pub fn divide(solid: &mut Solid, a: u16, b: u16) -> u16 {
    let negative = (a as i16) < 0;
    solid.work_2 = if negative { a.wrapping_neg() } else { a };
    solid.work = b;
    while solid.work >= 256 {
        solid.work >>= 1;
        solid.work_2 >>= 1;
    }
    let q = solid.work_2 / solid.work;
    if negative { q.wrapping_neg() } else { q }
}

pub fn set_shape_pointer(solid: &mut Solid) {
    solid.depth = u16::from(solid.distance).wrapping_mul(2).wrapping_add(0x80);
    solid.work = u16::from(solid.shape).wrapping_mul(2);
    let config = &POLY_CONFIGS[usize::from(solid.shape)];
    solid.corner_count = config.num_vtx;
    solid.faces_left = config.num_poly;
    solid.corners_source = config.vtx_val;
    solid.faces_source = config.polys_val;
}

pub fn set_rotation_matrix(solid: &mut Solid) {
    let a = usize::from(solid.turn_a);
    let b = usize::from(solid.turn_b);
    solid.sin_a = i16::from(POLY_SIN_COS[a]);
    solid.cos_a = i16::from(POLY_SIN_COS[a + 64]);
    solid.sin_b = i16::from(POLY_SIN_COS[b]);
    solid.cos_b = i16::from(POLY_SIN_COS[b + 64]);
    let sin_a = i32::from(solid.sin_a as i8);
    let cos_a = i32::from(solid.cos_a as i8);
    let sin_b = i32::from(solid.sin_b);
    let cos_b = i32::from(solid.cos_b);
    solid.sin_b_sin_a = (((sin_b * sin_a) >> 8) * 4) as i16;
    solid.cos_b_cos_a = (((cos_b * cos_a) >> 8) * 4) as i16;
    solid.cos_b_sin_a = (((cos_b * sin_a) >> 8) * 4) as i16;
    solid.sin_b_cos_a = (((sin_b * cos_a) >> 8) * 4) as i16;
}

pub fn operate_rotation(solid: &mut Solid) {
    let config = &POLY_CONFIGS[usize::from(solid.shape)];
    let mut i = usize::from(solid.corner_count);
    do_loop(&mut i, |i| {
        let vertex = config.vertex[i];
        // The source walks the packed struct backwards and names z/y/x in reverse.
        solid.corner_x = vertex.z;
        solid.corner_y = vertex.y;
        solid.corner_z = vertex.x;
        rotate_point(solid);
        project_point(solid);
        solid.xs[i] = solid.x.wrapping_add(solid.turned_x as u8);
        solid.ys[i] = solid.y.wrapping_sub(solid.turned_y as u8);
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

pub fn rotate_point(solid: &mut Solid) {
    let x = i32::from(solid.corner_x);
    let y = i32::from(solid.corner_y);
    let z = i32::from(solid.corner_z);
    let sin_a = i32::from(solid.sin_a);
    let cos_a = i32::from(solid.cos_a);
    let sin_b = i32::from(solid.sin_b);
    let cos_b = i32::from(solid.cos_b);
    let e0 = i32::from(solid.sin_b_sin_a);
    let e1 = i32::from(solid.cos_b_cos_a);
    let e2 = i32::from(solid.cos_b_sin_a);
    let e3 = i32::from(solid.sin_b_cos_a);
    solid.turned_x = (cos_b * z - sin_b * x) as u16;
    solid.turned_y = (e0 * z + cos_a * y + e2 * x) as u16;
    solid.turned_z =
        (((e3 * z) >> 8) - ((sin_a * y) >> 8) + ((e1 * x) >> 8) + i32::from(solid.depth)) as u16;
}

pub fn project_point(solid: &mut Solid) {
    let f0 = divide(solid, solid.turned_x, solid.turned_z);
    solid.turned_x = f0;
    let f1 = divide(solid, solid.turned_y, solid.turned_z);
    solid.turned_y = f1;
}

pub fn draw_polyhedron(game: &mut Game<'_>) {
    let config = &POLY_CONFIGS[usize::from(game.solid().shape)];
    let mut src = 0;
    loop {
        let count = config.poly[src];
        src += 1;
        game.solid_mut().face_corner_count = count;
        at::put_low(count, &mut game.solid_mut().work);
        game.solid_mut().face[0] = count.wrapping_mul(2);
        let mut i = 1usize;
        loop {
            let j = usize::from(config.poly[src]);
            src += 1;
            game.solid_mut().face[i] = game.solid().xs[j];
            game.solid_mut().face[i + 1] = game.solid().ys[j];
            i += 2;
            let left = game.solid().work.to_le_bytes()[0].wrapping_sub(1);
            at::put_low(left, &mut game.solid_mut().work);
            if left == 0 {
                break;
            }
        }
        game.solid_mut().face_color = config.poly[src];
        src += 1;
        if calculate_cross_product(game.solid_mut()) > 0 {
            set_foreground_color(game.solid_mut());
            draw_face(game);
        }
        let left = game.solid().faces_left.wrapping_sub(1);
        game.solid_mut().faces_left = left;
        if left == 0 {
            break;
        }
    }
}

pub fn set_foreground_color(solid: &mut Solid) {
    let t = if solid.shape != 0 {
        solid.distance >> 5
    } else {
        0
    };
    let a = ((u32::from(solid.work) << (u32::from(t) + 1)) >> 8) as u8;
    set_color_mask(solid, a.clamp(1, 7));
}

#[must_use]
pub fn calculate_cross_product(solid: &mut Solid) -> i16 {
    let a = i16::from(solid.face[3]) - i16::from(solid.face[1]);
    let rhs = solid.face[6].wrapping_sub(solid.face[4]) as i8;
    let mut value = (i32::from(a) * i32::from(rhs)) as u16;
    let a = i16::from(solid.face[5]) - i16::from(solid.face[3]);
    let rhs = solid.face[4].wrapping_sub(solid.face[2]) as i8;
    value = value.wrapping_sub((i32::from(a) * i32::from(rhs)) as u16);
    solid.work = value;
    value as i16
}

pub fn set_color_mask(solid: &mut Solid, color: u8) {
    let value = RASTER_COLORS[usize::from(color)];
    solid.color_low = value as u16;
    solid.color_high = (value >> 16) as u16;
}

pub fn empty_bitmap_buffer(game: &mut Game<'_>) {
    game.bytes_at_mut(at::POLYHEDRAL_BUFFER, 0x800).fill(0);
}

pub fn draw_face(game: &mut Game<'_>) {
    let mut n = usize::from(game.solid().face[0]);
    let mut min_y = game.solid().face[n];
    let mut min_idx = n;
    loop {
        n = n.wrapping_sub(2);
        if n == 0 {
            break;
        }
        let y = game.solid().face[n];
        if y < min_y {
            min_y = y;
            min_idx = n;
        }
    }
    let row = ((u16::from(min_y & 0x38)) ^ if min_y & 0x20 != 0 { 0x24 } else { 0 }) << 6;
    game.solid_mut().line = 0xe800u16
        .wrapping_add(row)
        .wrapping_add(u16::from(min_y & 7) * 2);
    game.solid_mut().left.corner = min_idx as u8;
    game.solid_mut().right.corner = min_idx as u8;
    game.solid_mut().corners_left = game.solid().face[0] >> 1;
    let y = game.solid().face[min_idx];
    let x = game.solid().face[min_idx - 1];
    game.solid_mut().left.y = y;
    game.solid_mut().right.y = y;
    game.solid_mut().left.x = x;
    game.solid_mut().right.x = x;
    if set_left(game.solid_mut()) || set_right(game.solid_mut()) {
        return;
    }
    loop {
        fill_line(game);
        let ptr = game.solid().line;
        if ptr as u8 != 0x0e {
            game.solid_mut().line = ptr.wrapping_add(2);
        } else {
            let a = ((ptr >> 8) as u8).wrapping_add(2);
            game.solid_mut().line = u16::from(a ^ if a & 8 != 0 { 0 } else { 0x19 }) << 8;
        }
        if game.solid().left.y == game.solid().left.last_y {
            game.solid_mut().left.x = game.solid().left.target_x;
            if set_left(game.solid_mut()) {
                return;
            }
        }
        game.solid_mut().left.y = game.solid().left.y.wrapping_add(1);
        if game.solid().right.y == game.solid().right.last_y {
            game.solid_mut().right.x = game.solid().right.target_x;
            if set_right(game.solid_mut()) {
                return;
            }
        }
        game.solid_mut().right.y = game.solid().right.y.wrapping_add(1);
        game.solid_mut().left.fraction = game
            .solid()
            .left
            .fraction
            .wrapping_add(game.solid().left.step);
        game.solid_mut().right.fraction = game
            .solid()
            .right
            .fraction
            .wrapping_add(game.solid().right.step);
    }
}

pub fn fill_line(game: &mut Game<'_>) {
    let (color_low, color_high) = (game.solid().color_low, game.solid().color_high);
    let left = LEFT_SIDE_MASK[usize::from((game.solid().left.fraction >> 8) & 7)];
    let right = RIGHT_SIDE_MASK[usize::from((game.solid().right.fraction >> 8) & 7)];
    let tmp2 = ((game.solid().left.fraction >> 8) & 0x38) as u8;
    game.solid_mut().left_column = tmp2;
    let right_offset = i16::from(((game.solid().right.fraction >> 8) & 0x38) as u8);
    let mut ptr = at::POLYHEDRAL_BUFFER.numbered(FIRST_PIXEL, game.solid().line)
        + usize::from(right_offset as u16) * 4;
    let delta = right_offset - i16::from(tmp2);
    if delta == 0 {
        let mask = left & right;
        game.solid_mut().work_2 = mask;
        masked_write(game, ptr, color_low, mask);
        masked_write(game, ptr + 16, color_high, mask);
        return;
    }
    if delta < 0 {
        return;
    }
    let mut n = delta >> 3;
    masked_write(game, ptr, color_low, right);
    masked_write(game, ptr + 16, color_high, right);
    ptr = ptr - 32;
    loop {
        n -= 1;
        if n == 0 {
            break;
        }
        game.set_u16(ptr, game.solid().color_low);
        game.set_u16(ptr + 16, game.solid().color_high);
        ptr = ptr - 32;
    }
    masked_write(game, ptr, color_low, left);
    masked_write(game, ptr + 16, color_high, left);
    game.solid_mut().work_2 = left;
    game.solid_mut().full_columns = 0;
}

fn masked_write(game: &mut Game<'_>, address: Field, color: u16, mask: u16) {
    let old = game.get_u16(address);
    game.set_u16(address, old ^ ((old ^ color) & mask));
}

/// Both return whether the face is complete.
pub fn set_left(solid: &mut Solid) -> bool {
    let last = solid.face[0];
    solid.left.go_on(
        &solid.face,
        &mut solid.corners_left,
        |corner| match corner.wrapping_sub(2) {
            0 => last,
            before => before,
        },
    )
}

pub fn set_right(solid: &mut Solid) -> bool {
    let last = solid.face[0];
    solid
        .right
        .go_on(&solid.face, &mut solid.corners_left, |corner| {
            if corner == last { 2 } else { corner + 2 }
        })
}

impl Edge {
    /// Turns to the next corner that is further down. Returns whether there
    /// is none.
    fn go_on(&mut self, face: &[u8; 32], corners_left: &mut u8, next: impl Fn(u8) -> u8) -> bool {
        let (x, y) = loop {
            at::count_down(corners_left);
            if corners_left.cast_signed() < 0 {
                return true;
            }
            let corner = next(self.corner);
            let (x, y) = (face[usize::from(corner) - 1], face[usize::from(corner)]);
            if y < self.y {
                return true;
            }
            self.corner = corner;
            if y != self.y {
                break (x, y);
            }
            self.x = x;
        };
        self.target_x = x;
        self.last_y = y;
        let step = (u16::from(x.abs_diff(self.x)) << 8) / u16::from(y - self.y);
        self.fraction = u16::from(self.x) << 8 | 0x80;
        self.step = if x < self.x {
            step.wrapping_neg()
        } else {
            step
        };
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game_state::GameState;

    #[test]
    fn divide_preserves_signed_result_and_scales_large_denominators() {
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        assert_eq!(divide(game.solid_mut(), 1000, 10), 100);
        assert_eq!(
            divide(game.solid_mut(), (-1000i16) as u16, 10),
            (-100i16) as u16
        );
        assert_eq!(divide(game.solid_mut(), 0x7000, 0x0200), 56);
        assert_eq!(game.solid().work, 0x0080);
        assert_eq!(game.solid().work_2, 0x1c00);
    }

    #[test]
    fn fill_line_writes_masked_edges_and_full_middle_tile() {
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        game.solid_mut().line = FIRST_PIXEL;
        game.solid_mut().left.fraction = 1 << 8;
        game.solid_mut().right.fraction = 18 << 8;
        game.solid_mut().color_low = 0xffff;
        game.solid_mut().color_high = 0x00ff;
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
        game.solid_mut().distance = 0;
        game.solid_mut().shape = 0;
        game.solid_mut().turn_a = 0;
        game.solid_mut().turn_b = 0;
        game.solid_mut().x = 64;
        game.solid_mut().y = 64;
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
        assert_eq!(game.solid().faces_left, 0);
        assert_eq!(game.solid().xs, [64, 64, 64, 44, 64, 84]);
    }
}
