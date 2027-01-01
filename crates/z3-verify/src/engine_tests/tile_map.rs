use crate::mapping::OriginalImage;
use z3_engine::game::Game;
use z3_engine::game_state::GameState;
use z3_engine::rooms::tile_map::*;

#[test]
fn edge_and_lower_floor_writes_preserve_the_entire_remaining_image() {
    let mut bytes = GameState::filled(0xa5);
    let mut expected = bytes.to_image();
    let mut game = Game::new(&mut bytes);
    DUNGEON_BG2.write(&mut game, TileWordIndex::new(0x1000), 0x1234);
    DungeonAttributes::write(&mut game, TileWordIndex::new(0x1000), 0x56);
    DungeonAttributes::write_pair(&mut game, TileWordIndex::new(0x1001), 0xbcde);
    OVERWORLD_MAP16.write_at_byte(&mut game, TileByteOffset::new(1), 0x789a);
    expected[0x4000..0x4002].copy_from_slice(&[0x34, 0x12]);
    expected[0x13000] = 0x56;
    expected[0x13001..0x13003].copy_from_slice(&[0xde, 0xbc]);
    expected[0x2001..0x2003].copy_from_slice(&[0x9a, 0x78]);
    assert_eq!(DUNGEON_BG1.read(&game, TileWordIndex::new(0)), 0x1234);
    assert_eq!(
        DungeonAttributes::read_pair(&game, TileWordIndex::new(0x1001)),
        0xbcde
    );
    assert_eq!(game.memory().to_image(), expected);
}
