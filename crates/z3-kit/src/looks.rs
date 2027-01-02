//! Pictures that only this quest has: what weapons throw, and its panel.

use std::collections::HashMap;
use std::f32::consts::TAU;
use std::sync::{Arc, LazyLock};

use z3_engine::drawing::artwork::{Depth, Image};
use z3_engine::game_state::GameState;

use crate::art::{self, Color, Dot, NOTHING, paint, scatter, solid};
use crate::sheet;
use crate::stage;
use crate::things::{self, Thing, What, quake_reach};

type Images = Vec<Arc<Image>>;

const WHITE: Color = [255; 3];

/// A color, with so much of it there: from 0 to 1.
fn faint([red, green, blue]: Color, part: f32) -> Dot {
    [red, green, blue, (f32::from(u8::MAX) * part) as u8]
}

fn mix(one: Color, other: Color, part: f32) -> Dot {
    let part = part.clamp(0.0, 1.0);
    solid(std::array::from_fn(|at| {
        (f32::from(one[at]) * (1.0 - part) + f32::from(other[at]) * part).round() as u8
    }))
}

/// Paints a square. Places are told from its middle, in dots.
fn paint_around(size: usize, dot: impl Fn(f32, f32) -> Dot) -> Arc<Image> {
    let middle = (size as f32 - 1.0) / 2.0;
    paint(size, size, |x, y| dot(x as f32 - middle, y as f32 - middle))
}

/// A ball of light: white inside, then its color, and a glow around it.
fn orb(size: usize, core: Color, color: Color, wobble: f32) -> Arc<Image> {
    /// It is white up to here, then has its color, and glows up to 1.
    const CORE: f32 = 0.36;
    const BODY: f32 = 0.68;
    /// The edge has so many bulges, which are so high.
    const BULGES: f32 = 4.0;
    const HIGH: f32 = 0.08;
    /// How much of the glow is there where it begins, if it went on to 0.
    const GLOW: f32 = 420.0;
    let half = size as f32 / 2.0;
    paint_around(size, |x, y| {
        let far = x.hypot(y) / half + (y.atan2(x) * BULGES + wobble).sin() * HIGH;
        match far {
            ..CORE => mix(WHITE, core, far / CORE),
            CORE..BODY => mix(core, color, (far - CORE) / (BODY - CORE)),
            BODY..1.0 => {
                let [red, green, blue] = color;
                [red, green, blue, ((1.0 - far) * GLOW) as u8]
            }
            _ => NOTHING,
        }
    })
}

/// A flame that flickers and burns down with its steps.
fn flame(step: i32) -> Arc<Image> {
    const WIDTH: i32 = 16;
    const HEIGHT: i32 = 18;
    /// It sways in waves, more at its tip than at its foot.
    const WAVE: f32 = 0.7;
    const MOVES: f32 = 1.9;
    const SWAYS: f32 = 0.14;
    /// It burns down so many dots with each step.
    const BURNS: f32 = 1.6;
    /// How fast it gets wider from the tip, and narrower at the foot.
    const TIP: f32 = 0.55;
    const FOOT: f32 = 1.5;
    const WIDEST: f32 = 6.5;
    const NARROWEST: f32 = 0.01;
    /// The parts of it from the middle, and their colors.
    const INNER: f32 = 0.35;
    const MIDDLE: f32 = 0.7;
    const HOT: Dot = [255, 248, 190, 255];
    const WARM: Dot = [255, 190, 60, 255];
    const EDGE: Dot = [226, 84, 30, 255];
    paint(WIDTH as usize, HEIGHT as usize, |x, y| {
        let sway = (y as f32 * WAVE + step as f32 * MOVES).sin();
        let sway = (sway * (HEIGHT - 1 - y) as f32 * SWAYS).round();
        let across = ((x - WIDTH / 2) as f32 + 1.0 / 2.0 - sway).abs();
        let high = y as f32 - step as f32 * BURNS;
        let wide = if high < 0.0 {
            0.0
        } else {
            let foot = (HEIGHT - y) as f32 * FOOT;
            (high * TIP).min(foot).min(WIDEST)
        };
        match across / wide.max(NARROWEST) {
            ..INNER => HOT,
            INNER..MIDDLE => WARM,
            MIDDLE..1.0 => EDGE,
            _ => NOTHING,
        }
    })
}

