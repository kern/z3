//! Everything the rules of the original quest can be asked, and which part of
//! the game's state each question comes from.

use crate::mapping::{OriginalImage, OriginalPlace};
use std::collections::{HashMap, HashSet};

use z3_engine::fields::{self as at, Field};
use z3_engine::game_state::GameState;
use z3_engine::quest::Quest;
use z3_game::original_quest::OriginalQuest;

use crate::rule_probe::{ARGUMENTS, Asked, Key, RULES};

/// One value written into the state, as bytes at original addresses.
pub type Change = (usize, u8);

fn byte(field: Field, value: u8) -> Vec<Change> {
    vec![(field.address(), value)]
}

fn word(field: Field, value: u16) -> Vec<Change> {
    let [low, high] = value.to_le_bytes();
    vec![(field.address(), low), (field.address() + 1, high)]
}

pub fn apply(memory: &mut GameState, changes: &[Change]) {
    for &(address, value) in changes {
        memory.legacy_write(address, value);
    }
}

/// Values an argument can take in play.
fn argument_values(rule: &str, argument: &str) -> Vec<i64> {
    let special_areas = [0x180, 0x181, 0x182, 0x183, 0x189];
    match argument {
        "room" if rule == "chest_game" => vec![0, 6, 0x18],
        "room" if rule == "special_area_room" => vec![0x180, 0x181, 0x182, 0x183, 0x189, 0x1010],
        // Asked together with a screen: every room that is treated specially, and
        // a few that are not.
        "room" if matches!(rule, "outdoor_arrival" | "overlay" | "screen_look") => {
            let mut rooms = vec![0, 1, 0x12, 0x18, 0x1f, 0x2f, 0xe1, 0xe3, 0x104, 0x10d];
            if rule != "outdoor_arrival" {
                rooms.extend(special_areas);
            }
            rooms
        }
        "room" => (0..0x128).chain(special_areas).collect(),
        "area" => special_areas.to_vec(),
        "screen" if rule == "ordinary_secrets" => (0..0x40).collect(),
        "screen" if rule == "outdoor_arrival" => (0..0x80).collect(),
        // On the others C stops: they have none.
        "screen" if rule == "draw_lasting_change" => (0..0x80)
            .filter(|screen| ![114, 115, 116, 117, 118, 122, 124, 125, 126, 127].contains(screen))
            .collect(),
        "screen" => (0..0x82).collect(),
        "follower" => (0..15).collect(),
        "dungeon"
            if [
                "key_slot",
                "keeps_death_count_after",
                "prize_lands_mid_quadrant",
            ]
            .contains(&rule) =>
        {
            (0..28).step_by(2).collect()
        }
        "dungeon" if rule.ends_with("dungeon_prize") => (0..13).collect(),
        "dungeon" => (0..14).collect(),
        "item" if rule == "item_name" => (0..21).collect(),
        // For chests that hold something else once their item is owned. In this
        // quest the story keeps none of those items, so nobody asks.
        "item" if rule == "has_story_item" => vec![],
        // The other two prizes do not come this way.
        "item" if rule == "prize_picture" => (0..76)
            .filter(|item| ![0x0f, 0x10].contains(item))
            .collect(),
        "item" => (0..76).collect(),
        "kind" if rule == "overlord_start" => (1..28).collect(),
        "kind" => (0..0xf3).collect(),
        "secret" => (1..23).collect(),
        "prize" => (0..7).collect(),
        "icon" => (0..7).collect(),
        "spell" | "second_world" | "by_mirror" => vec![0, 1],
        "moment" => (0..5).collect(),
        "message" => (0..8).collect(),
        "module" => (0..28).collect(),
        "entrance" => (0..0x85).collect(),
        "song" | "entrance_song" => vec![2, 3, 5, 7, 9, 13, 16, 17, 18, 20, 0xff],
        "starting_point" => (0..7).collect(),
        "overlay" => (0x93..=0x9f).chain([0xb5, 0xbe]).collect(),
        "source" => (0..4).collect(),
        // C reads outside its list for items that are not owned; the menu does
        // not stop at them.
        "level" if rule == "item_name" => (1..9).collect(),
        "level" => (0..9).collect(),
        "cell" => vec![1],
        "room_state" => vec![0, 0x1000, 0x2000, 0x3000, 0x8000, 0xffff],
        "position" if rule == "has_buried_item" => vec![0x490, 0x492, 0x494],
        "position" => vec![0x826, 0x5a0, 0x81a, 0x400],
        "tile" => vec![0x105, 0x1e4, 0xad, 0xb9, 0x17c, 0x20],
        "x" => vec![0x1ce, 0x1cf, 0x200, 0x22f, 0x230],
        "y" => vec![0x75f, 0x760, 0x7a0, 0x7df, 0x7e0],
        _ => panic!("no values for {argument} of {rule}"),
    }
}

