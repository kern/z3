//! Switches to pull out of a wall.

use crate::natives::Mind;
use z3_engine::characters::sprite::SpriteHooks;

/// Where the hero is, seen from a switch.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Side {
    Above,
    Below,
    Left,
    Right,
}

/// The step of a switch that was pulled out of the wall, in its graphics.
pub const PULLED_OUT: u8 = 13;
const ACTION_HELD: u8 = 0x80;
const LEFT_OR_RIGHT: u8 = 3;
const DOWN: u8 = 4;
/// The hero is above a switch if they are so much higher.
const HIGHER: i8 = -12;

impl<H: SpriteHooks> Mind<'_, '_, H> {
    /// Stops a hero who touches a switch.
    fn touches_switch(
        &mut self,
        slot: usize,
        stops_dash: &mut impl FnMut(&mut Self),
    ) -> Option<Side> {
        if !self.check_damage_same_layer(slot) {
            return None;
        }
        self.game.hero_mut().speed_y = 0;
        self.game.hero_mut().speed_x = 0;
        stops_dash(self);
        self.game.hero_mut().pushes = 0;
        let (hero, sprite) = (self.game.hero(), self.game.sprite(slot));
        let down = (hero.y as u8).wrapping_sub(sprite.y_low());
        let across = (hero.x as u8).wrapping_sub(sprite.x_low());
        Some(if down.wrapping_sub(2) as i8 >= 0 {
            Side::Below
        } else if (down.wrapping_sub(HIGHER.cast_unsigned()) as i8) < 0 {
            Side::Above
        } else if (across as i8) < 0 {
            Side::Left
        } else {
            Side::Right
        })
    }

    /// Keeps the hero out of a switch.
    fn beside_switch(&mut self, slot: usize, side: Side) {
        const ABOVE: u16 = 21;
        const BELOW: u16 = 9;
        const LEFT: u16 = 16;
        const RIGHT: u16 = 14;
        let (x, y) = (self.sprite_x(slot), self.sprite_y(slot));
        let hero = self.game.hero_mut();
        match side {
            Side::Above => hero.y = y.wrapping_sub(ABOVE),
            Side::Below => hero.y = y.wrapping_add(BELOW),
            Side::Left => hero.x = x.wrapping_sub(LEFT),
            Side::Right => hero.x = x.wrapping_add(RIGHT),
        }
    }

    fn holds_action(&self) -> bool {
        let buttons = self.game.buttons();
        buttons.held_more & ACTION_HELD != 0 && buttons.held & LEFT_OR_RIGHT == 0
    }

    fn cannot_lift_here(&mut self) {
        let hero = self.game.hero_mut();
        hero.cannot_lift = hero.cannot_lift.wrapping_add(1);
    }

    fn begins_to_pull(&mut self, slot: usize, turns: u8) {
        const SOUND: u8 = 0x22;
        self.game.set_sprite_graphics(slot, 1);
        self.game.set_sprite_main_delay(slot, turns);
        self.sfx2(slot, SOUND);
    }

    /// A switch that someone who stands above it pushes down. `opens` is called
    /// once, at the end.
    pub fn switch_from_above(
        &mut self,
        slot: usize,
        stops_dash: &mut impl FnMut(&mut Self),
        opens: &mut impl FnMut(&mut Self, usize),
    ) {
        const DONE: u8 = 11;
        const FIRST: u8 = 8;
        /// How far above it the hero stands on it.
        const ABOVE: u16 = 19;
        const TURNS: [u8; 10] = [8, 24, 4, 4, 4, 4, 4, 4, 2, 10];
        const POSE: [u8; 10] = [6, 7, 8, 8, 8, 8, 8, 9, 9, 9];
        if let Some(side) = self.touches_switch(slot, stops_dash) {
            if side == Side::Above {
                self.cannot_lift_here();
                if self.holds_action() && self.game.sprite(slot).graphics() == 0 {
                    self.begins_to_pull(slot, FIRST);
                }
            }
            self.beside_switch(slot, side);
        }
        let step = self.game.sprite(slot).graphics();
        if step == 0 || step == DONE {
            return;
        }
        let (x, y) = (self.sprite_x(slot), self.sprite_y(slot));
        let hero = self.game.hero_mut();
        hero.raised_sword_pose = POSE[usize::from(step - 1)];
        hero.y = y.wrapping_sub(ABOVE);
        hero.x = x;
        if self.game.sprite(slot).main_delay() == 0 {
            self.game.set_sprite_graphics(slot, step + 1);
            if step + 1 == DONE {
                opens(self, slot);
            }
            self.game
                .set_sprite_main_delay(slot, TURNS[usize::from(step - 1)]);
        }
    }

    /// A switch that someone who stands below it pulls out.
    pub fn switch_from_below(
        &mut self,
        slot: usize,
        stops_dash: &mut impl FnMut(&mut Self),
        opens: &mut impl FnMut(&mut Self, usize),
    ) {
        const FIRST: u8 = 12;
        const TURNS: u8 = 5;
        const POSE: [u8; 12] = [1, 1, 2, 2, 3, 3, 1, 1, 4, 4, 5, 5];
        const OUT: [u16; 12] = [9, 9, 10, 10, 11, 11, 12, 12, 13, 13, 14, 14];
        if let Some(side) = self.touches_switch(slot, stops_dash) {
            if side == Side::Below {
                self.cannot_lift_here();
                if self.holds_action() {
                    let hero = self.game.hero_mut();
                    hero.raised_sword_pose = hero.raised_sword_pose.wrapping_add(1);
                    let pulls = self.game.buttons().held & DOWN != 0;
                    if pulls && self.game.sprite(slot).graphics() == 0 {
                        self.begins_to_pull(slot, FIRST);
                    }
                }
            }
            self.beside_switch(slot, side);
        }
        let step = self.game.sprite(slot).graphics();
        if step == 0 || step == PULLED_OUT {
            return;
        }
        let (x, y) = (self.sprite_x(slot), self.sprite_y(slot));
        let hero = self.game.hero_mut();
        hero.raised_sword_pose = POSE[usize::from(step - 1)];
        hero.y = y.wrapping_add(OUT[usize::from(step - 1)]);
        hero.x = x;
        if self.game.sprite(slot).main_delay() == 0 {
            self.game.set_sprite_graphics(slot, step + 1);
            if step + 1 == PULLED_OUT {
                opens(self, slot);
            }
            self.game.set_sprite_main_delay(slot, TURNS);
        }
    }
}