/// A cloud that comes apart.
fn puff(step: i32) -> Arc<Image> {
    const SIZE: usize = 32;
    /// How large it is at first, and how much it grows with each step. The
    /// hole in it grows faster.
    const LARGE: (f32, f32) = (7.0, 2.2);
    const HOLE: (f32, f32) = (-5.0, 3.2);
    const LOBES: f32 = 5.0;
    const HIGH: f32 = 2.0;
    const RIM: f32 = 1.6;
    /// From here down it is in shadow.
    const SHADED: f32 = 2.0;
    const EDGE: Dot = [150, 146, 170, 255];
    const SHADOW: Dot = [214, 212, 228, 255];
    const LIGHT: Dot = [250, 250, 255, 255];
    let grown = LARGE.0 + step as f32 * LARGE.1;
    let hole = step as f32 * HOLE.1 + HOLE.0;
    paint_around(SIZE, |x, y| {
        let lobes = (y.atan2(x) * LOBES + step as f32).sin() * HIGH;
        let far = x.hypot(y) - lobes;
        match far {
            _ if far > grown || far < hole => NOTHING,
            _ if far > grown - RIM => EDGE,
            _ if y > SHADED => SHADOW,
            _ => LIGHT,
        }
    })
}

/// Splinters of ice.
fn chill(step: i32) -> Arc<Image> {
    const SIZE: usize = 24;
    const SPLINTERS: f32 = 6.0;
    /// How far out they are at first, and how much farther with each step.
    const OUT: (f32, f32) = (3.0, 2.2);
    /// How long one is, inward and outward.
    const LONG: (f32, f32) = (4.0, 2.0);
    const THICK: f32 = 1.4;
    const ICE: Color = [120, 190, 250];
    const MIDDLE: f32 = 0.5;
    let out = OUT.0 + step as f32 * OUT.1;
    paint_around(SIZE, |x, y| {
        let turn = (y.atan2(x) / TAU * SPLINTERS).rem_euclid(1.0);
        let far = x.hypot(y);
        let thin = (turn - MIDDLE).abs() * far;
        if (out - LONG.0..out + LONG.1).contains(&far) && thin < THICK {
            mix(WHITE, ICE, thin / THICK)
        } else {
            NOTHING
        }
    })
}

/// A cross of light that gets smaller.
fn spark(step: i32) -> Arc<Image> {
    const MIDDLE: i32 = 7;
    const LONGEST: i32 = 6;
    const INNER: Dot = [255, 250, 210, 255];
    const OUTER: Dot = [255, 200, 90, 255];
    let long = LONGEST - step;
    paint(MIDDLE as usize * 2, MIDDLE as usize * 2, |x, y| {
        let (x, y) = ((x - MIDDLE).abs(), (y - MIDDLE).abs());
        match (x.min(y), x.max(y)) {
            (0, far) if far <= long => INNER,
            (1, far) if far < long / 2 => OUTER,
            _ => NOTHING,
        }
    })
}

/// A star of ice that turns.
fn frost(step: i32) -> Arc<Image> {
    const SIZE: usize = 16;
    const TURNS: f32 = 0.26;
    /// Half as many as it has rays, as each goes through the middle.
    const RAYS: f32 = 3.0;
    const SHARP: i32 = 3;
    /// How far it reaches between the rays, and how much farther they do.
    const REACH: (f32, f32) = (2.6, 5.0);
    /// The parts of it from the middle.
    const INNER: f32 = 0.45;
    const MIDDLE: f32 = 0.8;
    const ICE: Dot = [170, 222, 255, 255];
    const EDGE: Dot = [70, 130, 226, 255];
    paint_around(SIZE, |x, y| {
        let turn = y.atan2(x) + step as f32 * TURNS;
        let far = x.hypot(y);
        let ray = (turn * RAYS).cos().abs();
        let reach = REACH.0 + ray.powi(SHARP) * REACH.1;
        match far / reach {
            ..INNER => solid(WHITE),
            INNER..MIDDLE => ICE,
            MIDDLE..1.0 => EDGE,
            _ => NOTHING,
        }
    })
}

