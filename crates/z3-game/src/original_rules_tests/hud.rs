use crate::game::Game;
use z3_verify::mapping::OriginalAccess;

const ABILITY_FLAGS: usize = 0xf379;
const FLASH_TIMER: usize = 0x207;
const HUD_CUR_ITEM: usize = 0x202;
const ITEM_POSITIONS: [usize; 20] = [
    hud_xy(4, 7),
    hud_xy(7, 7),
    hud_xy(10, 7),
    hud_xy(13, 7),
    hud_xy(16, 7),
    hud_xy(4, 10),
    hud_xy(7, 10),
    hud_xy(10, 10),
    hud_xy(13, 10),
    hud_xy(16, 10),
    hud_xy(4, 13),
    hud_xy(7, 13),
    hud_xy(10, 13),
    hud_xy(13, 13),
    hud_xy(16, 13),
    hud_xy(4, 16),
    hud_xy(7, 16),
    hud_xy(10, 16),
    hud_xy(13, 16),
    hud_xy(16, 16),
];
const LINK_BOOTS: usize = 0xf355;
const LINK_GLOVES: usize = 0xf354;
const LINK_ITEMS: usize = 0xf340;

fn menu_tile(game: &Game<'_>, index: usize) -> u16 {
    game.read_u16(0x1000 + index * 2)
}

const fn hud_xy(x: usize, y: usize) -> usize {
    x + y * 32
}
use z3_engine::menus::hud::*;

#[derive(Default)]
struct TestRuntime(Vec<HudRenderOp>);
impl HudRuntime for TestRuntime {
    fn render(&mut self, operation: HudRenderOp, _game: &mut Game<'_>) {
        self.0.push(operation);
    }
    fn display_select_menu(&mut self, _game: &mut Game<'_>) {}
}

#[test]
fn pause_menu_renderers_write_tilemap_without_local_runtime_hooks() {
    let mut bytes = crate::new_memory();
    let mut game = Game::new(&mut bytes);
    let mut runtime = TestRuntime::default();
    game.write_u8(LINK_ITEMS, 1);
    game.write_u8(LINK_GLOVES, 2);
    game.write_u8(LINK_BOOTS, 1);
    game.write_u8(ABILITY_FLAGS, 0x88);
    game.write_u8(0xf374, 5);
    game.write_u8(HUD_CUR_ITEM, 1);
    game.write_u8(FLASH_TIMER, 0x10);
    let mut hud = Hud {
        game: &mut game,
        runtime: &mut runtime,
    };

    hud.draw_y_button_items();
    hud.draw_ability_box();
    hud.draw_progress_icons();
    hud.draw_equipment_box();
    hud.draw_selected_y_button_item();

    assert_eq!(menu_tile(hud.game, ITEM_POSITIONS[0]), 0x28ba);
    assert_eq!(menu_tile(hud.game, hud_xy(4, 22)), 0x2cf5);
    assert_eq!(menu_tile(hud.game, hud_xy(25, 14)), 0x252b);
    assert_eq!(menu_tile(hud.game, hud_xy(22, 22)), 0x2479);
    assert_eq!(menu_tile(hud.game, hud_xy(25, 6)), 0x28ba);
    assert!(hud.runtime.0.is_empty());
}
