//! More characters than the original's sixteen.
//!
//! All character code works on sixteen fixed slots. A quest can ask for more
//! groups of sixteen: each is swapped into those same slots while it runs, so
//! the code needs no change. With one group nothing is ever swapped.

use crate::fields::store::Stored;
use crate::fields::{self as at, CHARACTER_COPIES, FAR_ORIGINS, Place};

use crate::cel::CEL_ENTRY_COUNT;
use crate::delays::{Delay, LargeDelays};
use crate::game::Game;
use crate::game_state::GameState;
use crate::numbers::{Amount, LargeAmounts};
use crate::reach::Places;
use crate::residents::ROOMS;
use crate::sprite_state::{Character, Characters, SPRITE_CAPACITY};

pub const MAX_CHARACTER_GROUPS: u8 = 8;
/// Slots a room's own characters fill when there are more groups to go to.
/// The rest are for what appears later: thrown jars, prizes, helpers.
pub const FILLED_SLOTS: usize = 14;

/// What a group has beside its characters.
const TABLES: [Place; 4] = [
    CHARACTER_COPIES[0],
    CHARACTER_COPIES[1],
    CHARACTER_COPIES[2],
    FAR_ORIGINS,
];
const CELS: Place = Place::new(at::CEL_BUF, EXTENDED + CEL_ENTRY_COUNT);
/// Where the second part of each cel starts.
const EXTENDED: usize = at::BYTEWISE_EXTENDED_CEL.offset_from(at::CEL_BUF);
const HIDDEN: u8 = 0xf0;

const fn health(slot: usize) -> Amount {
    Amount::CharacterHealth(slot as u8)
}

fn table_bytes() -> usize {
    TABLES.iter().map(|table| table.length).sum::<usize>() + ROOMS * 2
}

fn character_bytes() -> usize {
    let places = Characters::default().places().iter();
    places.map(|place| place.length).sum()
}

/// Every place of the characters and every slot of it.
fn all_places(characters: &Characters) -> impl Iterator<Item = (usize, usize)> + use<> {
    let places = characters.places().iter().enumerate();
    places.flat_map(|(place, table)| (0..table.length).map(move |slot| (place, slot)))
}

fn all_bytes() -> usize {
    character_bytes() + table_bytes() + CELS.length
}

/// Where pictures were drawn next before another group took its turn.
pub(crate) struct PictureCursor {
    region_ends: [u16; 6],
    region_turns: [u16; 6],
    cursor: u16,
    size_cursor: u16,
}

/// The sixteen characters that are not in the working slots.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CharacterGroup {
    characters: Characters,
    tables: Vec<u8>,
    pictures: Vec<u8>,
    health: LargeAmounts,
    delays: LargeDelays,
    places: Places,
}

impl CharacterGroup {
    /// Moves everyone back by a distance across and down.
    pub(crate) fn move_places(&mut self, across: u16, down: u16) {
        self.characters.move_places(across, down);
    }

    pub(crate) fn new() -> Self {
        let mut group = Self {
            characters: Characters::default(),
            tables: vec![0; table_bytes()],
            pictures: vec![0; CELS.length],
            health: LargeAmounts::new(),
            delays: LargeDelays::new(),
            places: Places::default(),
        };
        group.hide_pictures();
        group
    }

    fn hide_pictures(&mut self) {
        for picture in 0..CEL_ENTRY_COUNT {
            self.pictures[picture * 4 + 1] = HIDDEN;
        }
    }

    #[must_use]
    pub(crate) fn character(&self, slot: usize) -> &Character {
        self.characters.get(slot)
    }

    #[must_use]
    pub fn state(&self, slot: usize) -> u8 {
        self.character(slot).state
    }

    /// This group's pictures, four bytes each, and the size bytes.
    pub(crate) fn cel_bytes(&self) -> (&[u8], &[u8]) {
        let (pictures, sizes) = self.pictures.split_at(EXTENDED);
        (&pictures[..CEL_ENTRY_COUNT * 4], sizes)
    }

    pub(crate) const fn places(&self) -> &Places {
        &self.places
    }

    /// This group's pictures in the graphics chip's format.
    #[must_use]
    pub fn picture_words(&self) -> [u16; 0x110] {
        let mut words = [0; 0x110];
        let (pairs, _) = self.pictures[..CEL_ENTRY_COUNT * 4].as_chunks::<2>();
        for (word, &pair) in words.iter_mut().zip(pairs) {
            *word = u16::from_le_bytes(pair);
        }
        let extended = &self.pictures[EXTENDED..];
        for (picture, bits) in extended.iter().enumerate() {
            words[0x100 + picture / 8] |= u16::from(bits & 3) << (picture % 8 * 2);
        }
        words
    }
}

