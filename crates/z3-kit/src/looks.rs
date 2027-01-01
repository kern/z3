//! Pictures that only this quest has: what weapons throw, and its panel.

use std::collections::HashMap;
use std::sync::{Arc, LazyLock};

use z3_engine::drawing::artwork::{Depth, Image};
use z3_engine::game_state::GameState;

use crate::art::{self, Color, paint, scatter};
use crate::sheet;
use crate::stage;
use crate::things::{self, Thing, What, quake_reach};

type Images = Vec<Arc<Image>>;

fn mix(one: Color, other: Color, part: f32) -> [u8; 4] {
    let part = part.clamp(0.0, 1.0);
    let mixed =
        |at: usize| (f32::from(one[at]) * (1.0 - part) + f32::from(other[at]) * part).round() as u8;
    [mixed(0), mixed(1), mixed(2), 255]
}

/// A ball of light: white inside, then its color, and a glow around it.
fn orb(size: i32, core: Color, color: Color, wobble: f32) -> Arc<Image> {
    let half = size as f32 / 2.0;
    paint(size as usize, size as usize, |x, y| {
        let (x, y) = (x as f32 + 0.5 - half, y as f32 + 0.5 - half);
        let far = x.hypot(y) / half + (y.atan2(x) * 4.0 + wobble).sin() * 0.08;
        match far {
            ..0.36 => mix([255; 3], core, far / 0.36),
            0.36..0.68 => mix(core, color, (far - 0.36) / 0.32),
            0.68..1.0 => {
                let [red, green, blue, _] = mix(color, color, 0.0);
                [red, green, blue, ((1.0 - far) * 420.0) as u8]
            }
            _ => [0; 4],
        }
    })
}

/// A flame that flickers and burns down with its steps.
fn flame(step: i32) -> Arc<Image> {
    paint(16, 18, |x, y| {
        let sway = ((y as f32 * 0.7 + step as f32 * 1.9).sin() * (17 - y) as f32 * 0.14).round();
        let across = (x as f32 + 0.5 - 8.0 - sway).abs();
        let high = y as f32 - step as f32 * 1.6;
        let wide = if high < 0.0 {
            0.0
        } else {
            (high * 0.55).min((18 - y) as f32 * 1.5).min(6.5)
        };
        match across / wide.max(0.01) {
            ..0.35 => [255, 248, 190, 255],
            0.35..0.7 => [255, 190, 60, 255],
            0.7..1.0 => [226, 84, 30, 255],
            _ => [0; 4],
        }
    })
}

/// A cloud that comes apart.
fn puff(step: i32) -> Arc<Image> {
    let grown = 7.0 + step as f32 * 2.2;
    paint(32, 32, |x, y| {
        let (x, y) = (x as f32 - 15.5, y as f32 - 15.5);
        let lobes = (y.atan2(x) * 5.0 + step as f32).sin() * 2.0;
        let far = x.hypot(y) - lobes;
        let hole = step as f32 * 3.2 - 5.0;
        match far {
            _ if far > grown || far < hole => [0; 4],
            _ if far > grown - 1.6 => [150, 146, 170, 255],
            _ if y > 2.0 => [214, 212, 228, 255],
            _ => [250, 250, 255, 255],
        }
    })
}

/// Splinters of ice.
fn chill(step: i32) -> Arc<Image> {
    paint(24, 24, |x, y| {
        let (x, y) = (x as f32 - 11.5, y as f32 - 11.5);
        let turn = (y.atan2(x) / std::f32::consts::TAU * 6.0).rem_euclid(1.0);
        let far = x.hypot(y);
        let out = 3.0 + step as f32 * 2.2;
        let thin = (turn - 0.5).abs() * far;
        if (out - 4.0..out + 2.0).contains(&far) && thin < 1.4 {
            mix([255; 3], [120, 190, 250], thin / 1.4)
        } else {
            [0; 4]
        }
    })
}

fn spark(step: i32) -> Arc<Image> {
    let long = 6 - step;
    paint(14, 14, |x, y| {
        let (x, y) = ((x - 7).abs(), (y - 7).abs());
        match (x.min(y), x.max(y)) {
            (0, far) if far <= long => [255, 250, 210, 255],
            (1, far) if far < long / 2 => [255, 200, 90, 255],
            _ => [0; 4],
        }
    })
}

/// A star of ice that turns.
fn frost(step: i32) -> Arc<Image> {
    paint(16, 16, |x, y| {
        let (x, y) = (x as f32 - 7.5, y as f32 - 7.5);
        let turn = y.atan2(x) + step as f32 * 0.26;
        let far = x.hypot(y);
        let ray = (turn * 3.0).cos().abs();
        let reach = 2.6 + ray.powi(3) * 5.0;
        match far / reach {
            ..0.45 => [255, 255, 255, 255],
            0.45..0.8 => [170, 222, 255, 255],
            0.8..1.0 => [70, 130, 226, 255],
            _ => [0; 4],
        }
    })
}

