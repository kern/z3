//! Shows what the game prepared: at the end of each turn its pictures, maps,
//! colors and view go to the [`Screen`], and its songs and effects are played.

use crate::assets::RuntimeAssets;
use crate::fields::{self as at, Field};
use crate::game::Game;
use crate::screen::{Screen, View};
use crate::sound::SoundPort;
use crate::transfers::{
    PacketStream, PictureAddress, ScrollStream, StripeStream, Transfer, TransferBounds,
    TransferLayout,
};
use core::fmt;

/// Decompressed pictures. Animation picks what to show by a stored position here.
const GRAPHICS: Field = at::ANIMATED_PICTURES;
/// The number that stored cursors have for its first byte.
const FIRST_PICTURE: u16 = 0x8000;

const MAP_TARGETS: [u8; 35] = [
    0, 0, 4, 8, 12, 8, 12, 0, 4, 0, 8, 4, 12, 4, 12, 0, 8, 16, 20, 24, 28, 24, 28, 16, 20, 16, 24,
    20, 28, 20, 28, 16, 24, 96, 104,
];

pub struct ScreenAssets<'a> {
    pub link_graphics: &'a [u8],
    pub bg_tilemaps: [&'a [u8]; 6],
    pub light_overworld_tilemap: &'a [u8],
}

/// The uploads that come straight from the asset file.
#[must_use]
pub fn screen_assets<'a>(assets: &'a RuntimeAssets<'_>) -> ScreenAssets<'a> {
    ScreenAssets {
        link_graphics: assets.bytes(57),
        bg_tilemaps: [99, 100, 101, 102, 103, 104].map(|index| assets.bytes(index)),
        light_overworld_tilemap: assets.bytes(67),
    }
}

/// What plays the songs and sound effects the game asks for.
pub trait SoundPlayer {
    /// Whether a requested song is the current one, which then goes on.
    fn keeps_song(&self, song: u8, current: u8) -> bool {
        song == current
    }
    fn play_song(&mut self, game: &mut Game<'_>, song: u8);
    /// The last ambient sound that the player has started.
    fn ambient_heard(&self) -> u8;
    /// Plays an effect. Zero is none, and ends an ambient sound.
    fn play(&mut self, port: SoundPort, effect: u8);
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PublishError {
    InvalidJob(u8),
    InvalidBackgroundSource(u8),
    InvalidTarget(usize),
    TruncatedData,
    UnsupportedLayout(u8),
    AssetRange {
        asset: &'static str,
        start: usize,
        len: usize,
    },
}
impl fmt::Display for PublishError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for PublishError {}

fn checked<'a>(
    data: &'a [u8],
    start: usize,
    len: usize,
    asset: &'static str,
) -> Result<&'a [u8], PublishError> {
    data.get(start..start.saturating_add(len))
        .ok_or(PublishError::AssetRange { asset, start, len })
}

#[track_caller]
fn write_bytes(screen: &mut dyn Screen, word_addr: usize, src: &[u8]) -> Result<(), PublishError> {
    Transfer {
        destination: PictureAddress::new(word_addr),
        layout: TransferLayout::PackedBytes,
        bounds: TransferBounds::Strict,
        bytes: src,
    }
    .apply(screen.pictures_mut())
}

fn write_vertical(
    screen: &mut dyn Screen,
    word_addr: usize,
    src: &[u8],
) -> Result<(), PublishError> {
    Transfer {
        destination: PictureAddress::new(word_addr),
        layout: TransferLayout::ColumnWords,
        bounds: TransferBounds::Strict,
        bytes: src,
    }
    .apply(screen.pictures_mut())
}

fn write_low(screen: &mut dyn Screen, word_addr: usize, src: &[u8]) -> Result<(), PublishError> {
    Transfer {
        destination: PictureAddress::new(word_addr),
        layout: TransferLayout::LowBytes,
        bounds: TransferBounds::Strict,
        bytes: src,
    }
    .apply(screen.pictures_mut())
}

fn read_words<const N: usize>(game: &Game<'_>, address: Field) -> [u16; N] {
    let (pairs, _) = game.bytes_at(address, N * 2).as_chunks::<2>();
    core::array::from_fn(|index| u16::from_le_bytes(pairs[index]))
}

const MISC_BUG_FIXES: u32 = 4096;

