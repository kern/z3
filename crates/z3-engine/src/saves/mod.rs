//! What an expanded quest saves beside the original's save file.
//!
//! The original's file has fixed room for each saved game. Amounts too large
//! for it and the memory of other worlds are kept here, next to a copy of the
//! saved game they belong to. A copied or erased saved game needs no care: an
//! entry is found by that copy, and dropped when no saved game matches it.

pub(crate) mod snapshot;

use crate::fields::SAVE_BLOCK_SIZE;
use crate::game_state::GameState;
use crate::overworld::land::{Arrival, Lands, Past, Visit};
use crate::overworld::worlds::{Remembered, Worlds, remembered_bytes};
use crate::quest::Quest;
use crate::state::delays::{Delay, LargeDelays};
use crate::state::facts::Facts;
use crate::state::numbers::{Amount, LargeAmounts};

/// How long the original's save file is.
pub const SAVE_FILE_SIZE: usize = 0x2000;
const SLOTS: usize = 3;

#[derive(Clone, Debug, Eq, PartialEq)]
struct Entry {
    block: Vec<u8>,
    amounts: LargeAmounts,
    worlds: Worlds,
    facts: Facts,
    lands: Lands,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct Saves(Vec<Entry>);

/// Writes and reads little-endian numbers.
struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn bytes(&mut self, length: usize) -> Option<&'a [u8]> {
        let (bytes, rest) = self.0.split_at_checked(length)?;
        self.0 = rest;
        Some(bytes)
    }
    fn number(&mut self) -> Option<u64> {
        let bytes = self.bytes(8)?.try_into().ok()?;
        Some(u64::from_le_bytes(bytes))
    }
    fn count(&mut self) -> Option<usize> {
        let count = usize::try_from(self.number()?).ok()?;
        // Everything counted takes at least a byte.
        (count <= self.0.len()).then_some(count)
    }
    fn amounts(&mut self) -> Option<LargeAmounts> {
        let mut amounts = LargeAmounts::new();
        for _ in 0..self.count()? {
            let amount = Amount::from_code(u16::try_from(self.number()?).ok()?)?;
            amounts.insert(amount, self.number()?.cast_signed());
        }
        Some(amounts)
    }
}

fn write(bytes: &mut Vec<u8>, number: u64) {
    bytes.extend(number.to_le_bytes());
}

fn write_facts(bytes: &mut Vec<u8>, facts: &Facts) {
    write(bytes, facts.numbers.len() as u64);
    for (&name, value) in &facts.numbers {
        write(bytes, name);
        write(bytes, value.cast_unsigned());
    }
    write(bytes, facts.clocks.len() as u64);
    for (&name, &turns) in &facts.clocks {
        write(bytes, name);
        write(bytes, turns);
    }
}

fn read_facts(reader: &mut Reader<'_>) -> Option<Facts> {
    let mut facts = Facts::default();
    for _ in 0..reader.count()? {
        let name = reader.number()?;
        facts.numbers.insert(name, reader.number()?.cast_signed());
    }
    for _ in 0..reader.count()? {
        let name = reader.number()?;
        facts.clocks.insert(name, reader.number()?);
    }
    Some(facts)
}

fn write_place(bytes: &mut Vec<u8>, (x, y): (i64, i64)) {
    write(bytes, x.cast_unsigned());
    write(bytes, y.cast_unsigned());
}

fn read_place(reader: &mut Reader<'_>) -> Option<(i64, i64)> {
    Some((
        reader.number()?.cast_signed(),
        reader.number()?.cast_signed(),
    ))
}

fn write_lands(bytes: &mut Vec<u8>, lands: &Lands, quest: &dyn Quest) {
    write(bytes, u64::from(lands.visit.is_some()));
    if let Some(visit) = &lands.visit {
        write(bytes, visit.arrival.land);
        write_place(bytes, visit.arrival.place);
    }
    write(bytes, lands.pasts.len() as u64);
    for (&land, past) in &lands.pasts {
        write(bytes, land);
        let changes = past.changes.iter();
        let changes: Vec<_> = changes
            .filter_map(|(&place, &tile)| {
                let name = quest.land(land).map_or(Some(tile), |land| land.name(tile));
                Some((place, name?))
            })
            .collect();
        write(bytes, changes.len() as u64);
        for (place, name) in changes {
            write_place(bytes, place);
            write(bytes, name);
        }
        write(bytes, past.gone.len() as u64);
        for &number in &past.gone {
            write(bytes, number);
        }
    }
}

