//! Music and sounds, as lists of notes that can be read.

pub mod build;
pub mod take;

/// Everything that the chip for sounds can see.
const MEMORY: usize = 0x1_0000;
/// The parts of the music, each of which replaces the one before in the memory.
const BANKS: [(&str, u32); 3] = [
    ("intro", 0x99_8000),
    ("indoor", 0x9b_8000),
    ("ending", 0x9a_d380),
];
/// The sounds of instruments and how they are played.
const INFO: &str = "music_info.yaml";
const EFFECTS_FILE: &str = "sfx.txt";

fn music_file(bank: &str) -> String {
    format!("sound_{bank}.txt")
}

/// Where the memory has the sounds of instruments, and how they are played.
const SAMPLES: usize = 0x3c00;
const INSTRUMENTS: usize = 0x3d00;
const GATES: usize = 0x3d96;
const VOLUMES: usize = 0x3d9e;
const EFFECT_INSTRUMENTS: usize = 0x3e00;

/// Notes have this bit.
const NOTE: u8 = 0x80;
const KEYS: [&str; 12] = [
    "C-", "C#", "D-", "D#", "E-", "F-", "F#", "G-", "G#", "A-", "A#", "B-",
];
/// The note before goes on.
const HOLD: u8 = 72;
/// Nothing is to be heard.
const REST: u8 = 73;

/// Commands between the notes, and how many numbers come after each.
const COMMANDS: [(&str, usize); 27] = [
    ("Instrument", 1),
    ("Pan", 1),
    ("PanFade", 2),
    ("Vibrato", 3),
    ("VibratoOff", 0),
    ("SongVolume", 1),
    ("SongVolumeFade", 2),
    ("Tempo", 1),
    ("TempoFade", 2),
    ("Transpose", 1),
    ("ChannelTranpose", 1),
    ("Tremolo", 3),
    ("TremoloOff", 0),
    ("Volume", 1),
    ("VolumeFade", 2),
    (CALL, 3),
    ("VibratoFade", 1),
    ("PitchEnvelopeTo", 3),
    ("PitchEnvelopeFrom", 3),
    ("PitchEnvelopeOff", 0),
    ("FineTune", 1),
    ("EchoEnable", 3),
    ("EchoOff", 0),
    ("EchoSetup", 3),
    ("EchoVolumeFade", 3),
    ("PitchSlide", 3),
    ("PercussionDefine", 1),
];
const CALL: &str = "Call";
const FIRST_COMMAND: u8 = 0xe0;

/// Commands in the lists of sounds.
mod effect {
    pub const INSTRUMENT: u8 = 0xe0;
    pub const SLIDE: u8 = 0xf1;
    pub const NOTE_SLIDE: u8 = 0xf9;
    pub const RESTART: u8 = 0xff;
}

fn note_name(note: u8) -> String {
    match note {
        HOLD => "-+-".into(),
        REST => "---".into(),
        _ => format!("{}{}", KEYS[usize::from(note % 12)], note / 12 + 1),
    }
}

fn note(name: &str) -> Option<u8> {
    (0..=REST).find(|note| note_name(*note) == name)
}
