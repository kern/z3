use crate::fields::Field;
use crate::story_state::StoryAccess;
use z3_engine::rooms::dungeon::*;
use z3_verify::mapping::OriginalPlace;

struct EntranceHooks;
impl DungeonHooks for EntranceHooks {
    fn dungeon_entrance(&self, starting_point: bool, index: usize) -> DungeonEntrance {
        assert!(!starting_point);
        assert_eq!(index, 3);
        DungeonEntrance {
            room: 0x123,
            scroll_y: 0x200,
            scroll_x: 0x400,
            player_y: 0x250,
            player_x: 0x450,
            camera_y: 0x88,
            camera_x: 0x99,
            door_settings: 0x55aa,
            relative_coords: [1, 2, 3, 4, 5, 6, 7, 8],
            blockset: 9,
            floor: 4,
            palace: 6,
            doorway_orientation: 2,
            starting_bg: 0x10,
            quadrant1: 0x21,
            quadrant2: 0x12,
            music: 7,
            ..DungeonEntrance::default()
        }
    }
}

#[test]
fn entrance_record_populates_all_packed_room_geometry() {
    let mut bytes = crate::new_memory();
    let mut hooks = EntranceHooks;
    let mut dungeon = Dungeon::new(&mut bytes, &mut hooks);
    dungeon.w8(Field::original(0x10e), 3);
    dungeon.game.story_mut().progress = 1;
    dungeon.dungeon_load_entrance();
    assert_eq!(
        (
            dungeon.r16(Field::original(0xa0)),
            dungeon.r16(Field::original(0x48e))
        ),
        (0x123, 0x123)
    );
    assert_eq!(
        (
            dungeon.r16(Field::original(0xe8)),
            dungeon.r16(Field::original(0xe2))
        ),
        (0x200, 0x400)
    );
    assert_eq!(
        (
            dungeon.r16(Field::original(0x20)),
            dungeon.r16(Field::original(0x22))
        ),
        (0x250, 0x450)
    );
    assert_eq!(
        (
            dungeon.r16(Field::original(0x618)),
            dungeon.r16(Field::original(0x61c))
        ),
        (0x88, 0x99)
    );
    assert_eq!(
        (
            dungeon.r16(Field::original(0x600)),
            dungeon.r16(Field::original(0x606))
        ),
        (0x100, 0x410)
    );
    assert_eq!(
        (
            dungeon.r16(Field::original(0x608)),
            dungeon.r16(Field::original(0x60e))
        ),
        (0x500, 0x800)
    );
    assert_eq!(
        (
            dungeon.r8(Field::original(0xa6)),
            dungeon.r8(Field::original(0xa7))
        ),
        (2, 1)
    );
    assert_eq!(
        (
            dungeon.r8(Field::original(0xa9)),
            dungeon.r8(Field::original(0xaa))
        ),
        (1, 2)
    );
    assert_eq!(dungeon.r8(Field::original(0x132)), 7);
}
