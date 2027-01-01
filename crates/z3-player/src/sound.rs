//! Plays songs and sound effects from recordings.
//!
//! A [`SoundBook`] pairs what the game asks for with recordings of any rate,
//! number of channels and length. Any number of them can sound at once.
//!
//! A quest whose songs are notes gives the [`Mixer`] a [`Synth`] with them. It
//! then plays what the game asks for, and the book only what the quest's own
//! [`Cue`]s do.

use std::collections::{BTreeMap, VecDeque};
use std::sync::Arc;

use z3_engine::drawing::publish::SoundPlayer;
use z3_engine::game::Game;
use z3_engine::sound::cues::Cue;
use z3_engine::sound::{SoundOutput, SoundPort, Soundtrack};
use z3_synth::{Line, Synth};

/// Samples in the precision they were made in.
#[derive(Clone, Debug, PartialEq)]
pub enum Samples {
    /// From -1 to 1.
    Real(Vec<f32>),
    Whole(Vec<i16>),
}

impl Samples {
    #[must_use]
    pub const fn len(&self) -> usize {
        match self {
            Self::Real(samples) => samples.len(),
            Self::Whole(samples) => samples.len(),
        }
    }

    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// A sample from -1 to 1, or silence after the end.
    fn at(&self, index: usize) -> f32 {
        match self {
            Self::Real(samples) => samples.get(index).copied().unwrap_or(0.0),
            Self::Whole(samples) => samples
                .get(index)
                .map_or(0.0, |&value| f32::from(value) / 32_768.0),
        }
    }
}

/// A recording: samples one after the other for each channel.
#[derive(Clone, Debug, PartialEq)]
pub struct Recording {
    pub samples: Samples,
    pub channels: usize,
    pub rate: u32,
    /// Where it goes on after its end, in moments. Without it, it ends.
    pub repeats_from: Option<usize>,
}

impl Recording {
    fn length(&self) -> usize {
        self.samples.len() / self.channels
    }
}

/// The recordings of a quest. What is missing stays silent.
#[derive(Clone, Debug, Default)]
pub struct SoundBook {
    pub songs: BTreeMap<u8, Arc<Recording>>,
    /// Songs of places that have their own under the same numbers, by the
    /// [`bank_id`] of what the game loads there.
    pub banks: BTreeMap<u64, BTreeMap<u8, Arc<Recording>>>,
    /// By the way they are played and their number, without its direction.
    pub effects: BTreeMap<(Channel, u8), Arc<Recording>>,
    /// The quest's own songs and sounds, which it plays with [`Cue`]s.
    pub own: BTreeMap<u64, Arc<Recording>>,
}

/// A short name for the songs that the game loads together.
#[must_use]
pub fn bank_id(contents: &[u8]) -> u64 {
    contents.iter().fold(0xcbf2_9ce4_8422_2325, |id, &byte| {
        (id ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3)
    })
}

/// Effects of the same channel replace each other; others sound together.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Channel {
    Ambient,
    EffectsA,
    EffectsB,
}

impl From<SoundPort> for Channel {
    fn from(port: SoundPort) -> Self {
        match port {
            SoundPort::Ambient => Self::Ambient,
            SoundPort::EffectsA => Self::EffectsA,
            SoundPort::EffectsB => Self::EffectsB,
        }
    }
}

/// What made a voice sound, to end it later.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Source {
    Song,
    Channel(Channel),
    Own(u64),
}

#[derive(Clone, Debug)]
struct Voice {
    recording: Arc<Recording>,
    source: Source,
    /// Moments of the recording played so far.
    position: f64,
    /// Loudness on the left and the right.
    sides: [f32; 2],
}

/// Requests above the last song change the loudness instead.
const FADE_OUT: u8 = 0xf1;
const HALF: u8 = 0xf2;
const FULL: u8 = 0xf3;
/// Loudness gained or lost in a second.
const FADE: f32 = 0.7;

