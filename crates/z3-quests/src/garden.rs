//! Slime Garden: three gardens full of slimes, and their queen, who has more
//! health than a byte can count.

use std::ops::Range;
use std::sync::{Arc, LazyLock};

use z3_engine::artwork::Image;
use z3_engine::delays::{CharacterDelay, Delay};
use z3_engine::fields as at;
use z3_engine::game::Game;
use z3_engine::game_state::GameState;
use z3_engine::integration::IntegratedGame;
use z3_engine::land::{Arrival, Ground, Inhabitant, Land, TILE_SIZE, Tile, TileLook, TilePlace};
use z3_engine::numbers::{Amount, Limits};
use z3_engine::quest::{ActiveQuest, Quest};
use z3_engine::scenes::QuestScenes;
use z3_engine::sprite::{Sprite, SpriteSpawnInfo};
use z3_engine::sprite_state::SpriteInitialProperties;

use crate::art;
use crate::kit::{self, Beginning, Host, facts, standing_on};
use crate::sheet::{picture, pictures};
use crate::{pilot, sounds};

pub const QUEST: ActiveQuest = ActiveQuest::new(&SlimeGarden);
pub const QUEEN_HEALTH: i64 = 3000;
const BLOW: i64 = 100;

const GREETING: &str = "Slimes are eating the\n\
garden! Take your sword.\n\
Drive out their queen.";
const DONE: &str = "The queen is gone, and\n\
the garden is yours.\n\
Well fought!";

const SLIME: u8 = 0;
const RED_SLIME: u8 = 1;
const QUEEN: u8 = 2;
const HEART: u8 = 3;
/// Raises the number of hearts.
const BIG_HEART: u8 = 4;

/// `#` hedge, `.` grass, `,` flowers, `o` bush, `~` pond, `G` gate, `@` hero,
/// `s` and `r` slimes, `h` big heart, `Q` queen.
const MAP: [&str; 45] = [
    "##############################",
    "##############################",
    "##..........................##",
    "##..o....................o..##",
    "##..........................##",
    "##.........,......,.........##",
    "##..........................##",
    "##............Q.............##",
    "##..........................##",
    "##.........,......,.........##",
    "##..........................##",
    "##..o....................o..##",
    "##..........................##",
    "##..........................##",
    "##############GG##############",
    "##############..##############",
    "##.........................,##",
    "##.oo....r..........r...oo..##",
    "##.oh..............,....ho..##",
    "##.oo......~~~~~~~......oo..##",
    "##....,....~~~~~~~..........##",
    "##.........~~~~~~~....,.....##",
    "##..s......~~~~~~~.......s..##",
    "##..........................##",
    "##.......r..........r.......##",
    "##..,.......................##",
    "##############GG##############",
    "##############..##############",
    "##..........................##",
    "##.oo...............,...oo..##",
    "##.oo..s............s...oo..##",
    "##......,...................##",
    "##..........oooooo..........##",
    "##...s......o....o......s...##",
    "##..........o....o..........##",
    "##..........oo..oo...,......##",
    "##...,......................##",
    "##..........................##",
    "##.oo.......................##",
    "##.oo.........@.........oo..##",
    "##......................oo..##",
    "##...........,..............##",
    "##..........................##",
    "##############################",
    "##############################",
];

const HEDGE: Tile = 0;
const GRASS: Tile = 1;
const FLOWERS: Tile = 2;
const BUSH: Tile = 3;
const POND: Tile = 4;
const GATE: Tile = 5;
const STUBBLE: Tile = 6;

#[must_use]
pub fn content() -> Vec<u8> {
    kit::content(&[GREETING, DONE])
}

fn find(letters: &str) -> Vec<(char, TilePlace)> {
    let rows = (0..).zip(MAP);
    rows.flat_map(|(row, line)| {
        (0..)
            .zip(line.chars())
            .map(move |(at, letter)| (letter, (at, row)))
    })
    .filter(|(letter, _)| letters.contains(*letter))
    .collect()
}

#[derive(Debug)]
struct Garden {
    looks: Vec<TileLook>,
    inhabitants: Vec<Inhabitant>,
}

