use super::*;
use crate::game_state::GameState;

#[derive(Default)]
struct TestRuntime(Vec<HudRenderOp>);
impl HudRuntime for TestRuntime {
    fn render(&mut self, operation: HudRenderOp, _game: &mut Game<'_>) {
        self.0.push(operation);
    }
    fn display_select_menu(&mut self, _game: &mut Game<'_>) {}
}

#[test]
fn item_selection_skips_missing_items_and_wraps() {
    let mut bytes = GameState::default();
    let mut game = Game::new(&mut bytes);
    let mut runtime = TestRuntime::default();
    game.set_u8(at::LINK_ITEM_BOW + 2, 1);
    game.menu_mut().item = 1;
    let mut hud = Hud {
        game: &mut game,
        runtime: &mut runtime,
    };
    let mut item = 1;
    hud.equip_next(&mut item, true);
    assert_eq!(item, 3);
    hud.equip_previous(&mut item, true);
    assert_eq!(item, 3);
}

/// Three pages, with one tool on the second and one on the third.
struct ThreePages;
const FAR_TOOLS: [u8; 2] = [menu_cell(1, 7), menu_cell(2, 19)];
impl crate::quest::Quest for ThreePages {
    fn name(&self) -> &'static str {
        "three pages"
    }
    fn menu_pages(&self) -> u8 {
        3
    }
    fn menu_tool(&self, _: &GameState, cell: u8) -> Option<crate::quest::MenuTool> {
        FAR_TOOLS.contains(&cell).then_some(crate::quest::MenuTool {
            owned: true,
            icon: [u16::from(cell); 4],
        })
    }
}

#[test]
fn tools_on_later_pages_can_be_reached_drawn_and_used() {
    let quest = crate::quest::ActiveQuest::new(&ThreePages);
    for ordered in [false, true] {
        let mut memory = GameState::filled_for(quest, 0);
        let mut game = Game::new(&mut memory);
        game.pack_mut().bow = 1;
        if ordered {
            for i in 0..20 {
                game.status_mut().order[i] = i as u8 + 1;
            }
        }
        let mut runtime = TestRuntime::default();
        let mut hud = Hud {
            game: &mut game,
            runtime: &mut runtime,
        };
        let mut item = 1;
        let mut visit = |hud: &mut Hud<'_, '_, TestRuntime>, forward| {
            if forward {
                hud.equip_next(&mut item, true);
            } else {
                hud.equip_previous(&mut item, true);
            }
            item
        };
        let [second, third] = FAR_TOOLS;
        let forward = [(); 3].map(|()| visit(&mut hud, true));
        assert_eq!(forward, [second, third, 1]);
        let back = [(); 3].map(|()| visit(&mut hud, false));
        assert_eq!(back, [third, second, 1]);

        hud.game.menu_mut().item = second;
        hud.draw_y_button_items();
        hud.draw_selected_y_button_item();
        assert_eq!(hud.menu_get(ITEM_POSITIONS[7]), u16::from(second));
        assert_eq!(hud.menu_get(ITEM_POSITIONS[0]), EMPTY_ICON[0]);
        hud.update_equipped_item();
        assert_eq!(hud.game.hero().item_in_use, second);
    }
}

#[test]
fn counters_advance_toward_goals_with_original_sfx_cadence() {
    let mut bytes = GameState::default();
    let mut game = Game::new(&mut bytes);
    let mut runtime = TestRuntime::default();
    game.pack_mut().money = 2;
    game.pack_mut().bomb_refill = 1;
    game.pack_mut().arrow_refill = 1;
    let mut hud = Hud {
        game: &mut game,
        runtime: &mut runtime,
    };
    hud.refill_logic();
    assert_eq!(hud.game.pack().shown_money, 1);
    assert_eq!(hud.game.pack().bombs, 1);
    assert_eq!(hud.game.pack().arrows, 1);
    assert_eq!(hud.game.sounds().effect_a, 41);
}

#[test]
fn rebuild_writes_representative_magic_inventory_and_heart_tiles() {
    let mut bytes = GameState::default();
    let mut game = Game::new(&mut bytes);
    let mut runtime = TestRuntime::default();
    game.pack_mut().magic = 8;
    game.pack_mut().max_health = 24;
    game.pack_mut().health = 12;
    game.pack_mut().shown_money = 123;
    game.pack_mut().keys = 0xff;
    let mut hud = Hud {
        game: &mut game,
        runtime: &mut runtime,
    };
    hud.rebuild();
    assert_eq!(hud.tile(hud_xy(3, 4)), 0x3c5f);
    assert_eq!(hud.tile(hud_xy(8, 1)) & 0xff, 0x91);
    assert_eq!(hud.tile(hud_xy(18, 1)), 0x247f);
    assert_ne!(hud.tile(hud_xy(20, 1)), 0x207f);
}

#[test]
fn bottle_menu_and_row_animation_match_c_layout() {
    let mut bytes = GameState::default();
    let mut game = Game::new(&mut bytes);
    let mut runtime = TestRuntime::default();
    game.pack_mut().bottles[0] = 3;
    game.pack_mut().bottles[1] = 6;
    game.pack_mut().bottle = 2;
    game.menu_mut().blink_timer = 0x10;
    game.menu_mut().bottle_row = 17;
    let mut hud = Hud {
        game: &mut game,
        runtime: &mut runtime,
    };

    hud.draw_bottle_menu();
    assert_eq!(hud.menu_get(hud_xy(25, 13)), 0x24d2);
    assert_eq!(hud.menu_get(hud_xy(25, 17)), 0x2855);
    assert_eq!(hud.menu_get(ITEM_POSITIONS[15]), 0x2855);
    hud.expand_bottle_menu();
    assert_eq!(hud.menu_get(hud_xy(21, 28)), 0x28fb);
    assert_eq!(hud.menu_get(hud_xy(21, 29)), 0xa8fb);
    assert_eq!(hud.game.menu().bottle_row, 16);
    assert!(hud.runtime.0.is_empty());
}

#[test]
fn quick_switch_refreshes_only_the_live_item_box() {
    let mut bytes = GameState::default();
    let mut game = Game::new(&mut bytes);
    let mut runtime = TestRuntime::default();
    game.settings_mut().features = FEATURE_SWITCH_LR;
    game.menu_mut().item = 1;
    game.pack_mut().bow = 1;
    game.set_u8(at::LINK_ITEM_BOW + 2, 1);
    game.buttons_mut().pressed_more = JOY_R;
    let mut hud = Hud {
        game: &mut game,
        runtime: &mut runtime,
    };

    hud.handle_item_switch_inputs();

    assert_eq!(hud.game.menu().item, 3);
    assert_eq!(hud.game.hero().item_in_use, 14);
    assert_eq!(hud.tile(hud_xy(6, 1)), 0x24f6);
    assert_eq!(hud.game.sounds().effect_b, 32);
    assert_eq!(hud.game.display().hud_changed, 1);
}

#[test]
fn raw_item_box_lookup_covers_message_only_equipment_entries() {
    assert_eq!(
        Hud::<TestRuntime>::item_box_icon(25, 4),
        [0x288a, 0x2865, 0x2c74, 0x2d39]
    );
    assert_eq!(
        Hud::<TestRuntime>::item_box_icon(26, 3),
        [0x2880, 0x2881, 0x288d, 0x288e]
    );
    assert_eq!(
        Hud::<TestRuntime>::item_box_icon(28, 2),
        [0x2837, 0x2838, 0x2cc3, 0x2cd3]
    );
}
