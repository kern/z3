//! What the hero and the characters have, as numbers of any size.
//!
//! The original keeps these in one or two bytes and lets them wrap. A quest
//! with [`Limits`] counts in 64 bits instead. Its amounts never fall below
//! zero, and code that still reads a byte sees the nearest value it can hold.

use std::collections::BTreeMap;

use crate::fields::{self as at, Field};
use crate::game::Game;
use crate::game_state::GameState;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Amount {
    Money,
    /// The money on display, which follows [`Self::Money`].
    ShownMoney,
    MaxHealth,
    Health,
    HealthRefill,
    Magic,
    MagicRefill,
    Bombs,
    BombRefill,
    Arrows,
    ArrowRefill,
    /// Keys in hand. See [`GameState::keys`].
    Keys,
    /// Keys left in a dungeon.
    DungeonKeys(u8),
    /// The hurt the hero is about to take.
    HeroDamage,
    /// Health of the character in a slot.
    CharacterHealth(u8),
}

/// How much the hero of an expanded quest can have.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Limits {
    pub money: i64,
    /// In eighths of a heart.
    pub health: i64,
    pub magic: i64,
    pub bombs: i64,
    pub arrows: i64,
}

/// Amounts too large for the original's bytes.
pub(crate) type LargeAmounts = BTreeMap<Amount, i64>;

const NO_KEYS: i64 = 0xff;
const MONEY: [i64; 2] = [999, 9999];
const CARRY_MORE_MONEY: u32 = 2048;
pub(crate) const FULL_MAGIC: i64 = 0x80;
const FULL_HEALTH: i64 = 0xa0;
const BOMBS: [u8; 8] = [10, 15, 20, 25, 30, 35, 40, 50];
const ARROWS: [u8; 8] = [30, 35, 40, 45, 50, 55, 60, 70];
/// A loss that wraps to this much or more empties the hero's health.
const WRAPPED_HEALTH: i64 = 0xa8;

fn dungeon_keys(dungeon: u8) -> Field {
    at::LINK_KEYS_EARNED_PER_DUNGEON + usize::from(dungeon)
}

fn character_health(slot: u8) -> Field {
    at::SPRITE_HEALTH + usize::from(slot)
}

impl Amount {
    /// The most the bytes can show. The highest key count means no keys at all.
    const fn most_shown(self) -> i64 {
        match self {
            Self::Money | Self::ShownMoney => 0xffff,
            Self::Keys | Self::DungeonKeys(_) => 0xfe,
            _ => 0xff,
        }
    }

    /// Whether the saved game keeps it.
    pub(crate) const fn is_saved(self) -> bool {
        !matches!(self, Self::HeroDamage | Self::CharacterHealth(_))
    }

    pub(crate) const fn slot(self) -> Option<u8> {
        match self {
            Self::CharacterHealth(slot) => Some(slot),
            _ => None,
        }
    }

    pub(crate) fn code(self) -> u16 {
        const PLAIN: [Amount; 12] = [
            Amount::Money,
            Amount::ShownMoney,
            Amount::MaxHealth,
            Amount::Health,
            Amount::HealthRefill,
            Amount::Magic,
            Amount::MagicRefill,
            Amount::Bombs,
            Amount::BombRefill,
            Amount::Arrows,
            Amount::ArrowRefill,
            Amount::Keys,
        ];
        match self {
            Self::DungeonKeys(dungeon) => 0x100 | u16::from(dungeon),
            Self::CharacterHealth(slot) => 0x200 | u16::from(slot),
            Self::HeroDamage => 0x300,
            _ => {
                let place = PLAIN.iter().position(|&plain| plain == self);
                place.expect("a plain amount") as u16
            }
        }
    }

    pub(crate) fn from_code(code: u16) -> Option<Self> {
        let number = code as u8;
        Some(match code >> 8 {
            0 => match number {
                0 => Self::Money,
                1 => Self::ShownMoney,
                2 => Self::MaxHealth,
                3 => Self::Health,
                4 => Self::HealthRefill,
                5 => Self::Magic,
                6 => Self::MagicRefill,
                7 => Self::Bombs,
                8 => Self::BombRefill,
                9 => Self::Arrows,
                10 => Self::ArrowRefill,
                11 => Self::Keys,
                _ => return None,
            },
            1 => Self::DungeonKeys(number),
            2 => Self::CharacterHealth(number),
            3 => Self::HeroDamage,
            _ => return None,
        })
    }
}

