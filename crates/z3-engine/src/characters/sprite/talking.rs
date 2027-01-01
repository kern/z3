//! Characters that say something.

use super::*;

impl<'a, 'h, H: SpriteHooks> Sprite<'a, 'h, H> {
    pub fn sprite_show_message_minimal(&mut self) {
        self.game.status_mut().blink = 0;
        self.game.dialogue_mut().step = 0;
        self.game.scene_mut().step = 2;
        self.game.scene_mut().interrupted = self.game.scene().module;
        self.game.scene_mut().module = 14;
    }

    pub fn sprite_show_message_unconditional(&mut self, message: u16) {
        self.game.dialogue_mut().number = message;
        self.sprite_show_message_minimal();
        self.sprite_nullify_hookshot_drag();
        self.game.hero_mut().gait = 0;
        SpriteHooks::link_cancel_dash(self.hooks, &mut self.game);
        self.game.hero_mut().recoil = 0;
        self.game.hero_mut().knocked_back_for = 0;
        if self.game.hero().action == 2 {
            self.game.hero_mut().action = 0;
        }
    }
    /// Whether the hero touches someone, faces them and asks them something,
    /// and is free to listen. If so, the direction from them to the hero.
    pub fn sprite_is_asked(&mut self, slot: usize) -> Option<u8> {
        const FACING: [u8; 4] = [4, 6, 0, 2];
        if !self.sprite_check_damage_to_link_same_layer(slot)
            || self.sprite_check_if_link_is_busy()
            || self.game.buttons().pressed_more & 0x80 == 0
            || self.game.sprite(slot).aux4_delay() != 0
            || self.game.hero().recoil == 2
        {
            return None;
        }
        let direction = self.sprite_direction_to_face_link(slot).0;
        let faces = self.game.hero().facing == FACING[usize::from(direction)];
        faces.then_some(direction)
    }

    pub fn sprite_show_solicited_message(&mut self, slot: usize, message: u16) -> u16 {
        self.game.dialogue_mut().number = message;
        let Some(direction) = self.sprite_is_asked(slot) else {
            return u16::from(self.game.sprite(slot).scratch_d());
        };
        self.sprite_show_message_unconditional(message);
        self.game.set_sprite_aux4_delay(slot, 64);
        u16::from(direction) ^ 0x103
    }

    pub fn sprite_show_message_on_contact(&mut self, slot: usize, message: u16) -> u16 {
        self.game.dialogue_mut().number = message;
        if !self.sprite_check_damage_to_link_same_layer(slot) || self.game.hero().recoil == 2 {
            return u16::from(self.game.sprite(slot).scratch_d());
        }
        self.sprite_show_message_unconditional(message);
        u16::from(self.sprite_direction_to_face_link(slot).0) ^ 0x103
    }

    pub fn sprite_tutorial_guard_show_message_on_contact(
        &mut self,
        slot: usize,
        message: u16,
    ) -> bool {
        self.game.dialogue_mut().number = message;
        let flags2 = self.game.sprite(slot).flags2();
        let flags4 = self.game.sprite(slot).flags4();
        self.game.set_sprite_flags2(slot, 0x80);
        self.game.set_sprite_flags4(slot, 7);
        let result = self.sprite_check_damage_to_link_same_layer(slot);
        self.game.set_sprite_flags2(slot, flags2);
        self.game.set_sprite_flags4(slot, flags4);
        if result {
            self.sprite_nullify_hookshot_drag();
            self.game.hero_mut().is_running = 0;
            self.game.hero_mut().gait = 0;
            if self.game.hero().recoil == 0 {
                self.sprite_show_message_minimal();
            }
        }
        result
    }
}
