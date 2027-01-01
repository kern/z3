use crate::mapping::{OriginalAccess, OriginalImage};
use z3_engine::game::Game;
use z3_engine::game_state::GameState;

#[test]
fn short_array_aliases_and_raw_patches_are_immediately_visible() {
    let mut bytes = GameState::filled(0xa5);
    let mut game = Game::new(&mut bytes);
    game.ancilla_mut(9).set_state_k(0x34);
    assert_eq!(game.ancilla(4).state_l(), 0x34);
    game.write_u8(0x385 + 4, 0x56);
    assert_eq!(game.ancilla(9).state_k(), 0x56);
    game.ancilla_mut(5).set_state_a(0x78);
    assert_eq!(game.ancilla(0).state_b(), 0x78);
    game.ancilla_mut(4).set_carried_player_y(0xabcd);
    assert_eq!(game.ancilla(4).state_a(), 0xcd);
    assert_eq!(game.ancilla(0).state_b(), 0xab);
    assert_eq!(game.ancilla(4).carried_player_y(), 0xabcd);
}

#[test]
fn writes_retain_inactive_slots_and_all_neighboring_bytes() {
    let mut bytes = GameState::filled(0xa5);
    let mut expected = bytes.to_image();
    let mut game = Game::new(&mut bytes);
    for slot in [0, 9] {
        game.ancilla_mut(slot).set_kind(0);
        game.ancilla_mut(slot).set_timer(0xff);
        game.ancilla_mut(slot).set_x_velocity(0x80);
        expected[0xc4a + slot] = 0;
        expected[0xc68 + slot] = 0xff;
        expected[0xc2c + slot] = 0x80;
    }
    assert_eq!(game.memory().to_image(), expected);
}