fn read_lands(reader: &mut Reader<'_>, quest: &dyn Quest) -> Option<Lands> {
    let mut lands = Lands::default();
    if reader.number()? != 0 {
        lands.visit = Some(Visit::new(Arrival {
            land: reader.number()?,
            place: read_place(reader)?,
        }));
    }
    for _ in 0..reader.count()? {
        let land = reader.number()?;
        let mut past = Past::default();
        for _ in 0..reader.count()? {
            let place = read_place(reader)?;
            let name = reader.number()?;
            // What the quest no longer has is as it was in the beginning.
            if let Some(tile) = quest.land(land).map_or(Some(name), |land| land.named(name)) {
                past.changes.insert(place, tile);
            }
        }
        for _ in 0..reader.count()? {
            past.gone.insert(reader.number()?);
        }
        lands.pasts.insert(land, past);
    }
    Some(lands)
}

fn write_delays(bytes: &mut Vec<u8>, delays: &LargeDelays) {
    write(bytes, delays.len() as u64);
    for (delay, &turns) in delays {
        write(bytes, u64::from(delay.code()));
        write(bytes, turns);
    }
}

fn read_delays(reader: &mut Reader<'_>) -> Option<LargeDelays> {
    let mut delays = LargeDelays::new();
    for _ in 0..reader.count()? {
        let delay = Delay::from_code(u16::try_from(reader.number()?).ok()?)?;
        delays.insert(delay, reader.number()?);
    }
    Some(delays)
}

fn write_amounts(bytes: &mut Vec<u8>, amounts: &LargeAmounts) {
    bytes.extend((amounts.len() as u64).to_le_bytes());
    for (amount, value) in amounts {
        bytes.extend(u64::from(amount.code()).to_le_bytes());
        bytes.extend(value.to_le_bytes());
    }
}

fn write_worlds(bytes: &mut Vec<u8>, worlds: &Worlds) {
    bytes.extend(worlds.current.to_le_bytes());
    bytes.extend((worlds.others.len() as u64).to_le_bytes());
    for (world, remembered) in &worlds.others {
        bytes.extend(world.to_le_bytes());
        bytes.extend(&remembered.bytes);
        write_amounts(bytes, &remembered.keys);
    }
}

fn read_worlds(reader: &mut Reader<'_>) -> Option<Worlds> {
    let mut worlds = Worlds {
        current: reader.number()?,
        ..Worlds::default()
    };
    for _ in 0..reader.count()? {
        let world = reader.number()?;
        let remembered = Remembered {
            bytes: reader.bytes(remembered_bytes())?.to_vec(),
            keys: reader.amounts()?,
        };
        worlds.others.insert(world, remembered);
    }
    Some(worlds)
}

impl GameState {
    /// Keeps what belongs to a game just saved as `block`.
    pub(crate) fn keep_save(&mut self, block: &[u8], save_file: &[u8]) {
        let games = || {
            save_file
                .as_chunks::<SAVE_BLOCK_SIZE>()
                .0
                .iter()
                .take(SLOTS)
        };
        self.saves
            .0
            .retain(|entry| entry.block != block && games().any(|game| game[..] == entry.block));
        let amounts = self.large_amounts.iter();
        let amounts = amounts.filter(|(amount, _)| amount.is_saved());
        let amounts: LargeAmounts = amounts.map(|(&amount, &value)| (amount, value)).collect();
        if !amounts.is_empty() || self.has_wide_past() {
            self.saves.0.push(Entry {
                block: block.to_vec(),
                amounts,
                worlds: self.worlds.clone(),
                facts: self.facts.clone(),
                lands: Lands {
                    // The hero comes back at the start of the visit.
                    visit: self
                        .lands
                        .visit
                        .as_ref()
                        .map(|visit| Visit::new(visit.arrival)),
                    next: None,
                    pasts: self.lands.pasts.clone(),
                },
            });
        }
    }

    /// Keeps the game under a number, without a save screen. The host stores
    /// `save_file` together with [`Self::export_saves`].
    ///
    /// # Panics
    /// Panics if there is no such number.
    pub fn save_game(&mut self, number: usize, save_file: &mut [u8]) {
        assert!(number < SLOTS, "there are {SLOTS} saved games");
        let mut block = self.save_block();
        // Games that are alike otherwise must differ, as what is kept beside
        // them is found by their blocks. The original's sum of the block is
        // here, which only its own save screen writes and checks.
        block[SAVE_BLOCK_SIZE - 1] = number as u8 + 1;
        save_file[number * SAVE_BLOCK_SIZE..][..SAVE_BLOCK_SIZE].copy_from_slice(&block);
        self.keep_save(&block, save_file);
    }

    /// Continues a game kept with [`Self::save_game`]. False if there is none.
    pub fn continue_game(&mut self, number: usize, save_file: &[u8]) -> bool {
        let games = save_file.as_chunks::<SAVE_BLOCK_SIZE>().0;
        let game = games.get(number).filter(|_| number < SLOTS);
        let Some(block) = game.filter(|block| block.iter().any(|&byte| byte != 0)) else {
            return false;
        };
        self.load_saved_game(block);
        true
    }