/// A disc of jade with three blades, which turns.
fn disc(step: i32) -> Arc<Image> {
    const SIZE: usize = 16;
    const TURNS: f32 = 0.52;
    const BLADES: f32 = 3.0;
    const HUB: f32 = 1.8;
    const RIM: f32 = 6.2;
    const EDGE: f32 = 7.4;
    /// Up to here around a blade it shines, and then is half in shadow.
    const SHINES: f32 = 0.7;
    const HALF: f32 = 1.3;
    const GOLD: Dot = [250, 230, 130, 255];
    const OUTLINE: Dot = [28, 70, 62, 255];
    const SHINE: Dot = [214, 255, 232, 255];
    const JADE: Dot = [96, 214, 168, 255];
    const SHADOW: Dot = [44, 140, 116, 255];
    paint_around(SIZE, |x, y| {
        let far = x.hypot(y);
        let turn = (y.atan2(x) + step as f32 * TURNS).rem_euclid(TAU / BLADES);
        match far {
            EDGE.. => NOTHING,
            RIM.. => OUTLINE,
            ..HUB => GOLD,
            _ if turn < SHINES => SHINE,
            _ if turn < HALF => JADE,
            _ => SHADOW,
        }
    })
}

/// A stone that rolls.
fn rock(step: i32) -> Arc<Image> {
    const SIZE: i32 = 10;
    /// How far its face and its outline reach from the middle: in half dots,
    /// times themselves.
    const FACE: i32 = 62;
    const EDGE: i32 = 96;
    /// The size of its spots, of which there are three kinds.
    const SPOT: i32 = 3;
    const KINDS: u64 = 3;
    const ROUGH: i32 = 10;
    const STONE: Color = [170, 140, 110];
    const OUTLINE: Dot = [60, 44, 40, 255];
    /// How light it is at the top left, and how much darker with each dot.
    const LIGHT: i32 = 30;
    const DARKER: i32 = 6;
    paint(SIZE as usize, SIZE as usize, |x, y| {
        let (across, down) = (2 * x - (SIZE - 1), 2 * y - (SIZE - 1));
        let rough = scatter(((x + step * SPOT) / SPOT).into(), (y / SPOT).into()) % KINDS;
        match across * across + down * down {
            0..FACE => art::shade(STONE, LIGHT - (x + y) * DARKER + rough as i32 * ROUGH),
            FACE..EDGE => OUTLINE,
            _ => NOTHING,
        }
    })
}

/// The ring that a heavy blow sends over the ground.
fn quake(age: i64) -> Arc<Image> {
    /// Dots around it on both sides together.
    const AROUND: usize = 6;
    const BUMPS: f32 = 9.0;
    const HIGH: f32 = 1.6;
    /// It is gone after so many turns.
    const LASTS: f32 = 26.0;
    /// Its three colors from the middle: up to where, and how much is there.
    const INNER: f32 = 1.6;
    const MIDDLE: f32 = 3.2;
    const OUTER: f32 = 5.0;
    const LIGHT: Color = [255, 246, 214];
    const FIRE: (Color, f32) = ([230, 160, 70], 230.0);
    const DUST: (Color, f32) = ([130, 84, 50], 150.0);
    let reach = quake_reach(age) as f32;
    let size = (reach * 2.0) as usize + AROUND;
    let fade = (1.0 - age as f32 / LASTS).max(0.0);
    let partly = |([red, green, blue], most): (Color, f32)| [red, green, blue, (most * fade) as u8];
    paint_around(size, |x, y| {
        let uneven = (y.atan2(x) * BUMPS).sin() * HIGH;
        let far = (reach - x.hypot(y) + uneven).abs();
        match far {
            ..INNER => faint(LIGHT, fade),
            INNER..MIDDLE => partly(FIRE),
            MIDDLE..OUTER => partly(DUST),
            _ => NOTHING,
        }
    })
}

