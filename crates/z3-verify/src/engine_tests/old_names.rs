//! Names that the frozen references from before `Hero` use.

use z3_engine::game::Game;
use z3_engine::hero::Hero;

pub struct PlayerRef<'a>(&'a Hero);

macro_rules! old_names {
    ($($get:ident, $set:ident: $field:ident, $kind:ty;)*) => {
        #[allow(dead_code)] // not every one is read
        impl PlayerRef<'_> {
            $(pub fn $get(&self) -> $kind {
                self.0.$field as $kind
            })*
        }

        pub trait OldNames {
            fn player(&self) -> PlayerRef<'_>;
            $(fn $set(&mut self, value: $kind);)*
        }

        impl OldNames for Game<'_> {
            fn player(&self) -> PlayerRef<'_> {
                PlayerRef(self.hero())
            }
            $(fn $set(&mut self, value: $kind) {
                self.hero_mut().$field = value as _;
            })*
        }
    };
}

old_names! {
    x, set_player_x: x, u16;
    y, set_player_y: y, u16;
    subpixel_x, set_player_subpixel_x: fraction_x, u8;
    subpixel_y, set_player_subpixel_y: fraction_y, u8;
    actual_velocity_x, set_player_actual_velocity_x: speed_x, u8;
    actual_velocity_y, set_player_actual_velocity_y: speed_y, u8;
    velocity_x, set_player_velocity_x: step_x, u8;
    velocity_y, set_player_velocity_y: step_y, u8;
}