/// Parts of the state that the story depends on, each with its values.
fn story() -> Vec<Vec<Change>> {
    let mut all = Vec::new();
    let mut bytes = |field: Field, values: &[u8]| {
        all.extend(values.iter().map(|&value| byte(field, value)));
    };
    bytes(Field::original(0xf3c5), &[0, 1, 2, 3, 4]);
    bytes(Field::original(0xf3c6), &[0, 1, 0x10, 0x3f]);
    bytes(
        at::SAVEGAME_MAP_ICONS_INDICATOR,
        &[0, 1, 2, 3, 4, 5, 6, 7, 8],
    );
    bytes(at::LINK_SWORD_TYPE, &[0, 1, 2, 3, 4]);
    bytes(at::LINK_WHICH_PENDANTS, &[0, 1, 2, 3, 4, 5, 6, 7]);
    bytes(at::LINK_HAS_CRYSTALS, &[0, 1, 2, 4, 8, 16, 32, 64, 127]);
    bytes(at::LINK_ITEM_MOON_PEARL, &[0, 1]);
    bytes(at::LINK_ITEM_MIRROR, &[0, 1, 2]);
    bytes(at::LINK_ITEM_MUSHROOM, &[0, 1, 2]);
    bytes(Field::original(0xf3ca), &[0, 0x40]);
    bytes(at::WHICH_STARTING_POINT, &[0, 1, 5]);
    for item in [
        at::LINK_ITEM_BOW,
        at::LINK_ITEM_GLOVES,
        at::LINK_ITEM_HOOKSHOT,
        at::LINK_ITEM_HAMMER,
        at::LINK_ITEM_CANE_SOMARIA,
        at::LINK_ITEM_FIRE_ROD,
        at::LINK_ARMOR,
        at::LINK_SHIELD_TYPE,
    ] {
        bytes(item, &[0, 1, 2, 3]);
    }
    bytes(at::LINK_HEART_PIECES, &[0, 1, 2, 3]);
    bytes(at::QUEUED_MUSIC_CONTROL, &[0, 0xf2]);
    bytes(at::PLAYER_IS_INDOORS, &[0, 1]);
    for screen in [2, 7, 0x3b, 0x43, 0x47, 0x5b, 0x62, 0x70, 0x7b, 0x80] {
        bytes(at::SAVE_OW_EVENT_INFO + screen, &[0, 0x20, 0x40]);
    }
    for room in [40, 101, 267] {
        bytes(at::SAVE_DUNG_INFO + room * 2, &[0, 0x80]);
        bytes(at::SAVE_DUNG_INFO + room * 2 + 1, &[0, 1]);
    }
    all.push(word(at::AREA_PUZZLE_PROGRESS, 0));
    all.push(word(at::AREA_PUZZLE_PROGRESS, 2));
    all.push(word(at::AREA_PUZZLE_PROGRESS, 4));
    all.push(word(at::AREA_PUZZLE_PROGRESS, 21));
    all.push(word(at::AREA_PUZZLE_PROGRESS, 0xffff));
    for room in [0xffu16, 0x10f, 0x110, 0x112, 0x11f, 0x100] {
        let mut shop = word(at::DUNGEON_ROOM_INDEX, room);
        shop.extend(byte(at::PLAYER_IS_INDOORS, 1));
        all.push(shop);
    }
    // Just inside and just outside the places where spells open the way.
    for (screen, x, y, reach) in [(0x70, 0x128, 0xcf0, 16), (0x47, 0xf08, 0xf4, 12)] {
        for (dx, dy) in [(0, 0), (15, 0), (16, 0), (0, reach - 1), (0, reach)] {
            let mut spot = byte(at::OVERWORLD_SCREEN_INDEX, screen);
            spot.extend(word(at::LINK_X_COORD, x + dx));
            spot.extend(word(at::LINK_Y_COORD, y + dy));
            all.push(spot);
        }
    }
    all
}

/// An answer that has to be seen, and the story state that leads to it.
#[derive(Clone, Debug)]
pub struct Requirement {
    pub asked: Asked,
    pub story: Vec<Change>,
    /// What it is needed for.
    pub values: Vec<Value>,
}

/// One value of an answer, given one argument: rule, which argument and what it
/// was, name and value. Each argument has to be seen with each value it leads
/// to, but not together with every value of the other arguments.
pub type Value = (u16, usize, i64, String, String);

