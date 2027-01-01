//! A sword in its stone, and stones with an inscription.

use crate::natives::Mind;
use z3_engine::characters::sprite::SpriteHooks;
use z3_engine::characters::sprite_state::SpriteField;

/// What a character of the sword's kind is, in the order of its second type.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SwordPart {
    Sword,
    /// Light that wells up, and sends out beams.
    Fountain,
    Beam,
    /// A charm that circles and flies off.
    Charm,
    /// Light that wells up.
    Well,
}

impl SwordPart {
    #[must_use]
    pub const fn of(number: u8) -> Option<Self> {
        Some(match number {
            0 => Self::Sword,
            1 => Self::Fountain,
            2 => Self::Beam,
            3 => Self::Charm,
            4 => Self::Well,
            _ => return None,
        })
    }
}

/// How the hero stands before a stone with an inscription.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Reader {
    /// Too far below to see it.
    pub is_far: bool,
    /// Strikes, and does not read.
    pub strikes: bool,
    /// Has what it takes to understand it, and looks it up now.
    pub translates: bool,
    /// May have what it gives.
    pub is_worthy: bool,
}

const ACTION: u8 = 0x80;
/// Turns that the charms need to their places.
const CHARMS_FLY: u8 = 228;

impl<H: SpriteHooks> Mind<'_, '_, H> {
    /// A sword that only someone worthy can pull out. Then charms of some colors
    /// circle around the hero, light bursts out, and the quest `gives` it.
    pub fn sword_in_stone(
        &mut self,
        slot: usize,
        is_worthy: bool,
        (song, charms): (u8, &[u8]),
        gives: &mut impl FnMut(&mut Self, usize),
    ) {
        let step = self.game.sprite(slot).ai_state();
        let is_over = self.game.sprite(slot).main_delay() == 0;
        let pose = match step {
            0 => {
                if self.body().sprite_check_if_link_is_busy()
                    || !self.check_damage_same_layer(slot)
                    || self.game.hero().facing != 2
                    || self.game.buttons().pressed_more & ACTION == 0
                    || !is_worthy
                {
                    return;
                }
                self.game.sounds_mut().song = song;
                self.game.hero_mut().untouchable = 1;
                for &color in charms {
                    self.sends_charm(slot, color);
                }
                self.shines(slot, SwordPart::Well);
                self.next_step(slot, 1, 240);
                return;
            }
            1 => {
                if is_over {
                    self.shines(slot, SwordPart::Fountain);
                    self.next_step(slot, 2, 192);
                }
                10
            }
            2 => {
                if is_over {
                    self.sends_beams(slot, 0, 0xff);
                    self.next_step(slot, 3, 8);
                }
                10
            }
            3 => {
                if is_over {
                    self.sends_beams(slot, 1, 0xff);
                    self.next_step(slot, 4, 16);
                }
                11
            }
            4 => {
                if is_over {
                    gives(self, slot);
                    self.game.hero_mut().raised_sword_pose = 0;
                    self.game.set_sprite_ai_state(slot, 5);
                }
                return;
            }
            5 => {
                self.game.set_sprite_state(slot, 0);
                return;
            }
            _ => return,
        };
        self.game.hero_mut().raised_sword_pose = pose;
        self.game.hero_mut().is_held = 1;
    }

    fn next_step(&mut self, slot: usize, step: u8, turns: u8) {
        self.game.set_sprite_ai_state(slot, step);
        self.game.set_sprite_main_delay(slot, turns);
    }

    /// Light around the sword. A fountain sends out beams while it is strong.
    pub fn sword_light(&mut self, slot: usize, is_fountain: bool) {
        const LOOKS: [u8; 8] = [0, 1, 1, 2, 2, 2, 1, 1];
        const BEAMS: [u8; 8] = [0, 0, 1, 1, 2, 2, 0, 0];
        let clock = self.game.sprite(slot).scratch_a().wrapping_add(1);
        self.game.set_sprite_scratch_a(slot, clock);
        if clock == 0 {
            let times = self.game.sprite(slot).scratch_c().wrapping_add(1);
            self.game.set_sprite_scratch_c(slot, times);
            self.game.set_sprite_state(slot, 0);
        }
        self.game.set_sprite_scratch_d(slot, clock >> 2 & 3);
        let step = usize::from(clock >> 5);
        let look = if is_fountain { LOOKS[step] } else { 0 };
        self.game.set_sprite_graphics(slot, look);
        if is_fountain && BEAMS[step] != 0 {
            self.sends_beams(slot, clock >> 2 & 1, BEAMS[step]);
        }
    }