/// What a synthesizer plays, as the mixer's output takes it.
#[derive(Clone, Debug)]
pub struct Notes {
    pub synth: Synth,
    /// Left and right in turn, not taken yet.
    waiting: VecDeque<i16>,
    /// How many sixtieths of a second it has played.
    played: u64,
}

impl Notes {
    #[must_use]
    pub const fn new(synth: Synth) -> Self {
        Self {
            synth,
            waiting: VecDeque::new(),
            played: 0,
        }
    }

    fn next(&mut self, rate: u32) -> [i16; 2] {
        while self.waiting.len() < 2 {
            let end = |parts: u64| parts * u64::from(rate) / 60;
            let moments = (end(self.played + 1) - end(self.played)) as usize;
            self.played += 1;
            let mut samples = vec![0; moments * 2];
            self.synth.play(&mut samples, moments, 2);
            self.waiting.extend(samples);
        }
        [(); 2].map(|()| self.waiting.pop_front().expect("just filled"))
    }

    fn play(&mut self, moment: &mut [f32], rate: u32) {
        let sides = self.next(rate).map(|side| f32::from(side) / 32_768.0);
        match moment {
            [both] => *both += (sides[0] + sides[1]) / 2.0,
            _ => {
                for (index, sample) in moment.iter_mut().enumerate() {
                    *sample += sides[index % 2];
                }
            }
        }
    }
}

/// Recordings in place of a synthesizer's songs, such as an orchestra's.
#[derive(Clone)]
pub struct Replacements {
    /// Which recording a song has in an area and behind an entrance. Zero is
    /// none.
    pub choose: fn(song: u8, area: u8, entrance: u16) -> u8,
    pub load: Arc<dyn Fn(u8) -> Option<Recording> + Send + Sync>,
    pub loudness: f32,
    /// What the last song was replaced with, or zero.
    playing: u8,
}

impl std::fmt::Debug for Replacements {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Replacements, playing {}", self.playing)
    }
}

impl Replacements {
    #[must_use]
    pub fn new(
        choose: fn(u8, u8, u16) -> u8,
        load: impl Fn(u8) -> Option<Recording> + Send + Sync + 'static,
        loudness: f32,
    ) -> Self {
        Self {
            choose,
            load: Arc::new(load),
            loudness,
            playing: 0,
        }
    }

    fn chosen(&self, game: &Game<'_>, song: u8) -> u8 {
        let area = game.area();
        (self.choose)(song, area.region as u8, u16::from(area.entrance as u8))
    }
}

/// How far a replacement has played, to go on from there.
pub(crate) type Progress = (u8, f64, [f32; 2]);

/// Mixes everything that sounds.
#[derive(Clone, Debug, Default)]
pub struct Mixer {
    pub book: SoundBook,
    /// Plays the songs and effects that the game asks for, in place of the book.
    pub notes: Option<Notes>,
    /// Used only with notes.
    pub replacements: Option<Replacements>,
    voices: Vec<Voice>,
    song: Option<Voice>,
    loudness: f32,
    wanted_loudness: f32,
    ambient: u8,
    bank: u64,
}

impl Mixer {
    #[must_use]
    pub fn new(book: SoundBook) -> Self {
        Self {
            book,
            ..Self::default()
        }
    }

    /// Does what the quest asked for in a turn.
    pub fn follow(&mut self, cues: &[Cue]) {
        for &cue in cues {
            match cue {
                Cue::Play { sound, sides } => {
                    let recording = self.book.own.get(&sound).cloned();
                    self.voices.extend(recording.map(|recording| Voice {
                        recording,
                        source: Source::Own(sound),
                        position: 0.0,
                        sides: sides.map(|percent| f32::from(percent) / 100.0),
                    }));
                }
                Cue::Stop { sound } => {
                    let source = Source::Own(sound);
                    self.voices.retain(|voice| voice.source != source);
                }
                Cue::Song(song) => {
                    let song = song.and_then(|song| self.book.own.get(&song));
                    self.start_song(song.cloned());
                }
            }
        }
    }

