//! The three spells that shake the whole screen.

use super::*;

/// How all of them are drawn.
const FLAGS: u8 = shown::bits::LAYER | shown::bits::colors(6);
/// The side of a large cel.
const SIDE: u16 = 2 * TILE;
/// Nobody keeps doing what they did, once the spell is over.
const NOTHING: u8 = u8::MAX;
/// No spell is cast, as the half of the palette that it uses.
const NO_SPELL: u8 = 1;

/// The steps of the lightning.
mod lightning {
    pub const STRIKES: u8 = 0;
    pub const PULSES: u8 = 1;
    pub const OPENS: u8 = 2;
    pub const GROWS: u8 = 3;
    pub const GOES_ROUND: u8 = 4;
    pub const FLIES_APART: u8 = 5;
}

/// Turns of each picture of the lightning, of its parts, and of what is left of it.
const LIGHTNING_TURNS: u8 = 2;
const PART_TURNS: u8 = 3;
const REST_TURNS: u8 = 9;
/// How fast the ring around the hero grows.
const RING_GROWS: u8 = 16;

/// Turns of each picture of fire, and when a column and a blast are over.
const FIRE_TURNS: u8 = 3;
const COLUMN_ENDS: u8 = 13;
const BLAST_ENDS: u8 = 8;
const COLUMN_PARTS: usize = 3;
const BLAST_PARTS: usize = 4;
const FIRE_BYTES: u8 = BLAST_PARTS as u8 * CEL;

/// The last picture of each crack in the ground.
const CRACKS_END: [u8; Earthquake::CRACKS] = [0x17, 0x16, 0x17, 0x16, 0x10];
const CRACK_PICTURES: [u8; 15] = [
    0x40, 0x42, 0x44, 0x46, 0x48, 0x4a, 0x4c, 0x4e, 0x60, 0x62, 0x64, 0x66, 0x68, 0x6a, 0x63,
];
/// The bits that say which of them it is.
const WHICH_CRACK: u8 = 0x0f;

impl<R: AncillaRuntime> Ancilla<'_, '_, R> {
    pub fn bombos_spell_control_blasting(&mut self, k: usize) {
        self.control_bombos_blasting(k);
    }

    pub fn bombos_spell_control_fire_columns(&mut self, k: usize) {
        self.control_bombos_fire_columns(k);
    }

    pub fn bombos_spell_finish_fire_columns(&mut self, k: usize) {
        self.finish_bombos_fire_columns(k);
    }

    pub fn ether_spell_handle_lightning_stroke(&mut self, k: usize) {
        self.ether_lightning_stroke(k);
    }

    pub fn ether_spell_handle_orb_pulse(&mut self, k: usize) {
        self.ether_orb_pulse(k);
    }

    pub fn ether_spell_handle_radial_spin(&mut self, k: usize) {
        self.ether_radial_spin(k);
    }

    pub fn quake_spell_control_bolts(&mut self, k: usize) {
        self.quake_control_bolts(k);
    }

    pub fn quake_spell_shake_screen(&mut self, _k: usize) {
        self.quake_shake_screen();
    }

    pub fn quake_spell_spread_bolts(&mut self, k: usize) {
        self.quake_spread_bolts(k);
    }

    pub fn medallion_check_sprite_damage(&mut self, k: usize) {
        let kind = self.kind(k);
        self.game.cast_mut().counter = kind;
        for number in 0..self.game.group_count() {
            let group = self.game.enter_group(number);
            for sprite in (0..SPRITE_CAPACITY).rev() {
                if self.game.sprite(sprite).state() >= IS_THERE
                    && (self.game.sprite(sprite).ignore_projectile()
                        | self.game.sprite(sprite).pause())
                        == 0
                {
                    self.check_damage_to_sprite_aggressive(sprite, kind);
                }
            }
            self.game.leave_group(group);
        }
    }

    pub fn add_ether_spell(&mut self, kind: u8, limit: u8) -> Option<usize> {
        const SPEED: u8 = 127;
        const RADIUS: u8 = 40;
        const COLORS: u8 = 9;
        const GOES_ROUND_FOR: u8 = 0x40;
        const STRIKES: u8 = 0x26;
        /// How far below the place where it strikes its middle is.
        const MIDDLE: u16 = 0x24;
        /// Rows of tiles that it is counted in.
        const ROW: u8 = 16;
        let k = self.add_ancilla(kind, limit)?;
        self.set_item_to_link(k, 0);
        self.set_arr25(k, 0);
        self.set_step(k, 0);
        self.game.hero_mut().casts_spell = 1;
        self.set_aux_timer(k, LIGHTNING_TURNS);
        self.set_arr3(k, PART_TURNS);
        self.set_y_velocity(k, SPEED);
        self.game.put(|ring: &mut Ring| &mut ring.radius, RADIUS);
        self.game.look_mut().half_slot = COLORS;
        self.game.put(
            |lightning: &mut Lightning| &mut lightning.time,
            GOES_ROUND_FOR,
        );
        let sound = SoundRequest::at_player(self.game, STRIKES);
        SoundPort::EffectsB.overwrite(self.game, sound);
        for i in 0..Ring::BALLS {
            self.game.put(
                |ring: &mut Ring| &mut ring.angles[i],
                i as u8 * (ROUND / Ring::BALLS as u8),
            );
        }
        let link_y = self.game.hero().y;
        let link_x = self.game.hero().x;
        self.game
            .put(|lightning: &mut Lightning| &mut lightning.y, link_y);
        let top = self.game.camera().back_y.wrapping_sub(SIDE);
        self.game.put(
            |lightning: &mut Lightning| &mut lightning.row,
            u16::from(top as u8 / ROW * ROW),
        );
        self.game
            .put(|lightning: &mut Lightning| &mut lightning.x, link_x);
        self.game.put(
            |ring: &mut Ring| &mut ring.center_x,
            link_x.wrapping_add(TILE),
        );
        self.game.put(
            |lightning: &mut Lightning| &mut lightning.end_y,
            link_y.wrapping_sub(SIDE),
        );
        self.game.put(
            |ring: &mut Ring| &mut ring.center_y,
            link_y.wrapping_sub(SIDE).wrapping_add(MIDDLE),
        );
        self.set_xy(k, link_x, top);
        Some(k)
    }

