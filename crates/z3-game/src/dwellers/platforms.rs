//! Platforms on tracks, and pipes.

use super::*;
use z3_kit::natives::Tube;

impl<R: DwellersRuntime> Dwellers<'_, '_, R> {
    pub fn sprite_ed_somaria_platform(&mut self, k: usize) {
        const ONLY_BEARS: u8 = 36;
        match self.game.sprite(k).graphics() {
            0 => {
                Mind::new(self.game, self.runtime).finds_track(k);
                if let Some(j) = self.runtime.spawn_superficial_bomb_blast(self.game, k) {
                    self.set_sprite_x(j, self.sprite_x(j).wrapping_sub(8));
                    self.set_sprite_y(j, self.sprite_y(j).wrapping_sub(8));
                }
            }
            1 => {
                self.somaria_platform_draw(k);
                let stays = self.game.room().number.to_le_bytes()[0] == ONLY_BEARS;
                Mind::new(self.game, self.runtime).platform(k, stays);
            }
            _ => {}
        }
    }

    pub fn somaria_platform_draw(&mut self, k: usize) {
        const D: [DrawPiece; 16] = [
            (-16, -16, 0x00ac, 2),
            (0, -16, 0x40ac, 2),
            (-16, 0, 0x80ac, 2),
            (0, 0, 0xc0ac, 2),
            (-13, -13, 0x00ac, 2),
            (-3, -13, 0x40ac, 2),
            (-13, -3, 0x80ac, 2),
            (-3, -3, 0xc0ac, 2),
            (-10, -10, 0x00ac, 2),
            (-6, -10, 0x40ac, 2),
            (-10, -6, 0x80ac, 2),
            (-6, -6, 0xc0ac, 2),
            (-8, -8, 0x00ac, 2),
            (-8, -8, 0x40ac, 2),
            (-8, -8, 0x80ac, 2),
            (-8, -8, 0xc0ac, 2),
        ];
        self.runtime.allocate_cel_region_b(self.game, 0x10);
        let i = (self.game.sprite(k).aux4_delay() & 12) as usize;
        self.runtime.draw_multiple(self.game, k, &D[i..i + 4]);
    }

    pub fn sprite_ae_pipe_down(&mut self, k: usize) {
        let way = self.game.sprite(k).kind().wrapping_sub(0xae);
        Mind::new(self.game, self.runtime).pipe(k, way, &mut |mind, tube| {
            let Mind { game, host } = mind;
            match tube {
                Tube::Asks => return !host.pipe_validate_entry(game),
                Tube::GoesIn => host.link_reset_properties_a(game),
                Tube::Walks | Tube::Slides => {
                    if tube == Tube::Walks {
                        host.link_handle_velocity(game);
                    }
                    host.link_handle_moving_animation(game);
                    host.handle_indoor_camera_and_doors(game);
                }
            }
            true
        });
    }
}