/// Starts, changes and stops what is heard, as the game asked this turn.
pub fn publish_sound(game: &mut Game<'_>, sound: &mut dyn SoundPlayer) {
    let song = game.get_u8(at::MUSIC_CONTROL);
    let current = game.get_u8(
        if game.get_u32(at::ENHANCED_FEATURES) & MISC_BUG_FIXES != 0 {
            at::MUSIC_UNK1
        } else {
            at::LAST_MUSIC_CONTROL
        },
    );
    if song != 0 && !sound.keeps_song(song, current) {
        game.set_u8(at::LAST_MUSIC_CONTROL, song);
        sound.play_song(game, song);
        if song < 0xf2 {
            game.set_u8(at::MUSIC_UNK1, song);
        }
        game.set_u8(at::MUSIC_CONTROL, 0);
    }
    let ambient = SoundPort::Ambient.pending(game);
    if ambient == 0 {
        if sound.ambient_heard() == game.get_u8(at::SOUND_EFFECT_AMBIENT_LAST) {
            sound.play(SoundPort::Ambient, 0);
        }
    } else {
        game.set_u8(at::SOUND_EFFECT_AMBIENT_LAST, ambient);
        sound.play(SoundPort::Ambient, ambient);
        SoundPort::Ambient.clear(game);
    }
    sound.play(SoundPort::EffectsA, SoundPort::EffectsA.pending(game));
    sound.play(SoundPort::EffectsB, SoundPort::EffectsB.pending(game));
    SoundPort::EffectsA.clear(game);
    SoundPort::EffectsB.clear(game);
}

pub fn finish_turn(
    game: &mut Game<'_>,
    screen: &mut dyn Screen,
    assets: &ScreenAssets<'_>,
    sound: &mut dyn SoundPlayer,
    buttons: u16,
) -> Result<(), PublishError> {
    publish_sound(game, sound);
    if game.get_u8(at::TURN_FINISHED) == 0 {
        game.set_u8(at::TURN_FINISHED, 1);
        do_updates(game, screen, assets)?;
        read_buttons(game, buttons);
    }
    if game.get_u8(at::POLYHEDRAL_ACTIVE) != 0 {
        publish_solids(game, screen)?;
        let stack = if game.get_u16(at::POLYHEDRAL_RESUME_POINT) != 0x1f31 {
            0x1f31
        } else {
            0x1f2
        };
        game.set_u16(at::POLYHEDRAL_RESUME_POINT, stack);
    }
    screen.show(&View::of(game));
    Ok(())
}

pub fn read_buttons(game: &mut Game<'_>, input: u16) {
    let reversed = input.reverse_bits();
    let low = reversed as u8;
    let high = (reversed >> 8) as u8;
    let old_low = game.get_u8(at::BUTTONS_BEFORE_2);
    let old_high = game.get_u8(at::BUTTONS_BEFORE);
    game.set_u8(at::BUTTONS_HELD_2, low);
    game.set_u8(at::BUTTONS_PRESSED_2, (low ^ old_low) & low);
    game.set_u8(at::BUTTONS_BEFORE_2, low);
    game.set_u8(at::BUTTONS_HELD, high);
    game.set_u8(at::BUTTONS_PRESSED, (high ^ old_high) & high);
    game.set_u8(at::BUTTONS_BEFORE, high);
}