static GARDEN: LazyLock<Garden> = LazyLock::new(|| Garden {
    looks: (HEDGE..=STUBBLE).map(look).collect(),
    inhabitants: (0..)
        .zip(find("srhQ"))
        .map(|(number, (letter, (column, row)))| Inhabitant {
            number,
            kind: match letter {
                's' => SLIME,
                'r' => RED_SLIME,
                'Q' => QUEEN,
                _ => BIG_HEART,
            },
            place: (column * TILE_SIZE, row * TILE_SIZE),
            returns: false,
        })
        .collect(),
});

fn look(tile: Tile) -> TileLook {
    let one = |name| vec![picture(name)];
    let (ground, images) = match tile {
        HEDGE => (Ground::Wall, one("hedge")),
        FLOWERS => (Ground::Open, one("flowers-1")),
        BUSH => (Ground::Bush, one("bush")),
        POND => (Ground::Wall, pictures("pond")),
        GATE => (Ground::Wall, one("gate")),
        STUBBLE => (Ground::Open, one("stubble")),
        _ => (Ground::Open, one("grass-1")),
    };
    TileLook {
        ground,
        images,
        becomes: (tile == BUSH).then_some(STUBBLE),
        ..TileLook::default()
    }
}

impl Land for Garden {
    fn tile(&self, (column, row): TilePlace) -> Tile {
        let line = usize::try_from(row).ok().and_then(|row| MAP.get(row));
        let letter = usize::try_from(column)
            .ok()
            .and_then(|column| line?.as_bytes().get(column));
        match letter {
            None | Some(b'#') => HEDGE,
            Some(b',') => FLOWERS,
            Some(b'o') => BUSH,
            Some(b'~') => POND,
            Some(b'G') => GATE,
            _ => GRASS,
        }
    }
    fn look(&self, tile: Tile) -> &TileLook {
        &self.looks[tile as usize]
    }
    fn bounds(&self) -> Option<[Range<i64>; 2]> {
        Some([0..MAP[0].len() as i64, 0..MAP.len() as i64])
    }
    fn inhabitants(&self, [columns, rows]: [Range<i64>; 2]) -> Vec<Inhabitant> {
        let all = self.inhabitants.iter().copied();
        all.filter(|someone| {
            let (x, y) = someone.place;
            columns.contains(&(x / TILE_SIZE)) && rows.contains(&(y / TILE_SIZE))
        })
        .collect()
    }
}

#[derive(Debug)]
struct SlimeGarden;

impl Quest for SlimeGarden {
    fn name(&self) -> &'static str {
        "Slime Garden"
    }
    fn land(&self, land: u64) -> Option<&'static dyn Land> {
        (land == 0).then(|| &*GARDEN as &dyn Land)
    }
    fn room_is_lit(&self, _memory: &GameState, _room: u16) -> bool {
        true
    }
    fn sprite_stats(&self, kind: u8) -> SpriteInitialProperties {
        match kind {
            HEART | BIG_HEART => kit::thing(),
            _ => kit::enemy(u8::from(kind != SLIME)),
        }
    }
    fn limits(&self, _memory: &GameState) -> Option<Limits> {
        Some(Limits {
            money: 0,
            health: 100 * kit::HEART,
            magic: 0,
            bombs: 0,
            arrows: 0,
        })
    }
    fn character_health(&self, kind: u8) -> Option<i64> {
        match kind {
            SLIME => Some(2 * BLOW),
            RED_SLIME => Some(3 * BLOW),
            QUEEN => Some(QUEEN_HEALTH),
            _ => None,
        }
    }
    fn hit_strength(&self, _memory: &GameState, _slot: usize, _damage: u8) -> i64 {
        BLOW
    }
    fn on_tile_worked(&self, memory: &mut GameState, _place: Arrival, _tile: Tile) {
        kit::play(memory, sounds::CUT);
    }
}

struct Pictures {
    slimes: [Vec<Arc<Image>>; 2],
    queen: Vec<Arc<Image>>,
    heart: Arc<Image>,
    big_heart: Arc<Image>,
}