fn disc(step: i32) -> Arc<Image> {
    paint(16, 16, |x, y| {
        let (x, y) = (x as f32 - 7.5, y as f32 - 7.5);
        let far = x.hypot(y);
        let turn = (y.atan2(x) + step as f32 * 0.52).rem_euclid(std::f32::consts::TAU / 3.0);
        match far {
            7.4.. => [0; 4],
            6.2.. => [28, 70, 62, 255],
            ..1.8 => [250, 230, 130, 255],
            _ if turn < 0.7 => [214, 255, 232, 255],
            _ if turn < 1.3 => [96, 214, 168, 255],
            _ => [44, 140, 116, 255],
        }
    })
}

fn rock(step: i32) -> Arc<Image> {
    paint(10, 10, |x, y| {
        let (across, down) = (2 * x - 9, 2 * y - 9);
        let rough = scatter(i64::from((x + step * 3) / 3), i64::from(y / 3)) % 3;
        match across * across + down * down {
            0..62 => art::shade([170, 140, 110], 30 - (x + y) * 6 + rough as i32 * 10),
            62..96 => [60, 44, 40, 255],
            _ => [0; 4],
        }
    })
}

/// The ring that a heavy blow sends over the ground.
fn quake(age: i64) -> Arc<Image> {
    let reach = quake_reach(age) as f32;
    let size = (reach * 2.0) as usize + 6;
    let half = size as f32 / 2.0;
    paint(size, size, |x, y| {
        let (x, y) = (x as f32 + 0.5 - half, y as f32 + 0.5 - half);
        let uneven = (y.atan2(x) * 9.0).sin() * 1.6;
        let far = (reach - x.hypot(y) + uneven).abs();
        let fade = (1.0 - age as f32 / 26.0).max(0.0);
        match far {
            ..1.6 => [255, 246, 214, (255.0 * fade) as u8],
            1.6..3.2 => [230, 160, 70, (230.0 * fade) as u8],
            3.2..5.0 => [130, 84, 50, (150.0 * fade) as u8],
            _ => [0; 4],
        }
    })
}

fn shard(step: i32) -> Arc<Image> {
    paint(16, 18, |x, y| {
        let (across, down) = ((2 * x - 15).abs(), y);
        let wide = if down < 6 {
            down * 2 + 2
        } else {
            24 - down * 4 / 3
        };
        let shine = (x + y + step * 5) % 20 < 3;
        match wide - across {
            ..0 => [0; 4],
            0..2 => [110, 70, 20, 255],
            _ if shine => [255, 255, 240, 255],
            _ if x < 7 => [255, 226, 110, 255],
            _ => [226, 166, 50, 255],
        }
    })
}

/// Pictures by their name here.
static OWN: LazyLock<HashMap<&'static str, Images>> = LazyLock::new(|| {
    let steps = |count: i32, draw: fn(i32) -> Arc<Image>| (0..count).map(draw).collect::<Images>();
    let orbs = |size: i32, core: Color, color: Color| -> Images {
        (0..4)
            .map(|step| orb(size, core, color, step as f32 * 1.57))
            .collect()
    };
    HashMap::from([
        ("bolt", orbs(16, [255, 236, 140], [246, 130, 30])),
        ("fire", orbs(14, [255, 200, 90], [230, 60, 24])),
        ("spell", orbs(14, [220, 170, 255], [130, 50, 220])),
        ("star", orbs(12, [190, 240, 255], [50, 120, 230])),
        ("frost", steps(4, frost)),
        ("disc", steps(4, disc)),
        ("rock", steps(4, rock)),
        ("flame", steps(7, flame)),
        ("puff", steps(5, puff)),
        ("chill", steps(5, chill)),
        ("spark", steps(5, spark)),
        ("shard", steps(4, shard)),
        ("quake", (0..=24).map(quake).collect()),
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
        &[
            ('o', [30, 22, 30]),
            ('w', [250, 250, 255]),
            ('s', [176, 184, 206]),
            ('d', [110, 116, 144]),
            ('b', [160, 100, 54]),
            ('y', [240, 196, 80]),
        ],
    )
}

fn bow() -> Arc<Image> {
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
        &[
            ('o', [70, 34, 16]),
            ('y', [250, 200, 70]),
            ('w', [250, 246, 226]),
            ('r', [230, 90, 40]),
        ],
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
    let left = thing
        .what
        .lasts()
        .map_or(i64::MAX, |turns| turns - thing.age);
    if thing.what.is_find() && left < BLINKS && left % 6 < 3 {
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
        what if what.is_find() => thing.age / 8 % count,
        _ => thing.age / 3 % count,
    };
    let image = &images[step as usize];
    let (x, y) = thing.dot();
    // Finds jump out of whoever leaves them.
    let up = if thing.what.is_find() {
        (thing.age * (20 - thing.age) / 7).max(0)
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
