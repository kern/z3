//! The solid shapes that turn in the intro and at the end.

use crate::fields::store::{Row, stored};

/// A shape of flat faces, and the picture that is drawn of it.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Solid {
    pub is_shown: u8,
    /// Whether the next picture can be drawn.
    pub is_due: u8,
    /// Whether a new picture waits to be shown.
    pub has_changed: u8,
    pub resume_point: u16,
    pub shape: u8,
    pub color_mode: u8,
    pub distance: u8,
    /// How far away the middle is, from the distance.
    pub depth: u16,
    /// How far it has turned, 256 being once around.
    pub turn_a: u8,
    pub turn_b: u8,
    pub x: u8,
    pub y: u8,
    pub corner_count: u8,
    pub faces_left: u8,
    pub corners_source: u16,
    pub faces_source: u16,
    /// The corner that is turned.
    pub corner_x: i8,
    pub corner_y: i8,
    pub corner_z: i8,
    /// Where it is after the turn.
    pub turned_x: u16,
    pub turned_y: u16,
    pub turned_z: u16,
    pub sin_a: i16,
    pub cos_a: i16,
    pub sin_b: i16,
    pub cos_b: i16,
    pub sin_b_sin_a: i16,
    pub cos_b_cos_a: i16,
    pub cos_b_sin_a: i16,
    pub sin_b_cos_a: i16,
    /// Where each corner is in the picture.
    pub xs: [u8; 6],
    pub ys: [u8; 6],
    pub face_corner_count: u8,
    pub face_color: u8,
    /// Twice the number of corners of a face, then x and y of each.
    pub face: [u8; 32],
    pub work: u16,
    pub work_2: u16,
    pub left_column: u8,
    pub color_low: u16,
    pub color_high: u16,
    /// Where the line of the picture is that is filled.
    pub line: u16,
    pub full_columns: u16,
    pub corners_left: u8,
    pub left: Edge,
    pub right: Edge,
    /// Turns are shared between the game and the solids by this.
    pub time: u8,
    /// What is drawn, in the format that is shown.
    pub picture: Row<u16, 0x400>,
}

/// The side of a face that is being filled.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Edge {
    /// The corner it goes to, as its place in the list of the face.
    pub corner: u8,
    pub x: u8,
    pub y: u8,
    pub target_x: u8,
    pub last_y: u8,
    /// Where it is on this line, in 256ths of a dot, and the change per line.
    pub fraction: u16,
    pub step: u16,
}

stored! { Solid, "solid";
    POLYHEDRAL_ACTIVE: is_shown, u8;
    INTRO_DID_RUN_STEP: is_due, u8;
    POLYHEDRAL_CHANGED: has_changed, u8;
    POLYHEDRAL_RESUME_POINT: resume_point, u16;
    POLY_WHICH_MODEL: shape, u8;
    POLY_CONFIG_COLOR_MODE: color_mode, u8;
    POLY_CONFIG1: distance, u8;
    POLY_VAR1: depth, u16;
    POLY_A: turn_a, u8;
    POLY_B: turn_b, u8;
    POLY_BASE_X: x, u8;
    POLY_BASE_Y: y, u8;
    POLY_CONFIG_NUM_VERTEX: corner_count, u8;
    POLY_CONFIG_NUM_POLYS: faces_left, u8;
    POLY_FROMLUT_PTR2: corners_source, u16;
    POLY_FROMLUT_PTR4: faces_source, u16;
    POLY_FROMLUT_X: corner_x, i8;
    POLY_FROMLUT_Y: corner_y, i8;
    POLY_FROMLUT_Z: corner_z, i8;
    POLY_F0: turned_x, u16;
    POLY_F1: turned_y, u16;
    POLY_F2: turned_z, u16;
    POLY_SIN_A: sin_a, i16;
    POLY_COS_A: cos_a, i16;
    POLY_SIN_B: sin_b, i16;
    POLY_COS_B: cos_b, i16;
    POLY_E0: sin_b_sin_a, i16;
    POLY_E1: cos_b_cos_a, i16;
    POLY_E2: cos_b_sin_a, i16;
    POLY_E3: sin_b_cos_a, i16;
    POLY_ARR_X: xs, [u8; 6];
    POLY_ARR_Y: ys, [u8; 6];
    POLY_NUM_VERTEX_IN_POLY: face_corner_count, u8;
    POLY_RASTER_COLOR_CONFIG: face_color, u8;
    POLY_XY_COORDS: face, [u8; 32];
    POLY_TMP0: work, u16;
    POLY_TMP1: work_2, u16;
    POLY_TMP2: left_column, u8;
    POLY_RASTER_COLOR0: color_low, u16;
    POLY_RASTER_COLOR1: color_high, u16;
    POLY_RASTER_DST_PTR: line, u16;
    POLY_RASTER_NUMFULL: full_columns, u16;
    POLY_TOTAL_NUM_STEPS: corners_left, u8;
    POLY_CUR_VERTEX_IDX0: left.corner, u8;
    POLY_X0_CUR: left.x, u8;
    POLY_Y0_CUR: left.y, u8;
    POLY_X0_TARGET: left.target_x, u8;
    POLY_Y0_TRIG: left.last_y, u8;
    POLY_X0_FRAC: left.fraction, u16;
    POLY_X0_STEP: left.step, u16;
    POLY_CUR_VERTEX_IDX1: right.corner, u8;
    POLY_X1_CUR: right.x, u8;
    POLY_Y1_CUR: right.y, u8;
    POLY_X1_TARGET: right.target_x, u8;
    POLY_Y1_TRIG: right.last_y, u8;
    POLY_X1_FRAC: right.fraction, u16;
    POLY_X1_STEP: right.step, u16;
    CRYSTAL_ROTATE_COUNTER: time, u8;
    POLYHEDRAL_BUFFER: picture, [u16; 0x400];
}
