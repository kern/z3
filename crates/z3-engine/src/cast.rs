//! What the rules of all characters share.

use crate::fields::store::{Row, stored};

/// Whose turn it is, and what holds for everyone.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Cast {
    /// Where the character whose turn it is stands.
    pub x: u16,
    pub y: u16,
    /// Whose turn it is.
    pub slot: u8,
    /// Whether all characters stand still.
    pub are_paused: u8,
    pub counter: u8,
    pub temporary: u8,
    pub are_alert: u8,
    /// The part of the world whose tiles characters bump into.
    pub region_x: u16,
    pub region_y: u16,
    pub region_width: u16,
    pub region_height: u16,
    pub room_x_high: u8,
    pub room_y_high: u8,
    pub kills: u8,
    pub hits_on_hero: u8,
    pub luck: u8,
    pub lucky_kills: u8,
    pub hit_streak: u8,
    pub damage_kind: u8,
    pub next_garnish: u8,
    pub borrowed_arrows: u8,
    pub borrowed_arrows_gone: u8,
    pub animals_leave: u8,
    pub in_second_world: u8,
    /// What the ground is where a character was last checked.
    pub tile_kind: u8,
    pub switch_was_pulled: u8,
    /// How many there are of a kind that may come only a few times.
    pub limited: u8,
    pub bombs_fall: u8,
    pub load_mark: u8,
    pub boulders_fall: u8,
    pub recolor: u16,
    pub next_secret: u8,
    pub looks_down_list: u8,
    /// The controller that placed a character last.
    pub controller: u8,
    pub shows_last_screen: u8,
    pub maiden_step: u8,
    pub boulder_delay: u8,
    pub next_effect: u8,
    /// Where in its list of prizes each kind of enemy is.
    pub prize_places: [u8; 16],
    /// What is below each character on the upper layer.
    pub upper_tile_kinds: [u8; 16],
    /// How each kind is hurt by each of 16 blows.
    pub damage_classes: Row<[u8; 16], 256>,
}

impl Cast {
    /// Changes how a kind is hurt by a blow, `place` being 16 per kind.
    pub fn set_damage_class(&mut self, place: usize, class: u8) {
        self.damage_classes[place / 16][place % 16] = class;
    }
}

stored! { Cast, "cast";
    CUR_SPRITE_X: x, u16;
    CUR_SPRITE_Y: y, u16;
    CUR_OBJECT_INDEX: slot, u8;
    FLAG_UNK1: are_paused, u8;
    TMP_COUNTER: counter, u8;
    CHARACTER_TEMP: temporary, u8;
    SPRITE_ALERT_FLAG: are_alert, u8;
    SPRCOLL_X_BASE: region_x, u16;
    SPRCOLL_Y_BASE: region_y, u16;
    SPRCOLL_X_SIZE: region_width, u16;
    SPRCOLL_Y_SIZE: region_height, u16;
    ROOM_ORIGIN_X_HIGH: room_x_high, u8;
    ROOM_ORIGIN_Y_HIGH: room_y_high, u8;
    NUM_SPRITES_KILLED: kills, u8;
    NUMBER_OF_TIMES_HURT_BY_SPRITES: hits_on_hero, u8;
    ITEM_DROP_LUCK: luck, u8;
    LUCK_KILL_COUNTER: lucky_kills, u8;
    HIT_STREAK: hit_streak, u8;
    DAMAGE_TYPE_DETERMINER: damage_kind, u8;
    GARNISH_OVERWRITE_CURSOR: next_garnish, u8;
    BORROWED_ARROWS_LEFT: borrowed_arrows, u8;
    BORROWED_ARROWS_GONE: borrowed_arrows_gone, u8;
    ANIMALS_LEAVING: animals_leave, u8;
    IS_IN_DARK_WORLD: in_second_world, u8;
    SPRITE_TILETYPE: tile_kind, u8;
    SWITCH_ACTIVATION: switch_was_pulled, u8;
    SPRITE_LIMIT_INSTANCE: limited, u8;
    ACTIVATE_BOMB_TRAP_OVERLORD: bombs_fall, u8;
    CHARACTER_LOAD_MARK: load_mark, u8;
    BOULDERS_FALLING: boulders_fall, u8;
    RECOLOR_MARK: recolor, u16;
    OVERWORLD_SECRET_SUBST_CTR: next_secret, u8;
    SPR_RANGED_BASED_TOGGLER: looks_down_list, u8;
    CHARACTER_SET_STATE: controller, u8;
    ALT_SPRITES_FLAG: shows_last_screen, u8;
    BLIND_MAIDEN_STATE: maiden_step, u8;
    CONTROLLER_RESULT: boulder_delay, u8;
    ANCILLA_ALLOC_ROTATE: next_effect, u8;
    PRIZES_ARR1: prize_places, [u8; 16];
    LOADING_KIND: upper_tile_kinds, [u8; 16];
    ENEMY_DAMAGE_DATA: damage_classes, [[u8; 16]; 256];
}
