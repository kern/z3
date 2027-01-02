//! What a hero can do with an endless land: take it apart, make tools from it,
//! and build on it.
//!
//! A quest lists its materials, where they come from and what they are good for
//! in [`Crafts`]. The sword, or a tool, takes [sources](Source) apart. Start
//! opens the satchel, where the hero makes things or takes a build in hand.

mod satchel;

use z3_engine::game_state::GameState;
use z3_engine::overworld::land::TilePlace;

use crate::adventure::Adventure;
use crate::art::scatter;
use crate::dice::Dice;
use crate::dungeon::Treasure;
use crate::gear::Gear;
use crate::sounds;
use crate::stage::{self, facts};
use crate::things::{self, What};
use crate::wilds::Wilds;

/// Something to gather. Quests call each by its place in their list.
#[derive(Clone, Copy, Debug)]
pub struct Material {
    pub name: &'static str,
    pub picture: &'static str,
}

/// So much of a material, by its place in the list.
pub type Amount = (usize, i64);

/// What a source gives when it is taken apart.
#[derive(Clone, Copy, Debug)]
pub struct Yield {
    pub material: usize,
    /// The least and the most.
    pub count: [i64; 2],
    /// It gives something so many of 100 times.
    pub often: i64,
}

/// What some things on the land are made of.
#[derive(Clone, Copy, Debug)]
pub struct Source {
    /// The names of their pictures, or of their blocks.
    pub of: &'static [&'static str],
    pub gives: &'static [Yield],
    /// The blows it takes with the sword, if that is enough.
    pub by_hand: Option<i64>,
    /// A tool, and the blows it takes with that.
    pub with: Option<(u8, i64)>,
}

/// What a recipe is for.
#[derive(Clone, Copy, Debug)]
pub enum Makes {
    /// A tool, by its number. The hero needs only one.
    Tool(u8),
    /// As if it had been in a chest.
    Treasure(Treasure),
    /// A sharper sword, up to so many times.
    Edge(i64),
    /// One of the land's builds. The costs are paid for each that is put down,
    /// and come back when it is taken apart.
    Build(usize),
}

#[derive(Clone, Copy, Debug)]
pub struct Recipe {
    pub name: &'static str,
    /// The name of its picture. Builds have their own.
    pub picture: &'static str,
    pub costs: &'static [Amount],
    pub makes: Makes,
}

/// Everything about gathering, making and building in a quest.
#[derive(Debug)]
pub struct Crafts {
    pub materials: &'static [Material],
    pub sources: &'static [Source],
    pub recipes: &'static [Recipe],
    /// Gives the hero something. Returns the message to show.
    pub give: fn(&mut GameState, Treasure) -> u16,
    /// The message for a sharper sword.
    pub sharper: u16,
    /// The first of the quest's numbers that keep all this. It takes
    /// [`OWN_NUMBERS`], and then one for each material.
    pub first: u64,
}

/// What each of the numbers keeps, counted from the first.
mod own {
    /// A bit for each tool.
    pub const TOOLS: u64 = 0;
    /// One more than the recipe that the hero builds from.
    pub const HAND: u64 = 1;
    /// The line of the satchel.
    pub const LINE: u64 = 2;
    /// What was hit last, and how often.
    pub const TARGET: [u64; 2] = [3, 4];
    pub const BLOWS: u64 = 5;
    /// The buttons of the turn before.
    pub const HELD: u64 = 6;
    /// The turn since when the materials are shown.
    pub const CHANGED: u64 = 7;
    /// One more than the tool that was missing, and the turn.
    pub const MISSING: u64 = 8;
    pub const MISSED: u64 = 9;
}
/// How many numbers there are before those of the materials.
pub const OWN_NUMBERS: u64 = 10;

/// The buttons of a controller that the satchel knows.
mod button {
    pub const UP: i64 = 0x10;
    pub const DOWN: i64 = 0x20;
    /// B, Y and A.
    pub const TAKE: i64 = 0x103;
}

impl Crafts {
    fn get(&self, state: &GameState, own: u64) -> i64 {
        state.number(self.first + own)
    }

    fn set(&self, state: &mut GameState, own: u64, value: i64) {
        state.set_number(self.first + own, value);
    }

    const fn fact_of(&self, material: usize) -> u64 {
        self.first + OWN_NUMBERS + material as u64
    }

    /// How much of a material the hero has.
    #[must_use]
    pub fn has(&self, state: &GameState, material: usize) -> i64 {
        state.number(self.fact_of(material))
    }

