//! What is to be heard.

use crate::fields::store::stored;

/// Songs and effects that wait to be sent, one for each channel.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Sounds {
    /// The song or the command to send this turn.
    pub song: u8,
    /// The last song that was sent.
    pub playing: u8,
    /// The last song or command that was sent.
    pub last_sent: u8,
    /// What to play after the next door; 255 is no change.
    pub next_song: u8,
    pub ambient: u8,
    pub last_ambient: u8,
    pub effect_a: u8,
    pub effect_b: u8,
    pub latch: u8,
    pub rupee_delay: u8,
    pub song_before_death: u8,
    pub ambient_before_death: u8,
}

stored! { Sounds, "sounds";
    MUSIC_CONTROL: song, u8;
    MUSIC_UNK1: playing, u8;
    LAST_MUSIC_CONTROL: last_sent, u8;
    QUEUED_MUSIC_CONTROL: next_song, u8;
    SOUND_EFFECT_AMBIENT: ambient, u8;
    SOUND_EFFECT_AMBIENT_LAST: last_ambient, u8;
    SOUND_EFFECT_1: effect_a, u8;
    SOUND_EFFECT_2: effect_b, u8;
    SFX_LATCH: latch, u8;
    RUPEE_SFX_SOUND_DELAY: rupee_delay, u8;
    MUSIC_UNK1_DEATH: song_before_death, u8;
    SOUND_EFFECT_AMBIENT_LAST_DEATH: ambient_before_death, u8;
}
