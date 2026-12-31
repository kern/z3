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

use z3_kit::art::{self, scatter};
use z3_kit::habits::{self, Nature};
use z3_kit::sheet::{flashing, picture};
use z3_kit::stage::{self, Beginning, Host, facts, standing_on};
use z3_kit::terrain::{ALL, Looks, Piece, corners};
use z3_kit::{pilot, sounds};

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

/// `#` hedge, `T` the corner of a large tree and `t` the rest of it, `P` and
/// `p` the same of a small one, `.` grass, `,` flowers, `:` bare ground, `o`
/// bush, `"` tall grass, `~` pond, `S` and `s` a statue, `G` gate, `@` hero,
/// `1` and `2` slimes, `h` big heart, `Q` queen.
const MAP: [&str; 49] = [
    "TtttTtttTtttTtttTtttTtttTtttTtttTttt",
    "tttttttttttttttttttttttttttttttttttt",
    "tttttttttttttttttttttttttttttttttttt",
    "tttttttttttttttttttttttttttttttttttt",
    "tttttttttttttttttttttttttttttttttttt",
    "Tttt############################Tttt",
    "tttt############################tttt",
    "tttt#..,,..................,,..#tttt",
    "tttt#..,Pp......::::......Pp,..#tttt",
    "tttt#...pp....::::::::....pp...#tttt",
    "Tttt#........::::::::::........#Tttt",
    "tttt#..Ss....:::::Q::::....Ss..#tttt",
    "tttt#..ss....::::::::::....ss..#tttt",
    "tttt#..ss.....::::::::.....ss..#tttt",
    "tttt#...........::::...........#tttt",
    "Tttt#..Pp........::........Pp..#Tttt",
    "tttt#..pp..,,....::....,,..pp..#tttt",
    "tttt#.,,.........::.........,,.#tttt",
    "tttt#############GG#############tttt",
    "tttt#############::#############tttt",
    "Tttt#..,,........::.........,,.#Tttt",
    "tttt#.oo....2....::....2....oo.#tttt",
    "tttt#.oh.........::.........ho.#tttt",
    "tttt#.oo...~~~~..::..~~~~...oo.#tttt",
    "tttt#.....~~~~~..::..~~~~~.....#tttt",
    "Tttt#..,,.~~~~~..::..~~~~~.,,..#Tttt",
    "tttt#...1..~~~...::...~~~..1...#tttt",
    "tttt#..........................#tttt",
    "tttt#.Pp....2....::....2....Pp.#tttt",
    "tttt#.pp.........::.........pp.#tttt",
    "Tttt#############GG#############Tttt",
    "tttt#############::#############tttt",
    "tttt#............::............#tttt",
    "tttt#.oo..\"\"\"....::....\"\"\"..oo.#tttt",
    "tttt#.oo..\"1\"....::....\"1\"..oo.#tttt",
    "Tttt#.....\"\"\"....::....\"\"\".....#Tttt",
    "tttt#...........oooo...........#tttt",
    "tttt#...1......oo..oo......1...#tttt",
    "tttt#..........oo..oo..........#tttt",
    "tttt#..,,.......oooo.......,,..#tttt",
    "Tttt#..,.........::.........,..#Tttt",
    "tttt#............::............#tttt",
    "tttt#.Pp........::::........Pp.#tttt",
    "tttt#.pp.......:::@::.......pp.#tttt",
    "tttt#...........::::...........#tttt",
    "Tttt#..,.........::.........,..#Tttt",
    "tttt#..,,..................,,..#tttt",
    "tttt############################tttt",
    "tttt############################tttt",
];

