//! Safe access to the C port's memory-backed cel staging buffers.

use crate::fields::store::Bytes;
use crate::fields::{self as at, Field};
use crate::game::Game;

/// One small picture as the list of them has it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CelEnt {
    pub x: u8,
    pub y: u8,
    pub charnum: u8,
    pub flags: u8,
}

/// The numbers that stored cursors have for the first cel of each list.
pub(crate) const FIRST_ENTRY: u16 = 0x800;
pub(crate) const FIRST_EXTENDED: u16 = 0xa20;

const fn entry_number(offset: usize) -> u16 {
    FIRST_ENTRY.wrapping_add(offset as u16)
}

const fn extended_number(index: usize) -> u16 {
    FIRST_EXTENDED.wrapping_add(index as u16)
}

pub const CEL_ENTRY_COUNT: usize = 128;
const MOST_PIECES_LOST: usize = 64;

pub const REGION_LIMITS: [u16; 6] = [0x171, 0x201, 0x31, 0xc1, 0x141, 0x1d1];
pub const REGION_FALLBACKS: [u16; 48] = [
    0x30, 0x50, 0x80, 0xb0, 0xe0, 0x110, 0x140, 0x170, 0x1d0, 0x1d4, 0x1dc, 0x1e0, 0x1e4, 0x1ec,
    0x1f0, 0x1f8, 0, 4, 8, 0xc, 0x10, 0x14, 0x18, 0x1c, 0x30, 0x38, 0x50, 0x68, 0x80, 0x98, 0xb0,
    0xc8, 0x120, 0x124, 0x128, 0x12c, 0x130, 0x134, 0x138, 0x13c, 0x140, 0x150, 0x160, 0x170,
    0x180, 0x190, 0x1a0, 0x1b8,
];
pub const REGION_INITIAL_BASES: [u16; 6] = [0x30, 0x1d0, 0, 0x30, 0x120, 0x140];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum CelRegion {
    A = 0,
    B = 1,
    C = 2,
    D = 3,
    E = 4,
    F = 5,
}

impl CelRegion {
    /// Legacy selectors use twice the region index; odd selectors intentionally
    /// name the same region as the preceding even selector.
    #[must_use]
    pub fn from_legacy_selector(selector: u8) -> Self {
        match selector >> 1 {
            0 => Self::A,
            1 => Self::B,
            2 => Self::C,
            3 => Self::D,
            4 => Self::E,
            5 => Self::F,
            _ => panic!("invalid CEL region selector {selector}"),
        }
    }

    const fn index(self) -> usize {
        self as usize
    }
}

/// Independent raw addresses retained by the C drawing interface. In
/// particular, the extended pointer is not rederived when loading a snapshot.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CelPointers {
    pub entry: u16,
    pub extended: u16,
}

impl CelPointers {
    /// Creates a newly selected allocation from a local entry cursor. Loading
    /// existing global pointers uses [`Self::load`] to retain independent words.
    #[must_use]
    pub fn for_cursor(cursor: CelCursor) -> Self {
        Self {
            entry: entry_number(cursor.index * 4),
            extended: extended_number(cursor.index),
        }
    }

    /// Reads the byte alias used by the ancilla's saved cel index field.
    #[must_use]
    pub fn legacy_primary_low_byte(game: &Game<'_>) -> u8 {
        game.drawing().cursor.to_le_bytes()[0]
    }
    #[must_use]
    pub fn load(game: &Game<'_>) -> Self {
        Self {
            entry: game.drawing().cursor,
            extended: game.drawing().size_cursor,
        }
    }

    pub fn publish_entry_first(self, game: &mut Game<'_>) {
        game.drawing_mut().cursor = self.entry;
        game.drawing_mut().size_cursor = self.extended;
    }

    pub fn publish_extended_first(self, game: &mut Game<'_>) {
        game.drawing_mut().size_cursor = self.extended;
        game.drawing_mut().cursor = self.entry;
    }

    /// Reads only the primary pointer and retains the existing draw-time
    /// validation. Allocating does not itself require a valid entry cursor.
    #[must_use]
    pub fn current_cursor(game: &Game<'_>) -> CelCursor {
        let offset = usize::from(game.drawing().cursor.saturating_sub(FIRST_ENTRY));
        assert!(offset < CEL_ENTRY_COUNT * 4);
        assert_eq!(offset & 3, 0);
        CelCursor::from_byte_offset(offset)
    }