    pub fn add_quake_spell(&mut self, kind: u8, limit: u8) -> Option<usize> {
        const COLORS: u8 = 13;
        const NOISE: u8 = 0x35;
        const DOWN: u16 = 26;
        const SHAKES: u16 = 3;
        let k = self.add_ancilla(kind, limit)?;
        self.set_step(k, 0);
        self.set_item_to_link(k, 0);
        self.game.look_mut().half_slot = COLORS;
        self.game.sounds_mut().effect_a = NOISE;
        for i in 0..Earthquake::CRACKS {
            self.game
                .put(|earthquake: &mut Earthquake| &mut earthquake.frames[i], 0);
            self.game
                .put(|earthquake: &mut Earthquake| &mut earthquake.delays[i], 1);
        }
        self.game
            .put(|earthquake: &mut Earthquake| &mut earthquake.part, 0);
        self.game.hero_mut().casts_spell = 1;
        self.set_timer(k, 2);
        self.game.put(
            |earthquake: &mut Earthquake| &mut earthquake.y,
            self.game.hero().y.wrapping_add(DOWN),
        );
        self.game.put(
            |earthquake: &mut Earthquake| &mut earthquake.x,
            self.game.hero().x.wrapping_add(TILE),
        );
        self.game
            .put(|earthquake: &mut Earthquake| &mut earthquake.shift, SHAKES);
        Some(k)
    }

    pub fn radial_projection(angle: u8, radius: u8) -> super::super::AncillaRadialProjection {
        /// A whole, for the lists.
        const WHOLE: u16 = 256;
        const QUARTER: usize = ROUND as usize / 4;
        const HALF: usize = 2 * QUARTER;
        const COSINE: [u8; ROUND as usize] = [
            255, 254, 251, 244, 236, 225, 212, 197, 181, 162, 142, 120, 97, 74, 49, 25, 0, 25, 49,
            74, 97, 120, 142, 162, 181, 197, 212, 225, 236, 244, 251, 254, 255, 254, 251, 244, 236,
            225, 212, 197, 181, 162, 142, 120, 97, 74, 49, 25, 0, 25, 49, 74, 97, 120, 142, 162,
            181, 197, 212, 225, 236, 244, 251, 254,
        ];
        const SINE: [u8; ROUND as usize] = [
            0, 25, 49, 74, 97, 120, 142, 162, 181, 197, 212, 225, 236, 244, 251, 254, 255, 254,
            251, 244, 236, 225, 212, 197, 181, 162, 142, 120, 97, 74, 49, 25, 0, 25, 49, 74, 97,
            120, 142, 162, 181, 197, 212, 225, 236, 244, 251, 254, 255, 254, 251, 244, 236, 225,
            212, 197, 181, 162, 142, 120, 97, 74, 49, 25,
        ];
        let i = usize::from(angle);
        let cosine = u16::from(COSINE[i]) * u16::from(radius);
        let sine = u16::from(SINE[i]) * u16::from(radius);
        super::super::AncillaRadialProjection {
            r0: ((cosine + WHOLE / 2) / WHOLE) as u8,
            r2: u8::from(!(QUARTER..HALF + QUARTER).contains(&i)),
            r4: ((sine + WHOLE / 2) / WHOLE) as u8,
            r6: u8::from(i > HALF),
        }
    }

    pub(super) fn draw_ether_orb(&mut self, k: usize, mut index: usize) {
        const PARTS: usize = 4;
        const CHAR: [u8; 2 * PARTS] = [0x48, 0x48, 0x4a, 0x4a, 0x4c, 0x4c, 0x4e, 0x4e];
        const TURNED: [u8; 2 * PARTS] = [0x3c, 0x7c, 0x3c, 0x7c, 0x3c, 0x7c, 0x3c, 0x7c];
        let mut y = self
            .game
            .shared::<Lightning>()
            .y
            .wrapping_sub(1)
            .wrapping_sub(self.game.camera().back_y);
        let mut x = self
            .game
            .shared::<Lightning>()
            .x
            .wrapping_sub(TILE)
            .wrapping_sub(self.game.camera().back_x);
        let frame = usize::from(self.item_to_link(k)) * PARTS;
        for i in 0..PARTS {
            self.set_cel(index, x, y, CHAR[frame + i], TURNED[frame + i], LARGE);
            index = self.allocate_cel_from_custom_region(index + 1);
            x = x.wrapping_add(SIDE);
            if i == 1 {
                x = x.wrapping_sub(2 * SIDE);
                y = y.wrapping_add(SIDE);
            }
        }
    }

    pub(super) fn draw_ether_blitz(&mut self, k: usize) {
        const SEGMENT_CHAR: [u8; 4] = [0x40, 0x42, 0x44, 0x46];
        let (x, mut y) = self.prep_cel_coord(k);
        let mut index = self.current_cel_index();
        let frame = usize::from(self.item_to_link(k));
        let mut alternating = 0;
        let mut remaining = self.arr25(k);
        loop {
            self.set_cel(
                index,
                x,
                y,
                SEGMENT_CHAR[frame * 2 + alternating],
                FLAGS | self.layer_bits(),
                LARGE,
            );
            y = y.wrapping_sub(SIDE);
            index += 1;
            alternating ^= 1;
            if remaining == 0 {
                break;
            }
            remaining -= 1;
        }
        if self.step(k) == lightning::PULSES {
            self.draw_ether_orb(k, index);
        }
    }

    pub(super) fn draw_ether_blitz_ball(
        &mut self,
        index: usize,
        radial: super::super::AncillaRadialProjection,
        frame: usize,
    ) -> usize {
        const CHAR: [u8; 2] = [0x68, 0x6a];
        let ring: Ring = self.game.shared();
        let (x, y) = radial.from(ring.center_x, ring.center_y);
        let x = x.wrapping_sub(TILE).wrapping_sub(self.game.camera().back_x);
        let y = y.wrapping_sub(TILE).wrapping_sub(self.game.camera().back_y);
        self.set_cel(index, x, y, CHAR[frame], FLAGS, LARGE);
        self.allocate_cel_from_custom_region(index + 1)
    }