/// The value, or one that means the same to the game.
pub(crate) fn meaning(rule: u16, value: &str) -> String {
    // The music fades out for every number but one.
    let fades = RULES[usize::from(rule)] == "doorway_song_change"
        && value.starts_with("0x")
        && value != "0xf2";
    if fades { "fade" } else { value }.to_owned()
}

/// What a proven value shows.
pub fn values(key: Key, name: &str, value: &str) -> impl Iterator<Item = Value> {
    let count = ARGUMENTS[usize::from(key.rule)].len().max(1);
    let (name, value) = (name.to_owned(), meaning(key.rule, value));
    (0..count).flat_map(move |position| {
        let (name, value) = (name.clone(), value.clone());
        [key.arguments[position], ANY].map(|argument| {
            let (name, value) = (name.clone(), value.clone());
            (key.rule, position, argument, name, value)
        })
    })
}

/// Asks a rule. Questions that C has no answer to either stop the rule.
fn ask(rule: usize, numbers: [i64; 3], memory: &GameState) -> Option<Asked> {
    let ask = || crate::rule_probe::ask(rule, numbers, memory);
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(ask)).ok()
}

fn questions(rule: usize) -> Vec<[i64; 3]> {
    let mut all = vec![[0; 3]];
    for (position, argument) in ARGUMENTS[rule].iter().enumerate() {
        let values = argument_values(RULES[rule], argument);
        all = all
            .iter()
            .flat_map(|base| {
                values.iter().map(move |&value| {
                    let mut numbers = *base;
                    numbers[position] = value;
                    numbers
                })
            })
            .collect();
    }
    all
}

/// Every special value a rule can answer with, each with one way to get it.
///
/// Where most places get the same answer, that answer has to be seen at one of
/// them. Every place with another answer has to be seen itself.
#[must_use]
pub fn requirements(rule: usize, bases: &[GameState]) -> Vec<Requirement> {
    let mut survey = Survey {
        rule,
        questions: questions(rule),
        seen: HashSet::new(),
        found: Vec::new(),
    };
    for memory in bases {
        survey.note(memory, &[]);
        if !is_live(rule) {
            break;
        }
        let story = story();
        let mut busy = Vec::new();
        for change in &story {
            let mut changed = memory.clone();
            apply(&mut changed, change);
            if survey.note(&changed, change) {
                busy.push(change);
            }
        }
        if matches!(RULES[rule], "progress_panel" | "charm_icon") {
            continue;
        }
        // Two conditions at once, among those that change an answer at all.
        for (position, first) in busy.iter().enumerate() {
            for second in &busy[position + 1..] {
                let both: Vec<_> = first.iter().chain(*second).copied().collect();
                let mut changed = memory.clone();
                apply(&mut changed, &both);
                survey.note(&changed, &both);
            }
        }
    }
    survey.found
}

struct Survey {
    rule: usize,
    questions: Vec<[i64; 3]>,
    seen: HashSet<Value>,
    found: Vec<Requirement>,
}

/// Stands for any one of the arguments that share the most common answer.
const ANY: i64 = -1;

impl Survey {
    /// Asks everything in one state. True if an answer was new.
    fn note(&mut self, memory: &GameState, story: &[Change]) -> bool {
        let rule = self.rule;
        let answers: Vec<_> = self
            .questions
            .iter()
            .filter_map(|&numbers| ask(rule, numbers, memory))
            .collect();
        let names = ARGUMENTS[rule];
        let common: Vec<_> = (0..names.len().max(1))
            .map(|position| match names.get(position) {
                Some(&name) if names.len() > 1 || is_place(name) => common(&answers, position),
                _ => HashMap::new(),
            })
            .collect();
        let mut any = false;
        for asked in answers {
            let mut values = Vec::new();
            for leaf in asked.leaves.iter().filter(|leaf| leaf.special) {
                for (position, common) in common.iter().enumerate() {
                    let row = (others(&asked.key, position), leaf.name.clone());
                    let is_common = common.get(&row).is_some_and(|value| *value == leaf.value);
                    let argument = if is_common {
                        ANY
                    } else {
                        asked.key.arguments[position]
                    };
                    let (name, value) = (leaf.name.clone(), meaning(asked.key.rule, &leaf.value));
                    let value = (rule as u16, position, argument, name, value);
                    if self.seen.insert(value.clone()) {
                        values.push(value);
                    }
                }
            }
            if !values.is_empty() {
                any = true;
                self.found.push(Requirement {
                    asked,
                    story: story.to_vec(),
                    values,
                });
            }
        }
        any
    }
}

fn is_place(argument: &str) -> bool {
    matches!(argument, "room" | "screen" | "area" | "entrance")
}

type Row = ([i64; 3], String);

fn others(key: &Key, position: usize) -> [i64; 3] {
    let mut others = key.arguments;
    others[position] = ANY;
    others
}