    /// Advances both live pointers in primary-then-extended order, retaining
    /// their existing relationship (including deliberately mismatched values).
    pub fn advance_entries(game: &mut Game<'_>, entries: u16) {
        game.drawing_mut().cursor = game.drawing().cursor.wrapping_add(entries.wrapping_mul(4));
        game.drawing_mut().size_cursor = game.drawing().size_cursor.wrapping_add(entries);
    }
}

/// Effect-specific local cursor wrap policies. These do not reserve a new
/// sprite region: they publish globals only when a local cursor must wrap.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EffectCelLayout {
    Unsorted,
    Sorted,
}

impl EffectCelLayout {
    #[must_use]
    pub const fn from_sort_setting(setting: u8) -> Self {
        if setting == 0 {
            Self::Unsorted
        } else {
            Self::Sorted
        }
    }

    /// Implements `Ancilla_AllocateCelFromCustomRegion`. Keep all comparisons
    /// in the original host-sized byte-offset domain until selecting a wrap.
    pub fn wrap_effect_cursor(self, game: &mut Game<'_>, cursor: CelCursor) -> CelCursor {
        let offset = cursor.index * 4;
        let destination = match self {
            Self::Sorted if offset < 0x100 => {
                if offset < 0xe0 {
                    return cursor;
                }
                CelCursor::from_byte_offset(0x20)
            }
            Self::Sorted => {
                if offset < 0x1d0 {
                    return cursor;
                }
                CelCursor::from_byte_offset(0x140)
            }
            Self::Unsorted => {
                if offset < 0x190 {
                    return cursor;
                }
                CelCursor::from_byte_offset(0x20)
            }
        };
        CelPointers::for_cursor(destination).publish_entry_first(game);
        destination
    }

    /// Hit stars have a different unsorted boundary and never wrap when sorted.
    pub fn wrap_hit_stars_cursor(self, game: &mut Game<'_>, cursor: CelCursor) -> CelCursor {
        let offset = cursor.index * 4;
        if self == Self::Unsorted && offset >= 0x1d0 {
            let destination = CelCursor::from_byte_offset(0x20);
            CelPointers::for_cursor(destination).publish_entry_first(game);
            destination
        } else {
            cursor
        }
    }
}

/// Result of a byte-count allocation. Its addresses may be unaligned; the
/// existing renderer checks entry alignment when it actually draws.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CelAllocation(CelPointers);

impl CelAllocation {
    #[must_use]
    pub const fn legacy_low_byte(self) -> u8 {
        self.0.entry as u8
    }

    #[must_use]
    pub const fn pointers(self) -> CelPointers {
        self.0
    }
}

/// Live region allocation state. Resetting region bases never resets fallback
/// rotation counters, global pointers, or inactive cel staging bytes.
pub struct CelAllocator<'a, 'r> {
    game: &'a mut Game<'r>,
}

impl<'a, 'r> CelAllocator<'a, 'r> {
    pub fn new(game: &'a mut Game<'r>) -> Self {
        Self { game }
    }

    pub fn reset_region_bases(&mut self) {
        for (index, base) in REGION_INITIAL_BASES.into_iter().enumerate() {
            self.game.drawing_mut().region_ends[index] = base;
        }
    }

    pub fn allocate_bytes(&mut self, region: CelRegion, bytes: u8) -> CelAllocation {
        let index = region.index();
        let drawing = self.game.drawing_mut();
        let mut start = drawing.region_ends[index];
        let end = start.wrapping_add(u16::from(bytes));
        if end >= REGION_LIMITS[index] {
            let turn = &mut drawing.region_turns[index];
            *turn = turn.wrapping_add(1);
            start = REGION_FALLBACKS[index * 8 + usize::from(turn.wrapping_sub(1) & 7)];
        } else {
            drawing.region_ends[index] = end;
        }
        let pointers = CelPointers {
            entry: FIRST_ENTRY.wrapping_add(start),
            extended: FIRST_EXTENDED.wrapping_add(start >> 2),
        };
        pointers.publish_extended_first(self.game);
        CelAllocation(pointers)
    }
}