    fn shines(&mut self, slot: usize, part: SwordPart) {
        let own = self.game.sprite(slot).kind();
        if let Some(new) = self.spawn(slot, own) {
            self.game.set_sprite_subtype2(new, part as u8);
            self.game.set_sprite_cel_flags(new, 5);
            self.game.set_sprite_flags2(new, 0);
        }
    }

    /// A beam, which leaves a trail of beams that stand still.
    pub fn sword_beam(&mut self, slot: usize) {
        if self.game.sprite(slot).scratch_a() != 0 {
            self.move_xy(slot);
            if self.game.scene().frame & 3 != 0 {
                return;
            }
            self.leaves_beam(slot);
        }
        let left = self.game.sprite(slot).scratch_b().wrapping_sub(1);
        self.game.set_sprite_scratch_b(slot, left);
        if left == 0 {
            self.game.set_sprite_state(slot, 0);
        }
    }

    fn leaves_beam(&mut self, slot: usize) {
        let beam = self.game.sprite(slot);
        let (own, look, flags) = (beam.kind(), beam.graphics(), beam.cel_flags());
        let Some((new, info)) = self.spawn_from(slot, own) else {
            return;
        };
        self.set_sprite_x(new, info.r0_x);
        self.set_sprite_y(new, info.r2_y);
        self.game.set_sprite_subtype2(new, SwordPart::Beam as u8);
        self.game.set_sprite_scratch_b(new, 3);
        self.game.set_sprite_graphics(new, look);
        self.game.set_sprite_cel_flags(new, flags);
        self.game.set_sprite_flags2(new, 0);
    }

    /// Four beams, straight or across.
    fn sends_beams(&mut self, slot: usize, pattern: u8, turns: u8) {
        const SPEED: [[(i8, i8); 4]; 2] = [
            [(0, -96), (0, 96), (-96, 0), (96, 0)],
            [(-48, -48), (48, 48), (-48, 48), (48, -48)],
        ];
        const LOOKS: [[(u8, u8); 4]; 2] = [
            [(1, 5), (1, 5), (3, 5), (3, 5)],
            [(0, 0x45), (0, 0x45), (2, 5), (2, 5)],
        ];
        let pattern = usize::from(pattern);
        let own = self.game.sprite(slot).kind();
        for (speed, (look, flags)) in SPEED[pattern].into_iter().zip(LOOKS[pattern]) {
            let Some((new, info)) = self.spawn_from(slot, own) else {
                return;
            };
            self.set_sprite_x(new, info.r0_x.wrapping_sub(4));
            self.set_sprite_y(new, info.r2_y.wrapping_add(4));
            self.game.set_sprite_subtype2(new, SwordPart::Beam as u8);
            self.game.set_sprite_scratch_a(new, 2);
            self.game.set_sprite_flags2(new, 0);
            self.game
                .set_sprite_signed_field(new, SpriteField::VelocityX, speed.0);
            self.game
                .set_sprite_signed_field(new, SpriteField::VelocityY, speed.1);
            self.game.set_sprite_graphics(new, look);
            self.game.set_sprite_cel_flags(new, flags);
            self.game.set_sprite_scratch_b(new, turns);
        }
    }

    fn sends_charm(&mut self, slot: usize, color: u8) {
        const SPEED: [(i8, i8); 4] = [(-4, -2), (4, -2), (0, -4), (0, -4)];
        let own = self.game.sprite(slot).kind();
        let Some((new, _)) = self.spawn_from(slot, own) else {
            return;
        };
        let (x, y) = (self.game.hero().x, self.game.hero().y);
        self.game.set_sprite_cel_flags(new, color);
        self.set_sprite_x(new, x);
        self.set_sprite_y(new, y.wrapping_add(8));
        self.game.set_sprite_graphics(new, 4);
        self.game.set_sprite_subtype2(new, SwordPart::Charm as u8);
        self.game.set_sprite_flags2(new, 64);
        self.game.set_sprite_main_delay(new, CHARMS_FLY);
        let (across, down) = SPEED[usize::from(color >> 1 & 3)];
        self.game
            .set_sprite_signed_field(new, SpriteField::VelocityX, across);
        self.game
            .set_sprite_signed_field(new, SpriteField::VelocityY, down);
    }