/// The answer that more than half of all values of one argument lead to.
fn common(answers: &[Asked], position: usize) -> HashMap<Row, String> {
    let mut counts = HashMap::<Row, HashMap<&str, usize>>::new();
    let mut totals = HashMap::<[i64; 3], usize>::new();
    for asked in answers {
        let others = others(&asked.key, position);
        *totals.entry(others).or_default() += 1;
        for leaf in &asked.leaves {
            let row = counts.entry((others, leaf.name.clone())).or_default();
            *row.entry(&leaf.value).or_default() += 1;
        }
    }
    counts
        .into_iter()
        .filter_map(|(row, values)| {
            let (value, count) = values.into_iter().max_by_key(|&(_, count)| count)?;
            let is_common = count > 1 && count * 2 > totals[&row.0];
            is_common.then(|| (row, value.to_owned()))
        })
        .collect()
}

fn is_live(rule: usize) -> bool {
    crate::rule_probe::KINDS[rule] != "pure"
}

/// A character of this kind appears in a slot, as if it had just been placed.
fn appears(slot: usize, kind: u8) -> Vec<Change> {
    const APPEARING: u8 = 8;
    // Everything a character remembers, except where it is and its slot data.
    let mut changes: Vec<Change> = (0xd80..0xfa0)
        .step_by(16)
        .filter(|list| ![0xdd0, 0xe20, 0xe30, 0xf20].contains(list))
        .map(|list| (list + slot, 0))
        .collect();
    changes.push((0xdd0 + slot, APPEARING));
    changes.push((0xe20 + slot, kind));
    changes.push((0xe30 + slot, 0));
    changes
}

/// How to make the game ask about `wanted` where it was about to ask about
/// `usual`.
#[must_use]
pub fn redirect(rule: usize, usual: [i64; 3], wanted: [i64; 3], memory: &GameState) -> Vec<Change> {
    let mut changes = Vec::new();
    for (position, argument) in ARGUMENTS[rule].iter().enumerate() {
        let (from, to) = (usual[position], wanted[position]);
        if from == to {
            continue;
        }
        let (low, wide) = (to as u8, to as u16);
        // Every slot of a list that holds the usual value.
        let slots = |list: Field, count: usize| {
            (0..count)
                .filter(|&slot| memory.get_u8(list + slot) == from as u8)
                .map(|slot| (list.address() + slot, low))
                .collect::<Vec<_>>()
        };
        changes.extend(match *argument {
            "room" | "area" => {
                let mut all = word(at::DUNGEON_ROOM_INDEX, wide);
                all.extend(word(at::DUNGEON_ROOM_INDEX2, wide));
                all
            }
            "screen" => {
                let mut all = word(at::OVERWORLD_SCREEN_INDEX, wide);
                all.extend(word(at::OVERWORLD_AREA_INDEX, wide));
                all
            }
            "follower" => byte(at::FOLLOWER_INDICATOR, low),
            "dungeon" => {
                let doubled = if RULES[rule] == "key_slot"
                    || RULES[rule] == "keeps_death_count_after"
                    || RULES[rule] == "prize_lands_mid_quadrant"
                {
                    low
                } else {
                    low * 2
                };
                let mut all = byte(at::CUR_PALACE_INDEX_X2, doubled);
                // The lowest floor, which every building has.
                if let Ok(palace) = usize::try_from(to)
                    && palace < 14
                {
                    let below = OriginalQuest.dungeon_facts(palace).floors & 0xf;
                    all.extend(byte(at::DUNG_CUR_FLOOR, (below as u8).wrapping_neg()));
                }
                all
            }
            // Only the one that acts first: many of a kind that is always alone
            // would fill the list of characters.
            "kind" => slots(at::SPRITE_TYPE, 16)
                .into_iter()
                .max_by_key(|&(address, _)| address)
                .into_iter()
                .flat_map(|(address, kind)| appears(address - at::SPRITE_TYPE.address(), kind))
                .collect(),
            "item" => {
                let mut all = slots(at::ANCILLA_ITEM_TO_LINK, 10);
                all.extend(byte(at::LINK_RECEIVEITEM_INDEX, low));
                all
            }
            "entrance" => word(at::WHICH_ENTRANCE, wide),
            "module" => byte(at::MAIN_MODULE_INDEX, low),
            "x" => word(at::LINK_X_COORD, wide),
            "y" => word(at::LINK_Y_COORD, wide),
            "starting_point" => byte(at::WHICH_STARTING_POINT, low),
            "source" => byte(at::ITEM_RECEIPT_METHOD, low),
            "overlay" => byte(at::OVERLAY_INDEX, low),
            _ => Vec::new(),
        });
    }
    changes
}
