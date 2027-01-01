//! The original adventure as one of the program's quests.

use std::fs;
use std::path::Path;
use std::sync::OnceLock;

use z3_engine::screen::Margins;
use z3_game::ORIGINAL;
use z3_game::scenes::OriginalScenes;
use z3_kit::files::find_assets;
use z3_play::sound::Notes;
use z3_quests::shelf::{Entry, Keeps, Session, run};
use z3_synth::Synth;

/// The file extracted from the player's own copy of the game.
static CONTENT: OnceLock<Vec<u8>> = OnceLock::new();

/// Where the older program `z3` keeps the saved games.
const OLDER_SAVES: &str = "saves/sram.dat";

pub const ENTRY: Entry = Entry {
    name: "original",
    title: "A Link to the Past",
    about: "The original adventure",
    quest: ORIGINAL,
    content: || CONTENT.get().cloned().unwrap_or_default(),
    autopilot: |_, _| 0,
    is_won: |_| false,
    keeps: Keeps::WholeFile,
    run: run::<OriginalScenes>,
};

/// Looks for the extracted file. Without it, the adventure is not offered.
pub fn find(asked: Option<&Path>, saves: &Path) -> bool {
    let found = asked.map(Path::to_owned).or_else(|| find_assets(saves));
    let content = found.and_then(|path| fs::read(path).ok());
    content.is_some_and(|content| CONTENT.set(content).is_ok())
}

/// The adventure's songs are notes, which it brings with it.
pub fn session(margins: Margins) -> Session {
    let mut session = Session::new(ENTRY, margins);
    session.player.mixer.notes = Some(Notes::new(Synth::new()));
    session
}

/// What the older program saved, if this is the folder it ran in.
pub fn older_saves() -> Option<Vec<u8>> {
    fs::read(OLDER_SAVES).ok()
}