    fn start_song(&mut self, recording: Option<Arc<Recording>>) {
        self.song = recording.map(|recording| Voice {
            recording,
            source: Source::Song,
            position: 0.0,
            sides: [1.0; 2],
        });
        (self.loudness, self.wanted_loudness) = (1.0, 1.0);
    }

    #[must_use]
    pub fn is_song_playing(&self) -> bool {
        if self.replaced() != 0 {
            return self.song.is_some();
        }
        let notes = self.notes.as_ref();
        self.song.is_some() || notes.is_some_and(|notes| notes.synth.heard(Line::Song) != 0)
    }

    /// Whether no recording sounds or is meant to.
    pub(crate) fn plays_only_notes(&self) -> bool {
        let has_song = self.song.is_some() && self.replaced() == 0;
        self.notes.is_some() && !has_song && self.voices.is_empty()
    }

    fn replaced(&self) -> u8 {
        self.replacements.as_ref().map_or(0, |songs| songs.playing)
    }

    pub(crate) fn progress(&self) -> Progress {
        let position = self.song.as_ref().map_or(f64::MAX, |song| song.position);
        let loudness = [self.loudness, self.wanted_loudness];
        (self.replaced(), position, loudness)
    }

    /// Goes on with a replacement. Without its file there is silence until the
    /// next song.
    pub(crate) fn go_on(&mut self, (number, position, loudness): Progress) {
        self.song = None;
        self.voices.clear();
        let Some(songs) = &mut self.replacements else {
            return;
        };
        songs.playing = number;
        if number == 0 || position == f64::MAX {
            return;
        }
        let recording = (songs.load)(number).map(Arc::new);
        self.start_song(recording);
        if let Some(song) = &mut self.song {
            song.position = position;
        }
        [self.loudness, self.wanted_loudness] = loudness;
    }

    /// Plays a recording in place of a song, if there is one. Returns what to
    /// ask the synthesizer for.
    fn replace(&mut self, game: &Game<'_>, song: u8) -> u8 {
        const SILENCE: u8 = 0xf0;
        let Some(songs) = &mut self.replacements else {
            return song;
        };
        match song {
            FADE_OUT => self.wanted_loudness = 0.0,
            HALF => self.wanted_loudness = 0.25,
            FULL => self.wanted_loudness = 1.0,
            SILENCE.. => {}
            _ => {
                let number = songs.chosen(game, song);
                let found = if number == 0 {
                    None
                } else {
                    (songs.load)(number)
                };
                songs.playing = if found.is_some() { number } else { 0 };
                self.start_song(found.map(Arc::new));
            }
        }
        if self.replaced() == 0 { song } else { SILENCE }
    }

    /// What was asked for until now belongs to one turn.
    pub fn end_turn(&mut self) {
        if let Some(notes) = &mut self.notes {
            notes.synth.end_turn();
        }
    }

    /// Fills a buffer with the next moments, `channels` samples for each.
    ///
    /// # Panics
    /// Panics without channels or a rate.
    pub fn mix(&mut self, output: &mut [f32], channels: usize, rate: u32) {
        assert!(channels > 0 && rate > 0);
        output.fill(0.0);
        let step = FADE / rate as f32;
        let own = self
            .replacements
            .as_ref()
            .map_or(1.0, |songs| songs.loudness);
        for moment in output.chunks_exact_mut(channels) {
            if let Some(notes) = &mut self.notes {
                notes.play(moment, rate);
            }
            self.loudness += (self.wanted_loudness - self.loudness).clamp(-step, step);
            if let Some(song) = &mut self.song
                && !song.play(moment, self.loudness * own, rate)
            {
                self.song = None;
            }
            self.voices
                .retain_mut(|voice| voice.play(moment, 1.0, rate));
        }
    }
}

