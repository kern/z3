//! Entrances, doors and ways out.

use super::*;

#[must_use]
pub fn can_enter_with_tagalong(game: &Game<'_>, entrance: i32) -> bool {
    let follower = game.companion().kind;
    game.quest().follower_may_enter(follower, entrance)
}

pub fn walk_from_exit_facing_down(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    mut handle_moving_animation: impl FnMut(&mut Game<'_>),
) {
    game.hero_mut().last_direction = 4;
    handle_moving_animation(game);
    game.hero_mut().y = game.hero().y.wrapping_add(1);
    let countdown = game.area().transition_timer.wrapping_sub(1);
    game.area_mut().transition_timer = countdown;
    if countdown != 0 {
        return;
    }
    game.scene_mut().step = 0;
    game.hero_mut().y = game.hero().y.wrapping_add(3);
    game.hero_mut().step_y = 3;
    operate_camera_scroll(game);
    if game.area().scrolls_towards.to_le_bytes()[0] != 0 {
        handle_map_scroll(game, assets);
    }
}

pub fn walk_from_exit_facing_up(
    game: &mut Game<'_>,
    mut handle_moving_animation: impl FnMut(&mut Game<'_>),
) {
    handle_moving_animation(game);
    game.hero_mut().y = game.hero().y.wrapping_sub(1);
    let countdown = game.area().transition_timer.wrapping_sub(1);
    game.area_mut().transition_timer = countdown;
    if countdown == 0 {
        game.scene_mut().step = 0;
    }
}

pub fn open_big_door_from_exit(
    game: &mut Game<'_>,
    mut update_map_32x32_conditional: impl FnMut(&mut Game<'_>),
) {
    if game.room().door_step.to_le_bytes()[0] != 3 {
        update_map_32x32_conditional(game);
        return;
    }
    game.area_mut().transition_timer = 36;
    at::put_low(0, &mut game.area_mut().scrolls_towards);
    game.scene_mut().step = game.scene().step.wrapping_add(1);
}

pub fn open_big_door(
    game: &mut Game<'_>,
    mut update_map_32x32_conditional: impl FnMut(&mut Game<'_>),
) {
    if game.room().door_step.to_le_bytes()[0] != 3 {
        update_map_32x32_conditional(game);
        return;
    }
    game.scene_mut().step = 0;
    game.scene_mut().substep = 0;
    at::put_low(0, &mut game.area_mut().scrolls_towards);
}

pub fn check_special_switch_area(game: &mut Game<'_>, assets: &impl OverworldAssets) {
    let map8 = get_map16_of_link_mult8(game, assets)[0] & 0x1ff;
    let screen = game.area().number;
    if let Some(passage) = game.quest().hidden_passage(screen, map8) {
        let direction = passage.direction;
        game.room_mut().number = passage.area;
        at::put_low(direction, &mut game.area_mut().leaves_towards);
        at::put_low(direction, &mut game.area_mut().scrolls_towards);
        game.hero_mut().direction = direction;
        let direction_enum = u16::from(dir_to_enum(direction));
        game.area_mut().transition_direction = direction_enum;
        game.area_mut().transition = direction_enum;
        game.scene_mut().step = 23;
        game.scene_mut().module = 11;
    }
}

pub fn scroll_and_check_for_special_overworld_exit(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
) {
    if game.area().scrolls_towards.to_le_bytes()[0] != 0 {
        handle_map_scroll(game, assets);
    }
    let map8 = get_map16_of_link_mult8(game, assets)[0] & 0x1ff;
    let screen = game.area().number;
    if let Some(direction) = game.quest().hidden_area_exit(screen, map8) {
        game.hero_mut().direction = direction;
        let transition = u16::from(dir_to_enum(direction));
        at::put_low(transition as u8, &mut game.area_mut().transition_direction);
        game.area_mut().transition = transition;
        game.scene_mut().step = 36;
        game.scene_mut().substep = 0;
        at::put_low(0, &mut game.room_mut().number);
    }
}

pub fn use_entrance(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    mut show_text_message: impl FnMut(&mut Game<'_>),
) {
    let x_coord = game.hero().x >> 3;
    let y_coord = game.hero().y.wrapping_add(7);
    let mut position = (y_coord.wrapping_sub(game.area().base_y) & game.area().mask_y)
        .wrapping_mul(8)
        .wrapping_add(x_coord.wrapping_sub(game.area().base_x) & game.area().mask_x);
    let map16 =
        usize::from(OVERWORLD_MAP16.read_at_byte(game, TileByteOffset::new(usize::from(position))));
    let map8 = assets.map16_to_map8();
    let mut map8_offset = map16 * 4;
    if game.hero().facing == 0 {
        let mut tile = map8[map8_offset + 1] & 0x41ff;
        if tile == 0xe9 {
            draw_open_entrance_tiles(game, assets, position);
            return;
        }
        let mut is_big_door = matches!(tile, 0x149 | 0x169);
        if !is_big_door {
            map8_offset = usize::from(
                OVERWORLD_MAP16.read_at_byte(game, TileByteOffset::new(usize::from(position) + 2)),
            ) * 4;
            tile = map8[map8_offset] & 0x41ff;
            if tile == 0x40e9 {
                position = position.wrapping_sub(2);
                draw_open_entrance_tiles(game, assets, position);
                return;
            }
            is_big_door = matches!(tile, 0x4149 | 0x4169);
            if is_big_door {
                position = position.wrapping_sub(2);
            }
        }
        if is_big_door {
            // Cleared even if the door then turns out to be sealed no longer.
            game.room_mut().door_counter = 0;
            if tile & 0x20 == 0 || game.quest().big_doors_are_sealed(game.memory()) {
                setup_big_overworld_door(game, position, tile);
                return;
            }
        }
    }
    if !lookup_in_ow_entrance_tab(map8[map8_offset + 2] & 0x1ff, map8[map8_offset + 3] & 0x1ff) {
        game.room_mut().told_of_big_key = 0;
        return;
    }
    let Some(index) = lookup_in_ow_entrance_tab2(game, assets, position) else {
        return;
    };
    let entrance = assets.entrance_ids()[index];
    let blocked = game.companion().was_left == 0
        && (game.hero().receive_pose == 1
            || !can_enter_with_tagalong(game, i32::from(entrance) - 1));
    if blocked {
        if game.room().told_of_big_key == 0 {
            game.room_mut().told_of_big_key = 1;
            let message = game
                .quest()
                .system_message(crate::quest::SystemMessage::FollowerCannotEnter);
            game.dialogue_mut().number = message;
            show_text_message(game);
        }
    } else {
        at::put_low(entrance, &mut game.area_mut().entrance);
        game.hero_mut().recoil = 0;
        game.hero_mut().knocked_back_for = 0;
        game.scene_mut().module = 15;
        game.scene_mut().interrupted = 6;
        game.scene_mut().step = 0;
        game.scene_mut().substep = 0;
    }
}

pub(super) fn draw_open_entrance_tiles(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    position: u16,
) {
    draw_map16_persist(game, assets, position, 0xda4);
    draw_map16_persist(game, assets, position.wrapping_add(2), 0xda6);
    game.sounds_mut().effect_b = 21;
    game.display_mut().pending_map_stripes = 1;
}

pub(super) fn setup_big_overworld_door(game: &mut Game<'_>, position: u16, tile: u16) {
    game.room_mut().door_counter = 0;
    if tile & 0x20 != 0 {
        game.room_mut().door_counter = 24;
    }
    game.area_mut().changed_place = position.wrapping_sub(0x80);
    game.sounds_mut().effect_b = 21;
    game.scene_mut().substep = 0;
    at::put_low(0, &mut game.room_mut().door_step);
    game.scene_mut().step = 12;
}

pub fn get_pit_destination(game: &mut Game<'_>, assets: &impl OverworldAssets) {
    let x = game.hero().x & !7;
    let y = game.hero().y & !7;
    let row = y.wrapping_sub(game.area().base_y) & game.area().mask_y;
    let position = row
        .wrapping_shl(3)
        .wrapping_add((x >> 3).wrapping_sub(game.area().base_x) & game.area().mask_x);
    let area = game.area().region;
    let destination = (0..19).rev().find_map(|index| {
        (assets.fall_hole_positions()[index] == position && assets.fall_hole_areas()[index] == area)
            .then_some(assets.fall_hole_entrances()[index])
    });
    if let Some(entrance) = destination {
        game.area_mut().entrance = u16::from(entrance);
    } else {
        game.world_state_mut().world = 0;
        let entrance = game.quest().entrance_below_unlisted_holes();
        game.area_mut().entrance = u16::from(entrance);
    }
}
pub fn module09_09_open_big_door_from_exiting(game: &mut Game<'_>, assets: &impl OverworldAssets) {
    open_big_door_from_exit(game, |game| {
        update_map_32x32_conditional(game, |game| update_map_32x32(game, assets));
    });
}
pub fn module09_0a_walk_from_exiting_facing_down(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    animate: impl FnMut(&mut Game<'_>),
) {
    walk_from_exit_facing_down(game, assets, animate);
}
pub fn module09_0b_walk_from_exiting_facing_up(
    game: &mut Game<'_>,
    animate: impl FnMut(&mut Game<'_>),
) {
    walk_from_exit_facing_up(game, animate);
}
