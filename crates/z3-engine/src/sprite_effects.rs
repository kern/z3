//! Effects any character or object can use: splashes, debris, keys, bombs.

use crate::characters::props;
use crate::fields as at;
use crate::game::Game;
use crate::sprite::{DrawMultipleData, PrepCelCoordsRet, Sprite, SpriteHooks, SpriteSpawnInfo};
use crate::swim_state::SwimAxis;

pub const THROWABLE_SCENERY_FLAGS: [u8; 9] = [0xc, 0xc, 0xc, 0, 0, 0, 0xb0, 0x08, 0xb4];

const fn piece(x: i8, y: i8, char_flags: u16, ext: u8) -> DrawMultipleData {
    DrawMultipleData {
        x,
        y,
        char_flags,
        ext,
    }
}

pub fn cancel_dash(game: &mut Game<'_>) {
    if game.get_u8(at::LINK_IS_RUNNING) != 0 {
        for slot in 0..5 {
            if game.get_u8(at::ANCILLA_TYPE + slot) == 0x1e {
                game.set_u8(at::ANCILLA_TYPE + slot, 0);
            }
        }
        for address in [
            at::LINK_COUNTDOWN_FOR_DASH,
            at::LINK_SPEED_SETTING,
            at::LINK_IS_RUNNING,
            at::LINK_CANT_CHANGE_DIRECTION,
        ] {
            game.set_u8(address, 0);
        }
        game.set_swim_acceleration_mode(SwimAxis::Vertical, 0);
    }
}

pub fn prepare_key(game: &mut Game<'_>, slot: usize) {
    let drop = game.get_u8(at::ROOM_ITEM_NUMBER);
    game.set_sprite_death_action(slot, drop);
    game.set_u8(at::ROOM_ITEM_NUMBER, drop.wrapping_add(1));
}

pub fn prepare_small_key(game: &mut Game<'_>, slot: usize) {
    game.set_sprite_subtype(slot, 0xff);
    prepare_key(game, slot);
}

pub fn turn_into_bomb(game: &mut Game<'_>, slot: usize) {
    game.set_sprite_kind(slot, props::BOMB);
    game.set_sprite_scratch_c(slot, 1);
    game.set_sprite_aux1_delay(slot, 255);
    game.set_sprite_flags3(slot, 0x18);
    game.set_sprite_cel_flags(slot, 8);
    game.set_sprite_health(slot, 0);
}

pub fn spawn_poof(game: &mut Game<'_>, sprite: usize) {
    let garnish = game.garnish_find_free_force();
    let source = game.sprite(sprite);
    let (x_low, x_high, floor) = (source.x_low(), source.x_high(), source.floor());
    let y = u16::from_le_bytes([source.y_low(), source.y_high()]).wrapping_add(16);
    game.set_garnish_kind(garnish, 10);
    game.set_garnish_active_marker(10);
    game.set_garnish_x_low(garnish, x_low);
    game.set_garnish_x_high(garnish, x_high);
    game.garnish_mut(garnish).set_y(y);
    game.set_garnish_source_sprite(garnish, floor);
    game.set_garnish_countdown(garnish, 15);
}

impl<H: SpriteHooks> Sprite<'_, '_, H> {
    pub fn draw_water_ripple(&mut self, slot: usize) {
        const PIECES: [DrawMultipleData; 6] = [
            piece(0, 10, 0x01d8, 0),
            piece(8, 10, 0x41d8, 0),
            piece(0, 10, 0x01d9, 0),
            piece(8, 10, 0x41d9, 0),
            piece(0, 10, 0x01da, 0),
            piece(8, 10, 0x41da, 0),
        ];
        let frame = [0, 1, 2, 1][usize::from(self.game.get_u8(at::FRAME_COUNTER) >> 2 & 3)] * 2;
        self.sprite_draw_multiple(slot, &PIECES[frame..frame + 2], None);
        let first = crate::cel::current_index(&self.game);
        let flags = (crate::cel::read(&self.game, first).flags & 0x30) | 4;
        for (index, flip) in [(first, 0), (first + 1, 0x40)] {
            let mut entry = crate::cel::read(&self.game, index);
            entry.flags = flags | flip;
            crate::cel::write(&mut self.game, index, entry);
        }
    }

