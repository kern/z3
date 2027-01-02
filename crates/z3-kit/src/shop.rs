//! Goods that lie on the ground with their price below, and people who sell.

use z3_engine::drawing::artwork::Depth;
use z3_engine::game::Game;
use z3_engine::game_state::GameState;
use z3_engine::overworld::land::{TILE_SIZE, Tile, TilePlace};

use crate::art;
use crate::gear::Gear;
use crate::looks;
use crate::sounds;
use crate::stage::{self, facts};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Goods {
    /// The hero carries up to so many.
    Potion(i64),
    Weapon(u8),
    /// One more heart. The number keeps whether it was sold.
    Heart(u64),
}

#[derive(Clone, Copy, Debug)]
pub struct Offer {
    pub goods: Goods,
    pub picture: &'static str,
    pub price: i64,
    pub place: TilePlace,
}

/// Something worth its coins: where to stand for it and which way to look.
#[derive(Clone, Copy, Debug)]
pub struct Errand {
    pub price: i64,
    pub place: TilePlace,
    pub way: (i64, i64),
}

impl Errand {
    /// To someone or something, from right below.
    #[must_use]
    pub const fn below((column, row): TilePlace, price: i64) -> Self {
        Self {
            price,
            place: (column, row + 1),
            way: (0, -1),
        }
    }
}

/// The messages for a potion, a heart, too few coins and too many potions.
#[derive(Clone, Copy, Debug)]
pub struct Words {
    pub potion: u16,
    pub heart: u16,
    pub poor: u16,
    pub full: u16,
}

#[derive(Clone, Copy, Debug)]
pub struct Shop<'a> {
    pub gear: &'static Gear,
    pub offers: &'a [Offer],
    pub words: Words,
}

/// What became of a wish to buy something.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Deal {
    Sold,
    /// The hero has too few coins.
    Poor,
    /// The hero has no room for it.
    Full,
}

/// Takes the price from the hero for something they want, if they have room
/// for it and enough coins.
pub fn deal(state: &mut GameState, price: impl Into<i64>, has_room: bool) -> Deal {
    if !has_room {
        Deal::Full
    } else if state.pay(price) {
        Deal::Sold
    } else {
        Deal::Poor
    }
}

/// Takes coins from the hero, if they have enough.
pub fn pay(state: &mut GameState, price: i64) -> bool {
    let paid = deal(state, price, true) == Deal::Sold;
    if paid {
        rejoice(state);
    }
    paid
}

/// Something was bought: it is kept, and heard.
fn rejoice(state: &mut GameState) {
    state.set_flag(facts::SAVE, true);
    stage::play(state, sounds::WON);
}

impl Shop<'_> {
    /// What is still to be had.
    pub fn left<'a>(&self, state: &'a GameState) -> impl Iterator<Item = &'a Offer>
    where
        Self: 'a,
    {
        let is_left = |offer: &&Offer| match offer.goods {
            Goods::Potion(_) => true,
            Goods::Weapon(weapon) => !self.gear.has(state, weapon),
            Goods::Heart(sold) => !state.flag(sold),
        };
        self.offers.iter().filter(is_left)
    }

    /// What the hero could still use. Two potions are enough.
    pub fn errands<'a>(&'a self, state: &'a GameState) -> impl Iterator<Item = Errand> + 'a {
        let has_enough = state.number(self.gear.numbers.potions) >= 2;
        self.left(state)
            .filter(move |offer| !has_enough || !matches!(offer.goods, Goods::Potion(_)))
            .map(|offer| Errand::below(offer.place, offer.price))
    }

    /// Shows the goods, clears `counter` from the place of what is sold, and
    /// sells to the hero. Returns whether something was said.
    pub fn run(&self, game: &mut Game<'_>, [counter, bare]: [Tile; 2]) -> bool {
        let state = game.bytes_mut();
        let left: Vec<Offer> = self.left(state).copied().collect();
        for offer in self.offers {
            if left.iter().any(|other| other.place == offer.place) {
                show(state, offer);
            } else if state.land_tile(offer.place) == Some(counter)
                && let Some(land) = state.current_land()
            {
                state.set_land_tile(land, offer.place, bare);
            }
        }
        if !stage::presses(state, stage::TALK) {
            return false;
        }
        let (here, ahead) = (stage::hero_tile(state), stage::tile_ahead(state));
        let chosen = |offer: &&Offer| here == offer.place || ahead == Some(offer.place);
        let Some(offer) = left.iter().find(chosen) else {
            return false;
        };
        let said = self.sell(state, offer);
        stage::say(game, said);
        true
    }

    fn sell(&self, state: &mut GameState, offer: &Offer) -> u16 {
        let potions = self.gear.numbers.potions;
        let has_room = !matches!(offer.goods, Goods::Potion(most) if state.number(potions) >= most);
        match deal(state, offer.price, has_room) {
            Deal::Sold => rejoice(state),
            Deal::Poor => return self.words.poor,
            Deal::Full => return self.words.full,
        }
        match offer.goods {
            Goods::Potion(_) => {
                state.add_number(potions, 1);
                self.words.potion
            }
            Goods::Weapon(weapon) => self.gear.learn(state, weapon),
            Goods::Heart(sold) => {
                state.set_flag(sold, true);
                stage::grow(state);
                self.words.heart
            }
        }
    }
}

fn show(state: &mut GameState, offer: &Offer) {
    let (column, row) = offer.place;
    /// How far down in its tile it stands.
    const FEET: i64 = 13;
    let (x, y) = (column * TILE_SIZE + TILE_SIZE / 2, row * TILE_SIZE + FEET);
    stage::stand(state, &looks::image(offer.picture), (x, y));
    let label = art::words(&offer.price.to_string(), stage::LIGHT);
    let left = x - label.width() as i64 / 2;
    stage::show(state, &label, (left, y + 1), Depth::Standing(y));
}
