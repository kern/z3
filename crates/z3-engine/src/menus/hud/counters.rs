//! Hearts, magic, money and the other numbers at the top.

use super::*;

impl<R: HudRuntime> Hud<'_, '_, R> {
    pub fn remove_super_bomb_indicator(&mut self) {
        for i in [0xf2 / 2, 0x132 / 2, 0xf4 / 2, 0x134 / 2] {
            self.set_tile(i, 0x7f);
        }
    }

    pub fn floor_indicator(&mut self) {
        const TOP: [u16; 11] = [
            0x2508, 0x2509, 0x2509, 0x250a, 0x250b, 0x250c, 0x250d, 0x251d, 0xe51c, 0x250e, 0x7f,
        ];
        const BOTTOM: [u16; 11] = [
            0x2518, 0x2519, 0xa509, 0x251a, 0x251b, 0x251c, 0x2518, 0xa51d, 0xe50c, 0xa50e, 0x7f,
        ];
        let mut timer = self.game.scene().floor_sign_timer;
        if timer == 0 {
            self.remove_super_bomb_indicator();
            return;
        }
        timer = timer.wrapping_add(1);
        if timer == 0xc0 {
            timer = 0;
        }
        self.game.scene_mut().floor_sign_timer = timer;
        self.set_tile(0xf2 / 2, 0x251e);
        self.set_tile(0x134 / 2, 0x251f);
        self.set_tile(0x132 / 2, 0x2520);
        self.set_tile(0xf4 / 2, 0x250f);
        let floor = self.game.room().floor;
        let (k, j) = if (floor as i8) < 0 {
            self.game.sounds_mut().ambient = 5;
            (1, usize::from(floor ^ 0xff))
        } else {
            if self.game.get_u16(at::DUNG_CUR_FLOOR) == 0
                && self
                    .game
                    .quest()
                    .rain_is_muffled_indoors(self.game.room().number)
                && self.game.quest().is_raining(self.game.memory())
            {
                self.game.sounds_mut().ambient = 3;
            }
            (0, usize::from(floor))
        };
        self.set_tile(k + 0xf2 / 2, TOP[j]);
        self.set_tile(k + 0x132 / 2, BOTTOM[j]);
        at::count(&mut self.game.display_mut().hud_changed);
    }

    pub fn super_bomb_indicator(&mut self) {
        if self.game.companion().bomb_frames == 0 {
            if self.game.companion().bomb_seconds.cast_signed() < 0 {
                self.game.companion_mut().bomb_seconds = 0xff;
                self.remove_super_bomb_indicator();
                return;
            }
            self.game.companion_mut().bomb_seconds =
                self.game.companion().bomb_seconds.wrapping_sub(1);
            self.game.companion_mut().bomb_frames = 62;
        }
        self.game.companion_mut().bomb_frames = self.game.companion().bomb_frames.wrapping_sub(1);
        let value = self.game.companion().bomb_seconds;
        if (value as i8) < 0 {
            self.game.companion_mut().bomb_seconds = 0xff;
            self.remove_super_bomb_indicator();
            return;
        }
        const TOP: [u16; 11] = [
            0x2508, 0x2509, 0x2509, 0x250a, 0x250b, 0x250c, 0x250d, 0x251d, 0xe51c, 0x250e, 0x7f,
        ];
        const BOTTOM: [u16; 11] = [
            0x2518, 0x2519, 0xa509, 0x251a, 0x251b, 0x251c, 0x2518, 0xa51d, 0xe50c, 0xa50e, 0x7f,
        ];
        let ones = value % 10;
        let tens = value / 10;
        let oi = if ones == 0 { 9 } else { usize::from(ones - 1) };
        let ti = if tens == 0 { 10 } else { usize::from(tens - 1) };
        self.set_tile(0xf4 / 2, TOP[oi]);
        self.set_tile(0x134 / 2, BOTTOM[oi]);
        self.set_tile(0xf2 / 2, TOP[ti]);
        self.set_tile(0x132 / 2, BOTTOM[ti]);
    }