    pub(super) fn draw_ether_blitz_segment(
        &mut self,
        index: usize,
        radial: super::super::AncillaRadialProjection,
        frame: usize,
        spoke: usize,
    ) -> usize {
        /// The pictures of all parts, of which each has two cels.
        const PARTS: usize = 2 * Ring::BALLS;
        const X: [i8; PARTS] = [
            -8, -16, -24, -16, -8, 0, 8, -16, -8, -16, -24, -16, -8, 0, 8, 0,
        ];
        const Y: [i8; PARTS] = [
            8, 0, -8, -16, -24, -16, -8, -16, 8, 0, -8, -16, -24, -16, -8, 0,
        ];
        const CHAR: [u8; 2 * PARTS] = [
            0x40, 0x42, 0x66, 0x64, 0x62, 0x60, 0x64, 0x66, 0x42, 0x40, 0x66, 0x64, 0x60, 0x62,
            0x64, 0x66, 0x68, 0x42, 0x68, 0x64, 0x68, 0x60, 0x68, 0x64, 0x68, 0x40, 0x68, 0x66,
            0x68, 0x62, 0x68, 0x64,
        ];
        const TURNED: [u8; 2 * PARTS] = [
            0x3c, 0x3c, 0xfc, 0xfc, 0x3c, 0x3c, 0xbc, 0xbc, 0x3c, 0x3c, 0x3c, 0x3c, 0x3c, 0x3c,
            0x7c, 0x7c, 0x3c, 0x7c, 0x3c, 0x3c, 0x3c, 0xbc, 0x3c, 0x7c, 0x3c, 0x7c, 0x3c, 0xfc,
            0x3c, 0xbc, 0x3c, 0xbc,
        ];
        let ring: Ring = self.game.shared();
        let (x, y) = radial.from(ring.center_x, ring.center_y);
        let base_x = x.wrapping_sub(self.game.camera().back_x);
        let base_y = y.wrapping_sub(self.game.camera().back_y);
        let t = frame * Ring::BALLS + spoke;
        self.set_cel(
            index,
            base_x.wrapping_sub(TILE),
            base_y.wrapping_sub(TILE),
            CHAR[t * 2],
            TURNED[t * 2],
            LARGE,
        );
        self.set_cel(
            index + 1,
            base_x.wrapping_add(i16::from(X[t]) as u16),
            base_y.wrapping_add(i16::from(Y[t]) as u16),
            CHAR[t * 2 + 1],
            TURNED[t * 2 + 1],
            LARGE,
        );
        self.allocate_cel_from_custom_region(index + 2)
    }

    /// All goes on once a spell is over. Who does what is given here keeps doing it.
    fn end_spell(&mut self, keeps: u8) {
        self.game.look_mut().half_slot = NO_SPELL;
        self.game.cast_mut().are_paused = 0;
        let swings = self.game.hero().sword_step != 0;
        let held = self.game.buttons().held;
        let hero = self.game.hero_mut();
        hero.medallion_runs = 0;
        hero.spell_frame = 0;
        hero.spell_step = 0;
        hero.keeps_facing = 0;
        if hero.action != keeps {
            hero.action = doing::STANDS;
            hero.swing_delay = 0;
            hero.tool_buttons = if swings { held & button::SWORD } else { 0 };
        }
        hero.gait = gait::WALKS;
        hero.medallion_mark = 0;
    }

    pub(super) fn ether_radial_spin(&mut self, k: usize) {
        /// It hums at the left, in the middle and at the right in turns.
        const HUM_TURNS: u8 = 8;
        const HUMS: [(u8, u8); 3] = [
            (0, noise::SPARKS_TURN),
            (4, noise::SPARKS_TURN | noise::LEFT),
            (7, noise::SPARKS_TURN | noise::RIGHT),
        ];
        /// The ring is so large when it goes around, and so large that none of it is seen.
        const LARGE_ENOUGH: u8 = 0x40;
        const TOO_LARGE: u8 = 0xf0;
        if self.step(k) == lightning::GOES_ROUND {
            let turn = self.game.scene().frame % HUM_TURNS;
            if let Some((_, hum)) = HUMS.into_iter().find(|&(at, _)| at == turn) {
                self.game.sounds_mut().effect_b = hum;
            }
        } else {
            self.set_x_low(k, self.game.shared::<Ring>().radius);
            self.set_x_high(k, 0);
            self.move_x(k);
            self.game
                .put(|ring: &mut Ring| &mut ring.radius, self.x_low(k));
            if self.game.shared::<Ring>().radius == LARGE_ENOUGH {
                self.set_step(k, lightning::GOES_ROUND);
            }
        }
        let step = self.step(k);
        let frame = usize::from(self.item_to_link(k));
        let mut index = self.current_cel_index();
        for spoke in (0..Ring::BALLS).rev() {
            if !matches!(step, lightning::OPENS | lightning::FLIES_APART) {
                self.game.put(
                    |ring: &mut Ring| &mut ring.angles[spoke],
                    self.game.shared::<Ring>().angles[spoke].wrapping_add(1) % ROUND,
                );
            }
            let radial = Self::radial_projection(
                self.game.shared::<Ring>().angles[spoke],
                self.game.shared::<Ring>().radius,
            );
            index = if step != lightning::OPENS {
                self.draw_ether_blitz_ball(index, radial, frame)
            } else {
                self.draw_ether_blitz_segment(index, radial, frame, spoke)
            };
        }
        if self.game.shared::<Ring>().radius < TOO_LARGE
            && (0..Ring::BALLS)
                .any(|i| cel::read(self.game, self.current_cel_index() + i).y != cel::GONE)
        {
            return;
        }
        self.clear(k);
        if let Some(entrance) = self
            .game
            .quest()
            .spell_opens_entrance(self.game.memory(), Spell::Ether)
        {
            self.game.area_mut().special_entrance = entrance;
            self.game.scene_mut().substep = 0;
            at::put_low(0, &mut self.game.sequence_mut().counter);
        }
        self.end_spell(doing::LEARNS_ETHER);
        self.runtime.load_actual_gear_palettes(self.game);
        self.runtime.palette_restore_bg_and_hud(self.game);
    }

