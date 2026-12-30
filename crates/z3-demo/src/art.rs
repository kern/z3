//! The quest's pictures, in full color. The engine's own layers stay empty.

use std::sync::{Arc, LazyLock, OnceLock};

use z3_engine::artwork::{Depth, Image, Origin, Placed};
use z3_engine::fields as at;
use z3_engine::game_state::GameState;

/// The part of the room that is seen, from the corner of the world.
const ROOM_X: i64 = 0x900;
const ROOM_Y: i64 = 0x2110;
const WIDTH: usize = 256;
const HEIGHT: usize = 240;
const WALL: usize = 24;

type Color = [u8; 3];

/// Colors of the letters in the pictures below. Any other is see-through.
const HERO: [(u8, Color); 4] = [
    (b'h', [92, 56, 28]),
    (b's', [240, 196, 150]),
    (b'c', [40, 120, 88]),
    (b'b', [60, 44, 40]),
];
const KEEPER: [(u8, Color); 4] = [
    (b'h', [226, 226, 232]),
    (b's', [226, 178, 134]),
    (b'c', [120, 60, 140]),
    (b'b', [58, 36, 76]),
];
const ONLOOKER: [(u8, Color); 4] = [
    (b'h', [44, 40, 60]),
    (b's', [206, 156, 118]),
    (b'c', [176, 112, 52]),
    (b'b', [72, 50, 40]),
];
const PERSON: [&str; 24] = [
    "................",
    ".....hhhhhh.....",
    "....hhhhhhhh....",
    "...hhhhhhhhhh...",
    "...hhsssssshh...",
    "...hssssssssh...",
    "...hsbssssbsh...",
    "....ssssssss....",
    "....ssssssss....",
    ".....ssssss.....",
    "....cccccccc....",
    "...cccccccccc...",
    "..cccccccccccc..",
    "..cccccccccccc..",
    "..cc.cccccc.cc..",
    "..ss.cccccc.ss..",
    ".....bbbbbb.....",
    ".....cccccc.....",
    "....cccccccc....",
    "....cccccccc....",
    "....cccccccc....",
    ".....bb..bb.....",
    "....bbb..bbb....",
    "................",
];

fn draw(rows: &[&str], colors: &[(u8, Color)]) -> Image {
    let dot = |letter| {
        let color = colors.iter().find(|(name, _)| *name == letter);
        color.map_or([0; 4], |(_, [red, green, blue])| [*red, *green, *blue, 255])
    };
    let dots = rows.iter().flat_map(|row| row.bytes().map(dot)).collect();
    Image::new(rows[0].len(), dots)
}

/// Boards on the floor and stones in the wall behind.
fn own_room(x: usize, y: usize, wall: bool) -> [u8; 4] {
    let [red, green, blue] = if wall {
        let seam = y.is_multiple_of(8) || (x + y / 8 * 8).is_multiple_of(16);
        if seam { [44, 42, 58] } else { [82, 80, 104] }
    } else {
        let seam = y.is_multiple_of(12) || (x + y / 12 * 40).is_multiple_of(96);
        let grain = ((x * 7 + y * 13) % 9) as u8;
        if seam {
            [70, 44, 28]
        } else {
            [128 + grain, 86 + grain, 52]
        }
    };
    [red, green, blue, 255]
}

/// The workshop in the light of the lamp, or without it. `dot` colors each
/// place, and is told whether it is part of a wall.
#[must_use]
pub fn room(lit: bool, dot: impl Fn(usize, usize, bool) -> [u8; 4]) -> Image {
    let dot = |x: usize, y: usize| {
        let wall = y < WALL || !(8..WIDTH - 8).contains(&x);
        let [red, green, blue, _] = dot(x, y, wall).map(i32::from);
        let (across, down) = (x as i32 - WIDTH as i32 / 2, y as i32 - 40);
        let distance = across * across + down * down;
        let light = if lit { 60 - distance / 300 } else { -30 }.max(-30);
        let blue = blue + light - light.max(0) / 2;
        [red + light, green + light, blue, 255].map(|value| value.clamp(0, 255) as u8)
    };
    let rows = (0..HEIGHT).flat_map(|y| (0..WIDTH).map(move |x| (x, y)));
    Image::new(WIDTH, rows.map(|(x, y)| dot(x, y)).collect())
}

/// Everything this quest shows.
#[derive(Clone, Debug)]
pub struct Pictures {
    pub dark: Arc<Image>,
    pub lit: Arc<Image>,
    /// Without it, whoever chose the pictures shows the hero.
    pub hero: Option<Arc<Image>>,
    pub keeper: Arc<Image>,
    pub onlooker: Arc<Image>,
}

static CHOSEN: OnceLock<Pictures> = OnceLock::new();

/// Shows other pictures than the quest's own. Only possible before the first
/// is shown. Returns whether it was.
pub fn choose(pictures: Pictures) -> bool {
    CHOSEN.set(pictures).is_ok()
}

#[must_use]
pub fn keeper() -> Arc<Image> {
    OWN.keeper.clone()
}

#[must_use]
pub fn onlooker() -> Arc<Image> {
    OWN.onlooker.clone()
}

static OWN: LazyLock<Pictures> = LazyLock::new(|| Pictures {
    dark: Arc::new(room(false, own_room)),
    lit: Arc::new(room(true, own_room)),
    hero: Some(Arc::new(draw(&PERSON, &HERO))),
    keeper: Arc::new(draw(&PERSON, &KEEPER)),
    onlooker: Arc::new(draw(&PERSON, &ONLOOKER)),
});

fn place(state: &mut GameState, image: &Arc<Image>, (x, y): (i64, i64), depth: Depth) {
    state.place_artwork(Placed {
        image: image.clone(),
        origin: Origin::World,
        x,
        y,
        depth,
    });
}

/// Shows the room and the hero.
pub fn show_workshop(state: &mut GameState, lit: bool) {
    let pictures = CHOSEN.get().unwrap_or(&OWN);
    let room = if lit { &pictures.lit } else { &pictures.dark };
    place(state, room, (ROOM_X, ROOM_Y), Depth::Backdrop);
    if let Some(hero) = &pictures.hero {
        let [x, y] = [at::LINK_X_COORD, at::LINK_Y_COORD].map(|at| i64::from(state.get_u16(at)));
        place(state, hero, (x, y), Depth::Characters);
    }
}

/// Shows someone whose feet stand at a place in the world.
pub fn show_person(state: &mut GameState, x: i64, y: i64, keeper: bool) {
    let pictures = CHOSEN.get().unwrap_or(&OWN);
    let image = if keeper {
        &pictures.keeper
    } else {
        &pictures.onlooker
    };
    place(state, image, (x, y - 8), Depth::Characters);
}