impl Voice {
    /// Adds one moment. Tells whether there is more.
    fn play(&mut self, moment: &mut [f32], loudness: f32, rate: u32) -> bool {
        let recording = &*self.recording;
        let length = recording.length();
        if self.position >= length as f64 {
            match recording.repeats_from {
                Some(start) if start < length => {
                    self.position -= (length - start) as f64;
                }
                _ => return false,
            }
        }
        let (at, part) = (self.position as usize, self.position.fract() as f32);
        let next = match recording.repeats_from {
            Some(start) if at + 1 == length => start,
            _ => at + 1,
        };
        let outputs = moment.len();
        for (index, sample) in moment.iter_mut().enumerate() {
            let from = index % recording.channels;
            let value = |at: usize| recording.samples.at(at * recording.channels + from);
            let side = match outputs {
                1 => (self.sides[0] + self.sides[1]) / 2.0,
                _ => self.sides[index % 2],
            };
            let value = value(at) + (value(next) - value(at)) * part;
            *sample += value * side * loudness;
        }
        self.position += f64::from(recording.rate) / f64::from(rate);
        true
    }
}

impl SoundOutput for Mixer {
    /// Only remembers which songs are meant; their recordings are in the book.
    fn load_songs(&mut self, bank: &[u8]) {
        self.bank = bank_id(bank);
        if let Some(notes) = &mut self.notes {
            notes.synth.load(bank).expect("a whole bank of songs");
        }
    }

    fn soundtrack(&self) -> Soundtrack {
        let songs = self.replacements.as_ref();
        let songs = songs.filter(|songs| songs.playing != 0);
        Soundtrack {
            recording: songs.map(|songs| z3_engine::sound::Recording {
                playing: songs.playing,
                choose: songs.choose,
            }),
        }
    }
}

impl SoundPlayer for Mixer {
    fn keeps_song(&self, game: &Game<'_>, song: u8, current: u8) -> bool {
        match &self.replacements {
            Some(songs) if songs.playing != 0 => songs.chosen(game, song) == songs.playing,
            _ => song == current,
        }
    }

    fn play_song(&mut self, game: &mut Game<'_>, song: u8) {
        if self.notes.is_some() {
            let song = self.replace(game, song);
            if let Some(notes) = &mut self.notes {
                notes.synth.ask(Line::Song, song);
            }
            return;
        }
        match song {
            FADE_OUT => self.wanted_loudness = 0.0,
            HALF => self.wanted_loudness = 0.5,
            FULL => self.wanted_loudness = 1.0,
            _ => {
                let here = self.book.banks.get(&self.bank);
                let recording = here.and_then(|songs| songs.get(&song));
                let recording = recording.or_else(|| self.book.songs.get(&song)).cloned();
                self.start_song(recording);
            }
        }
    }

    fn ambient_heard(&self) -> u8 {
        match &self.notes {
            Some(notes) => notes.synth.heard(Line::Ambient),
            None => self.ambient,
        }
    }

