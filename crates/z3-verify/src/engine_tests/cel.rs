use crate::mapping::{OriginalImage, OriginalPlace};
use z3_engine::drawing::cel::*;
use z3_engine::fields::{self as at};
use z3_engine::game::Game;
use z3_engine::game_state::GameState;

#[test]
fn effect_wrap_boundaries_publish_globals_only_when_the_local_cursor_wraps() {
    for (sorted, hit_stars, index, result, publishes) in [
        (false, false, 99, 99, false),
        (false, false, 100, 8, true),
        (true, false, 55, 55, false),
        (true, false, 56, 8, true),
        (true, false, 63, 8, true),
        (true, false, 64, 64, false),
        (true, false, 115, 115, false),
        (true, false, 116, 80, true),
        (false, true, 115, 115, false),
        (false, true, 116, 8, true),
        (true, true, 128, 128, false),
    ] {
        let mut bytes = GameState::filled(0xa5);
        let mut game = Game::new(&mut bytes);
        CelPointers {
            entry: 0x9fc,
            extended: 0xa21,
        }
        .publish_entry_first(&mut game);
        let mut expected = game.memory().to_image();
        let layout = EffectCelLayout::from_sort_setting(u8::from(sorted));
        let cursor = CelCursor::from_index(index);
        let actual = if hit_stars {
            layout.wrap_hit_stars_cursor(&mut game, cursor)
        } else {
            layout.wrap_effect_cursor(&mut game, cursor)
        };
        assert_eq!(actual.index(), result);
        if publishes {
            let primary = 0x800 + (result as u16) * 4;
            let extended = 0xa20 + result as u16;
            expected[0x90..0x92].copy_from_slice(&primary.to_le_bytes());
            expected[0x92..0x94].copy_from_slice(&extended.to_le_bytes());
        }
        assert_eq!(game.memory().to_image(), expected);
    }
}

#[test]
fn new_allocation_addresses_do_not_normalize_existing_independent_pointers() {
    assert_eq!(
        CelPointers::for_cursor(CelCursor::from_index(128)),
        CelPointers {
            entry: 0xa00,
            extended: 0xaa0
        }
    );
    for setting in [1, 2, 0xff] {
        assert_eq!(
            EffectCelLayout::from_sort_setting(setting),
            EffectCelLayout::Sorted
        );
    }
    let mut bytes = GameState::filled(0xa5);
    let mut game = Game::new(&mut bytes);
    game.drawing_mut().cursor = 0xfe80;
    assert_eq!(CelPointers::legacy_primary_low_byte(&game), 0x80);
    assert_eq!(CelPointers::load(&game).extended, 0xa5a5);
}

#[test]
fn region_reset_preserves_counters_global_pointers_and_staging_bytes() {
    let mut bytes = GameState::filled(0xa5);
    let mut expected = bytes.to_image();
    let mut game = Game::new(&mut bytes);
    CelAllocator::new(&mut game).reset_region_bases();
    for (index, value) in REGION_INITIAL_BASES.into_iter().enumerate() {
        expected[0xfe0 + index * 2..0xfe2 + index * 2].copy_from_slice(&value.to_le_bytes());
    }
    assert_eq!(game.memory().to_image(), expected);
}

#[test]
fn global_pointer_publication_and_advance_retain_independent_raw_addresses() {
    let mut bytes = GameState::filled(0xa5);
    let mut expected = bytes.to_image();
    let mut game = Game::new(&mut bytes);
    CelPointers {
        entry: 0xfffc,
        extended: 0x1234,
    }
    .publish_entry_first(&mut game);
    CelPointers::advance_entries(&mut game, 1);
    assert_eq!(
        CelPointers::load(&game),
        CelPointers {
            entry: 0,
            extended: 0x1235
        }
    );
    CelPointers {
        entry: 0x900,
        extended: 0xffff,
    }
    .publish_extended_first(&mut game);
    CelPointers::advance_entries(&mut game, 2);
    assert_eq!(CelPointers::current_cursor(&game).index(), 66);
    expected[0x90..0x94].copy_from_slice(&[8, 9, 1, 0]);
    assert_eq!(game.memory().to_image(), expected);
}

#[test]
fn fallback_rotates_from_old_counter_then_wraps_without_changing_region_base() {
    for (index, region) in [
        CelRegion::A,
        CelRegion::B,
        CelRegion::C,
        CelRegion::D,
        CelRegion::E,
        CelRegion::F,
    ]
    .into_iter()
    .enumerate()
    {
        let mut bytes = GameState::filled(0xa5);
        let mut game = Game::new(&mut bytes);
        game.drawing_mut().region_ends[index] = REGION_LIMITS[index];
        game.drawing_mut().region_turns[index] = 0xffff;
        let mut expected = game.memory().to_image();
        let start = REGION_FALLBACKS[index * 8 + 7];
        let result = CelAllocator::new(&mut game).allocate_bytes(region, 0);
        let pointers = CelPointers {
            entry: 0x800 + start,
            extended: 0xa20 + (start >> 2),
        };
        assert_eq!(result.pointers(), pointers);
        assert_eq!(result.legacy_low_byte(), pointers.entry as u8);
        expected[0x90..0x92].copy_from_slice(&pointers.entry.to_le_bytes());
        expected[0x92..0x94].copy_from_slice(&pointers.extended.to_le_bytes());
        expected[0xfec + index * 2..0xfee + index * 2].fill(0);
        assert_eq!(game.memory().to_image(), expected);
        assert_eq!(
            CelRegion::from_legacy_selector((index * 2 + 1) as u8),
            region
        );
    }
}

#[test]
fn cursor_edits_preserve_hidden_bytes_and_the_global_allocation_pointer() {
    let mut bytes = GameState::filled(0xa5);
    let mut expected = bytes.to_image();
    let mut game = Game::new(&mut bytes);
    let cursor = CelCursor::from_index(127);
    cursor.set_tile(&mut game, 0x1234);
    cursor.set_xy(&mut game, 0xff, 0x40);
    cursor.hide(&mut game);
    cursor.set_extended(&mut game, 0xfd);
    let address = at::CEL_BUF + 127 * 4;
    expected[address.address()..(address + 4).address()].copy_from_slice(&[0xff, 0xf0, 0x34, 0x12]);
    expected[(at::BYTEWISE_EXTENDED_CEL + 127).address()] = 0xfd;
    assert_eq!(game.memory().to_image(), expected);
}

#[test]
fn paired_extended_write_retains_last_entry_adjacent_byte_effect() {
    let mut bytes = GameState::filled(0xa5);
    let mut expected = bytes.to_image();
    let mut game = Game::new(&mut bytes);
    CelCursor::from_index(127).set_extended_pair(&mut game, 0x1234);
    expected[(at::BYTEWISE_EXTENDED_CEL + 127).address()] = 0x34;
    expected[(at::BYTEWISE_EXTENDED_CEL + 128).address()] = 0x12;
    assert_eq!(game.memory().to_image(), expected);
}