impl GameState {
    /// The limits of an expanded quest. `None` counts like the original.
    #[must_use]
    pub fn limits(&self) -> Option<Limits> {
        self.quest().limits(self)
    }

    fn shown_amount(&self, amount: Amount) -> i64 {
        let pack = &self.pack;
        i64::from(match amount {
            Amount::Money => return i64::from(pack.money),
            Amount::ShownMoney => return i64::from(pack.shown_money),
            Amount::MaxHealth => pack.max_health,
            Amount::Health => pack.health,
            Amount::HealthRefill => pack.health_refill,
            Amount::Magic => pack.magic,
            Amount::MagicRefill => pack.magic_refill,
            Amount::Bombs => pack.bombs,
            Amount::BombRefill => pack.bomb_refill,
            Amount::Arrows => pack.arrows,
            Amount::ArrowRefill => pack.arrow_refill,
            Amount::Keys => pack.keys,
            Amount::DungeonKeys(dungeon) => self.get_u8(dungeon_keys(dungeon)),
            Amount::HeroDamage => self.hero.damage,
            Amount::CharacterHealth(slot) => self.get_u8(character_health(slot)),
        })
    }

    fn show_amount(&mut self, amount: Amount, shown: i64) {
        let pack = &mut self.pack;
        let byte = shown as u8;
        match amount {
            Amount::Money => pack.money = shown as u16,
            Amount::ShownMoney => pack.shown_money = shown as u16,
            Amount::MaxHealth => pack.max_health = byte,
            Amount::Health => pack.health = byte,
            Amount::HealthRefill => pack.health_refill = byte,
            Amount::Magic => pack.magic = byte,
            Amount::MagicRefill => pack.magic_refill = byte,
            Amount::Bombs => pack.bombs = byte,
            Amount::BombRefill => pack.bomb_refill = byte,
            Amount::Arrows => pack.arrows = byte,
            Amount::ArrowRefill => pack.arrow_refill = byte,
            Amount::Keys => pack.keys = byte,
            Amount::DungeonKeys(dungeon) => self.set_u8(dungeon_keys(dungeon), byte),
            Amount::HeroDamage => self.hero.damage = byte,
            Amount::CharacterHealth(slot) => self.set_u8(character_health(slot), byte),
        }
    }

    #[must_use]
    pub fn amount(&self, amount: Amount) -> i64 {
        let shown = self.shown_amount(amount);
        if shown > amount.most_shown() && self.limits().is_some() {
            return -1;
        }
        match self.large_amounts.get(&amount) {
            // A smaller number written since then replaces the large one.
            Some(&large) if shown == amount.most_shown() => large,
            _ => shown,
        }
    }

    /// Sets an amount. The original's wrap at the size of their bytes.
    pub fn set_amount(&mut self, amount: Amount, value: i64) {
        self.large_amounts.remove(&amount);
        let shown = if self.limits().is_some() {
            if value > amount.most_shown() {
                self.large_amounts.insert(amount, value);
            }
            value.clamp(0, amount.most_shown())
        } else {
            value
        };
        self.show_amount(amount, shown);
    }

    pub fn add_amount(&mut self, amount: Amount, change: i64) {
        self.set_amount(amount, self.amount(amount).saturating_add(change));
    }

    /// Uses one key, if there is one. The original also accepts having no keys.
    pub fn use_key(&mut self) -> bool {
        let usable = match self.keys() {
            Some(keys) => keys != 0,
            None => self.limits().is_none(),
        };
        if usable {
            self.add_amount(Amount::Keys, -1);
        }
        usable
    }

    /// Pays, if there is enough money.
    pub fn pay(&mut self, price: impl Into<i64>) -> bool {
        let price = price.into();
        let enough = self.amount(Amount::Money) >= price;
        if enough {
            self.add_amount(Amount::Money, -price);
        }
        enough
    }

