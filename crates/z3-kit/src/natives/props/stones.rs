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
        const ALL: [SwordPart; 5] = [
            SwordPart::Sword,
            SwordPart::Fountain,
            SwordPart::Beam,
            SwordPart::Charm,
            SwordPart::Well,
        ];
        if (number as usize) < ALL.len() {
            Some(ALL[number as usize])
        } else {
            None
        }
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

/// How the hero stands with the book.
const READS: u8 = 0x20;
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
        /// What goes on, in this order, and for how many turns.
        const WAITS: u8 = 0;
        const SHINES: u8 = 1;
        const BURSTS: u8 = 2;
        const FLASHES: u8 = 3;
        const FADES: u8 = 4;
        const IS_OVER: u8 = 5;
        const SHINING: u8 = 240;
        const BURSTING: u8 = 192;
        const FLASHING: u8 = 8;
        const FADING: u8 = 16;
        /// How the hero holds the sword, and holds it up.
        const PULLS: u8 = 10;
        const RAISES: u8 = 11;
        const DOWN: u8 = 2;
        let step = self.game.sprite(slot).ai_state();
        let is_over = self.game.sprite(slot).main_delay() == 0;
        let pose = match step {
            WAITS => {
                if self.body().sprite_check_if_link_is_busy()
                    || !self.check_damage_same_layer(slot)
                    || self.game.hero().facing != DOWN
                    || !self.presses_action()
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
                self.next_step(slot, SHINES, SHINING);
                return;
            }
            SHINES => {
                if is_over {
                    self.shines(slot, SwordPart::Fountain);
                    self.next_step(slot, BURSTS, BURSTING);
                }
                PULLS
            }
            BURSTS => {
                if is_over {
                    self.sends_beams(slot, 0, u8::MAX);
                    self.next_step(slot, FLASHES, FLASHING);
                }
                PULLS
            }
            FLASHES => {
                if is_over {
                    self.sends_beams(slot, 1, u8::MAX);
                    self.next_step(slot, FADES, FADING);
                }
                RAISES
            }
            FADES => {
                if is_over {
                    gives(self, slot);
                    self.game.hero_mut().raised_sword_pose = 0;
                    self.game.set_sprite_ai_state(slot, IS_OVER);
                }
                return;
            }
            IS_OVER => {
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
        /// Turns that each of those takes, and that each of its four colors does.
        const LOOK: u8 = 32;
        const COLOR: u8 = 4;
        const COLORS: u8 = 4;
        let clock = self.game.sprite(slot).scratch_a().wrapping_add(1);
        self.game.set_sprite_scratch_a(slot, clock);
        if clock == 0 {
            let times = self.game.sprite(slot).scratch_c().wrapping_add(1);
            self.game.set_sprite_scratch_c(slot, times);
            self.game.set_sprite_state(slot, 0);
        }
        self.game.set_sprite_scratch_d(slot, clock / COLOR % COLORS);
        let step = usize::from(clock / LOOK);
        let look = if is_fountain { LOOKS[step] } else { 0 };
        self.game.set_sprite_graphics(slot, look);
        if is_fountain && BEAMS[step] != 0 {
            self.sends_beams(slot, clock / COLOR % 2, BEAMS[step]);
        }
    }

    fn shines(&mut self, slot: usize, part: SwordPart) {
        const COLORS: u8 = 5;
        let own = self.game.sprite(slot).kind();
        if let Some(new) = self.spawn(slot, own) {
            self.game.set_sprite_subtype2(new, part as u8);
            self.game.set_sprite_cel_flags(new, COLORS);
            self.game.set_sprite_flags2(new, 0);
        }
    }

    /// A beam, which leaves a trail of beams that stand still.
    pub fn sword_beam(&mut self, slot: usize) {
        /// Turns from one beam of the trail to the next.
        const APART: u8 = 4;
        if self.game.sprite(slot).scratch_a() != 0 {
            self.move_xy(slot);
            if !self.game.scene().frame.is_multiple_of(APART) {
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
        const LASTS: u8 = 3;
        let beam = self.game.sprite(slot);
        let (own, look, flags) = (beam.kind(), beam.graphics(), beam.cel_flags());
        let Some((new, info)) = self.spawn_from(slot, own) else {
            return;
        };
        self.set_sprite_x(new, info.r0_x);
        self.set_sprite_y(new, info.r2_y);
        self.game.set_sprite_subtype2(new, SwordPart::Beam as u8);
        self.game.set_sprite_scratch_b(new, LASTS);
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
        /// From the corner of the sword to where they begin.
        const ASIDE: u16 = 4;
        let pattern = usize::from(pattern);
        let own = self.game.sprite(slot).kind();
        for (speed, (look, flags)) in SPEED[pattern].into_iter().zip(LOOKS[pattern]) {
            let Some((new, info)) = self.spawn_from(slot, own) else {
                return;
            };
            self.set_sprite_x(new, info.r0_x.wrapping_sub(ASIDE));
            self.set_sprite_y(new, info.r2_y.wrapping_add(ASIDE));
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
        /// The hero's middle, its picture, and how the engine shows it.
        const MIDDLE: u16 = 8;
        const LOOK: u8 = 4;
        const PARTS: u8 = 64;
        let own = self.game.sprite(slot).kind();
        let Some((new, _)) = self.spawn_from(slot, own) else {
            return;
        };
        let (x, y) = (self.game.hero().x, self.game.hero().y);
        self.game.set_sprite_cel_flags(new, color);
        self.set_sprite_x(new, x);
        self.set_sprite_y(new, y.wrapping_add(MIDDLE));
        self.game.set_sprite_graphics(new, LOOK);
        self.game.set_sprite_subtype2(new, SwordPart::Charm as u8);
        self.game.set_sprite_flags2(new, PARTS);
        self.game.set_sprite_main_delay(new, CHARMS_FLY);
        let (across, down) = SPEED[usize::from(color >> 1) % SPEED.len()];
        self.game
            .set_sprite_signed_field(new, SpriteField::VelocityX, across);
        self.game
            .set_sprite_signed_field(new, SpriteField::VelocityY, down);
    }

    /// A charm: rises, glitters in all colors, and flies off faster and faster.
    pub fn sword_charm(&mut self, slot: usize) {
        const COLOR: u8 = 0xe;
        const RISES: u8 = 0;
        const GLITTERS: u8 = 1;
        const FLIES_OFF: u8 = 2;
        const GLITTERING: u8 = 208;
        /// Turns until it is twice as fast.
        const FASTER: u8 = 6;
        let step = self.game.sprite(slot).ai_state();
        if matches!(step, RISES | FLIES_OFF) {
            self.move_xy(slot);
        }
        let charm = self.game.sprite(slot);
        let flags = charm.cel_flags();
        let is_over = charm.main_delay() == 0;
        match step {
            RISES if is_over => {
                self.next_step(slot, GLITTERS, GLITTERING);
                self.game.set_sprite_scratch_a(slot, flags);
            }
            GLITTERS => {
                let color = ((slot << 1) as u8 ^ self.game.scene().frame) & COLOR;
                self.game.set_sprite_cel_flags(slot, flags & !COLOR | color);
                if is_over {
                    let own = self.game.sprite(slot).scratch_a();
                    self.game.set_sprite_ai_state(slot, FLIES_OFF);
                    self.game.set_sprite_cel_flags(slot, own);
                }
            }
            FLIES_OFF => {
                if is_over {
                    let (across, down) = (charm.velocity_x(), charm.velocity_y());
                    self.game.set_sprite_velocity_x(slot, across << 1);
                    self.game.set_sprite_velocity_y(slot, down << 1);
                    self.game.set_sprite_main_delay(slot, FASTER);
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
        /// What it does, and for how many turns.
        const WAITS: u8 = 0;
        const IS_READ: u8 = 1;
        const TREMBLES: u8 = 2;
        const IS_RUBBLE: u8 = 3;
        const PAUSE: u8 = 128;
        const CRUMBLING: u8 = 240;
        /// It looks worse with so many turns left.
        const WORSE: [u8; 3] = [0x20, 0x40, 0x60];
        const RUBBLE: u8 = 4;
        /// Turns from one cloud of dust to the next.
        const CLOUDS: u8 = 8;
        if self.return_if_inactive(slot) {
            return;
        }
        self.game.hero_mut().item_pose &= !READS;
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
            WAITS => reads(self, slot),
            IS_READ if left == 0 => self.next_step(slot, TREMBLES, PAUSE),
            TREMBLES if left == 0 => self.next_step(slot, IS_RUBBLE, CRUMBLING),
            TREMBLES => {
                if WORSE.contains(&left) {
                    let next = self.game.sprite(slot).graphics().wrapping_add(1);
                    self.game.set_sprite_graphics(slot, next);
                }
                if self.game.scene().frame.is_multiple_of(CLOUDS) {
                    self.raises_dust(slot, dust);
                }
            }
            IS_RUBBLE => self.game.set_sprite_graphics(slot, RUBBLE),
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
        const PAUSE: u8 = 64;
        if self.game.hero().facing != 0
            || self.body().sprite_direction_to_face_link(slot).0 != 2
            || reader.is_far
            || reader.strikes
        {
            return;
        }
        if !reader.translates {
            if self.presses_action() {
                self.show_message(foreign);
            }
            return;
        }
        self.game.hero_mut().action_step = 0;
        self.game.hero_mut().item_pose = READS;
        self.game.sounds_mut().effect_a = 0;
        if reader.is_worthy {
            self.game.set_sprite_ai_state(slot, 1);
            begins(self);
            self.game.set_sprite_main_delay(slot, PAUSE);
        }
        self.show_message(translated);
    }
}
