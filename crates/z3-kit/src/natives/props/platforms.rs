//! Platforms that ride on tracks, and pipes that carry the hero along.
//!
//! A track is ground of the kinds in [`track`]. Whoever rides stays over its
//! middle and turns where it does.

use crate::natives::Mind;
use z3_engine::characters::sprite::SpriteHooks;
use z3_engine::characters::sprite_state::SpriteField;
use z3_engine::fields as at;

/// The kinds of ground that are a track. It needs pits on both sides, as whoever
/// rides is not quite in the middle.
pub mod track {
    use z3_engine::characters::bodies::Facing;
    use z3_engine::overworld::land::Ground;

    /// Up, down, left and right.
    const WAYS: usize = 4;

    /// Straight on.
    pub const ACROSS: u8 = 0xb0;
    pub const DOWN: u8 = 0xb1;
    /// Corners, by where they are in a loop.
    pub const CORNER_TOP_LEFT: u8 = 0xb2;
    pub const CORNER_BOTTOM_LEFT: u8 = 0xb3;
    pub const CORNER_TOP_RIGHT: u8 = 0xb4;
    pub const CORNER_BOTTOM_RIGHT: u8 = 0xb5;
    /// The hero waits here, and may turn back.
    pub const STOP: u8 = 0xb6;
    /// Crossings without a way up, down, left, right, and with all four.
    pub const NO_WAY_UP: u8 = 0xb7;
    pub const NO_WAY_DOWN: u8 = 0xb8;
    pub const NO_WAY_LEFT: u8 = 0xb9;
    pub const NO_WAY_RIGHT: u8 = 0xba;
    pub const CROSSING: u8 = 0xbb;
    /// The hero waits here, and may go on or turn back.
    pub const HALT: u8 = 0xbc;
    /// Back from here.
    pub const END: u8 = 0xbe;
    /// Around the track, which is as wide as half a tile.
    const PIT: u8 = 0x20;

    /// A tile of a track that goes on up, down, left or right from it. Whoever
    /// rides is over the upper left quarter of it.
    ///
    /// # Panics
    /// Panics unless it goes on to two sides.
    #[must_use]
    pub const fn tile([up, down, left, right]: [bool; WAYS]) -> Ground {
        let middle = match (up, down, left, right) {
            (true, true, false, false) => DOWN,
            (false, false, true, true) => ACROSS,
            (false, true, false, true) => CORNER_TOP_LEFT,
            (true, false, false, true) => CORNER_BOTTOM_LEFT,
            (false, true, true, false) => CORNER_TOP_RIGHT,
            (true, false, true, false) => CORNER_BOTTOM_RIGHT,
            _ => panic!("a track has two ways"),
        };
        Ground::Quarters([
            middle,
            if right { ACROSS } else { PIT },
            if down { DOWN } else { PIT },
            PIT,
        ])
    }

    /// The tile at the end of a track, where the hero gets on and off on one side.
    #[must_use]
    pub const fn landing(shore: Facing) -> Ground {
        Ground::Quarters(match shore {
            Facing::Up => [STOP, PIT, DOWN, PIT],
            Facing::Down => [DOWN, PIT, STOP, PIT],
            Facing::Left => [STOP, ACROSS, PIT, PIT],
            Facing::Right => [ACROSS, STOP, PIT, PIT],
        })
    }

    /// Whether some of a tile is a track.
    #[must_use]
    pub fn is_track(ground: Ground) -> bool {
        let is_one = |kind: u8| (ACROSS..BEYOND).contains(&kind);
        match ground {
            Ground::Kind(kind) => is_one(kind),
            Ground::Quarters(kinds) => kinds.into_iter().any(is_one),
            _ => false,
        }
    }

    /// Whether a tile is a [`landing`].
    #[must_use]
    pub fn is_landing(ground: Ground) -> bool {
        matches!(ground, Ground::Quarters(kinds) if kinds.contains(&STOP))
    }

    /// What is beyond all of them.
    pub(super) const BEYOND: u8 = 0xbf;
}

/// What a quest does with a hero in a pipe.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Tube {
    /// Says whether they may go in.
    Asks,
    GoesIn,
    /// They walk as their direction says.
    Walks,
    /// They were moved, and the view has to follow.
    Slides,
}

/// The buttons for right, left, down and up, by direction: up, down, left, right.
const BUTTONS: [u8; 4] = [8, 4, 2, 1];
/// Tracks are in the middle of small tiles, which are so wide.
const SMALL: u8 = 8;
/// So many turns go by between two looks at the ground.
const LOOKS: u8 = 8;
/// What turns a direction around, and what it is changed with in the two kinds
/// of corners.
const BACK: u8 = 1;
const FALLING_CORNER: u8 = 3;
const RISING_CORNER: u8 = 2;