    pub fn refill_logic(&mut self) {
        if self.game.area().load_step != 0 {
            return;
        }
        self.refill_magic_counter();
        self.adjust_rupees();
        self.adjust_ammunition();
        self.low_health_beep();
        if self.game.menu().heart_is_filling != 0 {
            self.update_magic();
            self.update_inventory();
            self.animate_heart_refill();
            at::count(&mut self.game.display_mut().hud_changed);
            return;
        }
        let filler = self.game.amount(Amount::HealthRefill);
        let capacity = self.game.amount(Amount::MaxHealth);
        let health = self.game.amount(Amount::Health);
        if filler != 0 && health < capacity {
            let step = self.game.memory().counting_step(filler).max(8);
            let health = (health + step).min(capacity);
            self.game.set_amount(Amount::Health, health);
            if self.game.sounds().effect_b == 0 {
                self.game.sounds_mut().effect_b = 13;
            }
            self.game.set_amount(Amount::HealthRefill, filler - step);
            at::count(&mut self.game.menu_mut().heart_is_filling);
            self.game.menu_mut().heart_countdown = 7;
            self.update_magic();
            self.update_inventory();
            self.animate_heart_refill();
        } else {
            if filler != 0 {
                self.game.set_amount(Amount::Health, capacity);
                self.game.set_amount(Amount::HealthRefill, 0);
            }
            self.update_hearts();
            self.update_magic();
            self.update_inventory();
        }
        at::count(&mut self.game.display_mut().hud_changed);
    }

    pub(super) fn refill_magic_counter(&mut self) {
        let filler = self.game.amount(Amount::MagicRefill);
        let limit = self.game.magic_limit();
        if filler == 0 {
            return;
        }
        if self.game.amount(Amount::Magic) >= limit {
            self.game.set_amount(Amount::Magic, limit);
            self.game.set_amount(Amount::MagicRefill, 0);
        } else {
            let step = self.game.memory().counting_step(filler);
            self.game.set_amount(Amount::MagicRefill, filler - step);
            self.game.add_amount(Amount::Magic, step);
            if self.game.scene().frame & 3 == 0 && self.game.sounds().effect_a == 0 {
                self.game.sounds_mut().effect_a = 45;
            }
        }
    }

    pub(super) fn adjust_rupees(&mut self) {
        let mut actual = self.game.amount(Amount::ShownMoney);
        let mut goal = self.game.amount(Amount::Money);
        let limit = self.game.money_limit();
        let step = self.game.memory().counting_step((goal - actual).abs());
        if actual == goal {
            self.game.sounds_mut().rupee_delay = 0;
            return;
        }
        if actual >= goal {
            actual -= step;
            // Half of what two bytes hold counts as debt in the original.
            if self.game.limits().is_none() && actual >= 0x8000 {
                actual = 0;
                goal = 0;
            }
        } else {
            actual += step;
            if actual > limit {
                actual = limit;
                goal = limit;
            }
        }
        self.game.set_amount(Amount::ShownMoney, actual);
        self.game.set_amount(Amount::Money, goal);
        if self.game.sounds().effect_a == 0 {
            let delay = self.game.sounds().rupee_delay;
            self.game.sounds_mut().rupee_delay = delay.wrapping_add(1);
            if delay & 7 == 0 {
                self.game.sounds_mut().effect_a = 41;
            }
        } else {
            self.game.sounds_mut().rupee_delay = 0;
        }
    }

    /// Moves a step from what was found to what the hero has.
    pub(super) fn refill(&mut self, found: Amount, held: Amount, limit: i64) -> bool {
        let left = self.game.amount(found);
        if left == 0 {
            return false;
        }
        let step = self.game.memory().counting_step(left);
        self.game.set_amount(found, left - step);
        let room = limit - self.game.amount(held);
        if room > 0 {
            self.game.add_amount(held, step.min(room));
        } else if room < 0 && self.game.limits().is_none() {
            self.game.add_amount(held, 1);
        }
        true
    }

    pub(super) fn adjust_ammunition(&mut self) {
        let bombs = self.game.bomb_limit();
        self.refill(Amount::BombRefill, Amount::Bombs, bombs);
        let arrows = self.game.arrow_limit();
        if self.refill(Amount::ArrowRefill, Amount::Arrows, arrows) {
            let bow = self.game.pack().bow;
            if bow != 0 && bow & 1 != 0 {
                self.game.pack_mut().bow = bow + 1;
                self.refresh_icon();
            }
        }
    }

    pub(super) fn low_health_beep(&mut self) {
        let capacity = self.game.amount(Amount::MaxHealth);
        let level = (capacity >> 3) as usize;
        let enough = match ENOUGH_HEALTH.get(level) {
            None if self.game.limits().is_some() => capacity / 8,
            _ => i64::from(ENOUGH_HEALTH[level]),
        };
        if self.game.hero().is_held != 0
            || self.game.amount(Amount::HealthRefill) != 0
            || self.game.amount(Amount::Health) >= enough
        {
            return;
        }
        let timer = self.game.status().beep_delay;
        if timer != 0 {
            self.game.status_mut().beep_delay = timer - 1;
        } else if self.game.sounds().effect_a == 0 {
            if !self.feature(FEATURE_DISABLE_LOW_HEALTH_BEEP) {
                self.game.sounds_mut().effect_a = 43;
            }
            self.game.status_mut().beep_delay = 31;
        }
    }

