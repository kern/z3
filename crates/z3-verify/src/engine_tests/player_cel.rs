use crate::mapping::{OriginalImage, OriginalPlace};
use z3_engine::fields as at;
use z3_engine::game::Game;
use z3_engine::game_state::GameState;
use z3_engine::hero::player_cel::*;

#[test]
fn sparkle_at_last_entry_returns_one_past_without_advancing_global_pointer() {
    let mut bytes = GameState::filled(0xa5);
    let mut game = Game::new(&mut bytes);
    game.hero_mut().action = 0;
    game.hero_mut().gait = 0;
    game.pack_mut().sword = 2;
    game.hero_mut().tool_buttons = 0x80;
    game.hero_mut().sword_step = 2;
    game.hero_mut().facing = 0;
    game.hero_mut().x = 0x1f8;
    game.camera_mut().back_x = 0;
    game.drawing_mut().priority = 0x2000;
    game.hero_mut().palette_bits = 0xe00;
    let mut expected = game.memory().to_image();
    assert_eq!(
        calculate_sword_sparkle_position(&mut game, 127, 0xf8, 0x40),
        128
    );
    expected[0x44] = (-5i8) as u8;
    expected[0x45] = 15;
    expected[0x3fa..0x3fc].fill(0);
    expected[0x9fc..0xa00].copy_from_slice(&[7, 0x3b, 0x3e, 0x6a]);
    expected[(at::BYTEWISE_EXTENDED_CEL + 127).address()] = 0;
    assert_eq!(game.memory().to_image(), expected);
}

#[test]
fn blink_visibility_retains_shadow_and_all_unrelated_bytes_in_both_modes() {
    struct VisualHooks(u32);
    impl PlayerCelHooks for VisualHooks {
        fn enhanced_features0(&self) -> u32 {
            self.0
        }
    }
    for features in [0, z3_engine::features::FEATURE_WIDESCREEN_VISUAL_FIXES] {
        let mut bytes = GameState::filled(0xa5);
        let mut game = Game::new(&mut bytes);
        game.hero_mut().in_doorway = 0;
        game.scene_mut().step = 0;
        game.hero_mut().blinks_for = 7;
        game.hero_mut().hidden = 0;
        game.hero_mut().wears_cape = 0;
        game.drawing_mut().hero_start = 0x190;
        let mut expected = game.memory().to_image();
        expected[0x31f] = 6;
        for index in 100..112 {
            if features != 0 {
                if index < 110 {
                    expected[(at::CEL_BUF + index * 4 + 1).address()] = 0xf0;
                }
            } else {
                expected[(at::BYTEWISE_EXTENDED_CEL + index).address()] = u8::from(index < 110);
            }
        }
        apply_visibility(&mut game, &VisualHooks(features), false, 2);
        assert_eq!(game.memory().to_image(), expected);
    }
}