#[must_use]
pub fn content() -> Vec<u8> {
    stage::content(&[GREETING, DONE])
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

/// The numbers of the tiles.
#[derive(Debug)]
struct Tiles {
    grass: [Tile; 4],
    flowers: [Tile; 4],
    dirt: [Tile; 4],
    water: [Tile; 4],
    bank: [Tile; ALL + 1],
    path: [Tile; ALL + 1],
    hedge: [Tile; 11],
    tall: Tile,
    bush: Tile,
    gate: Tile,
    large: [(u8, u8, Piece); 3],
}

#[derive(Debug)]
struct Garden {
    looks: Looks,
    tiles: Tiles,
    inhabitants: Vec<Inhabitant>,
}

static GARDEN: LazyLock<Garden> = LazyLock::new(|| {
    let mut looks = Looks::default();
    let tiles = tiles(&mut looks);
    Garden {
        looks,
        tiles,
        inhabitants: inhabitants(),
    }
});

fn inhabitants() -> Vec<Inhabitant> {
    (0..)
        .zip(find("12hQ"))
        .map(|(number, (letter, (column, row)))| Inhabitant {
            number,
            kind: match letter {
                '1' => SLIME,
                '2' => RED_SLIME,
                'Q' => QUEEN,
                _ => BIG_HEART,
            },
            place: (column * TILE_SIZE, row * TILE_SIZE),
            returns: false,
        })
        .collect()
}

fn tiles(looks: &mut Looks) -> Tiles {
    let grass = picture("grass-1");
    let stubble = looks.still(Ground::Open, picture("stubble"));
    looks.call("stubble", stubble);
    let mown = looks.still(Ground::Open, picture("mown"));
    looks.call("mown", mown);
    let mut cut = |ground: Ground, name: &str, becomes: Tile| {
        looks.add(TileLook {
            ground,
            images: vec![picture(name)],
            becomes: Some(becomes),
            ..TileLook::default()
        })
    };
    let bush = cut(Ground::Bush, "bush", stubble);
    let tall = cut(Ground::TallGrass, "tall", mown);
    let dirt = looks.each(Ground::Open, "sand");
    looks.call("dirt", dirt[0]);
    // Nobody swims here, so all of the pond is in the way.
    Tiles {
        grass: looks.each(Ground::Open, "grass"),
        flowers: looks.each(Ground::Open, "flowers"),
        dirt,
        water: looks.each(Ground::Wall, "shallow"),
        bank: looks.border("bank", 0, [1; 2]),
        path: looks.border("path", 0, [0; 2]),
        hedge: looks.each(Ground::Wall, "hedge"),
        tall,
        bush,
        gate: looks.still(Ground::Wall, picture("gate")),
        large: [
            (b'T', b't', looks.piece("big-tree", &grass, &["####"; 5])),
            (b'P', b'p', looks.piece("round-tree", &grass, &["##"; 2])),
            (b'S', b's', looks.piece("statue", &grass, &["##"; 3])),
        ],
    }
}

fn letter((column, row): TilePlace) -> u8 {
    let line = usize::try_from(row).ok().and_then(|row| MAP.get(row));
    let column = usize::try_from(column).ok();
    let letter = column.and_then(|column| line?.as_bytes().get(column));
    letter.copied().unwrap_or(b't')
}

/// Which part of a hedge is at a place, in the order of the pictures. Hedges
/// along the rows are two tiles high, and those along the columns one wide.
fn hedge_part((column, row): TilePlace) -> usize {
    let is = |across: i64, down: i64| letter((column + across, row + down)) == b'#';
    let level = |down: i64| is(0, down) && (is(-1, down) || is(1, down));
    let (left, right) = (is(-1, 0), is(1, 0));
    if !level(0) {
        return 8;
    }
    let upper = !level(-1);
    match (upper, left, right) {
        (true, false, _) => [0, 9][usize::from(is(0, -1))],
        (true, _, false) => [2, 10][usize::from(is(0, -1))],
        (true, ..) => 1,
        (false, false, _) => [3, 6][usize::from(is(0, 1))],
        (false, _, false) => [5, 7][usize::from(is(0, 1))],
        (false, ..) => 4,
    }
}

impl Land for Garden {
    fn tile(&self, place: TilePlace) -> Tile {
        let tiles = &self.tiles;
        let (column, row) = place;
        let own = letter(place);
        let chance = scatter(column, row);
        let detail = (chance / 128 % 4) as usize;
        for (corner, rest, piece) in tiles.large {
            if own != corner && own != rest {
                continue;
            }
            // Beyond the map, trees go on in the same rows.
            let (across, down) = (column.rem_euclid(piece.columns), row.rem_euclid(piece.rows));
            if corner == b'T' {
                return piece.tile((across, down)).unwrap_or(tiles.grass[0]);
            }
            let parts = (0..piece.rows)
                .flat_map(|down| (0..piece.columns).map(move |across| (across, down)));
            let mut parts = parts.filter(|part| letter((column - part.0, row - part.1)) == corner);
            let part = parts.next().and_then(|part| piece.tile(part));
            return part.unwrap_or(tiles.grass[0]);
        }
        // The pond's bank is inside its tiles, and that of bare ground around.
        let around = |(column, row): TilePlace| {
            [(-1, -1), (0, -1), (-1, 0), (0, 0)]
                .map(|(across, down)| letter((column + across, row + down)))
        };
        let water = corners(place, |corner| around(corner) == [b'~'; 4]);
        let dirt = corners(place, |corner| around(corner).contains(&b':'));
        let in_tall = own == b'"' || own == b'1' && letter((column - 1, row)) == b'"';
        match own {
            b'#' => tiles.hedge[hedge_part(place)],
            b'G' => tiles.gate,
            b'o' => tiles.bush,
            _ if in_tall => tiles.tall,
            b',' => tiles.flowers[detail],
            b'~' if water == ALL => tiles.water[detail],
            b'~' => tiles.bank[water],
            _ => match dirt {
                0 if chance % 100 < 14 => tiles.grass[detail],
                0 => tiles.grass[0],
                ALL => tiles.dirt[if chance.is_multiple_of(3) { detail } else { 0 }],
                dirt => tiles.path[dirt],
            },
        }
    }
    fn look(&self, tile: Tile) -> &TileLook {
        self.looks.get(tile)
    }
    fn name(&self, tile: Tile) -> Option<u64> {
        self.looks.name(tile)
    }
    fn named(&self, name: u64) -> Option<Tile> {
        self.looks.named(name)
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
            HEART | BIG_HEART => stage::thing(),
            _ => stage::enemy(u8::from(kind != SLIME)),
        }
    }
    fn limits(&self, _memory: &GameState) -> Option<Limits> {
        Some(Limits {
            money: 0,
            health: 100 * stage::HEART,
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
        stage::play(memory, sounds::CUT);
    }
}

struct Pictures {
    slimes: [stage::Body; 2],
    queen: stage::Body,
    heart: Arc<Image>,
    big_heart: Arc<Image>,
}

static PICTURES: LazyLock<Pictures> = LazyLock::new(|| Pictures {
    slimes: [flashing("slime"), flashing("red-slime")],
    queen: flashing("queen"),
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
        stage::begin(runner, game, &beginning());
    }

    fn run_sprite(host: &mut Host<'_, Self>, game: &mut Game<'_>, slot: usize, kind: u8) {
        let (x, y) = game.memory().character_place(slot);
        let pictures = &*PICTURES;
        let moment = usize::from(game.get_u8(at::FRAME_COUNTER) / 12 % 2);
        let feet = (x + 8, y + 16);
        match kind {
            SLIME | RED_SLIME => {
                let body = &pictures.slimes[usize::from(kind)][moment];
                stage::stand_hit(game, slot, body, feet);
            }
            QUEEN => stage::stand_hit(game, slot, &pictures.queen[moment], (x + 8, y + 24)),
            HEART => stage::stand(game.bytes_mut(), &pictures.heart, (x + 8, y + 12)),
            _ => stage::stand(game.bytes_mut(), &pictures.big_heart, (x + 8, y + 15)),
        }
        match kind {
            SLIME => habits::prowl(host, game, slot, Nature { speed: 8, sees: 72 }),
            RED_SLIME => habits::prowl(
                host,
                game,
                slot,
                Nature {
                    speed: 11,
                    sees: 88,
                },
            ),
            QUEEN => run_queen(host, game, slot),
            _ => {
                if stage::is_taken(host, game, slot) {
                    let state = game.bytes_mut();
                    if kind == BIG_HEART {
                        state.add_amount(Amount::MaxHealth, stage::HEART);
                        stage::heal(state, i64::MAX / 2);
                    }
                    stage::heal(state, stage::HEART);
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
        stage::end_turn(game, &beginning());
        let state = game.bytes_mut();
        if state.current_land().is_none() {
            return;
        }
        open_gates(state);
        show_queen_health(state);
        if queen_is_gone(state) && !state.flag(facts::WON) && stage::is_playing(state) {
            state.set_flag(facts::WON, true);
            state.set_flag(facts::SAVE, true);
            stage::play(state, sounds::WON);
            stage::say(game, 1);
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
    if stage::is_playing(game.memory()) && game.memory().delay(delay) == 0 {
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
    habits::prowl(
        host,
        game,
        slot,
        Nature {
            speed: 12,
            sees: 200,
        },
    );
}

/// The gate below each row opens once everyone below it is gone.
fn open_gates(state: &mut GameState) {
    for (_, place) in find("G") {
        if state.land_tile(place) != Some(GARDEN.tiles.gate) {
            continue;
        }
        let mut below = GARDEN.inhabitants.iter().filter(|someone| {
            matches!(someone.kind, SLIME | RED_SLIME) && someone.place.1 > place.1 * TILE_SIZE
        });
        if below.all(|someone| state.is_gone(0, someone.number)) {
            state.set_land_tile(0, place, GARDEN.tiles.dirt[0]);
            stage::play(state, sounds::OPENED);
            state.set_return_place(standing_on((place.0, place.1 + 2)));
            state.set_flag(facts::SAVE, true);
        }
    }
}

/// Which of the three gardens a place is in, from the top.
fn garden_of((_, y): (i64, i64)) -> usize {
    let mut gates: Vec<_> = find("G").into_iter().map(|(_, (_, row))| row).collect();
    gates.dedup();
    gates
        .into_iter()
        .filter(|gate| y > gate * TILE_SIZE)
        .count()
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
    stage::show_on_screen(state, &bar, 66, 206);
    stage::write(state, &format!("Queen {health}"), 66, 194, stage::LIGHT);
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
    let next = left.max_by_key(|someone| (garden_of(someone.place), -far(someone.place)));
    next.map_or(0, |someone| {
        let (x, y) = someone.place;
        pilot::walk_to(state, (x / 16, y / 16), turn)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_large_is_cut_off() {
        let cuts = GARDEN
            .looks
            .cuts(&*GARDEN, [0..MAP[0].len() as i64, 0..MAP.len() as i64]);
        assert!(cuts.is_empty(), "{cuts:?}");
    }
}