pub fn do_updates(
    game: &mut Game<'_>,
    screen: &mut dyn Screen,
    assets: &ScreenAssets<'_>,
) -> Result<(), PublishError> {
    if game.get_u8(at::HOLD_SCREEN_UPDATES) == 0 {
        for (dst, address, len) in [
            (0x4100, at::TRANSFER_SOURCE_ADDR_0, 0x40),
            (0x4120, at::TRANSFER_SOURCE_ADDR_1, 0x40),
            (0x4140, at::TRANSFER_SOURCE_ADDR_2, 0x20),
            (0x4000, at::TRANSFER_SOURCE_ADDR_3, 0x40),
            (0x4020, at::TRANSFER_SOURCE_ADDR_4, 0x40),
            (0x4040, at::TRANSFER_SOURCE_ADDR_5, 0x20),
        ] {
            let source = usize::from(game.get_u16(address)).wrapping_sub(0x8000);
            write_bytes(
                screen,
                dst,
                checked(assets.link_graphics, source, len, "link_graphics")?,
            )?;
        }
        for (dst, address, len) in [
            (0x4050, at::TRANSFER_SOURCE_ADDR_6, 0x40),
            (0x4070, at::TRANSFER_SOURCE_ADDR_7, 0x40),
            (0x4090, at::TRANSFER_SOURCE_ADDR_8, 0x40),
            (0x40b0, at::TRANSFER_SOURCE_ADDR_9, 0x20),
            (0x40c0, at::TRANSFER_SOURCE_ADDR_10, 0x40),
            (0x4150, at::TRANSFER_SOURCE_ADDR_11, 0x40),
            (0x4170, at::TRANSFER_SOURCE_ADDR_12, 0x40),
            (0x4190, at::TRANSFER_SOURCE_ADDR_13, 0x40),
            (0x41b0, at::TRANSFER_SOURCE_ADDR_14, 0x20),
            (0x41c0, at::TRANSFER_SOURCE_ADDR_15, 0x40),
            (0x4200, at::TRANSFER_SOURCE_ADDR_16, 0x40),
            (0x4220, at::TRANSFER_SOURCE_ADDR_17, 0x40),
            (0x4300, at::TRANSFER_SOURCE_ADDR_18, 0x40),
            (0x4320, at::TRANSFER_SOURCE_ADDR_19, 0x40),
        ] {
            let source = GRAPHICS.numbered(FIRST_PICTURE, game.get_u16(address));
            write_bytes(screen, dst, game.bytes_at(source, len))?;
        }
        for (dst, offset) in [(0x4240, 0x3d40), (0x4340, 0x3d80)] {
            write_bytes(screen, dst, game.bytes_at(GRAPHICS + offset, 0x40))?;
        }
        if game.get_u8(at::FLAG_TRAVEL_BIRD) != 0 {
            for (dst, address) in [
                (0x40e0, at::TRANSFER_SOURCE_ADDR_20),
                (0x41e0, at::TRANSFER_SOURCE_ADDR_21),
            ] {
                let source = GRAPHICS.numbered(FIRST_PICTURE, game.get_u16(address));
                write_bytes(screen, dst, game.bytes_at(source, 0x40))?;
            }
        }
        let source = GRAPHICS.numbered(FIRST_PICTURE, game.get_u16(at::ANIMATED_TILE_DATA_SRC));
        let dst = usize::from(game.get_u16(at::ANIMATED_TILE_TARGET));
        write_bytes(screen, dst, game.bytes_at(source, 0x400))?;
    }
    if game.get_u8(at::HUD_CHANGED) != 0 {
        let dst = usize::from(game.get_u16(at::HUD_TILES_TARGET));
        write_bytes(screen, dst, game.bytes_at(at::HUD_TILE_INDICES_BUFFER, 330))?;
    }
    if game.get_u8(at::COLORS_CHANGED) != 0 {
        screen.set_colors(&read_words(game, at::MAIN_PALETTE_BUFFER));
    }
    game.set_u8(at::HUD_CHANGED, 0);
    game.set_u8(at::COLORS_CHANGED, 0);
    let groups = game.memory().other_groups().iter();
    let others = groups.map(|group| group.picture_words()).collect();
    let first = read_words(game, at::CEL_BUF);
    screen.set_cels(&first, others);
    if game.memory().reach().is_some() {
        screen.place_cels(game.memory().cel_spots(&first));
    }
    let bg = game.get_u8(at::PENDING_MAP_STRIPES);
    if bg != 0 {
        let source = match bg {
            1 => game.memory().bytes_from(at::TILE_EDITS),
            2 => game.memory().bytes_from(at::TILE_EDITS_LENGTH),
            3 => assets.bg_tilemaps[0],
            4 => game.memory().bytes_from(at::HUD_TILES_TARGET + 0x2),
            5..=9 => assets.bg_tilemaps[usize::from(bg - 4)],
            other => return Err(PublishError::InvalidBackgroundSource(other)),
        };
        if let Err(error) = apply_stripes(screen, source) {
            eprintln!(
                "map stream {bg}: length={:04x} first={:02x?} room={:04x} mapstate={:02x}",
                game.get_u16(at::TILE_EDITS_LENGTH),
                &source[..source.len().min(8)],
                game.get_u16(at::DUNGEON_ROOM_INDEX),
                game.get_u8(at::OVERWORLD_MAP_STATE)
            );
            return Err(error);
        }
        if bg == 1 {
            game.set_u16(at::TILE_EDITS_LENGTH, 0);
        }
        game.set_u8(at::PENDING_MAP_STRIPES, 0);
    }
    let tile_dst = game.get_u8(at::PENDING_MAP_TARGET);
    if tile_dst != 0 {
        let source = at::TILE_STAGING + usize::from(game.get_u16(at::PENDING_MAP_SOURCE));
        write_bytes(
            screen,
            usize::from(tile_dst) * 256,
            game.bytes_at(source, 0x200),
        )?;
        game.set_u8(at::PENDING_MAP_TARGET, 0);
    }
    if game.get_u8(at::PENDING_TILE_EDITS) != 0 {
        copy_packets(game, screen)?;
        game.set_u8(at::PENDING_TILE_EDITS, 0);
        game.set_u8(at::HOLD_SCREEN_UPDATES, 0);
    }
    let index = game.get_u8(at::PENDING_PICTURE_JOB);
    game.set_u8(at::PENDING_PICTURE_JOB, 0);
    dispatch_update(index, game, screen, assets)
}