impl GameState {
    /// Groups other than the one in the working slots.
    #[must_use]
    pub fn other_groups(&self) -> &[CharacterGroup] {
        &self.groups
    }

    pub(crate) fn reset_groups(&mut self) {
        let count = self.quest().character_groups();
        assert!((1..=MAX_CHARACTER_GROUPS).contains(&count));
        self.groups = vec![CharacterGroup::new(); usize::from(count) - 1];
    }

    /// Exchanges the working slots with a stored group. Doing it again undoes it.
    fn exchange_group(&mut self, index: usize, indoors: bool) {
        let mut group = core::mem::replace(
            &mut self.groups[index],
            CharacterGroup {
                characters: Characters::default(),
                tables: Vec::new(),
                pictures: Vec::new(),
                health: LargeAmounts::new(),
                delays: LargeDelays::new(),
                places: Places::default(),
            },
        );
        let mut rest = &mut group.tables[..];
        core::mem::swap(&mut self.characters, &mut group.characters);
        for table in TABLES {
            let (stored, after) = rest.split_at_mut(table.length);
            rest = after;
            self.buffer_mut(table).swap_with_slice(stored);
        }
        // Outdoors there is one list, which all groups share.
        if indoors {
            self.residents.room_lists().swap_with_slice(rest);
        }
        let here = self
            .large_amounts
            .extract_if(.., |amount, _| amount.slot().is_some())
            .collect();
        self.large_amounts
            .append(&mut core::mem::replace(&mut group.health, here));
        let here = self
            .large_delays
            .extract_if(.., |delay, _| delay.slot().is_some())
            .collect();
        self.large_delays
            .append(&mut core::mem::replace(&mut group.delays, here));
        self.groups[index] = group;
    }

    /// Exchanges one character with one of a stored group, except for where
    /// each came from.
    fn exchange_character(&mut self, slot: usize, index: usize, stored_slot: usize) {
        let stored = self.groups[index].characters.get_mut(stored_slot);
        let working = self.characters.get_mut(slot);
        core::mem::swap(working, stored);
        core::mem::swap(&mut working.scratch_n, &mut stored.scratch_n);
        let (here, there) = (health(slot), health(stored_slot));
        let working = self.large_amounts.remove(&here);
        let stored = self.groups[index].health.remove(&there);
        self.large_amounts.extend(stored.map(|value| (here, value)));
        let group = &mut self.groups[index];
        group.health.extend(working.map(|value| (there, value)));
        for which in crate::delays::CharacterDelay::ALL {
            let delay = |slot: usize| Delay::Character(which, slot as u8);
            let (here, there) = (delay(slot), delay(stored_slot));
            let working = self.large_delays.remove(&here);
            let group = &mut self.groups[index];
            let stored = group.delays.remove(&there);
            self.large_delays.extend(stored.map(|turns| (here, turns)));
            group.delays.extend(working.map(|turns| (there, turns)));
        }
    }

    pub fn hide_group_pictures(&mut self) {
        for group in &mut self.groups {
            group.hide_pictures();
            group.places.clear();
        }
    }

    /// The length of [`Self::export_groups`].
    pub(crate) fn group_bytes(&self) -> usize {
        self.groups.len() * all_bytes()
    }

    /// The characters the original save state has no room for.
    #[must_use]
    pub fn export_groups(&self) -> Vec<u8> {
        let groups = self.groups.iter();
        groups
            .flat_map(|group| {
                let characters = all_places(&group.characters)
                    .map(|(place, slot)| group.characters.byte(place, slot));
                let rest = group.tables.iter().chain(&group.pictures);
                characters.chain(rest.copied()).collect::<Vec<_>>()
            })
            .collect()
    }

    /// Restores [`Self::export_groups`]. A state from a quest with another
    /// number of groups leaves them empty.
    pub fn import_groups(&mut self, bytes: &[u8]) {
        self.reset_groups();
        let size = all_bytes();
        if bytes.len() != size * self.groups.len() {
            return;
        }
        for (group, bytes) in self.groups.iter_mut().zip(bytes.chunks_exact(size)) {
            let (characters, rest) = bytes.split_at(character_bytes());
            for ((place, slot), &byte) in all_places(&group.characters).zip(characters) {
                group.characters.set_byte(place, slot, byte);
            }
            let (tables, pictures) = rest.split_at(table_bytes());
            group.tables.copy_from_slice(tables);
            group.pictures.copy_from_slice(pictures);
        }
    }
}