    pub fn draw_flame(&mut self, slot: usize) {
        const PIECES: [DrawMultipleData; 12] = [
            piece(0, 0, 0x018e, 2),
            piece(0, 0, 0x018e, 2),
            piece(0, 0, 0x01a0, 2),
            piece(0, 0, 0x01a0, 2),
            piece(0, 0, 0x418e, 2),
            piece(0, 0, 0x418e, 2),
            piece(0, 0, 0x41a0, 2),
            piece(0, 0, 0x41a0, 2),
            piece(0, 0, 0x01a2, 2),
            piece(0, 0, 0x01a2, 2),
            piece(0, -6, 0x01a4, 0),
            piece(8, -6, 0x01a5, 0),
        ];
        let frame = usize::from(self.game.sprite(slot).graphics()) * 2;
        self.sprite_get_16_bit_coords(slot);
        self.sprite_draw_multiple(slot, &PIECES[frame..frame + 2], None);
    }

    pub fn spawn_small_splash(&mut self, slot: usize) -> Option<usize> {
        let mut info = SpriteSpawnInfo::default();
        let spawned =
            usize::try_from(self.sprite_spawn_dynamically_ex(slot, props::SCENERY, &mut info, 14))
                .ok()?;
        self.sprite_set_spawned_coordinates(spawned, info);
        self.game.set_u8(at::SOUND_EFFECT_1, 0);
        self.hooks.sprite_sfx2_with_pan(&mut self.game, slot, 0x28);
        self.game.set_sprite_state(spawned, 3);
        self.game.set_sprite_main_delay(spawned, 15);
        self.game.set_sprite_ai_state(spawned, 0);
        self.game.set_sprite_flags2(spawned, 3);
        Some(spawned)
    }

    /// Breaks a thrown pot, bush or rock. The two largest split in four.
    pub fn scatter_scenery(&mut self, slot: usize) {
        let scenery = self.game.sprite(slot).scratch_c();
        if (6..0x80).contains(&scenery) {
            for (x, y) in [(8, 8), (-8, 8), (8, -8), (-8, -8)] {
                let mut info = SpriteSpawnInfo::default();
                let Ok(piece) =
                    usize::try_from(self.sprite_spawn_dynamically(slot, props::SCENERY, &mut info))
                else {
                    continue;
                };
                self.sprite_set_spawned_coordinates(piece, info);
                self.sprite_set_x(piece, self.sprite_get_x(piece).wrapping_add_signed(x));
                self.sprite_set_y(piece, self.sprite_get_y(piece).wrapping_add_signed(y));
                self.game.set_sprite_scratch_c(piece, 1);
                self.sprite_schedule_for_breakage(piece);
                self.game
                    .set_sprite_cel_flags(piece, if scenery < 7 { 12 } else { 0 });
            }
            self.game.set_sprite_state(slot, 0);
            return;
        }
        self.game.set_sprite_state(slot, 0);
        let mut place = PrepCelCoordsRet::default();
        self.sprite_get_16_bit_coords(slot);
        if self.sprite_prep_cel_coord_or_double_ret(slot, &mut place) {
            return;
        }
        let garnish = self.game.garnish_find_free_force();
        let (x, floor) = (self.sprite_get_x(slot), self.game.sprite(slot).floor());
        let y = self
            .sprite_get_y(slot)
            .wrapping_sub(u16::from(self.game.sprite(slot).z()))
            .wrapping_add(0x10);
        self.game.set_garnish_kind(garnish, 22);
        self.game.set_garnish_active_marker(22);
        self.game.garnish_mut(garnish).set_x(x);
        self.game.garnish_mut(garnish).set_y(y);
        self.game.set_garnish_cel_flags(garnish, place.flags);
        self.game.set_garnish_floor(garnish, floor);
        self.game.set_garnish_countdown(garnish, 31);
        self.game.set_garnish_source_sprite(garnish, scenery);
    }
}
