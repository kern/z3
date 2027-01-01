//! Trees that burst or talk.

use super::*;

impl<R: CreaturesRuntime> Creatures<'_, '_, R> {
    pub fn sprite_lumberjack_tree(&mut self, k: usize) {
        self.game.set_sprite_flags2(k, 0x8f);
        self.game.set_sprite_flags4(k, 0x47);
        self.dash_tree_top_draw(k);
        Mind::new(self.game, self.runtime).bursting_tree(
            k,
            0x3b,
            &mut |mind| mind.host.repel_dash(mind.game),
            &mut |mind| mind.game.sounds_mut().effect_b = 0x1b,
        );
    }

    pub fn dash_tree_top_draw(&mut self, k: usize) {
        const CH: [u8; 6] = [8, 8, 0x28, 0x28, 0x2a, 0x2a];
        const FL: [u8; 6] = [0x31, 0x71, 0x31, 0x71, 0x31, 0x71];
        let Some((x, y)) = self.runtime.prep_cel(self.game, k) else {
            return;
        };
        let x = x.wrapping_sub(0x20);
        let y = y.wrapping_sub(0x20);
        self.game.work_mut().drawn_at[0] = x;
        self.game.work_mut().drawn_at[1] = y;
        let phase = self.game.sprite(k).subtype2();
        let first = crate::cel::current_index(self.game);
        for offset in 0..16 {
            let i = if phase == 0 { offset } else { 15 - offset };
            let (ox, oy, ch, fl) = if phase == 0 {
                let word = DASH_TREE_TOP_CHAR_FLAGS[i];
                (
                    ((i & 3) * 16) as u8,
                    ((i >> 2) * 16) as u8,
                    word as u8,
                    (word >> 8) as u8,
                )
            } else {
                let j = usize::from(phase - 1);
                (
                    DASH_TREE_TOP_X[i] as u8,
                    DASH_TREE_TOP_Y[i] as u8,
                    CH[j],
                    FL[j],
                )
            };
            crate::cel::write(
                self.game,
                first + offset,
                z3_engine::drawing::cel::CelEnt {
                    x: x.wrapping_add(ox),
                    y: y.wrapping_add(oy),
                    charnum: ch,
                    flags: fl,
                },
            );
        }
        self.body().sprite_correct_cel_entries(k, 15, 2);
    }

    pub fn sprite_25_talking_tree(&mut self, k: usize) {
        match self.game.sprite(k).subtype2() {
            0 => self.runtime.talking_tree_mouth(self.game, k),
            1 => self.runtime.talking_tree_eye(self.game, k),
            _ => {}
        }
    }
}