    /// Gives some of a material to the hero, or takes it.
    pub fn add(&self, state: &mut GameState, (material, count): Amount) {
        state.add_number(self.fact_of(material), count);
        self.set(state, own::CHANGED, stage::turns(state).max(1));
    }

    #[must_use]
    pub fn has_tool(&self, state: &GameState, tool: u8) -> bool {
        self.get(state, own::TOOLS) >> tool & 1 != 0
    }

    #[must_use]
    pub fn can_pay(&self, state: &GameState, costs: &[Amount]) -> bool {
        costs
            .iter()
            .all(|&(material, count)| self.has(state, material) >= count)
    }

    fn pay(&self, state: &mut GameState, costs: &[Amount]) -> bool {
        let can_pay = self.can_pay(state, costs);
        if can_pay {
            for &(material, count) in costs {
                self.add(state, (material, -count));
            }
        } else {
            stage::play(state, sounds::TICK);
        }
        can_pay
    }

    /// The recipe that the hero builds from, and its build.
    #[must_use]
    pub fn in_hand(&self, state: &GameState) -> Option<(&'static Recipe, usize)> {
        let number = self.get(state, own::HAND).checked_sub(1)?;
        let recipe = self.recipes.get(usize::try_from(number).ok()?)?;
        match recipe.makes {
            Makes::Build(build) => Some((recipe, build)),
            _ => None,
        }
    }

    /// Lets the hero build one of the land's builds from now on.
    pub fn take_in_hand(&self, state: &mut GameState, build: usize) {
        let is_it = |recipe: &Recipe| matches!(recipe.makes, Makes::Build(own) if own == build);
        let number = self.recipes.iter().position(is_it);
        let hand = number.map_or(0, |number| number as i64 + 1);
        self.set(state, own::HAND, hand);
    }

