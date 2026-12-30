//! Plays the demo quest and writes one frame as a PPM picture.
//!
//! `cargo run -p z3-demo --example snapshot -- FRAME OUTPUT.ppm`

use std::error::Error;

use z3_demo::{Host, content, new_player, next_buttons, progress, run_frame};
use z3_engine::assets::RuntimeAssets;
use z3_engine::fields as at;

fn main() -> Result<(), Box<dyn Error>> {
    let mut arguments = std::env::args().skip(1);
    let frames: u32 = arguments.next().ok_or("missing frame number")?.parse()?;
    let output = arguments.next().ok_or("missing output path")?;
    let bytes = content();
    let assets = RuntimeAssets::parse(&bytes)?;
    let mut services = Host::new(&assets);
    let mut player = new_player();
    for frame in 0..frames {
        let buttons = next_buttons(&player.state, frame);
        run_frame(&mut player, &mut services, &assets, buttons);
        player.draw();
    }
    let mut picture = b"P6 256 224 255\n".to_vec();
    picture.extend(player.draw().dots.as_flattened());
    std::fs::write(output, picture)?;
    let state = &player.state;
    println!(
        "module {:#x}/{:#x}, room {:#x}, hero at {:#x},{:#x}, {:?}",
        state.get_u8(at::MAIN_MODULE_INDEX),
        state.get_u8(at::SUBMODULE_INDEX),
        state.get_u16(at::DUNGEON_ROOM_INDEX),
        state.get_u16(at::LINK_X_COORD),
        state.get_u16(at::LINK_Y_COORD),
        progress(state)
    );
    for slot in 0..16 {
        if state.get_u8(at::SPRITE_STATE + slot) != 0 {
            let position = |low, high| {
                u16::from_le_bytes([state.get_u8(low + slot), state.get_u8(high + slot)])
            };
            println!(
                "character {:#x} at {:#x},{:#x}",
                state.get_u8(at::SPRITE_TYPE + slot),
                position(at::SPRITE_X_LO, at::SPRITE_X_HI),
                position(at::SPRITE_Y_LO, at::SPRITE_Y_HI)
            );
        }
    }
    Ok(())
}