    /// A charm: rises, glitters in all colors, and flies off faster and faster.
    pub fn sword_charm(&mut self, slot: usize) {
        const COLOR: u8 = 0xe;
        let step = self.game.sprite(slot).ai_state();
        if matches!(step, 0 | 2) {
            self.move_xy(slot);
        }
        let charm = self.game.sprite(slot);
        let flags = charm.cel_flags();
        let is_over = charm.main_delay() == 0;
        match step {
            0 if is_over => {
                self.next_step(slot, 1, 208);
                self.game.set_sprite_scratch_a(slot, flags);
            }
            1 => {
                let color = ((slot << 1) as u8 ^ self.game.scene().frame) & COLOR;
                self.game.set_sprite_cel_flags(slot, flags & !COLOR | color);
                if is_over {
                    let own = self.game.sprite(slot).scratch_a();
                    self.game.set_sprite_ai_state(slot, 2);
                    self.game.set_sprite_cel_flags(slot, own);
                }
            }
            2 => {
                if is_over {
                    let (across, down) = (charm.velocity_x(), charm.velocity_y());
                    self.game.set_sprite_velocity_x(slot, across << 1);
                    self.game.set_sprite_velocity_y(slot, down << 1);
                    self.game.set_sprite_main_delay(slot, 6);
                }
                let turns = self.game.sprite(slot).scratch_e().wrapping_add(1);
                self.game.set_sprite_scratch_e(slot, turns);
                if turns == 0 {
                    self.game.set_sprite_state(slot, 0);
                }
            }
            _ => {}
        }
    }

    /// A stone with an inscription, which crumbles after it was understood.
    /// `reads` calls [`Self::reads_stone`].
    pub fn tablet(
        &mut self,
        slot: usize,
        dust: u8,
        stops_dash: &mut impl FnMut(&mut Self),
        reads: &mut impl FnMut(&mut Self, usize),
    ) {
        if self.return_if_inactive(slot) {
            return;
        }
        self.game.hero_mut().item_pose &= !0x20;
        self.game.set_sprite_scratch_a(slot, 0);
        if self.check_damage_same_layer(slot) {
            self.nullify_hookshot_drag();
            self.game.hero_mut().gait = 0;
            stops_dash(self);
            self.game.set_sprite_scratch_a(slot, 1);
        }
        if self.body().sprite_check_if_link_is_busy() {
            return;
        }
        let left = self.game.sprite(slot).main_delay();
        match self.game.sprite(slot).ai_state() {
            0 => reads(self, slot),
            1 if left == 0 => self.next_step(slot, 2, 128),
            2 if left == 0 => self.next_step(slot, 3, 240),
            2 => {
                if matches!(left, 0x20 | 0x40 | 0x60) {
                    let next = self.game.sprite(slot).graphics().wrapping_add(1);
                    self.game.set_sprite_graphics(slot, next);
                }
                if self.game.scene().frame & 7 == 0 {
                    self.raises_dust(slot, dust);
                }
            }
            3 => self.game.set_sprite_graphics(slot, 4),
            _ => {}
        }
    }

    /// Shows the inscription, or what it means to someone who translates it. For
    /// someone worthy it `begins` what it gives.
    pub fn reads_stone(
        &mut self,
        slot: usize,
        reader: Reader,
        [foreign, translated]: [u16; 2],
        begins: &mut impl FnMut(&mut Self),
    ) {
        if self.game.hero().facing != 0
            || self.body().sprite_direction_to_face_link(slot).0 != 2
            || reader.is_far
            || reader.strikes
        {
            return;
        }
        if !reader.translates {
            if self.game.buttons().pressed_more & ACTION != 0 {
                self.show_message(foreign);
            }
            return;
        }
        self.game.hero_mut().action_step = 0;
        self.game.hero_mut().item_pose = 32;
        self.game.sounds_mut().effect_a = 0;
        if reader.is_worthy {
            self.game.set_sprite_ai_state(slot, 1);
            begins(self);
            self.game.set_sprite_main_delay(slot, 64);
        }
        self.show_message(translated);
    }
}
