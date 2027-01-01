use crate::mapping::OriginalImage;
use z3_engine::drawing::canvas::Canvas;
use z3_engine::drawing::publish::*;
use z3_engine::game::Game;
use z3_engine::game_state::GameState;

fn assets() -> ScreenAssets<'static> {
    static EMPTY: [u8; 0] = [];
    ScreenAssets {
        link_graphics: &EMPTY,
        bg_tilemaps: [&EMPTY; 6],
        light_overworld_tilemap: &EMPTY,
    }
}

#[test]
fn dispatch_character_upload() {
    let mut bytes = GameState::default();
    for i in 0..0x1000 {
        bytes.legacy_write(0x10000 + i, i as u8);
    }
    let mut game = Game::new(&mut bytes);
    game.display_mut().hold_updates = 1;
    let mut screen = Canvas::default();
    dispatch_update(14, &mut game, &mut screen, &assets()).unwrap();
    assert_eq!(screen.pictures[0x2000], 0x0100);
    assert_eq!(screen.pictures[0x27ff], 0xfffe);
    assert_eq!(game.display().hold_updates, 0);
}