    pub(super) fn ether_orb_pulse(&mut self, k: usize) {
        if (self.arr25(k) as i8) >= 0 {
            let timer = self.arr3(k).wrapping_sub(1);
            self.set_arr3(k, timer);
            if (timer as i8) >= 0 {
                self.draw_ether_blitz(k);
                return;
            }
            self.set_arr3(k, PART_TURNS);
            let segments = self.arr25(k).wrapping_sub(1);
            self.set_arr25(k, segments);
            if (segments as i8) >= 0 {
                self.draw_ether_blitz(k);
                return;
            }
            self.set_arr3(k, REST_TURNS);
        }
        let timer = self.arr3(k).wrapping_sub(1);
        self.set_arr3(k, timer);
        if (timer as i8) < 0 {
            self.set_step(k, lightning::OPENS);
            self.set_y_velocity(k, 0);
            self.set_x_velocity(k, RING_GROWS);
            self.set_item_to_link(k, 0);
            self.set_aux_timer(k, LIGHTNING_TURNS);
            if self.game.hero().spell_step != 0 {
                self.medallion_check_sprite_damage(k);
            }
        }
        self.draw_ether_orb(k, self.current_cel_index());
    }

    pub(super) fn ether_lightning_stroke(&mut self, k: usize) {
        /// Rows of tiles that it is counted in.
        const ROW: u8 = 16;
        /// From here on, a place is above the top of the land.
        const ABOVE: u16 = 0xe000;
        self.move_y(k);
        let y = self.get_y(k);
        let reached = y as u8 / ROW * ROW;
        let [low, high] = self.game.shared::<Lightning>().row.to_le_bytes();
        if low != reached {
            self.game.put(
                |lightning: &mut Lightning| &mut lightning.row,
                u16::from_le_bytes([reached, high]),
            );
            self.set_arr25(k, self.arr25(k).wrapping_add(1));
        }
        let end = self.game.shared::<Lightning>().end_y;
        if y < ABOVE && end < ABOVE && end <= y {
            self.set_step(k, lightning::PULSES);
        }
        self.draw_ether_blitz(k);
    }

    pub fn ether_spell(&mut self, k: usize) {
        /// The screen flashes, in turns of so many or while the hero does this.
        const FLASH_TURNS: u8 = 4;
        const FLASHES: u8 = 11;
        /// How much faster the ring flies apart each turn.
        const GROWS: u8 = 16;
        if self.game.scene().step != 0 {
            return;
        }
        if self.step(k) != 0 {
            let flash = if self.game.hero().spell_step == 0 {
                let value = self.arr4(k).wrapping_add(1);
                self.set_arr4(k, value);
                (value / FLASH_TURNS).is_multiple_of(2)
            } else {
                self.game.hero().spell_step == FLASHES
            };
            if flash {
                self.runtime.palette_electro_themed_gear(self.game);
                self.runtime.filter_majorly_whiten_bg(self.game);
            } else {
                self.runtime.load_actual_gear_palettes(self.game);
                self.runtime.palette_restore_bg_from_flash(self.game);
            }
        }
        if self.step(k) == lightning::OPENS {
            let timer = self.aux_timer(k).wrapping_sub(1);
            self.set_aux_timer(k, timer);
            if (timer as i8) < 0 {
                self.set_aux_timer(k, LIGHTNING_TURNS);
                let frame = self.item_to_link(k).wrapping_add(1);
                self.set_item_to_link(k, frame);
                if frame == 2 {
                    self.set_item_to_link(k, frame - 1);
                    self.set_x_velocity(k, RING_GROWS);
                    self.set_step(k, lightning::GROWS);
                }
            }
            self.set_x_velocity(k, self.x_velocity(k).wrapping_add(1));
            self.ether_radial_spin(k);
            return;
        }
        let timer = self.aux_timer(k).wrapping_sub(1);
        self.set_aux_timer(k, timer);
        if (timer as i8) < 0 {
            self.set_aux_timer(k, LIGHTNING_TURNS);
            self.set_item_to_link(k, self.item_to_link(k) ^ 1);
        }
        match self.step(k) {
            lightning::STRIKES => self.ether_lightning_stroke(k),
            lightning::PULSES => self.ether_orb_pulse(k),
            lightning::GROWS => self.ether_radial_spin(k),
            lightning::GOES_ROUND => {
                let duration = self.game.shared::<Lightning>().time.wrapping_sub(1);
                self.game
                    .put(|lightning: &mut Lightning| &mut lightning.time, duration);
                if duration == 0 {
                    self.set_step(k, lightning::FLIES_APART);
                }
                self.ether_radial_spin(k);
            }
            _ => {
                let velocity = self.x_velocity(k).wrapping_add(GROWS);
                self.set_x_velocity(
                    k,
                    if (velocity as i8) < 0 {
                        i8::MAX as u8
                    } else {
                        velocity
                    },
                );
                self.ether_radial_spin(k);
            }
        }
    }

    /// Puts a column of fire on the ring. Returns where it is, across.
    fn place_column(&mut self, slot: usize, radial: super::super::AncillaRadialProjection) -> u16 {
        self.game.change(|fire: &mut Firestorm| {
            let (x, y) = radial.from(fire.center_x, fire.center_y);
            [fire.x_low[slot], fire.x_high[slot]] = x.to_le_bytes();
            [fire.y_low[slot], fire.y_high[slot]] = y.to_le_bytes();
            x
        })
    }