/// The middle of the small tile that a dot is on.
const fn middle(place: u8) -> u8 {
    place / SMALL * SMALL + SMALL / 2
}

impl<H: SpriteHooks> Mind<'_, '_, H> {
    fn ground_below(&mut self, k: usize) -> u8 {
        let mut x = self.sprite_x(k);
        let y = self.sprite_y(k);
        self.body().get_tile_attribute(0, &mut x, y)
    }

    fn next_graphics(&mut self, k: usize) {
        let next = self.game.sprite(k).graphics().wrapping_add(1);
        self.game.set_sprite_graphics(k, next);
    }

    /// Turns away from the next piece of track, so that someone who waits at its
    /// end leaves towards it.
    pub fn faces_track(&mut self, k: usize) {
        const TILE: i16 = 16;
        const BESIDE: [(i16, i16, u8); 3] = [(0, -TILE, 1), (0, TILE, 0), (-TILE, 0, 3)];
        let (x, y) = (self.sprite_x(k), self.sprite_y(k));
        let mut way = 2;
        for (across, down, away) in BESIDE {
            let mut x = x.wrapping_add_signed(across);
            let y = y.wrapping_add_signed(down);
            let tile = self.body().get_tile_attribute(0, &mut x, y);
            if (track::ACROSS..track::BEYOND).contains(&tile) {
                way = away;
                break;
            }
        }
        self.game.set_sprite_scratch_d(k, way);
    }

    /// Looks for a track, down to the right, and gets on it. Someone who finds
    /// none is gone.
    pub fn finds_track(&mut self, k: usize) {
        const FARTHEST: usize = 0x1_0000 / 8;
        const WAIT: u8 = 14;
        let mut steps = 0;
        loop {
            let tile = self.ground_below(k);
            self.game.set_sprite_scratch_e(k, tile);
            if (track::ACROSS..track::BEYOND).contains(&tile) {
                break;
            }
            steps += 1;
            if steps > FARTHEST {
                self.game.set_sprite_state(k, 0);
                return;
            }
            self.set_sprite_x(k, self.sprite_x(k).wrapping_add(SMALL.into()));
            self.set_sprite_y(k, self.sprite_y(k).wrapping_add(SMALL.into()));
        }
        let sprite = self.game.sprite(k);
        let (x, y) = (sprite.x_low(), sprite.y_low());
        let (direction, ignores) = (sprite.scratch_d(), sprite.ignore_projectile());
        self.game.set_sprite_x_low(k, middle(x));
        self.game.set_sprite_y_low(k, middle(y));
        self.game.set_sprite_head_direction(k, direction);
        self.follows_track(k);
        self.game
            .set_sprite_ignore_projectile(k, ignores.wrapping_add(1));
        self.game.hero_mut().on_platform = 0;
        self.game.set_sprite_aux4_delay(k, WAIT);
        self.next_graphics(k);
    }

    /// Carries the hero along a track, who may choose the way at a crossing. One
    /// that `stays` only bears them.
    pub fn platform(&mut self, k: usize, stays: bool) {
        const ACROSS: [i16; 8] = [0, 0, -1, 1, -1, 1, 1, -1];
        const DOWN: [i16; 8] = [-1, 1, 0, 0, -1, 1, -1, 1];
        /// The engine's numbers of a hero who spins around and who throws the
        /// hookshot.
        const IS_BUSY: [u8; 2] = [3, 19];
        if self.return_if_inactive(k) {
            return;
        }
        let hero = self.game.hero();
        let is_dragged = hero.dragged_x != 0 || hero.dragged_y != 0;
        let is_falling = hero.pit_state.wrapping_sub(2) as i8 >= 0;
        if !is_dragged && !is_falling && self.check_damage_ignore_layer(k) {
            self.game.set_sprite_scratch_c(k, 1);
            self.link_cancel_dash();
            if !IS_BUSY.contains(&self.game.hero().action) {
                if self.game.sprite(k).ai_state() != 0 {
                    self.follows_track(k);
                    return;
                }
                let turns = self.game.sprite(k).scratch_a().wrapping_add(1);
                self.game.set_sprite_scratch_a(k, turns);
                self.game.hero_mut().on_platform = 2;
                if turns.is_multiple_of(LOOKS) {
                    let tile = self.ground_below(k);
                    if tile != self.game.sprite(k).scratch_e() {
                        self.game.set_sprite_scratch_e(k, tile);
                        self.turns_with_track(k);
                    }
                }
                if stays {
                    self.game.hero_mut().on_platform = 1;
                    return;
                }
                let way = usize::from(self.game.sprite(k).scratch_d());
                let hero = self.game.hero_mut();
                hero.dragged_x = hero.dragged_x.wrapping_add_signed(ACROSS[way]);
                hero.dragged_y = hero.dragged_y.wrapping_add_signed(DOWN[way]);
                self.move_xy(k);
                self.keeps_hero_on_top();
                return;
            }
        }
        if self.game.sprite(k).scratch_c() != 0 {
            self.game.hero_mut().on_platform = 0;
            self.game.set_sprite_scratch_c(k, 0);
        }
    }

