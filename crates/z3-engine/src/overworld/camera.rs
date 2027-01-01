//! The camera on land.

use super::*;

pub fn handle_map_scroll(game: &mut Game<'_>, assets: &impl OverworldAssets) {
    let transition = game.area().scrolls_towards.to_le_bytes()[0];
    let direction = match transition {
        1 => 1,
        2 => 2,
        4..=6 => 4,
        8..=10 => 8,
        _ => {
            game.scene_mut().step = 0;
            game.edits_mut().set_strip_word(0, 0xffff);
            game.edits_mut().set_strip_word(2, 0xffff);
            game.area_mut().transition = game.area().scrolls_towards;
            return;
        }
    };
    let destination = check_for_newly_loaded_map_area(game, assets, 0, direction);
    at::put_low(
        if matches!(transition, 5 | 6 | 9 | 10) {
            transition & 3
        } else {
            0
        },
        &mut game.area_mut().scrolls_towards,
    );
    game.edits_mut().set_strip_word(destination, 0xffff);
    game.edits_mut().set_strip_word(destination + 2, 0xffff);
    if destination != 0 {
        game.display_mut().pending_picture_job = 3;
    }
    game.area_mut().transition = game.area().scrolls_towards;
}

pub fn camera_boundary_check(
    game: &mut Game<'_>,
    xa: usize,
    ya: usize,
    velocity: i16,
    r8: usize,
) -> i16 {
    let axis = ya >> 1;
    let camera = game.camera_mut();
    let scroll = if xa != 0 {
        &mut camera.back_y
    } else {
        &mut camera.back_x
    };
    if *scroll == camera.bounds_y[axis] {
        game.camera_mut().since_strip[axis] = 0;
        game.camera_mut().since_strip[axis ^ 1] = 0;
        return 0;
    }
    *scroll = scroll.wrapping_add_signed(velocity);
    let (low, high) = if r8 == 0 {
        (&mut camera.follow_y_low, &mut camera.follow_y_high)
    } else {
        (&mut camera.follow_x_low, &mut camera.follow_x_high)
    };
    *high = high.wrapping_add_signed(velocity);
    *low = high.wrapping_add(2);
    let mut moved = game.camera().since_strip[axis].wrapping_add(1);
    if moved.wrapping_sub(0x10) & 0x8000 == 0 {
        moved = moved.wrapping_sub(0x10);
        game.area_mut().scrolls_towards |= [8, 4, 2, 1][axis];
    }
    let since_strip = &mut game.camera_mut().since_strip;
    since_strip[axis] = moved;
    since_strip[axis ^ 1] = moved.wrapping_neg();
    velocity
}

pub(super) fn add_bg1_scroll(
    game: &mut Game<'_>,
    subpixel_address: Field,
    offset_address: Field,
    amount: u32,
) {
    let value =
        u32::from(game.get_u16(subpixel_address)) | (u32::from(game.get_u16(offset_address)) << 16);
    let value = value.wrapping_add(amount);
    game.set_u16(subpixel_address, value as u16);
    game.set_u16(offset_address, (value >> 16) as u16);
}