/// A piece of gold with a shine that runs over it.
fn shard(step: i32) -> Arc<Image> {
    const WIDTH: i32 = 16;
    const HEIGHT: i32 = 18;
    /// It gets wider down to here, and then narrower by so much each row.
    const WIDEST: i32 = 6;
    const BELOW: i32 = 24;
    const NARROWER: (i32, i32) = (4, 3);
    /// Dots from one shine to the next, its width, and how far it runs.
    const APART: i32 = 20;
    const SHINES: i32 = 3;
    const RUNS: i32 = 5;
    /// Left of here it is light.
    const LIT: i32 = 7;
    const OUTLINE: Dot = [110, 70, 20, 255];
    const SHINE: Dot = [255, 255, 240, 255];
    const LIGHT: Dot = [255, 226, 110, 255];
    const GOLD: Dot = [226, 166, 50, 255];
    paint(WIDTH as usize, HEIGHT as usize, |x, y| {
        let across = (2 * x - (WIDTH - 1)).abs();
        let wide = if y < WIDEST {
            y * 2 + 2
        } else {
            BELOW - y * NARROWER.0 / NARROWER.1
        };
        let shine = (x + y + step * RUNS) % APART < SHINES;
        match wide - across {
            ..0 => NOTHING,
            0..2 => OUTLINE,
            _ if shine => SHINE,
            _ if x < LIT => LIGHT,
            _ => GOLD,
        }
    })
}

/// What a ball of light looks like: its size, its core and its color.
type Orb = (usize, Color, Color);
const BOLT: Orb = (16, [255, 236, 140], [246, 130, 30]);
const FIRE: Orb = (14, [255, 200, 90], [230, 60, 24]);
const SPELL: Orb = (14, [220, 170, 255], [130, 50, 220]);
const STAR: Orb = (12, [190, 240, 255], [50, 120, 230]);

/// How many pictures each has that moves, and each that is soon gone.
const MOVING: i32 = 4;
const PASSING: i32 = 5;
const BURNING: i32 = 7;
const QUAKING: i64 = 25;

/// Pictures by their name here.
static OWN: LazyLock<HashMap<&'static str, Images>> = LazyLock::new(|| {
    let steps = |count: i32, draw: fn(i32) -> Arc<Image>| (0..count).map(draw).collect::<Images>();
    let orbs = |(size, core, color): Orb| -> Images {
        /// About a quarter of a turn.
        const WOBBLES: f32 = 1.57;
        (0..MOVING)
            .map(|step| orb(size, core, color, step as f32 * WOBBLES))
            .collect()
    };
    HashMap::from([
        ("bolt", orbs(BOLT)),
        ("fire", orbs(FIRE)),
        ("spell", orbs(SPELL)),
        ("star", orbs(STAR)),
        ("frost", steps(MOVING, frost)),
        ("disc", steps(MOVING, disc)),
        ("rock", steps(MOVING, rock)),
        ("flame", steps(BURNING, flame)),
        ("puff", steps(PASSING, puff)),
        ("chill", steps(PASSING, chill)),
        ("spark", steps(PASSING, spark)),
        ("shard", steps(MOVING, shard)),
        ("quake", (0..QUAKING).map(quake).collect()),
        ("hammer", vec![hammer()]),
        ("bow", vec![bow()]),
    ])
});

/// A picture of something that flies or, if none has that name, one of all.
#[must_use]
pub fn image(name: &str) -> Arc<Image> {
    let own = OWN.get(name).map(|images| images[0].clone());
    own.unwrap_or_else(|| sheet::picture(name))
}