    pub fn refresh_icon(&mut self) {
        self.search_for_equipped_item();
        self.update_hud();
        self.rebuild();
        self.game.area_mut().load_step = 0;
    }

    pub fn refill_health(&mut self) -> bool {
        let capacity = self.game.amount(Amount::MaxHealth);
        if self.game.amount(Amount::Health) >= capacity {
            self.game.set_amount(Amount::Health, capacity);
            self.game.set_amount(Amount::HealthRefill, 0);
            return self.game.menu().heart_is_filling == 0;
        }
        let refill = self.game.health_limit();
        self.game.set_amount(Amount::HealthRefill, refill);
        false
    }

    pub fn refill_magic_power(&mut self) -> bool {
        let limit = self.game.magic_limit();
        if self.game.amount(Amount::Magic) >= limit {
            true
        } else {
            self.game.set_amount(Amount::MagicRefill, limit);
            false
        }
    }

    pub fn animate_heart_refill(&mut self) {
        let timer = self.game.menu().heart_countdown.wrapping_sub(1);
        self.game.menu_mut().heart_countdown = timer;
        if timer != 0 {
            return;
        }
        let mut n = u16::from((self.hearts(Amount::Health) & !7).wrapping_sub(1) >> 3) << 1;
        let mut index = hud_xy(20, 1);
        if n >= 20 {
            n -= 20;
            index += 0x20;
        }
        self.game.menu_mut().heart_countdown = 1;
        const PARTIAL: [u16; 4] = [0x24a3, 0x24a4, 0x24a3, 0x24a0];
        self.set_tile(
            index + usize::from(n >> 1),
            PARTIAL[usize::from(self.game.menu().heart_frame)],
        );
        let sub = (self.game.menu().heart_frame + 1) & 3;
        self.game.menu_mut().heart_frame = sub;
        if sub == 0 {
            self.rebuild();
            self.game.menu_mut().heart_is_filling = 0;
        }
    }

    pub fn restore_torch_background(&mut self) {
        if self.game.pack().lamp == 0
            || self.game.room().is_dark == 0
            || self.game.room().needs_lamp != 0
            || self.game.room().lit_torches != 0
        {
            return;
        }
        self.game.room_mut().needs_lamp = 1;
        if self.game.room().back_layer != 2 {
            self.game.display_mut().blend_layers = 1;
        }
    }

    pub fn rebuild_indoor(&mut self) {
        self.game.look_mut().tint_change = 0;
        self.game.pack_mut().keys = 0xff;
        self.rebuild();
    }

    pub(super) fn update_hearts_inner(&mut self, src: [u16; 3], mut n: i32) {
        let mut x = 0;
        let mut row = 0;
        while n > 0 {
            if x >= 10 {
                row += 1;
                x = 0;
            }
            self.set_tile(hud_xy(20 + x, 1 + row), src[if n >= 5 { 2 } else { 1 }]);
            x += 1;
            n -= 8;
        }
    }

    /// Health to draw with hearts. More than they can show is drawn to scale.
    pub(super) fn hearts(&self, amount: Amount) -> u8 {
        const MOST: i64 = 0xa0;
        let health = self.game.amount(amount);
        let capacity = self.game.amount(Amount::MaxHealth);
        if self.game.limits().is_none() || capacity <= MOST {
            return health as u8;
        }
        scaled(health, capacity, MOST) as u8
    }

    pub(super) fn update_hearts(&mut self) {
        self.update_hearts_inner([0x24a2; 3], i32::from(self.hearts(Amount::MaxHealth)));
        self.update_hearts_inner(
            [0x24a2, 0x24a1, 0x24a0],
            i32::from(self.hearts(Amount::Health).wrapping_add(3) & !3),
        );
    }

