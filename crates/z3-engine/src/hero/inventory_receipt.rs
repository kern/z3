//! Typed receipt identities and live, lossless inventory targets.
//! Addresses and ordered grant data stay in one place.
use crate::fields::{self as at, Field};
use crate::game::Game;
use crate::hero::pack::BOTTLES;
use crate::state::numbers::Amount;
use crate::words::bottle;

macro_rules! target_fields {
    ($($name:ident => $field:expr;)*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum InventoryTarget {
            $($name,)*
            /// The quest keeps it.
            Story,
        }
        impl InventoryTarget {
            pub fn field(self) -> Field {
                match self {
                    $(Self::$name => $field,)*
                    Self::Story => unreachable!("the quest keeps its story items"),
                }
            }
        }
    };
}

/// The highest item number the engine has rules for.
pub const LAST_ENGINE_ITEM: u8 = 75;

/// The quest's description of an item outside the engine's own list.
#[must_use]
pub fn new_item(game: &Game<'_>, item: u8) -> Option<crate::quest::NewItem> {
    (item > LAST_ENGINE_ITEM)
        .then(|| game.quest().new_item(item))
        .flatten()
}

/// Unknown raw IDs remain representable; lookup panics only at spec(), AFTER
/// allocation and immobilization stores at the existing runtime boundary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReceiptItem(u8);
impl ReceiptItem {
    pub const fn from_raw(raw: u8) -> Self {
        Self(raw)
    }
    pub const fn raw(self) -> u8 {
        self.0
    }
    pub fn spec(self) -> &'static ReceiptSpec {
        &RECEIPTS[usize::from(self.0)]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReceiptSpec {
    pub target: InventoryTarget,
    pub initial_value: i8,
}

include!("inventory_receipt/target_schema.rs");

impl InventoryTarget {
    /// What an expanded quest counts in 64 bits.
    #[must_use]
    pub const fn amount(self) -> Option<Amount> {
        Some(match self {
            Self::Keys => Amount::Keys,
            Self::MaxHealth => Amount::MaxHealth,
            Self::Health => Amount::Health,
            Self::HeartRefill => Amount::HealthRefill,
            Self::Magic => Amount::Magic,
            Self::MagicRefill => Amount::MagicRefill,
            Self::BombRefill => Amount::BombRefill,
            Self::ArrowRefill => Amount::ArrowRefill,
            Self::RupeesGoal => Amount::Money,
            _ => return None,
        })
    }

    /// Ordinary receipt writes use ONE byte even when a field has word aliases.
    pub fn byte(self, game: &Game<'_>) -> u8 {
        game.get_u8(self.field())
    }
    pub fn set_byte(self, game: &mut Game<'_>, value: u8) {
        game.set_u8(self.field(), value);
    }
    /// Caller evaluates the unchanged palace shift BEFORE entering this method.
    pub fn insert_dungeon_bits(self, game: &mut Game<'_>, bits: u16) {
        game.set_u16(self.field(), game.get_u16(self.field()) | bits);
    }
}

// Receiver-based conveniences retain two-phase borrowing for the original
// read/modify/write expression; a free mutable-RAM argument would borrow too
// early for target.set_byte(game, target.byte(game).wrapping_add(1)).
pub trait InventoryAccess {
    fn inventory_byte(&self, target: InventoryTarget) -> u8;
    fn set_inventory_byte(&mut self, target: InventoryTarget, value: u8);
    fn insert_inventory_dungeon_bits(&mut self, target: InventoryTarget, bits: u16);
}

impl InventoryAccess for Game<'_> {
    fn inventory_byte(&self, target: InventoryTarget) -> u8 {
        target.byte(self)
    }
    fn set_inventory_byte(&mut self, target: InventoryTarget, value: u8) {
        target.set_byte(self, value);
    }
    fn insert_inventory_dungeon_bits(&mut self, target: InventoryTarget, bits: u16) {
        target.insert_dungeon_bits(self, bits);
    }
}

const BOTTLE_ITEMS: [u8; 7] = [0x16, 0x2b, 0x2c, 0x2d, 0x3d, 0x3c, 0x48];
const POTION_ITEMS: [u8; 5] = [0x2e, 0x2f, 0x30, 0xff, 0xe];

#[derive(Clone, Copy)]
struct BottleSlot(u8);
impl BottleSlot {
    fn all() -> impl Iterator<Item = Self> {
        (0..BOTTLES as u8).map(Self)
    }
    fn contents(self, game: &Game<'_>) -> u8 {
        game.pack().bottles[usize::from(self.0)]
    }
    fn set_contents(self, game: &mut Game<'_>, value: u8) {
        game.pack_mut().bottles[usize::from(self.0)] = value;
    }
}

/// Original forward first-match slot writes. Raw itemff is meaningful here:
/// the potion list maps it to value6; do not reject it as an invalid receipt.
pub fn give_bottled_receipt(game: &mut Game<'_>, raw_item: u8) {
    if let Some(index) = BOTTLE_ITEMS.iter().position(|&item| item == raw_item) {
        for slot in BottleSlot::all() {
            if slot.contents(game) < bottle::EMPTY {
                slot.set_contents(game, index as u8 + bottle::EMPTY);
                return;
            }
        }
    }
    if let Some(index) = POTION_ITEMS.iter().position(|&item| item == raw_item) {
        for slot in BottleSlot::all() {
            if slot.contents(game) == bottle::EMPTY {
                slot.set_contents(game, index as u8 + bottle::HEARTS);
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game_state::GameState;

    #[test]
    fn byte_target_and_word_mask_share_live_bytes_and_keep_unknown_bits() {
        let mut bytes = GameState::filled(0xa5);
        let mut game = Game::new(&mut bytes);
        InventoryTarget::Compass.set_byte(&mut game, 0x12);
        assert_eq!(game.pack().compasses, 0xa512);
        InventoryTarget::Compass.insert_dungeon_bits(&mut game, 0x4000);
        assert_eq!(game.pack().compasses, 0xe512);
        assert_eq!(InventoryTarget::Compass.byte(&game), 0x12);
    }
    #[test]
    fn first_bottle_target_aliases_slot_zero_and_ff_is_not_rejected() {
        let mut bytes = GameState::filled(0xa5);
        let mut game = Game::new(&mut bytes);
        InventoryTarget::FirstBottle.set_byte(&mut game, 2);
        give_bottled_receipt(&mut game, 0xff);
        assert_eq!(InventoryTarget::FirstBottle.byte(&game), 6);
        assert_eq!(game.pack().bottles[0x1], 0xa5);
    }
    #[test]
    fn duplicate_targets_keep_ordered_rows_and_signed_initial_values() {
        assert_eq!(
            ReceiptItem::from_raw(0x34).spec().target,
            InventoryTarget::RupeesGoal
        );
        assert_eq!(
            ReceiptItem::from_raw(0x35).spec().target,
            InventoryTarget::RupeesGoal
        );
        assert_eq!(ReceiptItem::from_raw(0x35).spec().initial_value, -5);
        assert_eq!(ReceiptItem::from_raw(0x40).spec().initial_value, -100);
    }
}