    /// The recipes that are of use to the hero.
    fn open_recipes(&self, state: &GameState, gear: Option<&Gear>) -> Vec<&'static Recipe> {
        let is_open = |recipe: &Recipe| match recipe.makes {
            Makes::Tool(tool) => !self.has_tool(state, tool),
            Makes::Edge(most) => gear.is_some_and(|gear| state.number(gear.numbers.edge) < most),
            Makes::Treasure(_) | Makes::Build(_) => true,
        };
        let all = self.recipes.iter();
        all.filter(|recipe| is_open(recipe)).collect()
    }

    /// Lets the hero gather, make and build. Returns whether that needs their
    /// hands, so that they cannot use a weapon.
    pub fn run(&self, state: &mut GameState, wilds: &Wilds, gear: Option<&Gear>) -> bool {
        let held = state.number(facts::HELD);
        let pressed = held & !self.get(state, own::HELD);
        self.set(state, own::HELD, held);
        if state.flag(facts::SATCHEL) {
            self.choose(state, gear, pressed);
            return true;
        }
        // What was held in the satchel does not count when it opens again.
        state.set_number(facts::HELD, 0);
        let Some(ahead) = stage::tile_ahead(state) else {
            return self.in_hand(state).is_some();
        };
        if stage::is_swinging(state) && !state.flag(facts::SWINGING) {
            self.strike(state, wilds, ahead);
        }
        if stage::presses(state, stage::TALK) {
            wilds.swing_door(state, ahead);
        }
        let Some((recipe, build)) = self.in_hand(state) else {
            return false;
        };
        if stage::presses(state, stage::NEXT) || stage::presses(state, stage::BACK) {
            self.set(state, own::HAND, 0);
            stage::play(state, sounds::TICK);
        } else if stage::presses(state, stage::USE) {
            if !wilds.has_room(state, ahead, build) {
                stage::play(state, sounds::TICK);
            } else if self.pay(state, recipe.costs) {
                wilds.build(state, ahead, build);
                stage::play(state, sounds::SHUT);
                things::add(state, What::Puff, stage::middle_of(ahead), (0, 0));
                state.set_flag(facts::SAVE, true);
            }
        }
        true
    }

    /// Runs the open satchel.
    fn choose(&self, state: &mut GameState, gear: Option<&Gear>, pressed: i64) {
        let open = self.open_recipes(state, gear);
        let count = open.len() as i64;
        if count == 0 {
            return;
        }
        let line = self.get(state, own::LINE).clamp(0, count - 1);
        let step = i64::from(pressed & button::DOWN != 0) - i64::from(pressed & button::UP != 0);
        if step != 0 {
            stage::play(state, sounds::TICK);
        }
        self.set(state, own::LINE, (line + step).rem_euclid(count));
        if pressed & button::TAKE != 0 {
            self.make(state, open[line as usize], gear);
        }
    }

    fn make(&self, state: &mut GameState, recipe: &Recipe, gear: Option<&Gear>) {
        if let Makes::Build(build) = recipe.makes {
            self.take_in_hand(state, build);
            state.set_flag(facts::SATCHEL, false);
            stage::play(state, sounds::TICK);
            return;
        }
        if !self.pay(state, recipe.costs) {
            return;
        }
        match recipe.makes {
            Makes::Tool(tool) => {
                let all = self.get(state, own::TOOLS) | 1 << tool;
                self.set(state, own::TOOLS, all);
            }
            Makes::Treasure(treasure) => {
                let said = (self.give)(state, treasure);
                self.say(state, said);
            }
            Makes::Edge(_) => {
                if let Some(gear) = gear {
                    state.add_number(gear.numbers.edge, 1);
                }
                self.say(state, self.sharper);
            }
            Makes::Build(_) => {}
        }
        stage::play(state, sounds::WON);
        state.set_flag(facts::SAVE, true);
    }

    /// Closes the satchel, and then says something.
    fn say(&self, state: &mut GameState, message: u16) {
        state.set_flag(facts::SATCHEL, false);
        Adventure::say_next(state, message);
    }

    /// A blow with the sword, or with the right tool for what is there.
    fn strike(&self, state: &mut GameState, wilds: &Wilds, place: TilePlace) {
        /// It takes so many to take a build apart.
        const TO_RAZE: i64 = 2;
        let build = wilds.build_at(state, place);
        let recipe = build.and_then(|build| {
            let is_it =
                |recipe: &&Recipe| matches!(recipe.makes, Makes::Build(own) if own == build);
            self.recipes.iter().find(is_it)
        });
        if let Some(recipe) = recipe {
            if self.hit(state, place, TO_RAZE) {
                wilds.raze(state, place);
                for &cost in recipe.costs {
                    self.add(state, cost);
                }
                state.set_flag(facts::SAVE, true);
            }
            return;
        }
        let Some(standing) = wilds.source_at(state, place) else {
            return;
        };
        let is_it = |source: &&Source| source.of.contains(&standing.name);
        let Some(source) = self.sources.iter().find(is_it) else {
            return;
        };
        let tool = source.with.filter(|(tool, _)| self.has_tool(state, *tool));
        let Some(blows) = tool.map(|(_, blows)| blows).or(source.by_hand) else {
            stage::play(state, sounds::TICK);
            things::add(state, What::Spark, stage::middle_of(place), (0, 0));
            let missing = source.with.map_or(0, |(tool, _)| i64::from(tool) + 1);
            self.set(state, own::MISSING, missing);
            self.set(state, own::MISSED, stage::turns(state));
            return;
        };
        // All of something large counts as one.
        if !self.hit(state, standing.tiles[0], blows) {
            things::add(state, What::Spark, stage::middle_of(place), (0, 0));
            return;
        }
        wilds.take_away(state, &standing);
        // Dust from every other tile is enough.
        let dusty = standing
            .tiles
            .iter()
            .filter(|tile| (tile.0 + tile.1) % 2 == 0);
        for &tile in dusty {
            things::add(state, What::Puff, stage::middle_of(tile), (0, 0));
        }
        self.reap(state, source, place);
        state.set_flag(facts::SAVE, true);
    }

    fn reap(&self, state: &mut GameState, source: &Source, place: TilePlace) {
        const OF: i64 = 100;
        let chance = scatter(place.0, place.1) ^ stage::turns(state).cast_unsigned();
        let mut dice = Dice::new(chance);
        for one in source.gives {
            if dice.comes_true(one.often, OF) {
                let [least, most] = one.count;
                self.add(state, (one.material, dice.between(least, most)));
            }
        }
    }

    /// Notes a blow. True if it was the last that was needed.
    fn hit(&self, state: &mut GameState, place: TilePlace, needed: i64) -> bool {
        let known = own::TARGET.map(|own| self.get(state, own));
        let before = if known == [place.0, place.1] {
            self.get(state, own::BLOWS)
        } else {
            0
        };
        let is_last = before + 1 >= needed;
        for (own, value) in own::TARGET.into_iter().zip([place.0, place.1]) {
            self.set(state, own, value);
        }
        self.set(state, own::BLOWS, if is_last { 0 } else { before + 1 });
        stage::play(state, if is_last { sounds::CUT } else { sounds::HIT });
        is_last
    }
}