pub fn operate_camera_scroll(game: &mut Game<'_>) {
    if game.memory().current_land().is_some() {
        crate::overworld::land::follow_hero(game);
        return;
    }
    let z = if game.camera().follows_height != 0 && game.hero().z != 0xffff {
        game.hero().z
    } else {
        0
    };
    let y = game.hero().y.wrapping_sub(z).wrapping_add(12);
    let y_velocity = game.hero().step_y.cast_unsigned();
    if y_velocity != 0 {
        let negative = y_velocity & 0x80 != 0;
        let velocity = if negative { -1 } else { 1 };
        let count = if negative {
            (!y_velocity).wrapping_add(1)
        } else {
            y_velocity
        };
        let mut delta = 0i16;
        for _ in 0..count {
            if negative {
                if y <= game.camera().follow_y_low {
                    delta = delta.wrapping_add(camera_boundary_check(game, 6, 0, velocity, 0));
                }
            } else if y >= game.camera().follow_y_high {
                delta = delta.wrapping_add(camera_boundary_check(game, 6, 2, velocity, 0));
            }
        }
        game.camera_mut().last_step = (delta as u16).to_le_bytes();
        let drift = overlay_look(game).drift_y;
        if drift != Drift::Own && delta != 0 {
            let mut word_delta = delta as u16;
            let subpixel = if drift == Drift::Quarter {
                let value = (word_delta & 3) << 14;
                word_delta >>= 2;
                if word_delta >= 0x3000 {
                    word_delta |= 0xf000;
                }
                value
            } else {
                let value = (word_delta & 1) << 15;
                word_delta >>= 1;
                if word_delta >= 0x7000 {
                    word_delta |= 0xf000;
                }
                value
            };
            add_bg1_scroll(
                game,
                at::FRONT_SCROLL_Y_FRACTION,
                at::FRONT_SCROLL_Y,
                u32::from(subpixel) | (u32::from(word_delta) << 16),
            );
            let screen = game.area().number.to_le_bytes()[0] & 0x7f;
            if game.quest().has_distant_backdrop(screen) {
                game.camera_mut().front_y = game.camera().front_y.clamp(0x600, 0x6c0);
            }
        }
    }

    let x = game.hero().x.wrapping_add(8);
    let x_velocity = game.hero().step_x.cast_unsigned();
    if x_velocity != 0 {
        let negative = x_velocity & 0x80 != 0;
        let velocity = if negative { -1 } else { 1 };
        let count = if negative {
            (!x_velocity).wrapping_add(1)
        } else {
            x_velocity
        };
        let mut delta = 0i16;
        for _ in 0..count {
            if negative {
                if x <= game.camera().follow_x_low {
                    delta = delta.wrapping_add(camera_boundary_check(game, 0, 4, velocity, 4));
                }
            } else if x >= game.camera().follow_x_high {
                delta = delta.wrapping_add(camera_boundary_check(game, 0, 6, velocity, 4));
            }
        }
        note_step_across(game, delta as u16);
        let drift = overlay_look(game).drift_x;
        if drift != Drift::Own && delta != 0 {
            let mut word_delta = delta as u16;
            let subpixel = if drift == Drift::Quarter {
                let value = (word_delta & 3) << 14;
                word_delta >>= 2;
                if word_delta >= 0x3000 {
                    word_delta |= 0xf000;
                }
                value
            } else {
                let value = (word_delta & 1) << 15;
                word_delta >>= 1;
                if word_delta >= 0x7000 {
                    word_delta |= 0xf000;
                }
                value
            };
            add_bg1_scroll(
                game,
                at::FRONT_SCROLL_X_FRACTION,
                at::FRONT_SCROLL_X,
                u32::from(subpixel) | (u32::from(word_delta) << 16),
            );
        }
    }

    if !game
        .quest()
        .has_static_overlay(game.area().number.to_le_bytes()[0])
    {
        match game.area().overlay.to_le_bytes()[0] {
            0x9c => {
                add_bg1_scroll(
                    game,
                    at::FRONT_SCROLL_Y_FRACTION,
                    at::FRONT_SCROLL_Y,
                    0xffff_e000,
                );
                let value = game
                    .camera()
                    .front_y
                    .wrapping_add(game.camera().last_steps());
                game.camera_mut().front_y = value;
                game.camera_mut().front_x = game.camera().back_x;
            }
            0x97 | 0x9d => {
                add_bg1_scroll(
                    game,
                    at::FRONT_SCROLL_Y_FRACTION,
                    at::FRONT_SCROLL_Y,
                    0x2000,
                );
                add_bg1_scroll(
                    game,
                    at::FRONT_SCROLL_X_FRACTION,
                    at::FRONT_SCROLL_X,
                    0x2000,
                );
            }
            _ => {}
        }
    }
    if game.quest().has_fixed_backdrop(game.room().number) {
        game.camera_mut().front_y = game.camera().back_y | 0x100;
        game.camera_mut().front_x = game.camera().back_x;
    }
}

pub fn set_camera_boundaries(game: &mut Game<'_>, big: bool, area: usize) {
    let size = usize::from(big);
    let y_start = game.quest().world_layout().origin_y[area];
    let x_start = game.quest().world_layout().origin_x[area];
    game.camera_mut().bounds_y[0] = y_start;
    game.camera_mut().bounds_y[1] = y_start.wrapping_add([0x11e, 0x31e][size]);
    game.camera_mut().bounds_y[2] = x_start;
    game.camera_mut().bounds_y[3] = x_start.wrapping_add([0x100, 0x300][size]);
    let up_down = game.quest().world_layout().scroll_y[area];
    let left_right = game.quest().world_layout().scroll_x[area];
    game.camera_mut().targets[0] = up_down;
    game.camera_mut().targets[1] = up_down.wrapping_add([0x2e0, 0x4e0][size]);
    game.camera_mut().targets[2] = left_right;
    game.camera_mut().targets[3] = left_right.wrapping_add([0x300, 0x500][size]);
}