    fn turns_with_track(&mut self, k: usize) {
        let direction = self.game.sprite(k).scratch_d();
        self.game.set_sprite_head_direction(k, direction);
        self.follows_track(k);
        self.straightens_across(k);
        self.straightens_down(k);
    }

    /// Goes along its track without the hero, back from where it waits.
    pub fn platform_comes(&mut self, k: usize) {
        if self.return_if_inactive(k) {
            return;
        }
        let hero = self.game.hero();
        let before = (hero.dragged_x, hero.dragged_y, hero.on_platform);
        if self.game.sprite(k).ai_state() != 0 {
            let way = self.game.sprite(k).scratch_d() ^ BACK;
            self.game.set_sprite_scratch_d(k, way);
            self.game.set_sprite_ai_state(k, 0);
            self.goes_on(k);
        }
        let turns = self.game.sprite(k).scratch_a().wrapping_add(1);
        self.game.set_sprite_scratch_a(k, turns);
        if turns.is_multiple_of(LOOKS) {
            let tile = self.ground_below(k);
            if tile != self.game.sprite(k).scratch_e() {
                self.game.set_sprite_scratch_e(k, tile);
                self.turns_with_track(k);
            }
        }
        if self.game.sprite(k).ai_state() == 0 {
            self.move_xy(k);
        }
        let hero = self.game.hero_mut();
        (hero.dragged_x, hero.dragged_y, hero.on_platform) = before;
    }

    /// Takes the speed for the track below.
    pub fn follows_track(&mut self, k: usize) {
        self.chooses_way(k);
        self.goes_on(k);
    }

    fn goes_on(&mut self, k: usize) {
        const ACROSS: [i8; 8] = [0, 0, -16, 16, -16, 16, 16, -16];
        const DOWN: [i8; 8] = [-16, 16, 0, 0, -16, 16, -16, 16];
        let way = usize::from(self.game.sprite(k).scratch_d());
        self.game
            .set_sprite_signed_field(k, SpriteField::VelocityX, ACROSS[way]);
        self.game
            .set_sprite_signed_field(k, SpriteField::VelocityY, DOWN[way]);
    }

    fn chooses_way(&mut self, k: usize) {
        const UP: u8 = 0;
        const DOWN: u8 = 1;
        const LEFT: u8 = 2;
        const RIGHT: u8 = 3;
        // The first of the buttons for up, down, left and right.
        let pressed = |buttons: u8| (0_u8..).zip(BUTTONS).find(|way| buttons & way.1 != 0);
        let tile = self.game.sprite(k).scratch_e();
        let mut way = self.game.sprite(k).scratch_d();
        let held = self.game.buttons().held;
        let mut waits = 0;
        match tile {
            track::CORNER_TOP_LEFT | track::CORNER_BOTTOM_RIGHT => way ^= FALLING_CORNER,
            track::CORNER_BOTTOM_LEFT | track::CORNER_TOP_RIGHT => way ^= RISING_CORNER,
            track::STOP => {
                const TURNS_BACK: [u8; 4] = [4, 8, 1, 2];
                waits = 1;
                if held & TURNS_BACK[usize::from(way)] != 0 {
                    waits = 0;
                    way ^= BACK;
                }
                self.game.hero_mut().hidden = 0;
                self.game.hero_mut().on_platform = 1;
            }
            track::NO_WAY_UP..=track::CROSSING => {
                const OPEN: [[u8; 4]; 5] = [
                    [3, 7, 6, 5],
                    [11, 3, 10, 9],
                    [9, 5, 12, 13],
                    [10, 6, 14, 12],
                    [11, 7, 14, 13],
                ];
                let open = OPEN[usize::from(tile - track::NO_WAY_UP)][usize::from(way)];
                way = match (pressed(held & open), tile, way) {
                    (Some((chosen, _)), ..) => chosen,
                    (None, track::NO_WAY_UP, UP) | (None, track::NO_WAY_DOWN, DOWN) => LEFT,
                    (None, track::NO_WAY_LEFT, LEFT) | (None, track::NO_WAY_RIGHT, RIGHT) => UP,
                    _ => way,
                };
            }
            track::HALT => {
                const OPEN: [u8; 4] = [12, 12, 3, 3];
                waits = 1;
                if let Some((chosen, _)) = pressed(held & OPEN[usize::from(way)]) {
                    way = chosen;
                    waits = 0;
                }
                self.game.hero_mut().on_platform = 1;
            }
            track::END => {
                way ^= BACK;
                self.game.hero_mut().hidden = 0;
                self.game.hero_mut().on_platform = 1;
            }
            _ => return,
        }
        self.game.set_sprite_scratch_d(k, way);
        self.game.set_sprite_ai_state(k, waits);
    }