    pub(super) fn update_magic(&mut self) {
        const MAGIC: [[u16; 4]; 17] = [
            [0x3cf5, 0x3cf5, 0x3cf5, 0x3cf5],
            [0x3cf5, 0x3cf5, 0x3cf5, 0x3c5f],
            [0x3cf5, 0x3cf5, 0x3cf5, 0x3c4c],
            [0x3cf5, 0x3cf5, 0x3cf5, 0x3c4d],
            [0x3cf5, 0x3cf5, 0x3cf5, 0x3c4e],
            [0x3cf5, 0x3cf5, 0x3c5f, 0x3c5e],
            [0x3cf5, 0x3cf5, 0x3c4c, 0x3c5e],
            [0x3cf5, 0x3cf5, 0x3c4d, 0x3c5e],
            [0x3cf5, 0x3cf5, 0x3c4e, 0x3c5e],
            [0x3cf5, 0x3c5f, 0x3c5e, 0x3c5e],
            [0x3cf5, 0x3c4c, 0x3c5e, 0x3c5e],
            [0x3cf5, 0x3c4d, 0x3c5e, 0x3c5e],
            [0x3cf5, 0x3c4e, 0x3c5e, 0x3c5e],
            [0x3c5f, 0x3c5e, 0x3c5e, 0x3c5e],
            [0x3c4c, 0x3c5e, 0x3c5e, 0x3c5e],
            [0x3c4d, 0x3c5e, 0x3c5e, 0x3c5e],
            [0x3c4e, 0x3c5e, 0x3c5e, 0x3c5e],
        ];
        if self.game.pack().magic_savings >= 1 {
            self.set_tile(hud_xy(2, 0), 0x28f7);
            self.set_tile(hud_xy(3, 0), 0x2851);
            self.set_tile(hud_xy(4, 0), 0x28fa);
        }
        let magic = self.game.amount(Amount::Magic);
        let magic = if self.game.limits().is_some() {
            scaled(magic, self.game.magic_limit(), FULL_MAGIC) as u8
        } else {
            magic as u8
        };
        let src = MAGIC[usize::from(magic.wrapping_add(7) >> 3)];
        for (i, value) in src.into_iter().enumerate() {
            self.set_tile(hud_xy(3, 1 + i), value);
        }
    }

    /// An amount in the places the display has for it, at most all nines.
    pub(super) fn digits(amount: i64) -> [u8; 4] {
        Self::decimal(amount.clamp(0, 9999) as u16)
    }

    pub(super) fn decimal(mut number: u16) -> [u8; 4] {
        let thousands = number / 1000;
        number %= 1000;
        let hundreds = number / 100;
        number %= 100;
        [
            thousands as u8 + 0x90,
            hundreds as u8 + 0x90,
            (number / 10) as u8 + 0x90,
            (number % 10) as u8 + 0x90,
        ]
    }

    pub(super) fn update_inventory(&mut self) {
        let money = self.game.amount(Amount::ShownMoney);
        let d = if self.game.limits().is_some() {
            Self::digits(money)
        } else {
            Self::decimal(money as u16)
        };
        const BACKGROUND: [u16; 26] = [
            0x207f, 0x207f, 0x3ca8, 0x207f, 0x207f, 0x2c88, 0x2c89, 0x207f, 0x20a7, 0x20a9, 0x207f,
            0x2871, 0x207f, 0x207f, 0x207f, 0x207f, 0x207f, 0x207f, 0x207f, 0x207f, 0x207f, 0x207f,
            0x207f, 0x207f, 0x207f, 0x207f,
        ];
        let background_offset = usize::from(d[0] == 0x90);
        for x in 0..12 {
            self.set_tile(hud_xy(8 + x, 0), BACKGROUND[background_offset + x]);
            self.set_tile(hud_xy(8 + x, 1), BACKGROUND[13 + background_offset + x]);
        }
        let bow = self.game.pack().bow;
        if bow != 0 {
            let arrows = self.game.amount(Amount::Arrows);
            if bow >= 3 {
                self.set_tile(hud_xy(15, 0), 0x2486);
                self.set_tile(hud_xy(16, 0), 0x2487);
                self.game.pack_mut().bow = if arrows != 0 { 4 } else { 3 };
            } else {
                self.game.pack_mut().bow = if arrows != 0 { 2 } else { 1 };
            }
        }
        let yellow = self.feature(FEATURE_SHOW_MAX_YELLOW);
        let base = if money == self.game.money_limit() && yellow {
            0x3400
        } else {
            0x2400
        };
        let base_x = 8 + usize::from(d[0] != 0x90);
        if d[0] != 0x90 {
            self.set_tile(hud_xy(base_x - 1, 1), base | u16::from(d[0]));
        }
        self.set_tile(hud_xy(base_x, 1), base | u16::from(d[1]));
        self.set_tile(hud_xy(base_x + 1, 1), base | u16::from(d[2]));
        self.set_tile(hud_xy(base_x + 2, 1), base | u16::from(d[3]));
        let bombs = self.game.amount(Amount::Bombs);
        let d = Self::digits(bombs);
        let max = bombs == self.game.bomb_limit();
        let base = if max && yellow { 0x3400 } else { 0x2400 };
        self.set_tile(hud_xy(base_x + 4, 1), base | u16::from(d[2]));
        self.set_tile(hud_xy(base_x + 5, 1), base | u16::from(d[3]));
        let arrows = self.game.amount(Amount::Arrows);
        let d = Self::digits(arrows);
        let max = arrows == self.game.arrow_limit();
        let base = if max && yellow { 0x3400 } else { 0x2400 };
        self.set_tile(hud_xy(base_x + 7, 1), base | u16::from(d[2]));
        self.set_tile(hud_xy(base_x + 8, 1), base | u16::from(d[3]));
        let key = self.game.keys().map_or(0x7f, |keys| Self::digits(keys)[3]);
        self.set_tile(hud_xy(base_x + 10, 1), 0x2400 | u16::from(key));
        if key == 0x7f {
            self.set_tile(hud_xy(base_x + 10, 0), 0x247f);
        }
        self.show_large_amounts(money, bombs, arrows);
    }

