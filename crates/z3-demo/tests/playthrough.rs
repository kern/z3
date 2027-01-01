//! Plays the whole demo quest on the engine.

use z3_demo::{Chapter, Host, ONLOOKERS, content, new_player, next_buttons, progress, run_frame};
use z3_engine::assets::RuntimeAssets;
use z3_engine::fields as at;
use z3_engine::groups::FILLED_SLOTS;

#[test]
fn a_second_quest_plays_from_start_to_finish() {
    let bytes = content();
    let assets = RuntimeAssets::parse(&bytes).expect("valid compiled assets");
    let mut services = Host::new(&assets);
    let mut player = new_player();

    let mut chapters = vec![(0, progress(&player.state).chapter)];
    let mut message_shown = false;
    let mut lit_pixels = 0;
    for frame in 0..1200 {
        let buttons = next_buttons(&player.state, frame);
        run_frame(&mut player, &mut services, &assets, buttons);
        let chapter = progress(&player.state).chapter;
        if chapters.last().unwrap().1 != chapter {
            chapters.push((frame, chapter));
        }
        message_shown |= player.state.get_u8(at::MAIN_MODULE_INDEX) == 14;
        if message_shown && lit_pixels == 0 {
            let dots = player.draw().dots.iter();
            lit_pixels = dots.filter(|&&dot| dot != [0; 3]).count();
        }
        if progress(&player.state).dark {
            break;
        }
    }

    let order: Vec<_> = chapters.iter().map(|(_, chapter)| *chapter).collect();
    assert_eq!(
        order,
        [Chapter::Searching, Chapter::EmberGiven, Chapter::Finished]
    );
    assert!(message_shown);
    assert!(lit_pixels > 10_000, "the room was never drawn");
    let saved = [0, 1].map(|byte| player.state.get_u8(at::QUEST_PROGRESS + byte));
    assert_eq!(saved, [Chapter::Finished as u8, 1]);
}

#[test]
fn the_lamp_stays_cold_until_the_player_uses_it() {
    const A: u16 = 0x100;
    let bytes = content();
    let assets = RuntimeAssets::parse(&bytes).expect("valid compiled assets");
    let mut services = Host::new(&assets);
    let mut player = new_player();
    for frame in 0..600 {
        // Everything but the tool button.
        let buttons = next_buttons(&player.state, frame) & (0x80 | A);
        run_frame(&mut player, &mut services, &assets, buttons);
    }
    assert_eq!(
        player.state.get_u8(at::MAIN_MODULE_INDEX),
        7,
        "back in the room after the message"
    );
    // Everyone is here, and everyone is drawn: two pictures each.
    let first = (0..16).map(|slot| player.state.sprite(slot).state());
    let mut present = first.filter(|&state| state == 9).count();
    let mut pictures = 0;
    for group in player.state.other_groups() {
        present += (0..16).filter(|&slot| group.state(slot) == 9).count();
        let words = group.picture_words();
        let rows = words[..256].iter().step_by(2).map(|word| word >> 8);
        pictures += rows.filter(|&row| row != 0xf0).count();
    }
    assert_eq!(present, usize::from(ONLOOKERS) + 1);
    assert_eq!(pictures, (present - FILLED_SLOTS) * 2);
    assert_eq!(player.canvas.cels.len() - 1, 1);
    assert_eq!(progress(&player.state).chapter, Chapter::EmberGiven);
    // Start opens the menu, where the ember is the only tool.
    const START: u16 = 0x8;
    run_frame(&mut player, &mut services, &assets, START);
    let mut icons = 0;
    for _ in 0..12 {
        run_frame(&mut player, &mut services, &assets, 0);
        let tiles = player.state.bytes_at(at::TILE_EDITS_LENGTH, 0x800);
        let tiles = tiles.as_chunks::<2>().0;
        icons = icons.max(tiles.iter().filter(|tile| **tile == [0xb0, 0x24]).count());
    }
    assert!(icons >= 1, "the ember is missing from the menu");
    // An entry of the quest's own kind is found by its name.
    assert_eq!(
        assets.file().named("credits"),
        Some(&b"The Lamp Keeper"[..])
    );
}