fn copy_packets(game: &Game<'_>, screen: &mut dyn Screen) -> Result<(), PublishError> {
    // `map.data` follows the 0x100-byte pad in UploadVram_3.
    let mut stream = PacketStream::new(game.memory().bytes_from(at::TILE_EDITS_MAP));
    while let Some(upload) = stream.next_transfer()? {
        upload.apply(screen.pictures_mut())?;
    }
    Ok(())
}

pub fn dispatch_update(
    index: u8,
    game: &mut Game<'_>,
    screen: &mut dyn Screen,
    assets: &ScreenAssets<'_>,
) -> Result<(), PublishError> {
    match index {
        0 | 6 => Ok(()),
        1 => upload_tilemap(game, screen),
        2 => {
            copy_buffer(game, screen, 0x7c00, at::TILE_STAGING, 0x7e0)?;
            game.set_u8(at::HOLD_SCREEN_UPDATES, 0);
            Ok(())
        }
        3 => update_ow_scroll(game, screen),
        4 => arbitrary(game, screen, at::DUNG_BG2_ATTR_TABLE, 0, 0x80),
        5 => {
            let dst = usize::from(game.get_u16(at::PENDING_PICTURE_TARGET));
            copy_column(game, screen, dst, at::MOVING_WALL_ARR1, 0x40)?;
            copy_column(game, screen, dst + 0x800, at::MOVING_WALL_ARR1 + 0x40, 0x40)
        }
        7 => light_map(screen, assets.light_overworld_tilemap),
        8 => {
            copy_buffer(game, screen, 0, at::TILE_STAGING, 0x800)?;
            copy_buffer(game, screen, 0x800, at::BLASTWALL_VAR12 + 0x7c0, 0x800)
        }
        9 => copy_and_enable(game, screen, 0x2c00, at::TILE_STAGING, 0x1000),
        10 => copy_and_enable(game, screen, 0x3400, at::WIDE_PICTURES, 0x1000),
        11 => copy_buffer(
            game,
            screen,
            usize::from(game.get_u8(at::PENDING_PICTURE_TARGET)) * 256,
            at::WIDE_PICTURES,
            0x400,
        ),
        12 => arbitrary(game, screen, at::DUNG_BG1_ATTR_TABLE, 0x40, 0x80),
        13 => arbitrary(game, screen, at::DUNG_BG2_ATTR_TABLE, 0, 0x40),
        14..=17 => copy_and_enable(
            game,
            screen,
            0x2000 + usize::from(index - 14) * 0x800,
            at::TILE_STAGING,
            0x1000,
        ),
        18 => copy_and_enable(game, screen, 0x4400, at::TILE_STAGING, 0x800),
        19 => copy_and_enable(game, screen, 0x5000, at::TILE_STAGING, 0x1000),
        20 => copy_and_enable(game, screen, 0x5800, at::TILE_STAGING, 0x1000),
        21 => dark_map(game, screen),
        22 => {
            copy_buffer(game, screen, 0x7800, at::DUNG_BG2, 0x800)?;
            copy_buffer(game, screen, 0x7d00, at::DUNG_BG2 + 0x1400, 0x600)
        }
        23 => copy_buffer(game, screen, 0x3d00, at::TILE_STAGING, 0x100),
        24 => copy_buffer(game, screen, 0x3ed0, at::TILE_STAGING, 0x40),
        other => Err(PublishError::InvalidJob(other)),
    }
}

