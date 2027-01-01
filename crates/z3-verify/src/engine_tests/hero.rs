use z3_engine::game::Game;

/// Values chosen so that a swapped pair or half shows.
#[test]
fn places_of_the_original_reach_the_right_fields() {
    use crate::mapping::OriginalAccess;
    use z3_engine::game_state::GameState;
    let mut state = GameState::default();
    let mut game = Game::new(&mut state);
    for (address, value) in [(0x20, 0xfffe), (0x22, 0x12cd), (0x24, 0x8000)] {
        game.write_u16(address, value);
    }
    let bytes = [
        (0x2a, 0x78),
        (0x2b, 0x56),
        (0x2f, 6),
        (0x30, 0xfe),
        (0x31, 2),
    ];
    let owned = [
        (0xf359, 4),
        (0xf35a, 3),
        (0xf36c, 160),
        (0xf36d, 152),
        (0xf36e, 128),
    ];
    for (address, value) in bytes.into_iter().chain(owned) {
        game.write_u8(address, value);
    }
    game.write_u8(0x5d, 0xff);
    game.write_u16(0xf360, 999);
    let hero = game.hero();
    assert_eq!((hero.y, hero.x, hero.z), (0xfffe, 0x12cd, 0x8000));
    assert_eq!((hero.fraction_y, hero.fraction_x), (0x78, 0x56));
    assert_eq!((hero.facing, hero.step_y, hero.step_x), (6, -2, 2));
    assert_eq!(hero.action, 0xff);
    let pack = game.pack();
    assert_eq!((pack.sword, pack.shield, pack.money), (4, 3, 999));
    assert_eq!((pack.max_health, pack.health, pack.magic), (160, 152, 128));
}
