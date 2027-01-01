//! More characters than the original's sixteen.
//!
//! All character code works on sixteen fixed slots. A quest can ask for more
//! groups of sixteen: each is swapped into those same slots while it runs, so
//! the code needs no change. With one group nothing is ever swapped.

use crate::fields::store::Stored;
use crate::fields::{CHARACTER_COPIES, FAR_ORIGINS, Place};

use crate::characters::residents::ROOMS;
use crate::characters::sprite_state::{Character, Characters, SPRITE_CAPACITY};
use crate::drawing::cels::Cels;
use crate::drawing::reach::Places;
use crate::game::Game;
use crate::game_state::GameState;
use crate::state::delays::{Delay, LargeDelays};
use crate::state::numbers::{Amount, LargeAmounts};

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
fn all_places(characters: &dyn Stored) -> impl Iterator<Item = (usize, usize)> + use<> {
    let places = characters.places().iter().enumerate();
    places.flat_map(|(place, table)| (0..table.length).map(move |slot| (place, slot)))
}

fn picture_bytes() -> usize {
    Cels::default()
        .places()
        .iter()
        .map(|place| place.length)
        .sum()
}

fn all_bytes() -> usize {
    character_bytes() + table_bytes() + picture_bytes()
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
    pictures: Cels,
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
            pictures: Cels::default(),
            health: LargeAmounts::new(),
            delays: LargeDelays::new(),
            places: Places::default(),
        };
        group.pictures.hide_all();
        group
    }

    #[must_use]
    pub(crate) fn character(&self, slot: usize) -> &Character {
        self.characters.get(slot)
    }

    #[must_use]
    pub fn state(&self, slot: usize) -> u8 {
        self.character(slot).state
    }

    pub(crate) const fn pictures(&self) -> &Cels {
        &self.pictures
    }

    pub(crate) const fn places(&self) -> &Places {
        &self.places
    }

    /// This group's pictures in the graphics chip's format.
    #[must_use]
    pub fn picture_words(&self) -> [u16; 0x110] {
        self.pictures.current_words()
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
                pictures: Cels::default(),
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
        for which in crate::state::delays::CharacterDelay::ALL {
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
            group.pictures.hide_all();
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
                let pictures = all_places(&group.pictures)
                    .map(|(place, offset)| group.pictures.byte(place, offset));
                let tables = group.tables.iter().copied();
                characters.chain(tables).chain(pictures).collect::<Vec<_>>()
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
            for ((place, offset), &byte) in all_places(&group.pictures).zip(pictures) {
                group.pictures.set_byte(place, offset, byte);
            }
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

    pub fn exchange_with_group(&mut self, slot: usize, group: usize, stored_slot: usize) {
        self.bytes_mut()
            .exchange_character(slot, group - 1, stored_slot);
    }

    /// Gives an entered group its own picture list to draw on.
    pub fn exchange_pictures(&mut self, group: EnteredGroup) {
        let memory = self.bytes_mut();
        let stored = &mut memory.groups[group.number - 1];
        core::mem::swap(&mut memory.cels, &mut stored.pictures);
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
    use crate::drawing::cel::CelEnt;

    #[test]
    fn pictures_convert_to_the_chips_format() {
        let mut group = CharacterGroup::new();
        assert!(
            group.picture_words()[..256]
                .iter()
                .step_by(2)
                .all(|word| *word == 0xf000)
        );
        group.pictures.entries.0[1] = CelEnt {
            x: 1,
            y: 2,
            charnum: 3,
            flags: 4,
        };
        group.pictures.sizes.0[9] = 2;
        let words = group.picture_words();
        assert_eq!(words[2..4], [0x0201, 0x0403]);
        assert_eq!(words[0x101], 2 << 2);
    }
}