    pub fn add_bombos_spell(&mut self, kind: u8, limit: u8) -> Option<usize> {
        const TIME: u8 = 0x80;
        const ANGLE: u8 = 0x10;
        const RADIUS: u8 = 16;
        const COLORS: u8 = 11;
        /// The first blast is at a place between these.
        const TOO_LOW: u8 = 0xe0;
        const NEAR: u8 = 0x7f;
        let k = self.add_ancilla(kind, limit)?;
        for i in 0..Firestorm::COLUMNS {
            self.game.put(
                |firestorm: &mut Firestorm| &mut firestorm.column_frames[i],
                0,
            );
            self.game.put(
                |firestorm: &mut Firestorm| &mut firestorm.column_delays[i],
                FIRE_TURNS,
            );
        }
        for i in 0..Firestorm::BLASTS / 2 {
            self.game.put(
                |firestorm: &mut Firestorm| &mut firestorm.blast_frames[i],
                0,
            );
            self.game.put(
                |firestorm: &mut Firestorm| &mut firestorm.blast_delays[i],
                FIRE_TURNS,
            );
        }
        self.game
            .put(|firestorm: &mut Firestorm| &mut firestorm.step, 0);
        self.game
            .put(|firestorm: &mut Firestorm| &mut firestorm.ends, 0);
        self.game
            .put(|firestorm: &mut Firestorm| &mut firestorm.time, TIME);
        self.game
            .put(|firestorm: &mut Firestorm| &mut firestorm.angle, ANGLE);
        self.game.look_mut().half_slot = COLORS;
        self.game.hero_mut().casts_spell = 1;
        self.set_step(k, 0);
        self.set_item_to_link(k, 0);
        frame_support::ancilla_sfx2_near(self.game, act::BURNS);
        let mut generated = self
            .runtime
            .generated_bombos_position(self.game.scene().frame);
        if generated >= TOO_LOW {
            generated &= NEAR;
        }
        self.game.put(
            |firestorm: &mut Firestorm| &mut firestorm.blast_x[0],
            u16::from_le_bytes([generated, self.game.hero().x.to_le_bytes()[1]]),
        );
        self.game.put(
            |firestorm: &mut Firestorm| &mut firestorm.blast_y[0],
            u16::from_le_bytes([generated, self.game.hero().y.to_le_bytes()[1]]),
        );
        self.game.put(
            |firestorm: &mut Firestorm| &mut firestorm.center_x,
            self.game.hero().x.wrapping_sub(SIDE),
        );
        self.game.put(
            |firestorm: &mut Firestorm| &mut firestorm.center_y,
            self.game.hero().y.wrapping_add(SIDE),
        );
        self.game
            .put(|firestorm: &mut Firestorm| &mut firestorm.radius, RADIUS);
        let radial = Self::radial_projection(self.game.shared::<Firestorm>().angle, RADIUS);
        self.place_column(0, radial);
        Some(k)
    }

    pub(super) fn draw_bombos_fire_column(&mut self, slot: usize) {
        /// Pictures of the cels of a column, from its first step to its last.
        const PICTURES: usize = COLUMN_PARTS * COLUMN_ENDS as usize;
        const X: [i8; PICTURES] = [
            0, -1, -1, 0, 0, -1, 0, 0, -1, 0, 0, -1, 0, 0, -1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, -1, 1, -1, -1, 2, -1, -1,
        ];
        const Y: [i8; PICTURES] = [
            0, -1, -1, 0, -4, -1, 0, -8, -1, 0, -12, -1, 0, -16, -1, 0, -4, -20, 0, -8, -24, 0,
            -12, -28, 0, -16, -32, 0, -16, -32, -18, -34, -1, -35, -1, -1, -36, -1, -1,
        ];
        const TURNED: [u8; PICTURES] = [
            0x3c, 0xff, 0xff, 0x3c, 0x3c, 0xff, 0x3c, 0x3c, 0xff, 0x7c, 0x7c, 0xff, 0x3c, 0x7c,
            0xff, 0x3c, 0x3c, 0x3c, 0xbc, 0x3c, 0x3c, 0x7c, 0x3c, 0x3c, 0x3c, 0x3c, 0x7c, 0x3c,
            0x3c, 0x3c, 0x3c, 0x3c, 0xff, 0x3c, 0xff, 0xff, 0x3c, 0xff, 0xff,
        ];
        const CHAR: [u8; PICTURES] = [
            0x40, 0xff, 0xff, 0x42, 0x44, 0xff, 0x42, 0x44, 0xff, 0x42, 0x44, 0xff, 0x42, 0x44,
            0xff, 0x40, 0x46, 0x44, 0x4a, 0x4a, 0x48, 0x4c, 0x4c, 0x4a, 0x4e, 0x4c, 0x4a, 0x4e,
            0x6a, 0x4c, 0x4e, 0x68, 0xff, 0x6a, 0xff, 0xff, 0x4e, 0xff, 0xff,
        ];
        self.allocate_cel_from_region_a_d_f(slot, FIRE_BYTES);
        let state = self.game.shared::<Firestorm>().column_frames[slot];
        if state == COLUMN_ENDS {
            return;
        }
        let mut frame = (usize::from(state) + 1) * COLUMN_PARTS - 1;
        let mut index = self.current_cel_index();
        for _ in 0..COLUMN_PARTS {
            if CHAR[frame] != NO_PICTURE {
                let x = u16::from_le_bytes([
                    self.game.shared::<Firestorm>().x_low[slot],
                    self.game.shared::<Firestorm>().x_high[slot],
                ])
                .wrapping_add(i16::from(X[frame]) as u16)
                .wrapping_sub(self.game.camera().back_x);
                let y = u16::from_le_bytes([
                    self.game.shared::<Firestorm>().y_low[slot],
                    self.game.shared::<Firestorm>().y_high[slot],
                ])
                .wrapping_add(i16::from(Y[frame]) as u16)
                .wrapping_sub(self.game.camera().back_y);
                self.set_cel(index, x, y, CHAR[frame], TURNED[frame], LARGE);
                index += 1;
            }
            index = self.allocate_cel_from_custom_region(index);
            frame -= 1;
        }
    }