    /// A game kept with [`Self::save_game`] as it would go on, to tell something
    /// about it. This game stays as it is.
    #[must_use]
    pub fn kept_game(&self, number: usize, save_file: &[u8]) -> Option<Self> {
        let mut game = Self::filled_for(self.active_quest(), 0);
        game.saves = self.saves.clone();
        game.continue_game(number, save_file).then_some(game)
    }

    /// Forgets a game kept with [`Self::save_game`].
    ///
    /// # Panics
    /// Panics if there is no such number.
    pub fn erase_game(&mut self, number: usize, save_file: &mut [u8]) {
        assert!(number < SLOTS, "there are {SLOTS} saved games");
        save_file[number * SAVE_BLOCK_SIZE..][..SAVE_BLOCK_SIZE].fill(0);
        let games = save_file.as_chunks::<SAVE_BLOCK_SIZE>().0;
        let kept = |entry: &Entry| games.iter().take(SLOTS).any(|game| game[..] == entry.block);
        self.saves.0.retain(kept);
    }

    /// Continues the saved game `block`.
    pub fn load_saved_game(&mut self, block: &[u8]) {
        self.load_save_block(block);
        self.restore_save(block);
    }

    /// Restores what belongs to the saved game `block`.
    pub(crate) fn restore_save(&mut self, block: &[u8]) {
        let entry = self.saves.0.iter().find(|entry| entry.block == block);
        let (amounts, worlds, facts, lands) =
            entry.cloned().map_or_else(Default::default, |entry| {
                (entry.amounts, entry.worlds, entry.facts, entry.lands)
            });
        self.large_amounts = amounts;
        self.large_delays.clear();
        self.worlds = worlds;
        self.facts = facts;
        self.lands = lands;
        self.choose_rules();
    }

    /// What to store beside the save file. Empty for the original quest.
    #[must_use]
    pub fn export_saves(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        for entry in &self.saves.0 {
            bytes.extend(&entry.block);
            write_amounts(&mut bytes, &entry.amounts);
            write_worlds(&mut bytes, &entry.worlds);
            write_facts(&mut bytes, &entry.facts);
            let rules = self.rules_in(entry.worlds.current).rules();
            write_lands(&mut bytes, &entry.lands, rules);
        }
        bytes
    }

    /// Takes back [`Self::export_saves`]. Returns whether it was complete.
    pub fn import_saves(&mut self, bytes: &[u8]) -> bool {
        let mut reader = Reader(bytes);
        let mut entries = Vec::new();
        while !reader.0.is_empty() {
            let mut read = || {
                let block = reader.bytes(SAVE_BLOCK_SIZE)?.to_vec();
                let amounts = reader.amounts()?;
                let worlds = read_worlds(&mut reader)?;
                let facts = read_facts(&mut reader)?;
                let rules = self.rules_in(worlds.current).rules();
                Some(Entry {
                    block,
                    amounts,
                    worlds,
                    facts,
                    lands: read_lands(&mut reader, rules)?,
                })
            };
            let Some(entry) = read() else {
                return false;
            };
            entries.push(entry);
        }
        self.saves = Saves(entries);
        true
    }

    /// Whether anything happened that the original's save has no place for.
    fn has_wide_past(&self) -> bool {
        self.worlds != Worlds::default()
            || self.facts != Facts::default()
            || self.lands != Lands::default()
    }

    /// Whether the quest can have more than the original's state has room for.
    #[must_use]
    pub fn may_go_beyond(&self) -> bool {
        !self.other_groups().is_empty()
            || self.limits().is_some()
            || !self.large_delays.is_empty()
            || self.has_wide_past()
    }

    /// Everything the original's state has no room for, for a save state.
    #[must_use]
    pub fn export_beyond(&self) -> Vec<u8> {
        let mut bytes = self.export_groups();
        if !self.large_amounts.is_empty() || !self.large_delays.is_empty() || self.has_wide_past() {
            write_amounts(&mut bytes, &self.large_amounts);
            write_worlds(&mut bytes, &self.worlds);
            write_facts(&mut bytes, &self.facts);
            write_lands(&mut bytes, &self.lands, self.quest());
            write_delays(&mut bytes, &self.large_delays);
        }
        bytes
    }

    /// Restores [`Self::export_beyond`].
    pub fn import_beyond(&mut self, bytes: &[u8]) {
        let (groups, rest) = bytes.split_at(self.group_bytes().min(bytes.len()));
        self.import_groups(groups);
        let mut reader = Reader(rest);
        self.large_amounts = reader.amounts().unwrap_or_default();
        self.worlds = read_worlds(&mut reader).unwrap_or_default();
        self.facts = read_facts(&mut reader).unwrap_or_default();
        self.choose_rules();
        self.lands = read_lands(&mut reader, self.quest()).unwrap_or_default();
        self.large_delays = read_delays(&mut reader).unwrap_or_default();
    }
}