    fn has_turned(&self, k: usize) -> bool {
        (self.game.sprite(k).scratch_d() ^ self.game.sprite(k).head_direction()) & 2 != 0
    }

    /// Gets back to the middle of the track after a turn, with the hero.
    pub fn straightens_across(&mut self, k: usize) {
        let old = self.game.sprite(k).x_low();
        let new = middle(old);
        if self.has_turned(k) && new != old {
            let step = i16::from(new.wrapping_sub(old).cast_signed());
            self.game.hero_mut().dragged_x = step.cast_unsigned();
            self.game.set_sprite_x_low(k, new);
        }
    }

    fn straightens_down(&mut self, k: usize) {
        let old = self.game.sprite(k).y_low();
        let new = middle(old);
        if self.has_turned(k) && new != old {
            let step = i16::from(new.wrapping_sub(old).cast_signed());
            self.game.hero_mut().dragged_y = step.cast_unsigned();
            self.game.set_sprite_y_low(k, new);
        }
    }

    fn keeps_hero_on_top(&mut self) {
        /// From the hero to the middle of what carries them.
        const MIDDLE: (u16, u16) = (8, 16);
        let step = |far: u16| far.cast_signed().signum();
        let (x, y) = (self.game.cast().x, self.game.cast().y);
        let hero = self.game.hero_mut();
        let across = step(x.wrapping_sub(MIDDLE.0).wrapping_sub(hero.x));
        let down = step(y.wrapping_sub(MIDDLE.1).wrapping_sub(hero.y));
        hero.dragged_x = hero.dragged_x.wrapping_add_signed(across);
        hero.dragged_y = hero.dragged_y.wrapping_add_signed(down);
    }

    /// Takes a hero who touches it along its track, to the other end. It begins
    /// in direction `way`: 0 for up, 1 for down, 2 for left, 3 for right.
    pub fn pipe(&mut self, k: usize, way: u8, hero: &mut impl FnMut(&mut Self, Tube) -> bool) {
        const FREE: u8 = 0xff;
        /// What it does: it finds its track, goes to its end, waits for the
        /// hero, takes them in, carries them, and lets them out.
        const BEGINS: u8 = 0;
        const MEASURES: u8 = 1;
        const WAITS: u8 = 2;
        const SWALLOWS: u8 = 3;
        const CARRIES: u8 = 4;
        const LETS_OUT: u8 = 5;
        const STEPS_IN: u8 = 4;
        /// The engine's number of a hero who is not shown at all.
        const HIDDEN: u8 = 12;
        if self.return_if_inactive(k) {
            return;
        }
        match self.game.sprite(k).graphics() {
            BEGINS => {
                self.game.set_u8(at::ALT_SPRITE_SPAWNED_FLAG, FREE);
                self.game.set_sprite_scratch_d(k, way);
                self.finds_track(k);
            }
            MEASURES => {
                let mut tile = self.ground_below(k);
                if tile == track::END {
                    self.next_graphics(k);
                    tile = self.game.sprite(k).scratch_d() ^ BACK;
                    self.game.set_sprite_scratch_d(k, tile);
                }
                self.game.set_sprite_scratch_e(k, tile);
                let direction = self.game.sprite(k).scratch_d();
                self.game.set_sprite_head_direction(k, direction);
                self.follows_track(k);
                self.move_xy(k);
            }
            WAITS => {
                if self.game.get_u8(at::ALT_SPRITE_SPAWNED_FLAG) != FREE
                    || !self.check_damage_ignore_layer(k)
                {
                    return;
                }
                if hero(self, Tube::Asks) {
                    self.next_graphics(k);
                    self.game.set_sprite_aux1_delay(k, STEPS_IN);
                    hero(self, Tube::GoesIn);
                    self.game.hero_mut().is_held = 1;
                    self.game.hero_mut().untouchable = 1;
                    self.game.set_u8(at::ALT_SPRITE_SPAWNED_FLAG, k as u8);
                } else {
                    self.body().sprite_halt_all_movement();
                }
            }
            SWALLOWS => {
                if self.game.sprite(k).aux1_delay() == 0 {
                    self.next_graphics(k);
                    self.game.hero_mut().hidden = HIDDEN;
                } else {
                    self.game.hero_mut().is_held = 1;
                    self.game.hero_mut().untouchable = 1;
                    let way = self.game.sprite(k).scratch_d();
                    self.walks_in_pipe(way, hero);
                }
            }
            CARRIES => self.slides_in_pipe(k, hero),
            LETS_OUT => {
                if self.game.sprite(k).aux1_delay() == 0 {
                    let freed = self.game.hero_mut();
                    freed.is_held = 0;
                    freed.on_platform = 0;
                    freed.untouchable = 0;
                    freed.hidden = 0;
                    freed.step_x = 0;
                    freed.step_y = 0;
                    self.game.set_u8(at::ALT_SPRITE_SPAWNED_FLAG, FREE);
                    self.game.set_sprite_graphics(k, WAITS);
                } else {
                    let way = self.game.sprite(k).scratch_d() ^ BACK;
                    self.walks_in_pipe(way, hero);
                }
            }
            _ => {}
        }
    }