    pub(super) fn control_bombos_fire_columns(&mut self, k: usize) {
        const LAST: usize = Firestorm::COLUMNS - 1;
        /// How much farther out and around each column is, up to the farthest.
        const FARTHER: u8 = 3;
        const FARTHEST: u8 = 207;
        const AROUND: u8 = 6;
        let suppress_spawn = self.item_to_link(k) != 0;
        let mut last = usize::from(self.step(k));
        let mut slot = last;
        loop {
            let mut skip_draw = self.game.shared::<Firestorm>().column_frames[slot] == COLUMN_ENDS;
            if !skip_draw {
                let delay = self.game.shared::<Firestorm>().column_delays[slot].wrapping_sub(1);
                self.game.put(
                    |firestorm: &mut Firestorm| &mut firestorm.column_delays[slot],
                    delay,
                );
                if (delay as i8) < 0 {
                    self.game.put(
                        |firestorm: &mut Firestorm| &mut firestorm.column_delays[slot],
                        FIRE_TURNS,
                    );
                    let state = self.game.shared::<Firestorm>().column_frames[slot].wrapping_add(1);
                    self.game.put(
                        |firestorm: &mut Firestorm| &mut firestorm.column_frames[slot],
                        state,
                    );
                    if state == COLUMN_ENDS || state == 2 && suppress_spawn {
                        skip_draw = true;
                    } else if state == 2 {
                        let new_slot = if last == LAST {
                            let found = (0..=LAST).rev().find(|&i| {
                                self.game.shared::<Firestorm>().column_frames[i] == COLUMN_ENDS
                            });
                            if let Some(found) = found {
                                self.game.put(
                                    |firestorm: &mut Firestorm| &mut firestorm.column_frames[found],
                                    0,
                                );
                                found
                            } else {
                                LAST
                            }
                        } else {
                            last += 1;
                            last
                        };
                        let radius = self
                            .game
                            .shared::<Firestorm>()
                            .radius
                            .saturating_add(FARTHER)
                            .min(FARTHEST);
                        self.game
                            .put(|firestorm: &mut Firestorm| &mut firestorm.radius, radius);
                        self.game.put(
                            |firestorm: &mut Firestorm| &mut firestorm.angle,
                            self.game.shared::<Firestorm>().angle.wrapping_add(AROUND),
                        );
                        let radial = Self::radial_projection(
                            self.game.shared::<Firestorm>().angle % ROUND,
                            radius,
                        );
                        let x = self.place_column(new_slot, radial);
                        let screen_x = x.wrapping_sub(self.game.camera().back_x).wrapping_add(TILE);
                        if screen_x < HALF_ROOM {
                            self.game.sounds_mut().effect_a = side_noise(screen_x) | act::BURNS;
                        }
                    }
                }
                if !skip_draw {
                    self.draw_bombos_fire_column(slot);
                }
            }
            if slot == 0 {
                break;
            }
            slot -= 1;
        }
        if self.game.shared::<Firestorm>().angle >= 2 * ROUND {
            self.game
                .put(|firestorm: &mut Firestorm| &mut firestorm.step, 1);
        }
        self.set_step(k, last as u8);
    }

    pub(super) fn finish_bombos_fire_columns(&mut self, k: usize) {
        let mut slot = usize::from(self.step(k));
        loop {
            let delay = self.game.shared::<Firestorm>().column_delays[slot].wrapping_sub(1);
            self.game.put(
                |firestorm: &mut Firestorm| &mut firestorm.column_delays[slot],
                delay,
            );
            if (delay as i8) < 0 {
                self.game.put(
                    |firestorm: &mut Firestorm| &mut firestorm.column_delays[slot],
                    FIRE_TURNS,
                );
                self.game.put(
                    |firestorm: &mut Firestorm| &mut firestorm.column_frames[slot],
                    self.game.shared::<Firestorm>().column_frames[slot]
                        .wrapping_add(1)
                        .min(COLUMN_ENDS),
                );
            }
            self.draw_bombos_fire_column(slot);
            if slot == 0 {
                break;
            }
            slot -= 1;
        }
        if (0..Firestorm::COLUMNS)
            .any(|i| self.game.shared::<Firestorm>().column_frames[i] != COLUMN_ENDS)
        {
            return;
        }
        self.game
            .put(|firestorm: &mut Firestorm| &mut firestorm.step, 2);
        self.medallion_check_sprite_damage(k);
        self.set_step(k, 0);
    }

    pub(super) fn draw_bombos_blast(&mut self, k: usize) {
        /// Pictures of the cels of a blast, from its first step to its last.
        const PICTURES: usize = BLAST_PARTS * BLAST_ENDS as usize;
        const X: [i8; PICTURES] = [
            -8, -1, -1, -1, -12, -4, -12, -4, -16, 0, -16, 0, -16, 0, -16, 0, -17, 1, -17, 1, -19,
            3, -19, 3, -19, 3, -19, 3, -19, 3, -19, 3,
        ];
        const Y: [i8; PICTURES] = [
            -8, -1, -1, -1, -12, -12, -4, -4, -16, -16, 0, 0, -16, -16, 0, 0, -17, -17, 1, 1, -19,
            -19, 3, 3, -19, -19, 3, 3, -19, -19, 3, 3,
        ];
        const TURNED: [u8; PICTURES] = [
            0x3c, 0xff, 0xff, 0xff, 0x3c, 0x7c, 0xbc, 0xfc, 0x3c, 0x7c, 0xbc, 0xfc, 0x3c, 0x7c,
            0xbc, 0xfc, 0x3c, 0x7c, 0xbc, 0xfc, 0x3c, 0x7c, 0xbc, 0xfc, 0x3c, 0x7c, 0xbc, 0xfc,
            0x3c, 0x7c, 0xbc, 0xfc,
        ];
        const CHAR: [u8; PICTURES] = [
            0x60, 0xff, 0xff, 0xff, 0x62, 0x62, 0x62, 0x62, 0x64, 0x64, 0x64, 0x64, 0x66, 0x66,
            0x66, 0x66, 0x68, 0x68, 0x68, 0x68, 0x68, 0x68, 0x68, 0x68, 0x6a, 0x6a, 0x6a, 0x6a,
            0x4e, 0x4e, 0x4e, 0x4e,
        ];
        let state = self.game.shared::<Firestorm>().blast_frames[k];
        if state == BLAST_ENDS {
            return;
        }
        self.allocate_cel_from_region_a_d_f(k, FIRE_BYTES);
        let x0 = self.game.shared::<Firestorm>().blast_x[k];
        let y0 = self.game.shared::<Firestorm>().blast_y[k];
        let mut frame = (usize::from(state) + 1) * BLAST_PARTS - 1;
        let mut index = self.current_cel_index();
        for _ in 0..BLAST_PARTS {
            if CHAR[frame] != NO_PICTURE {
                self.set_cel(
                    index,
                    x0.wrapping_add(i16::from(X[frame]) as u16)
                        .wrapping_sub(self.game.camera().back_x),
                    y0.wrapping_add(i16::from(Y[frame]) as u16)
                        .wrapping_sub(self.game.camera().back_y),
                    CHAR[frame],
                    TURNED[frame],
                    LARGE,
                );
                index += 1;
            }
            index = self.allocate_cel_from_custom_region(index);
            frame -= 1;
        }
    }

