//! Sound-effect latches, distinct from music.
//!
//! These ports retain the C overwrite/first-writer policies and packed pan bits.
//! Constructing a request never queues, clears, or changes game state.

pub mod cues;
pub mod sounds;

use crate::{game::Game, turn::frame_support};

/// What the engine and quests ask of the machine that plays sound.
pub trait SoundOutput {
    /// Makes the songs and instruments of a bank available.
    fn load_songs(&mut self, bank: &[u8]);
    fn soundtrack(&self) -> Soundtrack;
}

/// Which music can be heard. A soundtrack from files may play a different
/// recording of the same song in different places.
#[derive(Clone, Copy, Debug, Default)]
pub struct Soundtrack {
    pub recording: Option<Recording>,
}

#[derive(Clone, Copy, Debug)]
pub struct Recording {
    pub playing: u8,
    /// The recording used for a song in an area and entrance.
    pub choose: fn(song: u8, area: u8, entrance: u16) -> u8,
}

impl Soundtrack {
    #[must_use]
    pub fn is_playing(self, song: u8, current: u8, area: u8, entrance: u16) -> bool {
        self.recording.map_or(song == current, |recording| {
            (recording.choose)(song, area, entrance) == recording.playing
        })
    }
}

/// The names describe the hardware destinations rather than C's off-by-one
/// `Sfx2`/`sound_effect_1` and `Sfx3`/`sound_effect_2` spellings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoundPort {
    Ambient,
    EffectsA,
    EffectsB,
}

impl SoundPort {
    fn latch<'a>(self, game: &'a mut Game<'_>) -> &'a mut u8 {
        let sounds = game.sounds_mut();
        match self {
            Self::Ambient => &mut sounds.ambient,
            Self::EffectsA => &mut sounds.effect_a,
            Self::EffectsB => &mut sounds.effect_b,
        }
    }

    pub fn pending(self, game: &Game<'_>) -> u8 {
        let sounds = game.sounds();
        match self {
            Self::Ambient => sounds.ambient,
            Self::EffectsA => sounds.effect_a,
            Self::EffectsB => sounds.effect_b,
        }
    }

    pub fn overwrite(self, game: &mut Game<'_>, request: SoundRequest) {
        *self.latch(game) = request.raw();
    }

    /// Zero is the idle value, even for a previously requested zero command.
    pub fn queue_if_idle(self, game: &mut Game<'_>, request: SoundRequest) -> bool {
        self.queue_if_idle_with(game, |_| request)
    }

    /// Resolve an emitter only if the port accepts its request. This retains
    /// the original hook evaluation order for first-writer-wins callers.
    pub fn queue_if_idle_with(
        self,
        game: &mut Game<'_>,
        request: impl FnOnce(&Game<'_>) -> SoundRequest,
    ) -> bool {
        if self.pending(game) != 0 {
            return false;
        }
        let request = request(game);
        self.overwrite(game, request);
        true
    }

    pub fn clear(self, game: &mut Game<'_>) {
        self.overwrite(game, SoundRequest::from_raw(0));
    }
}

/// Lossless packed effect/pan byte. IDs are not masked: some legacy commands
/// already contain pan bits, and OR-ing a further pan must preserve those bits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SoundRequest(u8);

impl SoundRequest {
    pub const fn from_raw(value: u8) -> Self {
        Self(value)
    }

    pub const fn with_pan(effect: u8, pan: u8) -> Self {
        Self(effect | pan)
    }

    pub fn at_player(game: &Game<'_>, effect: u8) -> Self {
        Self::with_pan(effect, frame_support::link_calculate_sfx_pan(game))
    }

    pub fn at_world_x(game: &Game<'_>, effect: u8, x: u16) -> Self {
        Self::with_pan(effect, frame_support::calculate_sfx_pan(game, x))
    }

    /// Dungeon tiles use an eight-zone pan table, not the world-coordinate rule.
    pub fn at_tile_x(game: &Game<'_>, effect: u8, x: u8) -> Self {
        Self::with_pan(effect, frame_support::calculate_sfx_pan_arbitrary(game, x))
    }

    pub const fn raw(self) -> u8 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fields as at;
    use crate::game_state::GameState;

    #[test]
    fn ports_keep_first_writer_and_overwrite_policies_separate() {
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        for (port, address) in [
            (SoundPort::Ambient, at::SOUND_EFFECT_AMBIENT),
            (SoundPort::EffectsA, at::SOUND_EFFECT_1),
            (SoundPort::EffectsB, at::SOUND_EFFECT_2),
        ] {
            assert!(port.queue_if_idle(&mut game, SoundRequest::from_raw(0x82)));
            assert!(!port.queue_if_idle(&mut game, SoundRequest::from_raw(0x1c)));
            assert!(!port.queue_if_idle_with(&mut game, |_| panic!("occupied emitter resolved")));
            assert_eq!(game.get_u8(address), 0x82);
            port.overwrite(&mut game, SoundRequest::from_raw(0x1c));
            assert_eq!(port.pending(&game), 0x1c);
            port.clear(&mut game);
            assert!(port.queue_if_idle(&mut game, SoundRequest::from_raw(0)));
            assert!(port.queue_if_idle(&mut game, SoundRequest::from_raw(0xff)));
        }
    }

    #[test]
    fn emitter_coordinates_and_existing_pan_bits_are_preserved() {
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        game.camera_mut().back_x = 0x300;
        game.hero_mut().x = 0x380;
        assert_eq!(SoundRequest::at_player(&game, 0x1c).raw(), 0x1c);
        assert_eq!(SoundRequest::at_world_x(&game, 0x1c, 0x330).raw(), 0x9c);
        assert_eq!(SoundRequest::at_tile_x(&game, 0x1e, 0xe0).raw(), 0x5e);
        for value in 0..=u8::MAX {
            assert_eq!(SoundRequest::from_raw(value).raw(), value);
            assert_eq!(SoundRequest::with_pan(value, 0x80).raw(), value | 0x80);
        }
    }
}
