use std::path::PathBuf;
use z3_verify::console::host::*;

#[test]
fn reference_save_paths_and_save_prohibition_match_c() {
    assert_eq!(
        save_slot_path(
            &z3_game::original_quest::OriginalQuest,
            SaveLoadKind::Load,
            256
        ),
        Some(PathBuf::from("saves/ref/Chapter 1 - Zelda's Rescue.sav"))
    );
    assert_eq!(
        save_slot_path(
            &z3_game::original_quest::OriginalQuest,
            SaveLoadKind::Save,
            256
        ),
        None
    );
    assert_eq!(
        save_slot_path(
            &z3_game::original_quest::OriginalQuest,
            SaveLoadKind::Replay,
            7
        ),
        Some(PathBuf::from("saves/save7.sav"))
    );
}
