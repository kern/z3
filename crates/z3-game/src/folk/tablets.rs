//! The stones that teach spells.

use super::*;
use z3_kit::natives::Reader;

const DUST: u8 = 0xf2;

impl<R: FolkRuntime> Folk<'_, '_, R> {
    pub fn sprite_prep_medallion_table(&mut self, slot: usize) {
        self.game.set_sprite_ignore_projectile(
            slot,
            self.game.sprite(slot).ignore_projectile().wrapping_add(1),
        );
        if self.game.area().number.to_le_bytes()[0] != 3 {
            self.game
                .set_sprite_x_low(slot, self.game.sprite(slot).x_low().wrapping_add(8));
            if self.game.pack().bombos != 0 {
                self.game.set_sprite_graphics(slot, 4);
                self.game.set_sprite_ai_state(slot, 3);
            }
        } else if self.game.pack().ether != 0 {
            self.game.set_sprite_graphics(slot, 4);
            self.game.set_sprite_ai_state(slot, 3);
        }
    }

    pub fn sprite_dust_cloud(&mut self, slot: usize) {
        self.runtime.dust_cloud_draw(self.game, slot);
        Mind::new(self.game, self.runtime).dust_cloud(slot);
    }

    pub fn sprite_spawn_dust_cloud(&mut self, slot: usize) -> i32 {
        let cloud = Mind::new(self.game, self.runtime).raises_dust(slot, DUST);
        cloud.map_or(-1, |new| new as i32)
    }

    pub fn medallion_tablet_main(&mut self, slot: usize) {
        self.runtime.medallion_tablet_draw(self.game, slot);
        Mind::new(self.game, self.runtime).tablet(
            slot,
            DUST,
            &mut |mind| mind.host.sprite_repel_dash(mind.game),
            &mut |mind, slot| {
                if mind.game.area().number.to_le_bytes()[0] != 3 {
                    Folk::of(mind).bombos_tablet(slot);
                } else {
                    Folk::of(mind).ether_tablet(slot);
                }
            },
        );
    }

    pub fn bombos_tablet(&mut self, slot: usize) {
        let is_far = self.game.cast().y.wrapping_add(16) < self.game.hero().y;
        let reader = self.tablet_reader(is_far);
        Mind::new(self.game, self.runtime).reads_stone(slot, reader, [0x10d, 0x10f], &mut |mind| {
            mind.host.bombos_tablet_start_cutscene(mind.game);
        });
    }

    pub fn ether_tablet(&mut self, slot: usize) {
        let is_far = self.game.sprite(slot).y_low().wrapping_add(16) < self.game.hero().y as u8;
        let reader = self.tablet_reader(is_far);
        Mind::new(self.game, self.runtime).reads_stone(slot, reader, [0x10d, 0x10e], &mut |mind| {
            mind.host.ether_tablet_start_cutscene(mind.game);
        });
    }

    /// It takes the book to read one, and the sword of the stone to be worthy.
    fn tablet_reader(&self, is_far: bool) -> Reader {
        const BOOK: u8 = 15;
        let (sword, pressed) = (self.game.pack().sword, self.game.buttons().pressed);
        Reader {
            is_far,
            strikes: pressed & 0x80 != 0 && sword == 2,
            translates: self.game.menu().item == BOOK && pressed & 0x40 != 0,
            is_worthy: (2..0x80).contains(&sword),
        }
    }
}