fn copy_buffer(
    game: &Game<'_>,
    screen: &mut dyn Screen,
    dst: usize,
    src: Field,
    len: usize,
) -> Result<(), PublishError> {
    write_bytes(screen, dst, game.bytes_at(src, len))
}
fn copy_column(
    game: &Game<'_>,
    screen: &mut dyn Screen,
    dst: usize,
    src: Field,
    len: usize,
) -> Result<(), PublishError> {
    write_vertical(screen, dst, game.bytes_at(src, len))
}
fn copy_and_enable(
    game: &mut Game<'_>,
    screen: &mut dyn Screen,
    dst: usize,
    src: Field,
    len: usize,
) -> Result<(), PublishError> {
    copy_buffer(game, screen, dst, src, len)?;
    game.set_u8(at::HOLD_SCREEN_UPDATES, 0);
    Ok(())
}

fn upload_tilemap(game: &mut Game<'_>, screen: &mut dyn Screen) -> Result<(), PublishError> {
    let index = usize::from(game.get_u8(at::PENDING_PICTURE_TARGET));
    let dst = *MAP_TARGETS
        .get(index)
        .ok_or(PublishError::InvalidTarget(index))?;
    copy_buffer(
        game,
        screen,
        usize::from(dst) << 8,
        at::TILE_EDITS_LENGTH,
        0x800,
    )?;
    game.set_u16(at::TILE_EDITS_LENGTH, 0);
    game.set_u8(at::HOLD_SCREEN_UPDATES, 0);
    Ok(())
}

fn update_ow_scroll(game: &mut Game<'_>, screen: &mut dyn Screen) -> Result<(), PublishError> {
    // C starts at `map.data`, not at the containing struct's base.
    let mut stream = ScrollStream::new(game.memory().bytes_from(at::TILE_EDITS_MAP));
    while let Some(upload) = stream.next_transfer() {
        upload.apply(screen.pictures_mut())?;
    }
    game.set_u8(at::HOLD_SCREEN_UPDATES, 0);
    Ok(())
}

fn arbitrary(
    game: &mut Game<'_>,
    screen: &mut dyn Screen,
    mut src: Field,
    mut i: usize,
    end: usize,
) -> Result<(), PublishError> {
    loop {
        let dst = usize::from(game.get_u16(at::UNPACKED_PICTURES + i));
        // Some transitions leave a place beyond the end of the picture store.
        // What lies there is never shown.
        let data = game.bytes_at(src, 0x80);
        Transfer {
            destination: PictureAddress::new(dst),
            layout: TransferLayout::PackedBytes,
            bounds: TransferBounds::Clip,
            bytes: data,
        }
        .apply(screen.pictures_mut())?;
        src += 0x80;
        i += 2;
        if i == end {
            break;
        }
    }
    game.set_u8(at::HOLD_SCREEN_UPDATES, 0);
    Ok(())
}

fn light_map(screen: &mut dyn Screen, source: &[u8]) -> Result<(), PublishError> {
    let mut cursor = 0;
    for base in [0, 0x20, 0x1000, 0x1020] {
        let mut dst = base;
        for _ in 0..0x20 {
            write_low(
                screen,
                dst,
                checked(source, cursor, 0x20, "light_overworld_tilemap")?,
            )?;
            cursor += 0x20;
            dst += 0x80;
        }
    }
    Ok(())
}
fn dark_map(game: &Game<'_>, screen: &mut dyn Screen) -> Result<(), PublishError> {
    let (mut src, mut dst) = (at::TILE_EDITS_LENGTH, 0x810);
    for _ in 0..0x20 {
        write_low(screen, dst, game.bytes_at(src, 0x20))?;
        src += 0x20;
        dst += 0x80;
    }
    Ok(())
}

pub fn apply_stripes(screen: &mut dyn Screen, data: &[u8]) -> Result<(), PublishError> {
    let mut stream = StripeStream::new(data);
    while let Some(stripe) = stream.next_stripe()? {
        stripe.apply(screen.pictures_mut())?;
    }
    Ok(())
}

