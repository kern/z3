//! What the hero owns.

use crate::fields::store::stored;

/// Bottles that the hero can have.
pub const BOTTLES: usize = 4;
/// Palaces that have keys of their own.
pub const PALACES: usize = 14;

/// Tools, gear, money, health and keys.
///
/// The numbers are those of the original. What an expanded quest counts higher
/// than they can go is an [`Amount`](crate::state::numbers::Amount).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Pack {
    /// 1 and 2 with plain arrows, 3 and 4 with silver ones.
    pub bow: u8,
    /// 2 is the better one.
    pub boomerang: u8,
    pub hookshot: u8,
    pub bombs: u8,
    /// 1 the mushroom, 2 powder.
    pub mushroom: u8,
    pub fire_rod: u8,
    pub ice_rod: u8,
    pub bombos: u8,
    pub ether: u8,
    pub quake: u8,
    pub lamp: u8,
    pub hammer: u8,
    /// 1 a shovel, 2 and 3 the flute.
    pub flute: u8,
    pub net: u8,
    pub book: u8,
    /// The chosen bottle, counted from 1.
    pub bottle: u8,
    pub block_cane: u8,
    pub guard_cane: u8,
    pub cape: u8,
    pub mirror: u8,
    pub gloves: u8,
    pub boots: u8,
    pub flippers: u8,
    pub moon_pearl: u8,
    /// 1 to 4; 0 and 255 are none.
    pub sword: u8,
    pub shield: u8,
    pub armor: u8,
    /// What is in each bottle; 0 is no bottle.
    pub bottles: [u8; BOTTLES],
    pub money: u16,
    /// The number on display, which follows the real one.
    pub shown_money: u16,
    /// One bit for each dungeon.
    pub compasses: u16,
    pub big_keys: u16,
    pub maps: u16,
    pub pond_money: u8,
    pub heart_pieces: u8,
    /// In eighths of a heart.
    pub max_health: u8,
    pub health: u8,
    pub magic: u8,
    /// 255 outside of places with keys.
    pub keys: u8,
    pub bomb_upgrades: u8,
    pub arrow_upgrades: u8,
    /// What is still to be added.
    pub health_refill: u8,
    pub magic_refill: u8,
    pub bomb_refill: u8,
    pub arrow_refill: u8,
    pub pendants: u8,
    pub crystals: u8,
    pub arrows: u8,
    pub abilities: u8,
    /// 1 halves what magic costs, 2 quarters it.
    pub magic_savings: u8,
    /// The keys left in each dungeon.
    pub dungeon_keys: [u8; PALACES],
}

stored! {
    Pack, "pack";
    LINK_ITEM_BOW: bow, u8;
    LINK_ITEM_BOOMERANG: boomerang, u8;
    LINK_ITEM_HOOKSHOT: hookshot, u8;
    LINK_ITEM_BOMBS: bombs, u8;
    LINK_ITEM_MUSHROOM: mushroom, u8;
    LINK_ITEM_FIRE_ROD: fire_rod, u8;
    LINK_ITEM_ICE_ROD: ice_rod, u8;
    LINK_ITEM_BOMBOS_MEDALLION: bombos, u8;
    LINK_ITEM_ETHER_MEDALLION: ether, u8;
    LINK_ITEM_QUAKE_MEDALLION: quake, u8;
    LINK_ITEM_TORCH: lamp, u8;
    LINK_ITEM_HAMMER: hammer, u8;
    LINK_ITEM_FLUTE: flute, u8;
    LINK_ITEM_BUG_NET: net, u8;
    LINK_ITEM_BOOK_OF_MUDORA: book, u8;
    LINK_ITEM_BOTTLE_INDEX: bottle, u8;
    LINK_ITEM_CANE_SOMARIA: block_cane, u8;
    LINK_ITEM_CANE_BYRNA: guard_cane, u8;
    LINK_ITEM_CAPE: cape, u8;
    LINK_ITEM_MIRROR: mirror, u8;
    LINK_ITEM_GLOVES: gloves, u8;
    LINK_ITEM_BOOTS: boots, u8;
    LINK_ITEM_FLIPPERS: flippers, u8;
    LINK_ITEM_MOON_PEARL: moon_pearl, u8;
    LINK_SWORD_TYPE: sword, u8;
    LINK_SHIELD_TYPE: shield, u8;
    LINK_ARMOR: armor, u8;
    LINK_BOTTLE_INFO: bottles, [u8; BOTTLES];
    LINK_RUPEES_GOAL: money, u16;
    LINK_RUPEES_ACTUAL: shown_money, u16;
    LINK_COMPASS: compasses, u16;
    LINK_BIGKEY: big_keys, u16;
    LINK_DUNGEON_MAP: maps, u16;
    LINK_RUPEES_IN_POND: pond_money, u8;
    LINK_HEART_PIECES: heart_pieces, u8;
    LINK_HEALTH_CAPACITY: max_health, u8;
    LINK_HEALTH_CURRENT: health, u8;
    LINK_MAGIC_POWER: magic, u8;
    LINK_NUM_KEYS: keys, u8;
    LINK_BOMB_UPGRADES: bomb_upgrades, u8;
    LINK_ARROW_UPGRADES: arrow_upgrades, u8;
    LINK_HEARTS_FILLER: health_refill, u8;
    LINK_MAGIC_FILLER: magic_refill, u8;
    LINK_BOMB_FILLER: bomb_refill, u8;
    LINK_ARROW_FILLER: arrow_refill, u8;
    LINK_WHICH_PENDANTS: pendants, u8;
    LINK_HAS_CRYSTALS: crystals, u8;
    LINK_NUM_ARROWS: arrows, u8;
    LINK_ABILITY_FLAGS: abilities, u8;
    LINK_MAGIC_CONSUMPTION: magic_savings, u8;
    LINK_KEYS_EARNED_PER_DUNGEON: dungeon_keys, [u8; PALACES];
}