    /// Takes health away and returns what is left.
    pub fn lose_health(&mut self, loss: i64) -> i64 {
        let mut left = self.amount(Amount::Health) - loss;
        if self.limits().is_none() {
            left &= 0xff;
            if left >= WRAPPED_HEALTH {
                left = 0;
            }
        }
        self.set_amount(Amount::Health, left);
        left.max(0)
    }

    /// Uses magic. Nothing is used when there is not enough.
    pub fn use_magic(&mut self, cost: u8) -> bool {
        let magic = self.amount(Amount::Magic);
        let left = self.magic_after(cost);
        if magic == 0 || left.is_none() {
            return false;
        }
        self.set_amount(Amount::Magic, left.unwrap_or(0));
        true
    }

    /// What using `cost` would leave, if there is enough.
    #[must_use]
    pub fn magic_after(&self, cost: u8) -> Option<i64> {
        let left = self.amount(Amount::Magic) - i64::from(cost);
        if self.limits().is_some() {
            (left >= 0).then_some(left)
        } else {
            let left = left & 0xff;
            (left < FULL_MAGIC).then_some(left)
        }
    }

    /// Keys in hand, or `None` outside of places with keys.
    #[must_use]
    pub fn keys(&self) -> Option<i64> {
        if self.pack().keys == NO_KEYS as u8 {
            return None;
        }
        Some(self.amount(Amount::Keys))
    }

    #[must_use]
    pub fn money_limit(&self) -> i64 {
        self.limits().map_or_else(
            || MONEY[usize::from(self.get_u32(at::ENHANCED_FEATURES) & CARRY_MORE_MONEY != 0)],
            |limits| limits.money,
        )
    }

    #[must_use]
    pub fn health_limit(&self) -> i64 {
        self.limits().map_or(FULL_HEALTH, |limits| limits.health)
    }

    #[must_use]
    pub fn magic_limit(&self) -> i64 {
        self.limits().map_or(FULL_MAGIC, |limits| limits.magic)
    }

    #[must_use]
    pub fn bomb_limit(&self) -> i64 {
        let level = usize::from(self.pack().bomb_upgrades);
        self.limits()
            .map_or_else(|| i64::from(BOMBS[level]), |limits| limits.bombs)
    }

    #[must_use]
    pub fn arrow_limit(&self) -> i64 {
        let level = usize::from(self.pack().arrow_upgrades);
        self.limits()
            .map_or_else(|| i64::from(ARROWS[level]), |limits| limits.arrows)
    }

    /// Moves part of `total` in one step: one at a time in the original, but
    /// never longer than a few seconds for a large number.
    #[must_use]
    pub(crate) fn counting_step(&self, total: i64) -> i64 {
        if self.limits().is_some() {
            (total / 32).max(1)
        } else {
            1
        }
    }
}

macro_rules! forward {
    ($($name:ident($($argument:ident: $kind:ty),*) -> $result:ty;)*) => {
        impl Game<'_> {
            $(
                #[must_use]
                pub fn $name(&self, $($argument: $kind),*) -> $result {
                    self.memory().$name($($argument),*)
                }
            )*
        }
    };
}

forward! {
    limits() -> Option<Limits>;
    amount(amount: Amount) -> i64;
    magic_after(cost: u8) -> Option<i64>;
    keys() -> Option<i64>;
    money_limit() -> i64;
    health_limit() -> i64;
    magic_limit() -> i64;
    bomb_limit() -> i64;
    arrow_limit() -> i64;
}

impl Game<'_> {
    pub fn set_amount(&mut self, amount: Amount, value: i64) {
        self.bytes_mut().set_amount(amount, value);
    }
    pub fn add_amount(&mut self, amount: Amount, change: i64) {
        self.bytes_mut().add_amount(amount, change);
    }
    pub fn use_key(&mut self) -> bool {
        self.bytes_mut().use_key()
    }
    pub fn pay(&mut self, price: impl Into<i64>) -> bool {
        self.bytes_mut().pay(price)
    }
    pub fn lose_health(&mut self, loss: i64) -> i64 {
        self.bytes_mut().lose_health(loss)
    }
    pub fn use_magic(&mut self, cost: u8) -> bool {
        self.bytes_mut().use_magic(cost)
    }
}
