//! Runs `z3-engine` in lockstep with the complete legacy game.
//!
//! ```sh
//! # A reference recording (saves/ref), until its tape ends:
//! cargo run --release -p z3-oracle --bin z3-lockstep -- zelda3_assets.dat --chapter 1
//! # Power-on with scripted input (Start pressed around frame 180):
//! cargo run --release -p z3-oracle --bin z3-lockstep -- zelda3_assets.dat --frames 5000
//! ```
//!
//! Exits nonzero at the first divergence, printing the frame, phase and the
//! differing engine fields.

use std::{env, error::Error, fs, process::ExitCode};

use z3_game::assets::RuntimeAssets;
use z3_game::host::{SaveLoadKind, save_slot_path};
use z3_oracle::Lockstep;
use z3_oracle::integrated::IntegratedOracle;

const START: u16 = 1 << 3;

enum Mode {
    Chapter(u16),
    Frames(u64),
}

fn parse_args() -> Result<(String, Mode), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let usage = "usage: z3-lockstep ASSETS (--chapter 1-13 | --frames N)";
    let assets = args.next().ok_or(usage)?;
    let mode = match (args.next().as_deref(), args.next()) {
        (Some("--chapter"), Some(n)) => {
            let chapter: u16 = n.parse()?;
            if !(1..=13).contains(&chapter) {
                return Err(usage.into());
            }
            Mode::Chapter(chapter)
        }
        (Some("--frames"), Some(n)) => Mode::Frames(n.parse()?),
        _ => return Err(usage.into()),
    };
    Ok((assets, mode))
}

fn run() -> Result<ExitCode, Box<dyn Error>> {
    let (assets_path, mode) = parse_args()?;
    let asset_bytes = fs::read(&assets_path)?;
    let assets = RuntimeAssets::parse(&asset_bytes)?;
    let messages = assets.messaging(None);
    let messaging = messages.as_assets();

    let result = match mode {
        Mode::Chapter(chapter) => {
            let path = save_slot_path(SaveLoadKind::Replay, 255 + chapter).ok_or("no path")?;
            let recording = fs::read(&path)?;
            let oracle = IntegratedOracle::from_recording(&assets, &messaging, &recording)?;
            let mut lockstep = Lockstep::new(oracle);
            loop {
                if let Err(divergence) = lockstep.step(0) {
                    break Err(divergence);
                }
                if !lockstep.oracle.replaying {
                    break Ok(lockstep.frames());
                }
            }
        }
        Mode::Frames(frames) => {
            let mut lockstep = Lockstep::new(IntegratedOracle::new(&assets, &messaging));
            lockstep.run((0..frames).map(|frame| {
                if (180..184).contains(&frame) {
                    START
                } else {
                    0
                }
            }))
        }
    };
    match result {
        Ok(frames) => {
            println!("{frames} frames: engine matches the oracle at every phase boundary");
            Ok(ExitCode::SUCCESS)
        }
        Err(divergence) => {
            eprintln!("divergence at {divergence}");
            Ok(ExitCode::FAILURE)
        }
    }
}

fn main() -> ExitCode {
    run().unwrap_or_else(|error| {
        eprintln!("error: {error}");
        ExitCode::from(2)
    })
}