/// A local position in the cel staging list, measured in entries rather than bytes.
///
/// Moving this value does not change the global allocation pointer in memory.
/// A cursor may point one past the list after emitting its last entry; entry
/// reads/writes retain the bounds checks of [`read`] and [`write`]. Advancing
/// does not wrap back to the first entry.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CelCursor {
    index: usize,
}

impl CelCursor {
    #[must_use]
    pub const fn from_index(index: usize) -> Self {
        Self { index }
    }

    /// Decodes a legacy byte offset relative to the beginning of cel.
    ///
    /// Low two bits are discarded, matching the original offset-to-entry
    /// conversion. Offsets are not implicitly narrowed to an 8-bit value.
    #[must_use]
    pub const fn from_byte_offset(offset: usize) -> Self {
        Self::from_index(offset >> 2)
    }

    #[must_use]
    pub const fn index(self) -> usize {
        self.index
    }

    #[must_use]
    pub const fn offset(self, entries: usize) -> Self {
        Self::from_index(self.index + entries)
    }

    #[must_use]
    pub const fn next(self) -> Self {
        self.offset(1)
    }

    pub fn advance(&mut self) {
        *self = self.next();
    }

    #[must_use]
    pub fn read(self, game: &Game<'_>) -> CelEnt {
        read(game, self.index)
    }

    pub fn write(self, game: &mut Game<'_>, entry: CelEnt) {
        write(game, self.index, entry);
    }

    /// Replaces tile/flags while retaining the entry's existing position.
    pub fn set_tile(self, game: &mut Game<'_>, tile: u16) {
        let mut entry = self.read(game);
        entry.charnum = tile as u8;
        entry.flags = (tile >> 8) as u8;
        self.write(game, entry);
    }

    /// Replaces position while retaining the entry's existing tile/flags.
    pub fn set_xy(self, game: &mut Game<'_>, x: u8, y: u8) {
        let mut entry = self.read(game);
        entry.x = x;
        entry.y = y;
        self.write(game, entry);
    }

    /// Hides an entry without clearing its other bytes or extended data.
    pub fn hide(self, game: &mut Game<'_>) {
        let mut entry = self.read(game);
        entry.y = 0xf0;
        self.write(game, entry);
    }

    /// Stores the unmasked legacy size/X-high byte.
    ///
    /// Some callers deliberately use bits beyond the hardware's two-bit
    /// format. Preserve the staging value until the existing packing step.
    pub fn set_extended(self, game: &mut Game<'_>, value: u8) {
        set_size(game, self.index, value);
    }

    /// Stores two adjacent extended bytes in the original low/high order.
    /// This deliberately retains the historical adjacent-byte write, even at
    /// the last entry, rather than truncating it to the cel list's bounds.
    pub fn set_extended_pair(self, game: &mut Game<'_>, value: u16) {
        let [size, next] = value.to_le_bytes();
        set_size(game, self.index, size);
        set_size(game, self.index + 1, next);
    }
}

/// Index of the entry the next picture is drawn to.
#[must_use]
pub fn current_index(game: &Game<'_>) -> usize {
    index_of(game.drawing().cursor)
}

/// The entry a stored drawing position refers to.
#[must_use]
pub fn index_of(position: u16) -> usize {
    usize::from(position.saturating_sub(FIRST_ENTRY)) / 4
}

/// Moves drawing to an entry. The size byte's position is kept separately and
/// does not move: see [`set_current_size_index`].
pub fn set_current_index(game: &mut Game<'_>, index: usize) {
    game.drawing_mut().cursor = entry_number(index * 4);
}

pub fn set_current_size_index(game: &mut Game<'_>, index: usize) {
    game.drawing_mut().size_cursor = extended_number(index);
}

/// Where the size of the next picture goes.
#[must_use]
pub fn current_size_index(game: &Game<'_>) -> usize {
    usize::from(game.drawing().size_cursor.saturating_sub(FIRST_EXTENDED))
}

/// What the original finds behind the end of the list.
fn beyond(index: usize) -> Field {
    at::CEL_BUF.unbounded() + index * 4
}