pub fn publish_solids(game: &mut Game<'_>, screen: &mut dyn Screen) -> Result<(), PublishError> {
    if game.get_u8(at::POLYHEDRAL_CHANGED) != 0 {
        copy_buffer(game, screen, 0x5800, at::POLYHEDRAL_BUFFER, 0x800)?;
        game.set_u8(at::POLYHEDRAL_CHANGED, 0);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canvas::Canvas;
    use crate::game_state::GameState;
    use crate::z3_mapping::OriginalImage;
    fn assets() -> ScreenAssets<'static> {
        static EMPTY: [u8; 0] = [];
        ScreenAssets {
            link_graphics: &EMPTY,
            bg_tilemaps: [&EMPTY; 6],
            light_overworld_tilemap: &EMPTY,
        }
    }
    #[test]
    fn buttons_reversal_and_edges() {
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        read_buttons(&mut game, 0x8001);
        assert_eq!(
            (
                game.get_u8(at::BUTTONS_HELD),
                game.get_u8(at::BUTTONS_HELD_2)
            ),
            (0x80, 1)
        );
        assert_eq!(
            (
                game.get_u8(at::BUTTONS_PRESSED),
                game.get_u8(at::BUTTONS_PRESSED_2)
            ),
            (0x80, 1)
        );
        read_buttons(&mut game, 0x8001);
        assert_eq!(
            (
                game.get_u8(at::BUTTONS_PRESSED),
                game.get_u8(at::BUTTONS_PRESSED_2)
            ),
            (0, 0)
        );
    }
    #[test]
    fn dispatch_character_upload() {
        let mut bytes = GameState::default();
        for i in 0..0x1000 {
            bytes.legacy_write(0x10000 + i, i as u8);
        }
        let mut game = Game::new(&mut bytes);
        game.set_u8(at::HOLD_SCREEN_UPDATES, 1);
        let mut screen = Canvas::default();
        dispatch_update(14, &mut game, &mut screen, &assets()).unwrap();
        assert_eq!(screen.pictures[0x2000], 0x0100);
        assert_eq!(screen.pictures[0x27ff], 0xfffe);
        assert_eq!(game.get_u8(at::HOLD_SCREEN_UPDATES), 0);
    }
    #[test]
    fn packet_plain_and_vertical_copies() {
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        let packet = [
            0, 1, 0x80, 4, 1, 2, 3, 4, 0x10, 1, 0x81, 4, 5, 6, 7, 8, 0xff, 0xff,
        ];
        game.bytes_at_mut(at::TILE_EDITS_MAP, packet.len())
            .copy_from_slice(&packet);
        let mut screen = Canvas::default();
        copy_packets(&game, &mut screen).unwrap();
        assert_eq!(screen.pictures[0x100..0x102], [0x0201, 0x0403]);
        assert_eq!(screen.pictures[0x110], 0x0605);
        assert_eq!(screen.pictures[0x130], 0x0807);
    }
    #[test]
    fn overworld_scroll_reads_map_data_after_struct_padding() {
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        // Horizontal, two-byte rows; one row ending with the high-bit sentinel.
        game.bytes_at_mut(at::TILE_EDITS_MAP, 8)
            .copy_from_slice(&[2, 0, 0x20, 0x04, 0x34, 0x12, 0xff, 0xff]);
        let mut screen = Canvas::default();
        update_ow_scroll(&mut game, &mut screen).unwrap();
        assert_eq!(screen.pictures[0x420], 0x1234);
    }
    #[test]
    fn overworld_scroll_truncates_odd_lengths_to_whole_words() {
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        game.bytes_at_mut(at::TILE_EDITS_MAP, 8)
            .copy_from_slice(&[3, 0, 0x20, 0x04, 0x34, 0x12, 0xff, 0xff]);
        let mut screen = Canvas::default();
        update_ow_scroll(&mut game, &mut screen).unwrap();
        assert_eq!(screen.pictures[0x420], 0x1234);
        assert_eq!(screen.pictures[0x421], 0);
    }
    #[test]
    fn stripe_fill_header_is_big_endian() {
        let mut screen = Canvas::default();
        apply_stripes(&mut screen, &[1, 0x20, 0x40, 3, 0x34, 0x12, 0x80, 0, 0, 0]).unwrap();
        assert_eq!(screen.pictures[0x120..0x122], [0x1234; 2]);
    }

    #[test]
    fn background_source_four_reads_the_wram_stripe_stream() {
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        game.set_u8(at::HOLD_SCREEN_UPDATES, 1);
        game.set_u8(at::PENDING_MAP_STRIPES, 4);
        game.bytes_at_mut(at::HUD_TILES_TARGET + 0x2, 7)
            .copy_from_slice(&[0x01, 0x20, 0x00, 0x01, 0x34, 0x12, 0x80]);
        let mut screen = Canvas::default();
        do_updates(&mut game, &mut screen, &assets()).unwrap();
        assert_eq!(screen.pictures[0x120], 0x1234);
        assert_eq!(game.get_u8(at::PENDING_MAP_STRIPES), 0);
    }
}
