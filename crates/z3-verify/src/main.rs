//! Compares the Rust version with the C version, one part at a time.
//!
//! `scripts/test-parity.sh` runs all of it. `verify` on its own lists the parts.

use std::error::Error;
use std::process::ExitCode;

type Outcome = Result<(), Box<dyn Error>>;

macro_rules! checks {
    ($($name:literal $module:ident $what:literal;)*) => {
        mod checks {
            $(pub mod $module;)*
        }

        /// What each part is called and compares.
        const CHECKS: &[(&str, &str)] = &[$(($name, $what),)*];

        fn run(name: &str, arguments: &[String]) -> Option<Outcome> {
            match name {
                $($name => Some(checks::$module::main(arguments).map_err(Into::into)),)*
                _ => None,
            }
        }
    };
}

checks! {
    "recordings" recordings "all 13 recordings: picture, sound, memory and saved states";
    "rules" rules "every rule of the original quest";
    "scenes" scenes "characters, effects, rooms and lands from random moments";
    "features" features "the optional improvements";
    "integrated-frame" integrated_frame "whole turns from the start or from a saved state";
    "full-replay" full_replay "one recording, with C playing beside it";
    "recording-file" recording_file "files of recordings and saved states";
    "runtime-snapshots" runtime_snapshots "snapshots of a running game";
    "oracle" oracle "C with itself: two runs must be the same";
    "ancilla-oam" ancilla_oam "places of effects in the list of pictures";
    "garnish" garnish "small effects";
    "hud" hud "the panel";
    "misc" misc "random numbers and panning";
    "oam-allocator" oam_allocator "how the list of pictures is shared out";
    "overlord" overlord "helpers of the controllers of rooms";
    "overlord-state" overlord_state "controllers of rooms";
    "overworld-decompress" overworld_decompress "unpacking and scrolling lands";
    "player-oam" player_oam "helpers for the hero's pictures";
    "player-oam-main" player_oam_main "the hero's pictures";
    "poly" poly "the turning solids";
    "positions" positions "movement";
    "select-file" select_file "repairing a save file";
    "sprite-state" sprite_state "the state of characters";
    "stripes" stripes "packed writes to maps";
    "tagalong" tagalong "companions";
    "tile-detect" tile_detect "what each tile does to the hero";
    "tile-maps" tile_maps "maps of rooms";
    "cpu" cpu "the main processor";
    "spc" spc "the sound processor";
    "spc-player" spc_player "the player of songs";
    "export-sounds" export_sounds "every song and effect, and writes them to files on request";
    "inspect-rom" inspect_rom "says what a ROM is";
}

fn main() -> Result<ExitCode, Box<dyn Error>> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let chosen = arguments.split_first();
    if let Some(outcome) = chosen.and_then(|(name, rest)| run(name, rest)) {
        return outcome.map(|()| ExitCode::SUCCESS);
    }
    eprintln!("usage: verify PART [ARGUMENTS]\n\nParts, and what each compares with C:");
    for (name, what) in CHECKS {
        eprintln!("  {name:<21} {what}");
    }
    Ok(ExitCode::from(2))
}
