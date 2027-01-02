//! Splashes, and dust.

use crate::natives::Mind;
use z3_engine::characters::sprite::{SpriteHooks, SpriteSpawnInfo};
use z3_engine::characters::sprite_state::SpriteField;

/// The engine's state of what falls into the water.
const SPLASHES: u8 = 3;

impl<H: SpriteHooks> Mind<'_, '_, H> {
    /// A small splash where something falls into the water, of some kind.
    pub fn plops(&mut self, slot: usize, kind: u8) -> Option<usize> {
        /// The highest place that it may take.
        const HIGHEST: i32 = 14;
        const SOUND: u8 = 0x28;
        const LASTS: u8 = 15;
        const PARTS: u8 = 3;
        let mut info = SpriteSpawnInfo::default();
        let new = self
            .body()
            .sprite_spawn_dynamically_ex(slot, kind, &mut info, HIGHEST);
        let new = usize::try_from(new).ok()?;
        self.body().sprite_set_spawned_coordinates(new, info);
        self.game.sounds_mut().effect_a = 0;
        self.sfx2(slot, SOUND);
        self.game.set_sprite_state(new, SPLASHES);
        self.game.set_sprite_main_delay(new, LASTS);
        self.game.set_sprite_ai_state(new, 0);
        self.game.set_sprite_flags2(new, PARTS);
        Some(new)
    }

    /// A large splash: eight drops of some kind, all around.
    pub fn splashes(&mut self, slot: usize, drop: u8) {
        const PLACE: [(i16, i16); 8] = [
            (-8, 4),
            (-5, -5),
            (4, -8),
            (13, -5),
            (16, 4),
            (13, 13),
            (4, 16),
            (-5, 13),
        ];
        const SPEED: [(i8, i8); 8] = [
            (-8, 0),
            (-6, -6),
            (0, -8),
            (6, -6),
            (8, 0),
            (6, 6),
            (0, 8),
            (-6, 6),
        ];
        const SOUND: u8 = 0x24;
        /// How fast they rise at least, and how much faster at most.
        const RISES: u8 = 24;
        const FASTER: u8 = 16;
        /// From the corner to the middle of a drop.
        const MIDDLE: i16 = 4;
        const NEVER_HURT: u8 = 0x40;
        self.sfx2(slot, SOUND);
        for number in (0..PLACE.len() as u8).rev() {
            let (place, speed) = (PLACE[usize::from(number)], SPEED[usize::from(number)]);
            let Some((new, info)) = self.spawn_from(slot, drop) else {
                continue;
            };
            self.game.set_sprite_state(new, SPLASHES);
            self.set_sprite_x(new, info.r0_x.wrapping_add_signed(place.0 - MIDDLE));
            self.set_sprite_y(new, info.r2_y.wrapping_add_signed(place.1 - MIDDLE));
            self.game
                .set_sprite_signed_field(new, SpriteField::VelocityX, speed.0);
            self.game
                .set_sprite_signed_field(new, SpriteField::VelocityY, speed.1);
            self.game.set_sprite_scratch_a(new, number);
            let up = RISES + self.random() % FASTER;
            self.game.set_sprite_velocity_z(new, up);
            self.game.set_sprite_ai_state(new, 1);
            self.game.set_sprite_z(new, 0);
            let flags = self.game.sprite(new).flags3() | NEVER_HURT;
            self.game.set_sprite_flags3(new, flags);
            self.game.set_sprite_ignore_projectile(new, flags);
        }
    }

    /// A cloud of dust, which rises and is gone.
    pub fn dust_cloud(&mut self, slot: usize) {
        const LOOKS: [u8; 8] = [0, 1, 2, 3, 4, 5, 1, 0];
        const STAYS: u8 = 5;
        if self.return_if_inactive(slot) || self.game.sprite(slot).main_delay() != 0 {
            return;
        }
        self.game.set_sprite_main_delay(slot, STAYS);
        let step = self.game.sprite(slot).scratch_a();
        if let Some(&look) = LOOKS.get(usize::from(step)) {
            self.game.set_sprite_graphics(slot, look);
            self.game.set_sprite_scratch_a(slot, step + 1);
        } else {
            self.game.set_sprite_state(slot, 0);
        }
    }

    /// Lets a cloud of dust of some kind rise somewhere on someone.
    pub fn raises_dust(&mut self, slot: usize, kind: u8) -> Option<usize> {
        const WIDE: u8 = 16;
        let (new, mut info) = self.spawn_from(slot, kind)?;
        info.r2_y = info.r2_y.wrapping_add(u16::from(self.random() % WIDE));
        let across = i16::from(self.random() % WIDE) - i16::from(WIDE / 2);
        info.r0_x = info.r0_x.wrapping_add_signed(across);
        self.body().sprite_set_spawned_coordinates(new, info);
        self.game.set_sprite_subtype2(new, 1);
        Some(new)
    }
}