    pub(super) fn control_bombos_blasting(&mut self, k: usize) {
        /// Places are taken from a list, across so many after down.
        const TURNS: u8 = 64;
        const ACROSS: usize = 3;
        const LAST: usize = Firestorm::BLASTS - 1;
        const RANDOM: [u8; 72] = [
            0xb6, 0x5d, 0xa1, 0x30, 0x69, 0xb5, 0xa3, 0x24, 0x96, 0xac, 0x73, 0x5f, 0x92, 0x48,
            0x52, 0x81, 0x39, 0x95, 0x7f, 0x20, 0x88, 0x5d, 0x34, 0x98, 0xbc, 0xd2, 0x51, 0x77,
            0xa2, 0x47, 0x94, 0xb2, 0x34, 0xda, 0x30, 0x62, 0x9f, 0x76, 0x51, 0x46, 0x98, 0x5c,
            0x9b, 0x61, 0x58, 0x95, 0x4c, 0xba, 0x7e, 0xcb, 0x12, 0xd0, 0x70, 0xa6, 0x46, 0xbf,
            0x40, 0x50, 0x7e, 0x8c, 0x2d, 0x61, 0xac, 0x88, 0x20, 0x6a, 0x72, 0x5f, 0xd2, 0x28,
            0x52, 0x80,
        ];
        let mut last = usize::from(self.step(k));
        for slot in (0..=last).rev() {
            if self.game.shared::<Firestorm>().blast_frames[slot] != BLAST_ENDS {
                let delay = self.game.shared::<Firestorm>().blast_delays[slot].wrapping_sub(1);
                self.game.put(
                    |firestorm: &mut Firestorm| &mut firestorm.blast_delays[slot],
                    delay,
                );
                if (delay as i8) < 0 {
                    self.game.put(
                        |firestorm: &mut Firestorm| &mut firestorm.blast_delays[slot],
                        FIRE_TURNS,
                    );
                    let state = self.game.shared::<Firestorm>().blast_frames[slot].wrapping_add(1);
                    self.game.put(
                        |firestorm: &mut Firestorm| &mut firestorm.blast_frames[slot],
                        state,
                    );
                    if state == 1 && self.game.shared::<Firestorm>().ends == 0 {
                        let new_slot = if last != LAST {
                            last += 1;
                            last
                        } else {
                            (0..=LAST)
                                .rev()
                                .find(|&i| {
                                    self.game.shared::<Firestorm>().blast_frames[i] == BLAST_ENDS
                                })
                                .unwrap_or(0)
                        };
                        self.game.put(
                            |firestorm: &mut Firestorm| &mut firestorm.blast_frames[new_slot],
                            0,
                        );
                        self.game.put(
                            |firestorm: &mut Firestorm| &mut firestorm.blast_delays[new_slot],
                            FIRE_TURNS,
                        );
                        let frame = usize::from(self.game.scene().frame % TURNS);
                        self.game.put(
                            |firestorm: &mut Firestorm| &mut firestorm.blast_y[new_slot],
                            u16::from(RANDOM[frame]).wrapping_add(self.game.camera().back_y),
                        );
                        self.game.put(
                            |firestorm: &mut Firestorm| &mut firestorm.blast_x[new_slot],
                            u16::from(RANDOM[frame + ACROSS])
                                .wrapping_add(self.game.camera().back_x),
                        );
                        self.game.sounds_mut().effect_a = act::EARTH_SHAKES
                            | side_noise(
                                self.game.shared::<Firestorm>().blast_x[new_slot] % HALF_ROOM,
                            );
                    }
                }
            }
            self.draw_bombos_blast(slot);
        }
        if (0..=LAST).any(|slot| self.game.shared::<Firestorm>().blast_frames[slot] != BLAST_ENDS) {
            self.set_step(k, last as u8);
        } else {
            self.clear(k);
            self.end_spell(doing::LEARNS_BOMBOS);
        }
        let timer = self.game.shared::<Firestorm>().time.wrapping_sub(1);
        self.game
            .put(|firestorm: &mut Firestorm| &mut firestorm.time, timer);
        if timer == 0 {
            self.game
                .put(|firestorm: &mut Firestorm| &mut firestorm.time, 1);
            self.game
                .put(|firestorm: &mut Firestorm| &mut firestorm.ends, 1);
        }
    }

    pub fn bombos_spell(&mut self, k: usize) {
        match self.game.shared::<Firestorm>().step {
            0 => {
                if self.game.scene().step == 0 {
                    self.control_bombos_fire_columns(k);
                } else {
                    for slot in (0..Firestorm::COLUMNS).rev() {
                        self.draw_bombos_fire_column(slot);
                    }
                }
            }
            2 => {
                if self.game.scene().step == 0 {
                    self.control_bombos_blasting(k);
                } else {
                    let mut slot = usize::from(self.step(k));
                    loop {
                        self.draw_bombos_blast(slot);
                        if slot == 0 {
                            break;
                        }
                        slot -= 1;
                    }
                }
            }
            _ => {
                if self.game.scene().step == 0 {
                    self.finish_bombos_fire_columns(k);
                } else {
                    for slot in (0..Firestorm::COLUMNS).rev() {
                        self.draw_bombos_fire_column(slot);
                    }
                }
            }
        }
    }

