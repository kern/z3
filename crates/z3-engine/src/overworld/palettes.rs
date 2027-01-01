//! Colors of the land.

use super::*;

#[must_use]
pub fn get_background_palette(assets: &impl OverworldAssets, index: usize) -> u8 {
    assets.background_palettes()[index]
}

#[must_use]
pub fn get_overworld_sprite_ptr<'a>(
    game: &Game<'_>,
    assets: &'a impl OverworldAssets,
    area: usize,
) -> &'a [u8] {
    let bank = game.quest().overworld_sprite_stage(game.memory());
    let offset = usize::from(assets.sprite_offsets()[area + bank * 144]);
    &assets.sprites()[offset..]
}

#[must_use]
pub fn get_overworld_bg_palette(assets: &impl OverworldAssets, index: usize) -> u8 {
    assets.background_palettes()[index]
}

pub fn set_fixed_color_and_scroll(game: &mut Game<'_>) {
    let screen = game.area().number;
    let look = game.quest().screen_look(screen, game.room().number);
    game.display_mut().blend_layers = u8::from(look.backdrop_on_sub_screen);
    game.colors_mut().set(0, look.backdrop);
    game.colors_mut().set(32, look.backdrop);
    game.display_mut().tint_red = 0x20;
    game.display_mut().tint_green = 0x40;
    game.display_mut().tint_blue = 0x80;
    match look.haze {
        Haze::None | Haze::Rain => {
            if look.haze == Haze::Rain {
                game.display_mut().blend_layers = 1;
            }
            game.display_mut().colors_changed = game.display().colors_changed.wrapping_add(1);
            return;
        }
        Haze::Color([red, green, blue]) => {
            game.display_mut().tint_red = red;
            game.display_mut().tint_green = green;
            game.display_mut().tint_blue = blue;
        }
        Haze::Layer => {}
    }
    if game.scene().step != 4 {
        game.camera_mut().front_y = game.camera().back_y;
        game.camera_mut().front_x = game.camera().back_x;
        if game.quest().has_distant_backdrop(screen as u8) {
            let delta = (game.camera().back_x.wrapping_sub(0x778) as i16) >> 1;
            game.camera_mut().front_x = game.camera().back_x.wrapping_sub(delta as u16);
            let vertical = game.camera().front_y;
            if vertical >= 0x6c0 {
                let adjusted = vertical.wrapping_sub(0x600) & 0x3ff;
                game.camera_mut().front_y = if adjusted < 0x180 {
                    adjusted >> 1 | 0x600
                } else {
                    0x6c0
                };
            } else {
                game.camera_mut().front_y = (vertical & 0xff) >> 1 | 0x600;
            }
        }
    } else if game.quest().has_distant_backdrop(screen as u8) {
        let horizontal = if game.area().leaves_towards.to_le_bytes()[0] != 8 {
            0x838
        } else {
            game.camera().back_x
        };
        game.camera_mut().front_x = horizontal;
        game.camera_mut().front_y = 0x6c0;
    }
    game.display_mut().blend_layers = 1;
    game.display_mut().colors_changed = game.display().colors_changed.wrapping_add(1);
}

pub fn highland_palette_animation(game: &mut Game<'_>) {
    if game.area().special_entrance != 0 {
        return;
    }
    let screen = game.area().number.to_le_bytes()[0];
    let Some(embers) = game.quest().embers(game.memory(), screen) else {
        return;
    };
    let colors = game.quest().ember_colors();
    let frame = game.scene().frame;
    if matches!(frame, 5 | 44 | 90) {
        for index in 1..8 {
            for base in [0x30usize, 0x38, 0x48, 0x70, 0x78] {
                let value = game.colors().goal[base + index];
                game.colors_mut().shown[base + index] = value;
            }
        }
    } else if matches!(frame, 3 | 36 | 88) {
        if frame == 36 {
            game.sounds_mut().effect_a = 54;
        }
        for index in 1..8 {
            for (group, base) in [0x30usize, 0x38, 0x48, 0x70, 0x78].into_iter().enumerate() {
                game.colors_mut().shown[base + index] = colors.flash[group * 7 + index - 1];
            }
        }
    }
    game.display_mut().colors_changed = game.display().colors_changed.wrapping_add(1);
    let offset = match embers {
        Embers::Out => return,
        Embers::Pulsing => usize::from(frame & 0x0c) * 2,
        Embers::Steady => 32,
    };
    for index in 0..8 {
        game.colors_mut().shown[0x68 + index] = colors.glow[offset + index];
    }
}