static PICTURES: LazyLock<Pictures> = LazyLock::new(|| Pictures {
    slimes: [pictures("slime"), pictures("red-slime")],
    queen: pictures("queen"),
    heart: picture("heart"),
    big_heart: picture("big-heart"),
});

#[derive(Debug, Default)]
pub struct Scenes;

impl QuestScenes for Scenes {
    type Action = core::convert::Infallible;

    fn run_module(
        runner: &mut IntegratedGame<'_, '_, Host<'_, Self>>,
        game: &mut Game<'_>,
        _module: u8,
    ) {
        kit::begin(runner, game, &beginning());
    }

    fn run_sprite(host: &mut Host<'_, Self>, game: &mut Game<'_>, slot: usize, kind: u8) {
        let (x, y) = game.memory().character_place(slot);
        let pictures = &*PICTURES;
        let moment = usize::from(game.get_u8(at::FRAME_COUNTER) / 12 % 2);
        let blinks = game.sprite(slot).hit_timer() & 2 != 0;
        let (image, feet) = match kind {
            SLIME | RED_SLIME => (&pictures.slimes[usize::from(kind)][moment], 16),
            QUEEN => (&pictures.queen[moment], 24),
            HEART => (&pictures.heart, 12),
            _ => (&pictures.big_heart, 15),
        };
        if !blinks {
            kit::stand(game.bytes_mut(), image, (x + 8, y + feet));
        }
        match kind {
            SLIME => kit::prowl(host, game, slot, (8, 72)),
            RED_SLIME => kit::prowl(host, game, slot, (11, 88)),
            QUEEN => run_queen(host, game, slot),
            _ => {
                if kit::is_taken(host, game, slot) {
                    let state = game.bytes_mut();
                    if kind == BIG_HEART {
                        state.add_amount(Amount::MaxHealth, kit::HEART);
                        kit::heal(state, i64::MAX / 2);
                    }
                    kit::heal(state, kit::HEART);
                }
            }
        }
    }

    /// Every other slime leaves a heart.
    fn finish_sprite_death(
        _host: &mut Host<'_, Self>,
        game: &mut Game<'_>,
        slot: usize,
        kind: u8,
    ) -> bool {
        const KILLED: u64 = 1;
        if !matches!(kind, SLIME | RED_SLIME) {
            return false;
        }
        let state = game.bytes_mut();
        state.add_number(KILLED, 1);
        if state.number(KILLED) % 2 != 0 {
            return false;
        }
        game.set_sprite_kind(slot, HEART);
        game.set_sprite_state(slot, 8);
        true
    }

    fn end_turn(_host: &mut Host<'_, Self>, game: &mut Game<'_>) {
        kit::end_turn(game, &beginning());
        let state = game.bytes_mut();
        if state.current_land().is_none() {
            return;
        }
        open_gates(state);
        show_queen_health(state);
        if queen_is_gone(state) && !state.flag(facts::WON) && kit::is_playing(state) {
            state.set_flag(facts::WON, true);
            state.set_flag(facts::SAVE, true);
            kit::play(state, sounds::WON);
            kit::say(game, 1);
        }
    }
}

fn beginning() -> Beginning {
    let (_, start) = find("@")[0];
    Beginning {
        arrival: Arrival {
            land: 0,
            place: standing_on(start),
        },
        hearts: 5,
        song: sounds::GARDEN_SONG,
        greeting: 0,
    }
}

/// She chases the hero and sends a slime every ten seconds.
fn run_queen(host: &mut Host<'_, Scenes>, game: &mut Game<'_>, slot: usize) {
    const BETWEEN: u64 = 600;
    let delay = Delay::Character(CharacterDelay::Main, slot as u8);
    if kit::is_playing(game.memory()) && game.memory().delay(delay) == 0 {
        game.bytes_mut().set_delay(delay, BETWEEN);
        let slimes = (0..16).filter(|&slot| {
            let slime = game.sprite(slot);
            slime.state() != 0 && slime.kind() == SLIME
        });
        if slimes.count() < 3 {
            let mut queen = Sprite::new(game.bytes_mut(), host);
            let slime =
                queen.sprite_spawn_dynamically(slot, SLIME, &mut SpriteSpawnInfo::default());
            if let Ok(slime) = usize::try_from(slime) {
                let place = game.memory().character_place(slot);
                game.bytes_mut().place_character(slime, place);
            }
        }
    }
    kit::prowl(host, game, slot, (12, 200));
}