    /// The upper two bits of an effect say where it comes from.
    fn play(&mut self, port: SoundPort, effect: u8) {
        if let Some(notes) = &mut self.notes {
            let line = match port {
                SoundPort::Ambient => Line::Ambient,
                SoundPort::EffectsA => Line::EffectsA,
                SoundPort::EffectsB => Line::EffectsB,
            };
            notes.synth.ask(line, effect);
            return;
        }
        const RIGHT: u8 = 0x40;
        const LEFT: u8 = 0x80;
        let channel = Channel::from(port);
        let stops_ambient = port == SoundPort::Ambient && effect != self.ambient;
        if port == SoundPort::Ambient {
            self.ambient = effect;
        }
        if effect != 0 || stops_ambient {
            let source = Source::Channel(channel);
            self.voices.retain(|voice| voice.source != source);
        }
        let number = effect & !(LEFT | RIGHT);
        if let Some(recording) = self.book.effects.get(&(channel, number)) {
            const FAR: f32 = 0.35;
            self.voices.push(Voice {
                recording: recording.clone(),
                source: Source::Channel(channel),
                position: 0.0,
                sides: [
                    if effect & RIGHT != 0 { FAR } else { 1.0 },
                    if effect & LEFT != 0 { FAR } else { 1.0 },
                ],
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(value: f32, length: usize, rate: u32, repeats: bool) -> Arc<Recording> {
        Arc::new(Recording {
            samples: Samples::Real(vec![value; length]),
            channels: 1,
            rate,
            repeats_from: repeats.then_some(0),
        })
    }

    #[test]
    fn recordings_of_any_rate_sound_together() {
        let mut book = SoundBook::default();
        book.songs.insert(2, tone(0.25, 10, 8_000, true));
        let effect = (Channel::EffectsA, 5);
        book.effects.insert(effect, tone(0.5, 480, 96_000, false));
        let mut mixer = Mixer::new(book);
        let mut state = z3_engine::game_state::GameState::default();
        mixer.play_song(&mut Game::new(&mut state), 2);
        mixer.play(SoundPort::EffectsA, 5);
        let mut output = [0.0; 480 * 6];
        mixer.mix(&mut output, 6, 48_000);
        // The effect is half as long as the output; the song goes on.
        assert!(output[..239 * 6].iter().all(|&value| value == 0.75));
        assert!(output[240 * 6..].iter().all(|&value| value == 0.25));
        assert!(mixer.is_song_playing());
    }

    #[test]
    fn a_quest_has_as_many_recordings_as_it_likes() {
        const FAR: u64 = 1 << 40;
        let mut book = SoundBook::default();
        for number in 0..1_000 {
            let value = number as f32 / 1_024.0;
            let sound = tone(value, 8, 48_000, true);
            book.own.insert(FAR + number, sound);
        }
        let mut mixer = Mixer::new(book);
        let sounds = (0..1_000).map(|number| Cue::Play {
            sound: FAR + number,
            sides: [100, 50],
        });
        mixer.follow(&sounds.collect::<Vec<_>>());
        let mut output = [0.0; 2];
        mixer.mix(&mut output, 2, 48_000);
        // All of them sound at once.
        let sum = (999.0 * 1_000.0 / 2.0) / 1_024.0;
        assert_eq!(output, [sum, sum / 2.0]);
        let quiet = (0..1_000).map(|number| Cue::Stop {
            sound: FAR + number,
        });
        mixer.follow(&quiet.collect::<Vec<_>>());
        mixer.follow(&[Cue::Song(Some(FAR + 512))]);
        mixer.mix(&mut output, 2, 48_000);
        assert_eq!(output, [0.5; 2]);
        mixer.follow(&[Cue::Song(None)]);
        assert!(!mixer.is_song_playing());
    }

    #[test]
    fn places_have_their_own_songs() {
        let mut book = SoundBook::default();
        book.songs.insert(1, tone(0.25, 4, 48_000, true));
        let indoors = BTreeMap::from([(1, tone(0.5, 4, 48_000, true))]);
        book.banks.insert(bank_id(b"indoors"), indoors);
        let mut mixer = Mixer::new(book);
        let mut state = z3_engine::game_state::GameState::default();
        let mut output = [0.0; 1];
        for (bank, loudness) in [(&b"indoors"[..], 0.5), (b"outdoors", 0.25)] {
            mixer.load_songs(bank);
            mixer.play_song(&mut Game::new(&mut state), 1);
            mixer.mix(&mut output, 1, 48_000);
            assert_eq!(output, [loudness]);
        }
    }

    #[test]
    fn an_ambient_sound_stops_when_asked_for_none() {
        let mut book = SoundBook::default();
        let sound = (Channel::Ambient, 1);
        book.effects.insert(sound, tone(1.0, 4, 48_000, true));
        let mut mixer = Mixer::new(book);
        let mut output = [0.0; 16];
        mixer.play(SoundPort::Ambient, 1);
        mixer.mix(&mut output, 2, 48_000);
        assert_eq!((output[0], mixer.ambient_heard()), (1.0, 1));
        mixer.play(SoundPort::Ambient, 0);
        mixer.mix(&mut output, 2, 48_000);
        assert_eq!(output, [0.0; 16]);
    }
}