#[must_use]
pub fn read(game: &Game<'_>, index: usize) -> CelEnt {
    if let Some(entry) = game.cels().entries.0.get(index) {
        return *entry;
    }
    assert!(index < CEL_ENTRY_COUNT + MOST_PIECES_LOST);
    let mut entry = CelEnt::default();
    for offset in 0..4 {
        entry.set_byte(offset, game.get_u8(beyond(index) + offset));
    }
    entry
}

/// Changes a picture without a note of its exact place.
pub fn change(game: &mut Game<'_>, index: usize, change: impl FnOnce(&mut CelEnt)) {
    if let Some(entry) = game.cels_mut().entries.0.get_mut(index) {
        return change(entry);
    }
    // A picture of several pieces may start at the very end of a full list. Its
    // last pieces are then lost, in memory that is made anew every turn.
    let mut entry = read(game, index);
    change(&mut entry);
    for offset in 0..4 {
        game.set_u8(beyond(index) + offset, entry.byte(offset));
    }
}

#[track_caller]
pub fn write(game: &mut Game<'_>, index: usize, entry: CelEnt) {
    change(game, index, |old| *old = entry);
    game.note_cel(index);
}

/// Whether a picture is large (2) and beyond the left edge (1).
#[must_use]
pub fn size(game: &Game<'_>, index: usize) -> u8 {
    match game.cels().sizes.0.get(index) {
        Some(&size) => size,
        None => game.get_u8(at::BYTEWISE_EXTENDED_CEL.unbounded() + index),
    }
}

pub fn set_size(game: &mut Game<'_>, index: usize, size: u8) {
    match game.cels_mut().sizes.0.get_mut(index) {
        Some(place) => *place = size,
        None => game.set_u8(at::BYTEWISE_EXTENDED_CEL.unbounded() + index, size),
    }
}

#[track_caller]
pub fn set_helper0(
    game: &mut Game<'_>,
    index: usize,
    x: u16,
    y: u16,
    charnum: u8,
    flags: u8,
    big: u8,
) {
    let visible_y = if y.wrapping_add(0x10) < 0x100 {
        y as u8
    } else {
        0xf0
    };
    write(
        game,
        index,
        CelEnt {
            x: x as u8,
            y: visible_y,
            charnum,
            flags,
        },
    );
    set_size(game, index, big | ((x >> 8) as u8 & 1));
    game.note_exact_cel(index, x, y);
}

#[track_caller]
pub fn set_helper1(
    game: &mut Game<'_>,
    index: usize,
    x: u16,
    y: u8,
    charnum: u8,
    flags: u8,
    big: u8,
) {
    write(
        game,
        index,
        CelEnt {
            x: x as u8,
            y,
            charnum,
            flags,
        },
    );
    set_size(game, index, big | ((x >> 8) as u8 & 1));
}

#[track_caller]
pub fn set_plain(game: &mut Game<'_>, index: usize, x: u8, y: u8, charnum: u8, flags: u8, big: u8) {
    write(
        game,
        index,
        CelEnt {
            x,
            y,
            charnum,
            flags,
        },
    );
    set_size(game, index, big);
}