    fn slides_in_pipe(&mut self, k: usize, hero: &mut impl FnMut(&mut Self, Tube) -> bool) {
        const STEPS: u8 = 3;
        const TURNS_CORNER: u8 = 0x0b;
        const STEPS_OUT: u8 = 24;
        /// From the hero to the middle of the pipe.
        const MIDDLE: (u16, u16) = (8, 14);
        let closer = |from: u16, to: u16| match from.cmp(&to) {
            std::cmp::Ordering::Less => from.wrapping_add(1),
            std::cmp::Ordering::Equal => from,
            std::cmp::Ordering::Greater => from.wrapping_sub(1),
        };
        self.game.set_sprite_subtype2(k, STEPS);
        let inside = self.game.hero_mut();
        [inside.safe_x_low, inside.safe_x_high] = inside.x.to_le_bytes();
        [inside.safe_y_low, inside.safe_y_high] = inside.y.to_le_bytes();
        for left in (0..STEPS).rev() {
            let turns = self.game.sprite(k).scratch_a().wrapping_add(1);
            self.game.set_sprite_scratch_a(k, turns);
            if turns.is_multiple_of(LOOKS) {
                let tile = self.ground_below(k);
                if (track::CORNER_TOP_LEFT..=track::CORNER_BOTTOM_RIGHT).contains(&tile) {
                    self.sfx2(k, TURNS_CORNER);
                }
                if tile != self.game.sprite(k).scratch_e() {
                    self.game.set_sprite_scratch_e(k, tile);
                    if tile == track::END {
                        self.next_graphics(k);
                        self.game.set_sprite_aux1_delay(k, STEPS_OUT);
                    }
                    self.turns_with_track(k);
                }
            }
            self.move_xy(k);
            let x = self.sprite_x(k).wrapping_sub(MIDDLE.0);
            let y = self.sprite_y(k).wrapping_sub(MIDDLE.1);
            let inside = self.game.hero_mut();
            inside.x = closer(inside.x, x);
            inside.y = closer(inside.y, y);
            self.game.set_sprite_subtype2(k, left);
        }
        let way = usize::from(self.game.sprite(k).scratch_d());
        let inside = self.game.hero_mut();
        let step = |now: u16, before: u8| (now as u8).wrapping_sub(before).cast_signed();
        inside.step_x = step(inside.x, inside.safe_x_low);
        inside.step_y = step(inside.y, inside.safe_y_low);
        inside.last_direction = BUTTONS[way];
        hero(self, Tube::Slides);
        self.link_cancel_dash();
    }

    fn walks_in_pipe(&mut self, way: u8, hero: &mut impl FnMut(&mut Self, Tube) -> bool) {
        let button = BUTTONS[usize::from(way)];
        self.game.hero_mut().last_direction = button;
        self.game.hero_mut().direction = button;
        hero(self, Tube::Walks);
    }
}