/// The gate below each row opens once everyone below it is gone.
fn open_gates(state: &mut GameState) {
    for (_, place) in find("G") {
        if state.land_tile(place) != Some(GATE) {
            continue;
        }
        let mut below = GARDEN.inhabitants.iter().filter(|someone| {
            matches!(someone.kind, SLIME | RED_SLIME) && someone.place.1 > place.1 * TILE_SIZE
        });
        if below.all(|someone| state.is_gone(0, someone.number)) {
            state.set_land_tile(0, place, GRASS);
            kit::play(state, sounds::OPENED);
            state.set_return_place(standing_on((place.0, place.1 + 2)));
            state.set_flag(facts::SAVE, true);
        }
    }
}

fn queen_slot(state: &GameState) -> Option<usize> {
    let present = |slot: &usize| {
        let place = |table: at::Field| state.get_u8(table + *slot);
        place(at::SPRITE_STATE) == 9 && place(at::SPRITE_TYPE) == QUEEN
    };
    (0..16).find(present)
}

fn show_queen_health(state: &mut GameState) {
    let Some(slot) = queen_slot(state) else {
        return;
    };
    let health = state.amount(Amount::CharacterHealth(slot as u8));
    let part = (health * 120 / QUEEN_HEALTH) as i32;
    let bar = art::paint(124, 8, |x, y| match (x, y) {
        (0 | 123, _) | (_, 0 | 7) => [20, 14, 30, 255],
        _ if x <= part + 1 => art::shade([186, 90, 220], 30 - y * 8),
        _ => [60, 50, 66, 255],
    });
    kit::show_on_screen(state, &bar, 66, 206);
    kit::write(state, &format!("Queen {health}"), 66, 194, kit::LIGHT);
}

#[must_use]
pub fn queen_is_gone(state: &GameState) -> bool {
    let queen = GARDEN
        .inhabitants
        .iter()
        .find(|someone| someone.kind == QUEEN);
    queen.is_some_and(|queen| state.is_gone(0, queen.number))
}

/// The buttons to press now to win.
#[must_use]
pub fn autopilot(state: &GameState, turn: u64) -> u16 {
    if let Some(buttons) = pilot::read_on(state, turn) {
        return buttons;
    }
    let (x, y) = state.hero_place();
    let far = |(other_x, other_y): (i64, i64)| (other_x - x).pow(2) + (other_y - y).pow(2);
    let low = state.amount(Amount::Health) * 2 < state.amount(Amount::MaxHealth);
    let present = (0..16).filter(|&slot| state.get_u8(at::SPRITE_STATE + slot) == 9);
    let mut present: Vec<_> = present
        .map(|slot| {
            (
                state.get_u8(at::SPRITE_TYPE + slot),
                state.character_place(slot),
            )
        })
        .collect();
    present.retain(|&(_, (x, y))| pilot::can_reach(state, ((x + 8) / 16, (y + 8) / 16)));
    present.sort_by_key(|&(_, place)| far(place));
    let things = |kind: &u8| *kind == BIG_HEART || low && *kind == HEART;
    if let Some((_, (x, y))) = present.iter().find(|(kind, _)| things(kind)) {
        return pilot::walk_to(state, ((x + 8) / 16, (y + 8) / 16), turn);
    }
    let foe = |kind: &u8| matches!(*kind, SLIME | RED_SLIME | QUEEN);
    if let Some(&(_, place)) = present.iter().find(|(kind, _)| foe(kind)) {
        return pilot::fight(state, place, turn);
    }
    // Lowest garden first.
    let left = GARDEN
        .inhabitants
        .iter()
        .filter(|someone| foe(&someone.kind) && !state.is_gone(0, someone.number));
    let next = left.max_by_key(|someone| (someone.place.1 / 224, -far(someone.place)));
    next.map_or(0, |someone| {
        let (x, y) = someone.place;
        pilot::walk_to(state, (x / 16, y / 16), turn)
    })
}