/// Moves every sprite off the screen before a new turn.
pub fn clear_sprite_list(game: &mut Game<'_>) {
    game.cels_mut().hide_all();
    game.bytes_mut().cel_places.clear();
    game.bytes_mut().hide_group_pictures();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game_state::GameState;
    use crate::z3_mapping::{OriginalImage, OriginalPlace};

    #[test]
    fn effect_wrap_boundaries_publish_globals_only_when_the_local_cursor_wraps() {
        for (sorted, hit_stars, index, result, publishes) in [
            (false, false, 99, 99, false),
            (false, false, 100, 8, true),
            (true, false, 55, 55, false),
            (true, false, 56, 8, true),
            (true, false, 63, 8, true),
            (true, false, 64, 64, false),
            (true, false, 115, 115, false),
            (true, false, 116, 80, true),
            (false, true, 115, 115, false),
            (false, true, 116, 8, true),
            (true, true, 128, 128, false),
        ] {
            let mut bytes = GameState::filled(0xa5);
            let mut game = Game::new(&mut bytes);
            CelPointers {
                entry: 0x9fc,
                extended: 0xa21,
            }
            .publish_entry_first(&mut game);
            let mut expected = game.memory().to_image();
            let layout = EffectCelLayout::from_sort_setting(u8::from(sorted));
            let cursor = CelCursor::from_index(index);
            let actual = if hit_stars {
                layout.wrap_hit_stars_cursor(&mut game, cursor)
            } else {
                layout.wrap_effect_cursor(&mut game, cursor)
            };
            assert_eq!(actual.index(), result);
            if publishes {
                let primary = 0x800 + (result as u16) * 4;
                let extended = 0xa20 + result as u16;
                expected[0x90..0x92].copy_from_slice(&primary.to_le_bytes());
                expected[0x92..0x94].copy_from_slice(&extended.to_le_bytes());
            }
            assert_eq!(game.memory().to_image(), expected);
        }
    }

    #[test]
    fn new_allocation_addresses_do_not_normalize_existing_independent_pointers() {
        assert_eq!(
            CelPointers::for_cursor(CelCursor::from_index(128)),
            CelPointers {
                entry: 0xa00,
                extended: 0xaa0
            }
        );
        for setting in [1, 2, 0xff] {
            assert_eq!(
                EffectCelLayout::from_sort_setting(setting),
                EffectCelLayout::Sorted
            );
        }
        let mut bytes = GameState::filled(0xa5);
        let mut game = Game::new(&mut bytes);
        game.drawing_mut().cursor = 0xfe80;
        assert_eq!(CelPointers::legacy_primary_low_byte(&game), 0x80);
        assert_eq!(CelPointers::load(&game).extended, 0xa5a5);
    }

    #[test]
    fn region_reset_preserves_counters_global_pointers_and_staging_bytes() {
        let mut bytes = GameState::filled(0xa5);
        let mut expected = bytes.to_image();
        let mut game = Game::new(&mut bytes);
        CelAllocator::new(&mut game).reset_region_bases();
        for (index, value) in REGION_INITIAL_BASES.into_iter().enumerate() {
            expected[0xfe0 + index * 2..0xfe2 + index * 2].copy_from_slice(&value.to_le_bytes());
        }
        assert_eq!(game.memory().to_image(), expected);
    }

    #[test]
    fn global_pointer_publication_and_advance_retain_independent_raw_addresses() {
        let mut bytes = GameState::filled(0xa5);
        let mut expected = bytes.to_image();
        let mut game = Game::new(&mut bytes);
        CelPointers {
            entry: 0xfffc,
            extended: 0x1234,
        }
        .publish_entry_first(&mut game);
        CelPointers::advance_entries(&mut game, 1);
        assert_eq!(
            CelPointers::load(&game),
            CelPointers {
                entry: 0,
                extended: 0x1235
            }
        );
        CelPointers {
            entry: 0x900,
            extended: 0xffff,
        }
        .publish_extended_first(&mut game);
        CelPointers::advance_entries(&mut game, 2);
        assert_eq!(CelPointers::current_cursor(&game).index(), 66);
        expected[0x90..0x94].copy_from_slice(&[8, 9, 1, 0]);
        assert_eq!(game.memory().to_image(), expected);
    }

    #[test]
    fn fallback_rotates_from_old_counter_then_wraps_without_changing_region_base() {
        for (index, region) in [
            CelRegion::A,
            CelRegion::B,
            CelRegion::C,
            CelRegion::D,
            CelRegion::E,
            CelRegion::F,
        ]
        .into_iter()
        .enumerate()
        {
            let mut bytes = GameState::filled(0xa5);
            let mut game = Game::new(&mut bytes);
            game.drawing_mut().region_ends[index] = REGION_LIMITS[index];
            game.drawing_mut().region_turns[index] = 0xffff;
            let mut expected = game.memory().to_image();
            let start = REGION_FALLBACKS[index * 8 + 7];
            let result = CelAllocator::new(&mut game).allocate_bytes(region, 0);
            let pointers = CelPointers {
                entry: 0x800 + start,
                extended: 0xa20 + (start >> 2),
            };
            assert_eq!(result.pointers(), pointers);
            assert_eq!(result.legacy_low_byte(), pointers.entry as u8);
            expected[0x90..0x92].copy_from_slice(&pointers.entry.to_le_bytes());
            expected[0x92..0x94].copy_from_slice(&pointers.extended.to_le_bytes());
            expected[0xfec + index * 2..0xfee + index * 2].fill(0);
            assert_eq!(game.memory().to_image(), expected);
            assert_eq!(
                CelRegion::from_legacy_selector((index * 2 + 1) as u8),
                region
            );
        }
    }

    #[test]
    fn allocation_keeps_unaligned_starts_and_wraps_u16_base_before_threshold() {
        let mut bytes = GameState::filled(0xa5);
        let mut game = Game::new(&mut bytes);
        game.drawing_mut().region_ends[0] = 0x0e;
        let result = CelAllocator::new(&mut game).allocate_bytes(CelRegion::A, 3);
        assert_eq!(
            result.pointers(),
            CelPointers {
                entry: 0x80e,
                extended: 0xa23
            }
        );
        assert_eq!(game.drawing().region_ends[0], 0x11);
        assert_eq!(game.drawing().region_turns[0], 0xa5a5);
        game.drawing_mut().region_ends[0] = 0xffff;
        let result = CelAllocator::new(&mut game).allocate_bytes(CelRegion::A, 1);
        assert_eq!(
            result.pointers(),
            CelPointers {
                entry: 0x7ff,
                extended: 0x4a1f
            }
        );
        assert_eq!(game.drawing().region_ends[0], 0);
        assert_eq!(game.drawing().region_turns[0], 0xa5a5);
    }

    #[test]
    fn local_cursor_keeps_full_offsets_and_does_not_wrap_at_list_end() {
        for offset in [0, 1, 3, 4, 0x1fc, 0x1ff, 0x200] {
            assert_eq!(CelCursor::from_byte_offset(offset).index(), offset / 4);
        }
        let mut cursor = CelCursor::from_index(127);
        cursor.advance();
        assert_eq!(cursor.index(), 128);
        assert_eq!(cursor.offset(2).index(), 130);
    }

    #[test]
    fn cursor_edits_preserve_hidden_bytes_and_the_global_allocation_pointer() {
        let mut bytes = GameState::filled(0xa5);
        let mut expected = bytes.to_image();
        let mut game = Game::new(&mut bytes);
        let cursor = CelCursor::from_index(127);
        cursor.set_tile(&mut game, 0x1234);
        cursor.set_xy(&mut game, 0xff, 0x40);
        cursor.hide(&mut game);
        cursor.set_extended(&mut game, 0xfd);
        let address = at::CEL_BUF + 127 * 4;
        expected[address.address()..(address + 4).address()]
            .copy_from_slice(&[0xff, 0xf0, 0x34, 0x12]);
        expected[(at::BYTEWISE_EXTENDED_CEL + 127).address()] = 0xfd;
        assert_eq!(game.memory().to_image(), expected);
    }

    #[test]
    fn paired_extended_write_retains_last_entry_adjacent_byte_effect() {
        let mut bytes = GameState::filled(0xa5);
        let mut expected = bytes.to_image();
        let mut game = Game::new(&mut bytes);
        CelCursor::from_index(127).set_extended_pair(&mut game, 0x1234);
        expected[(at::BYTEWISE_EXTENDED_CEL + 127).address()] = 0x34;
        expected[(at::BYTEWISE_EXTENDED_CEL + 128).address()] = 0x12;
        assert_eq!(game.memory().to_image(), expected);
    }

    #[test]
    fn helper0_matches_visibility_and_x_high_bit_rules() {
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        set_helper0(&mut game, 3, 0x1ab, 0xef, 0x42, 0x31, 2);
        assert_eq!(
            read(&game, 3),
            CelEnt {
                x: 0xab,
                y: 0xef,
                charnum: 0x42,
                flags: 0x31
            }
        );
        assert_eq!(size(&game, 3), 3);
        set_helper0(&mut game, 4, 0, 0xf0, 0, 0, 0);
        assert_eq!(read(&game, 4).y, 0xf0);
    }
}