/// A group taken into the working slots. Give it back with [`Game::leave_group`].
#[must_use]
#[derive(Clone, Copy, Debug)]
pub struct EnteredGroup {
    number: usize,
    indoors: bool,
}

impl Game<'_> {
    /// How many groups of characters there are, at least one.
    #[must_use]
    pub fn group_count(&self) -> usize {
        self.memory().groups.len() + 1
    }

    /// Brings a group into the working slots. Group 0 is there already.
    pub fn enter_group(&mut self, number: usize) -> EnteredGroup {
        let group = EnteredGroup {
            number,
            indoors: self.scene().indoors != 0,
        };
        self.leave_group(group);
        group
    }

    pub fn leave_group(&mut self, group: EnteredGroup) {
        if group.number > 0 {
            self.bytes_mut()
                .exchange_group(group.number - 1, group.indoors);
        }
    }

    /// Whether any character outside the working slots fits. The test is given
    /// the group and a slot.
    #[must_use]
    pub fn any_in_other_groups(&self, test: impl Fn(&CharacterGroup, usize) -> bool) -> bool {
        let groups = self.memory().other_groups().iter();
        groups
            .into_iter()
            .any(|group| (0..SPRITE_CAPACITY).any(|slot| test(group, slot)))
    }

    pub(crate) fn exchange_with_group(&mut self, slot: usize, group: usize, stored_slot: usize) {
        self.bytes_mut()
            .exchange_character(slot, group - 1, stored_slot);
    }

    /// Gives an entered group its own picture list to draw on.
    pub(crate) fn exchange_pictures(&mut self, group: EnteredGroup) {
        let memory = self.bytes_mut();
        let mut pictures = core::mem::take(&mut memory.groups[group.number - 1].pictures);
        memory.buffer_mut(CELS).swap_with_slice(&mut pictures);
        let stored = &mut memory.groups[group.number - 1];
        stored.pictures = pictures;
        core::mem::swap(&mut memory.cel_places, &mut stored.places);
    }

    pub(crate) fn picture_cursor(&self) -> PictureCursor {
        PictureCursor {
            region_ends: self.drawing().region_ends,
            region_turns: self.drawing().region_turns,
            cursor: self.drawing().cursor,
            size_cursor: self.drawing().size_cursor,
        }
    }

    pub(crate) fn restore_picture_cursor(&mut self, saved: &PictureCursor) {
        let drawing = self.drawing_mut();
        drawing.region_ends = saved.region_ends;
        drawing.region_turns = saved.region_turns;
        drawing.cursor = saved.cursor;
        drawing.size_cursor = saved.size_cursor;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::z3_mapping::{OriginalAccess, OriginalImage, OriginalPlace};

    const DEFEATED: core::ops::Range<usize> = 0x1df80..0x1e200;
    const INDOORS: usize = 0x1b;
    const CEL_START: usize = 0x800;
    const EXTENDED_START: usize = 0xa20;
    use crate::quest::{ActiveQuest, Quest};
    use crate::sprite::{Sprite, SpriteHooks};
    use crate::sprite_state::layout::*;

    struct Crowded;
    impl Quest for Crowded {
        fn name(&self) -> &'static str {
            "crowded"
        }
        fn character_groups(&self) -> u8 {
            3
        }
    }

    /// Serves one room.
    struct Hooks {
        room: Vec<u8>,
    }
    impl SpriteHooks for Hooks {
        fn dungeon_sprite_data(&self, _room: u16) -> &[u8] {
            &self.room
        }
    }

    const KIND: usize = 0xe20;

    fn crowd(count: u8) -> (GameState, Hooks) {
        let mut memory = GameState::filled_for(ActiveQuest::new(&Crowded), 0);
        memory.legacy_write(INDOORS, 1);
        let mut hooks = Hooks { room: vec![0] };
        for number in 0..count {
            hooks.room.extend([number % 28, number % 28, 1 + number]);
        }
        hooks.room.push(0xff);
        (memory, hooks)
    }

    fn kinds(memory: &mut GameState) -> Vec<Vec<u8>> {
        let mut game = Game::new(memory);
        (0..game.group_count())
            .map(|number| {
                let group = game.enter_group(number);
                let kinds = (0..16)
                    .filter(|&slot| game.read_u8((SPRITE_STATE + slot).address()) != 0)
                    .map(|slot| game.read_u8(KIND + slot))
                    .collect();
                game.leave_group(group);
                kinds
            })
            .collect()
    }

    #[test]
    fn a_crowded_room_fills_one_group_after_another() {
        let (mut memory, mut hooks) = crowd(40);
        Sprite::new(&mut memory, &mut hooks).dungeon_load_sprites();
        let expected = [(1..=14), (15..=28), (29..=40)].map(Iterator::collect::<Vec<_>>);
        assert_eq!(kinds(&mut memory), expected);

        // Whoever is defeated stays away, in every group.
        for number in 0..3 {
            let mut game = Game::new(&mut memory);
            let group = game.enter_group(number);
            let mut sprites = Sprite::new(game.bytes_mut(), &mut hooks);
            sprites.sprite_manually_set_death_flag_uw(3);
            game.leave_group(group);
        }
        let mut sprites = Sprite::new(&mut memory, &mut hooks);
        sprites.sprite_disable_all();
        sprites.dungeon_load_sprites();
        let left = kinds(&mut memory).concat();
        let expected: Vec<_> = (1..=40)
            .filter(|kind| ![4, 18, 32].contains(kind))
            .collect();
        assert_eq!(left, expected);
    }

    #[test]
    fn a_room_is_clear_only_when_every_group_is_gone() {
        let (mut memory, mut hooks) = crowd(15);
        let mut sprites = Sprite::new(&mut memory, &mut hooks);
        sprites.dungeon_load_sprites();
        for slot in 0..16 {
            sprites.game.set_sprite_state(slot, 0);
        }
        assert!(!sprites.sprite_check_if_room_is_clear());
        sprites.sprite_disable_all();
        assert!(sprites.sprite_check_if_room_is_clear());
        assert_eq!(kinds(&mut memory).concat(), []);
    }

    #[test]
    fn entering_and_exchanging_restores_everything() {
        let (mut memory, mut hooks) = crowd(40);
        Sprite::new(&mut memory, &mut hooks).dungeon_load_sprites();
        let before = memory.clone();
        let mut game = Game::new(&mut memory);
        for number in 1..3 {
            let group = game.enter_group(number);
            game.exchange_pictures(group);
            game.exchange_with_group(4, number, 3);
            // Slot 3 of the first group now stands in slot 4 of this one.
            assert_eq!(game.read_u8(KIND + 4), 4);
            assert_eq!(usize::from(game.read_u8(KIND + 5)), number * 14 + 6);
            game.exchange_with_group(4, number, 3);
            game.exchange_pictures(group);
            game.leave_group(group);
        }
        assert_eq!(memory, before);
    }

    #[test]
    fn groups_survive_a_save_state() {
        let (mut memory, mut hooks) = crowd(40);
        Sprite::new(&mut memory, &mut hooks).dungeon_load_sprites();
        let image = memory.to_image();
        let saved = memory.export_groups();
        let mut loaded = GameState::filled_for(ActiveQuest::new(&Crowded), 7);
        loaded.load_image(&image);
        assert_eq!(kinds(&mut loaded)[1..], [[0_u8; 0]; 2]);
        loaded.import_groups(&saved);
        assert_eq!(loaded, memory);
        // The original's states are unchanged.
        assert!(GameState::filled(0).export_groups().is_empty());
    }

    #[test]
    fn something_thrown_reaches_every_slot_of_other_groups() {
        for target in 0..16 {
            let (mut memory, mut hooks) = crowd(0);
            let place = |game: &mut Game<'_>, slot: usize| {
                game.write_u8((SPRITE_STATE + slot).address(), 9);
                game.write_u8((SPRITE_X_LO + slot).address(), 100);
                game.write_u8((SPRITE_Y_LO + slot).address(), 100);
                game.write_u8(KIND + slot, 1);
            };
            let mut game = Game::new(&mut memory);
            place(&mut game, 5);
            game.write_u8((SPRITE_X_VEL + 5).address(), 32);
            let group = game.enter_group(2);
            place(&mut game, target);
            game.leave_group(group);
            // Each slot is looked at every fourth frame.
            for frame in 0..4 {
                game.write_u8(0x1a, frame);
                game.write_u8(0xfa0, 5);
                game.write_u8((SPRITE_X_VEL + 5).address(), 32);
                Sprite::new(game.bytes_mut(), &mut hooks).thrown_sprite_check_other_groups(5);
            }
            assert_eq!(game.read_u8(0xfa0), 5);
            assert_ne!(
                game.read_u8((SPRITE_DELAY_AUX4 + 5).address()),
                0,
                "slot {target}"
            );
            assert_eq!(game.read_u8(KIND + 5), 1);
            let group = game.enter_group(2);
            assert_eq!(
                game.read_u8((SPRITE_X_RECOIL + target).address()),
                64,
                "slot {target}"
            );
            game.leave_group(group);
        }
    }

    #[test]
    fn outdoor_characters_spill_into_other_groups_and_share_one_list() {
        let (mut memory, mut hooks) = crowd(0);
        memory.legacy_write(INDOORS, 0);
        let mut sprites = Sprite::new(&mut memory, &mut hooks);
        sprites.game.write_u16(0xfb8, 0x400);
        sprites.game.write_u16(0xfba, 0x400);
        for block in 0..20 {
            sprites
                .game
                .write_u8(DEFEATED.start + block, 0x20 + block as u8);
        }
        for _ in 0..2 {
            for block in 0..20 {
                sprites.overworld_load_proxima_sprite_if_alive(block);
            }
        }
        let found = kinds(&mut memory);
        assert_eq!(found[0].len(), 14);
        assert_eq!(found[1].len(), 6);
        let mut all = found.concat();
        all.sort_unstable();
        assert_eq!(all, (0x1f..0x1f + 20).collect::<Vec<_>>());
    }

    /// An arrow touches only the character of one kind.
    struct Target(u8);
    impl crate::ancilla::AncillaRuntime for Target {
        fn sprite_hitbox_overlaps(
            &mut self,
            game: &mut Game<'_>,
            sprite: usize,
            _hitbox: crate::ancilla::AncillaHitBox,
        ) -> bool {
            game.read_u8(KIND + sprite) == self.0
        }
    }

    #[test]
    fn an_arrow_sticks_to_a_character_of_another_group_and_follows_it() {
        const STUCK: u8 = 0x0a;
        const SLOT: usize = 6;
        let (mut memory, _) = crowd(0);
        let mut game = Game::new(&mut memory);
        for (number, kind) in [(0, 0x30), (2, 0x31)] {
            let group = game.enter_group(number);
            game.write_u8(KIND + SLOT, kind);
            game.write_u8((SPRITE_STATE + SLOT).address(), 9);
            game.write_u8((SPRITE_X_LO + SLOT).address(), kind);
            game.leave_group(group);
        }
        game.drawing_mut().cursor = CEL_START as u16;
        game.drawing_mut().size_cursor = EXTENDED_START as u16;
        let mut runtime = Target(0x31);
        let mut effects = crate::ancilla::Ancilla {
            game: &mut game,
            runtime: &mut runtime,
        };
        effects.set_kind(0, 9);
        effects.set_xy(0, 0x38, 0);
        for frame in 0..4 {
            if effects.kind(0) == 9 {
                effects.game.write_u8(0x1a, frame);
                effects.arrow(0);
            }
        }
        assert_eq!(effects.kind(0), STUCK);
        let offset = effects.get_x(0).wrapping_sub(0x31);
        // The character walks; the one in the same slot of group 0 stays.
        let group = effects.game.enter_group(2);
        effects.game.write_u8((SPRITE_X_LO + SLOT).address(), 0x51);
        effects.game.leave_group(group);
        effects.arrow_in_wall(0);
        assert_eq!(effects.kind(0), STUCK);
        assert_eq!(effects.get_x(0).wrapping_sub(0x51), offset);
        // Gone with it.
        let group = effects.game.enter_group(2);
        effects.game.write_u8((SPRITE_STATE + SLOT).address(), 0);
        effects.game.leave_group(group);
        effects.arrow_in_wall(0);
        assert_eq!(effects.kind(0), 0);
        assert_eq!(effects.game.read_u8((SPRITE_STATE + SLOT).address()), 9);
    }

    #[test]
    fn pictures_convert_to_the_chips_format() {
        let mut group = CharacterGroup::new();
        assert!(
            group.picture_words()[..256]
                .iter()
                .step_by(2)
                .all(|word| *word == 0xf000)
        );
        group.pictures[4..8].copy_from_slice(&[1, 2, 3, 4]);
        group.pictures[EXTENDED_START - CEL_START + 9] = 2;
        let words = group.picture_words();
        assert_eq!(words[2..4], [0x0201, 0x0403]);
        assert_eq!(words[0x101], 2 << 2);
    }
}
