//! Plays the demo quest and writes one frame as a PPM picture.
//!
//! `cargo run -p z3-quests --example snapshot -- FRAME OUTPUT.ppm`

use std::error::Error;

use z3_engine::content::assets::RuntimeAssets;
use z3_engine::fields as at;
use z3_quests::lamp::{Host, content, new_player, next_buttons, progress, run_frame};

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
        state.scene().module,
        state.scene().step,
        state.room().number,
        state.hero().x,
        state.hero().y,
        progress(state)
    );
    for slot in 0..16 {
        if state.sprite(slot).state() != 0 {
            let position = |low, high| {
                u16::from_le_bytes([state.get_u8(low + slot), state.get_u8(high + slot)])
            };
            println!(
                "character {:#x} at {:#x},{:#x}",
                state.sprite(slot).kind(),
                position(at::SPRITE_X_LO, at::SPRITE_X_HI),
                position(at::SPRITE_Y_LO, at::SPRITE_Y_HI)
            );
        }
    }
    Ok(())
}