    /// Compatibility entry point for `AncillaDraw_QuakeInitialBolts`.
    pub fn draw_quake_initial_bolts(&mut self, k: usize) {
        const OFFSET: [usize; Earthquake::CRACKS] = [0, 0x18, 0, 0x18, 0x2f];
        let table = usize::from(self.game.shared::<Earthquake>().frames[k]) + OFFSET[k];
        let start = usize::from(QUAKE_ITEM_POS[table]);
        let end = usize::from(QUAKE_ITEM_POS[table + 1]);
        let mut cursor = cel::CelPointers::current_cursor(self.game);
        for &(x_offset, y_offset, flags) in &QUAKE_ITEMS[start..end] {
            let x = self
                .game
                .shared::<Earthquake>()
                .x
                .wrapping_add(i16::from(x_offset) as u16)
                .wrapping_sub(self.game.camera().back_x);
            let y = self
                .game
                .shared::<Earthquake>()
                .y
                .wrapping_add(i16::from(y_offset) as u16)
                .wrapping_sub(self.game.camera().back_y);
            let old_x = cursor.read(self.game).x;
            let mut visible_x = old_x;
            let mut visible_y = cel::GONE;
            if x < HALF_ROOM && y < HALF_ROOM {
                visible_x = x as u8;
                if y < u16::from(cel::GONE) {
                    visible_y = y as u8;
                }
            }
            cel::set_plain(
                self.game,
                cursor.index(),
                visible_x,
                visible_y,
                CRACK_PICTURES[usize::from(flags & WHICH_CRACK)],
                flags & shown::bits::TURNS | FLAGS,
                LARGE,
            );
            cursor.advance();
            cel::CelPointers::advance_entries(self.game, 1);
        }
    }

    pub(super) fn quake_shake_screen(&mut self) {
        let offset = self.game.shared::<Earthquake>().shift;
        self.game.camera_mut().shake_y = offset;
        self.game.put(
            |earthquake: &mut Earthquake| &mut earthquake.shift,
            offset.wrapping_neg(),
        );
        self.game.hero_mut().step_y = (self
            .game
            .hero()
            .step_y
            .cast_unsigned()
            .wrapping_add(offset as u8))
        .cast_signed();
    }

    pub(super) fn quake_control_bolts(&mut self, k: usize) {
        /// The first crack starts the second in this picture, and that one all others.
        const STARTS: u8 = 2;
        const LAST: usize = Earthquake::CRACKS - 1;
        /// The last lets them spread in this picture.
        const SPREADS: u8 = 7;
        let mut next_step = self.step(k);
        self.game.put(
            |earthquake: &mut Earthquake| &mut earthquake.next_step,
            next_step,
        );
        let mut slot = usize::from(self.game.shared::<Earthquake>().part);
        loop {
            if self.game.shared::<Earthquake>().frames[slot] != CRACKS_END[slot] {
                let delay = self.game.shared::<Earthquake>().delays[slot].wrapping_sub(1);
                self.game.put(
                    |earthquake: &mut Earthquake| &mut earthquake.delays[slot],
                    delay,
                );
                let mut skip_draw = false;
                if (delay as i8) < 0 {
                    self.game.put(
                        |earthquake: &mut Earthquake| &mut earthquake.delays[slot],
                        1,
                    );
                    let state = self.game.shared::<Earthquake>().frames[slot].wrapping_add(1);
                    self.game.put(
                        |earthquake: &mut Earthquake| &mut earthquake.frames[slot],
                        state,
                    );
                    if state == CRACKS_END[slot] {
                        skip_draw = true;
                    } else if slot == 0 && state == STARTS {
                        frame_support::ancilla_sfx2_near(self.game, act::EARTH_SHAKES);
                        self.game
                            .put(|earthquake: &mut Earthquake| &mut earthquake.part, 1);
                    } else if slot == 1 && state == STARTS {
                        self.game.put(
                            |earthquake: &mut Earthquake| &mut earthquake.part,
                            LAST as u8,
                        );
                    } else if slot == LAST && state == SPREADS {
                        next_step = 1;
                        self.game.put(
                            |earthquake: &mut Earthquake| &mut earthquake.next_step,
                            next_step,
                        );
                    }
                }
                if !skip_draw {
                    self.draw_quake_initial_bolts(slot);
                }
            }
            if slot == 0 {
                break;
            }
            slot -= 1;
        }
        self.set_step(k, next_step);
    }

    pub(super) fn quake_spread_bolts(&mut self, k: usize) {
        /// Bits that say how large each is.
        const SIZE: u8 = 0x30;
        const LAST: u8 = QUAKE_ITEM_POS2.len() as u8 - 1;
        if self.step(k) != 1 {
            return;
        }
        if self.timer(k) == 0 {
            self.set_timer(k, 2);
            let frame = self.item_to_link(k).wrapping_add(1);
            self.set_item_to_link(k, frame);
            if frame == LAST {
                self.set_step(k, 2);
                return;
            }
        }
        let frame = usize::from(self.item_to_link(k));
        let start = usize::from(QUAKE_ITEM_POS2[frame]);
        let end = usize::from(QUAKE_ITEM_POS2[frame + 1]);
        let mut cursor = cel::CelPointers::current_cursor(self.game);
        for &(x, y, flags) in &QUAKE_ITEMS2[start..end] {
            cel::set_plain(
                self.game,
                cursor.index(),
                x as u8,
                y as u8,
                CRACK_PICTURES[usize::from(flags & WHICH_CRACK)],
                flags & shown::bits::TURNS | FLAGS,
                (flags & SIZE) >> SIZE.trailing_zeros(),
            );
            cel::CelPointers::advance_entries(self.game, 1);
            cursor = self.wrap_custom_cel_cursor(cursor.next());
        }
    }

    pub fn quake_spell(&mut self, k: usize) {
        const LAST: usize = Earthquake::CRACKS - 1;
        if self.game.scene().step != 0 {
            if self.game.shared::<Earthquake>().frames[LAST] != CRACKS_END[LAST] {
                self.draw_quake_initial_bolts(k);
            }
            return;
        }
        if self.step(k) != 2 {
            self.quake_shake_screen();
            self.quake_control_bolts(k);
            self.quake_spread_bolts(k);
            return;
        }
        self.medallion_check_sprite_damage(k);
        self.runtime.prepare_apply_rumble_to_sprites(self.game);
        self.clear(k);
        self.end_spell(NOTHING);
        self.game.camera_mut().shake_x = 0;
        self.game.camera_mut().shake_y = 0;
        if let Some(entrance) = self
            .game
            .quest()
            .spell_opens_entrance(self.game.memory(), Spell::Quake)
        {
            self.game.area_mut().special_entrance = entrance;
            self.game.scene_mut().substep = 0;
            at::put_low(0, &mut self.game.sequence_mut().counter);
        }
    }
}