    /// Writes what does not fit in the original's digits on lines of its own.
    pub(super) fn show_large_amounts(&mut self, money: i64, bombs: i64, arrows: i64) {
        if self.game.limits().is_none() {
            return;
        }
        let keys = self.game.keys().unwrap_or(0);
        let lines = [(money, 9999), (bombs, 99), (arrows, 99), (keys, 9)];
        for (line, (amount, most)) in lines.into_iter().enumerate() {
            let text = if amount > most {
                amount.to_string()
            } else {
                String::new()
            };
            let (x, y) = LARGE_AMOUNTS[line];
            let digits = text.bytes().chain(core::iter::repeat(b' '));
            for (place, digit) in digits.take(LARGE_DIGITS).enumerate() {
                let tile = match digit {
                    b' ' => 0x207f,
                    digit => 0x2490 | u16::from(digit - b'0'),
                };
                self.set_tile(hud_xy(x + place, y), tile);
            }
        }
    }

    /// `Hud_UpdateItemBox`: refresh only the equipped-item icon in the live
    /// HUD tilemap. This is intentionally narrower than `rebuild` because the
    /// L/R quick-switch path updates the item box in-place.
    pub(super) fn update_item_box(&mut self) {
        let item = self.game.menu().item;
        if item != 0 {
            let icon = self.icon_for(item);
            let index = hud_xy(5, 1);
            self.set_tile(index, icon[0]);
            self.set_tile(index + 1, icon[1]);
            self.set_tile(index + 32, icon[2]);
            self.set_tile(index + 33, icon[3]);
        }
    }

    pub fn rebuild(&mut self) {
        if self.tile(hud_xy(8, 2)) == 0 {
            for i in 0..165 {
                self.set_tile(i, 0x207f);
            }
        }
        const LEFT: [u16; 48] = [
            0x207f, 0x207f, 0x2850, 0xa856, 0x2852, 0x285b, 0x285b, 0x285c, 0x207f, 0x207f, 0x2854,
            0x2871, 0x2858, 0x207f, 0x207f, 0x285d, 0x207f, 0x207f, 0x2854, 0x304e, 0x2858, 0x207f,
            0x207f, 0x285d, 0x207f, 0x207f, 0x2854, 0x305e, 0x2859, 0xa85b, 0xa85b, 0xa85c, 0x207f,
            0x207f, 0x2854, 0x305e, 0x6854, 0x207f, 0x207f, 0x207f, 0x207f, 0x207f, 0xa850, 0x2856,
            0xe850, 0, 0, 0,
        ];
        for y in 0..6 {
            for x in 0..8 {
                self.set_tile(hud_xy(x, y), LEFT[y * 8 + x]);
            }
        }
        const RIGHT_ROW0: [u16; 12] = [
            0x207f, 0x207f, 0x288b, 0x288f, 0x24ab, 0x24ac, 0x688f, 0x688b, 0x207f, 0x207f, 0x207f,
            0x207f,
        ];
        for y in 0..5 {
            for (x, &top) in RIGHT_ROW0.iter().enumerate() {
                self.set_tile(hud_xy(20 + x, y), if y == 0 { top } else { 0x207f });
            }
        }
        self.update_hearts();
        self.update_magic();
        self.update_inventory();
        self.update_item_box();
        at::count(&mut self.game.display_mut().hud_changed);
    }
}
