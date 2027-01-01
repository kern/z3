//! Drives a whole frame the way the original schedules it: the game's turn,
//! the turning solids, and the console's end-of-frame work.

use crate::console::console_screen::ConsoleScreen;
use z3_engine::content::assets::RuntimeAssets;
pub use z3_engine::drawing::publish::screen_assets;
use z3_engine::drawing::publish::{PublishError, ScreenAssets, finish_turn};
use z3_engine::drawing::screen::Screen;
use z3_engine::game::Game;
use z3_engine::menus::messaging::MessagingAssets;
use z3_engine::sound::SoundOutput;
use z3_engine::turn::integration::GameServices;
use z3_engine::turn::{Machine, Schedule, Turn};

/// The console as the engine's [`Machine`].
struct Console<'a, LoadTrack> {
    screen: ConsoleScreen<'a>,
    audio: &'a mut crate::console::audio::AudioRuntime,
    load_pcm_track: LoadTrack,
}

impl<LoadTrack> Machine for Console<'_, LoadTrack>
where
    LoadTrack: FnMut(u8) -> Option<crate::console::audio::PcmTrack>,
{
    fn parts(&mut self) -> (&mut dyn Screen, &mut dyn SoundOutput) {
        (&mut self.screen, self.audio)
    }

    fn finish(
        &mut self,
        game: &mut Game<'_>,
        assets: &ScreenAssets<'_>,
        buttons: u16,
    ) -> Result<(), PublishError> {
        let mut sound = crate::console::audio::SoundAdapter {
            runtime: self.audio,
            area: game.area().region as u8,
            entrance: u16::from(game.area().entrance.to_le_bytes()[0]),
            load_pcm_track: &mut self.load_pcm_track,
        };
        finish_turn(game, &mut self.screen, assets, &mut sound, buttons)
    }
}

/// Host-facing native frame entry with the concrete game router installed.
/// Its recorder, feature-patch, scheduler, and audio ordering matches
/// `NativeRuntime::run_core_frame`.
#[allow(clippy::too_many_arguments)]
pub fn run_integrated_core_frame<'assets, 'messages, S, LoadTrack>(
    native: &mut crate::console::runtime::NativeRuntime,
    input: u16,
    screen_assets: ScreenAssets<'assets>,
    intro_song_bank: &'assets [u8],
    overworld_assets: &'assets RuntimeAssets<'assets>,
    messaging_assets: &'messages MessagingAssets<'messages>,
    services: &mut S,
    load_pcm_track: LoadTrack,
) -> Result<bool, crate::console::runtime::ReplayError>
where
    S: GameServices,
    LoadTrack: FnMut(u8) -> Option<crate::console::audio::PcmTrack>,
{
    let (input, replaying) = native.begin_frame(input)?;
    let schedule = Schedule::next(&mut Game::new(&mut native.memory));
    run_turn(
        native,
        input,
        schedule,
        screen_assets,
        intro_song_bank,
        overworld_assets,
        messaging_assets,
        services,
        load_pcm_track,
    );
    native.audio.push_apu_state();
    Ok(replaying)
}

#[allow(clippy::too_many_arguments)]
fn run_turn<'assets, 'messages, S, LoadTrack>(
    native: &mut crate::console::runtime::NativeRuntime,
    input: u16,
    schedule: Schedule,
    screen_assets: ScreenAssets<'assets>,
    first_songs: &'assets [u8],
    assets: &'assets RuntimeAssets<'assets>,
    messaging_assets: &'messages MessagingAssets<'messages>,
    services: &mut S,
    load_pcm_track: LoadTrack,
) where
    S: GameServices,
    LoadTrack: FnMut(u8) -> Option<crate::console::audio::PcmTrack>,
{
    let screen = ConsoleScreen {
        ppu: &mut native.ppu,
        dma: &mut native.dma,
    };
    let machine = Console {
        screen,
        audio: &mut native.audio,
        load_pcm_track,
    };
    let mut turn = Turn {
        save_file: &mut native.sram,
        machine,
        screen_assets,
        first_songs,
        assets,
        messaging_assets,
        enhanced_features0: native.wanted_features,
        services,
    };
    turn.run(&mut Game::new(&mut native.memory), input, schedule);
}

/// Oracle-facing equivalent of C `ZeldaRunFrameInternal`: run exactly the
/// requested scheduler bits without the host recorder's feature patches.
/// This is the correct entrypoint for byte-level differential streams.
#[allow(clippy::too_many_arguments)]
pub fn step_integrated_raw<'assets, 'messages, S, LoadTrack>(
    native: &mut crate::console::runtime::NativeRuntime,
    input: u16,
    run_what: u8,
    screen_assets: ScreenAssets<'assets>,
    intro_song_bank: &'assets [u8],
    overworld_assets: &'assets RuntimeAssets<'assets>,
    messaging_assets: &'messages MessagingAssets<'messages>,
    services: &mut S,
    load_pcm_track: LoadTrack,
) where
    S: GameServices,
    LoadTrack: FnMut(u8) -> Option<crate::console::audio::PcmTrack>,
{
    // C numbers the loops as bits.
    let schedule = Schedule {
        game: run_what & 1 != 0,
        solids: run_what & 2 != 0,
    };
    run_turn(
        native,
        input,
        schedule,
        screen_assets,
        intro_song_bank,
        overworld_assets,
        messaging_assets,
        services,
        load_pcm_track,
    );
}

/// Runner-facing extension that installs the complete Rust module router on a
/// [`NativeRuntime`](crate::console::runtime::NativeRuntime).
pub trait NativeRuntimeIntegratedExt {
    #[allow(clippy::too_many_arguments)]
    fn run_integrated_frame<'assets, 'messages, S, LoadTrack>(
        &mut self,
        input: u16,
        screen_assets: ScreenAssets<'assets>,
        intro_song_bank: &'assets [u8],
        overworld_assets: &'assets RuntimeAssets<'assets>,
        messaging_assets: &'messages MessagingAssets<'messages>,
        services: &mut S,
        load_pcm_track: LoadTrack,
    ) -> Result<bool, crate::console::runtime::ReplayError>
    where
        S: GameServices,
        LoadTrack: FnMut(u8) -> Option<crate::console::audio::PcmTrack>;
}

impl NativeRuntimeIntegratedExt for crate::console::runtime::NativeRuntime {
    fn run_integrated_frame<'assets, 'messages, S, LoadTrack>(
        &mut self,
        input: u16,
        screen_assets: ScreenAssets<'assets>,
        intro_song_bank: &'assets [u8],
        overworld_assets: &'assets RuntimeAssets<'assets>,
        messaging_assets: &'messages MessagingAssets<'messages>,
        services: &mut S,
        load_pcm_track: LoadTrack,
    ) -> Result<bool, crate::console::runtime::ReplayError>
    where
        S: GameServices,
        LoadTrack: FnMut(u8) -> Option<crate::console::audio::PcmTrack>,
    {
        run_integrated_core_frame(
            self,
            input,
            screen_assets,
            intro_song_bank,
            overworld_assets,
            messaging_assets,
            services,
            load_pcm_track,
        )
    }
}