fn hammer() -> Arc<Image> {
    const COLORS: [(char, Color); 6] = [
        ('o', [30, 22, 30]),
        ('w', [250, 250, 255]),
        ('s', [176, 184, 206]),
        ('d', [110, 116, 144]),
        ('b', [160, 100, 54]),
        ('y', [240, 196, 80]),
    ];
    art::draw(
        &[
            "...oooooooo...",
            "..owssssssdo..",
            "..owssssssdo..",
            "..osssssssdo..",
            "..oddddddddo..",
            "...ooobbooo...",
            ".....obbo.....",
            ".....obbo.....",
            ".....obbo.....",
            ".....obbo.....",
            ".....obbo.....",
            ".....oyyo.....",
            "......oo......",
        ],
        &COLORS,
    )
}

fn bow() -> Arc<Image> {
    const COLORS: [(char, Color); 4] = [
        ('o', [70, 34, 16]),
        ('y', [250, 200, 70]),
        ('w', [250, 246, 226]),
        ('r', [230, 90, 40]),
    ];
    art::draw(
        &[
            "..oooo........",
            ".oyyyoo.......",
            "..oooyyo...ww.",
            "....woyyo.www.",
            "...w..oyyoww..",
            "..w....oyyo...",
            ".w....rroyo...",
            "w....rr..oyo..",
            ".w..rr...oyo..",
            "..wrr....oyo..",
            "..rrw...oyo...",
            ".rr..wwwoyo...",
            "........ooo...",
        ],
        &COLORS,
    )
}

/// Shows everything that flies or lies around.
pub fn show_things(state: &mut GameState) {
    for (_, thing) in things::all(state) {
        show_thing(state, &thing);
    }
}

fn show_thing(state: &mut GameState, thing: &Thing) {
    /// Finds blink before they are gone.
    const BLINKS: i64 = 120;
    const BLINK: i64 = 6;
    /// A picture of a find stays so many turns, and one of what flies.
    const STAYS: i64 = 8;
    const STAYS_FLYING: i64 = 3;
    /// How long a find is in the air, and how flat its way is.
    const AIR: i64 = 20;
    const FLAT: i64 = 7;
    let left = thing
        .what
        .lasts()
        .map_or(i64::MAX, |turns| turns - thing.age);
    if thing.what.is_find() && left < BLINKS && left % BLINK < BLINK / 2 {
        return;
    }
    let name = match thing.what {
        What::Bolt => "bolt",
        What::Frost => "frost",
        What::Quake => "quake",
        What::Disc => "disc",
        What::Rock => "rock",
        What::Fire => "fire",
        What::Spell => "spell",
        What::Star => "star",
        What::Flame => "flame",
        What::Puff => "puff",
        What::Chill => "chill",
        What::Spark => "spark",
        What::Shard => "shard",
        What::Coin => "coin",
        What::RedCoin => "red-coin",
        What::Heart => "heart",
        What::Jar => "jar",
        What::BigHeart => "big-heart",
    };
    let shared;
    let images = if let Some(images) = OWN.get(name) {
        images
    } else {
        shared = sheet::pictures(name);
        &shared
    };
    let count = images.len() as i64;
    let step = match thing.what {
        What::Quake => thing.age.min(count - 1),
        What::Flame | What::Puff | What::Chill | What::Spark => {
            thing.age * count / (thing.what.lasts().unwrap_or(1) + 1)
        }
        what if what.is_find() => thing.age / STAYS % count,
        _ => thing.age / STAYS_FLYING % count,
    };
    let image = &images[step as usize];
    let (x, y) = thing.dot();
    // Finds jump out of whoever leaves them.
    let up = if thing.what.is_find() {
        (thing.age * (AIR - thing.age) / FLAT).max(0)
    } else {
        0
    };
    let corner = (
        x - image.width() as i64 / 2,
        y - image.height() as i64 / 2 - up,
    );
    let feet = Depth::Standing(y + image.height() as i64 / 2);
    stage::show(state, image, corner, feet);
}
