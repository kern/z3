//! What a hero carries besides the sword: weapons that need magic, potions,
//! and what lies around to pick up. A quest lists its weapons in a [`Gear`];
//! what each kind of shot does to people, water, thorns and walls is here.

use z3_engine::game_state::GameState;
use z3_engine::overworld::land::{Ground, Land, TILE_SIZE, Tile, TilePlace, WidePlace};
use z3_engine::state::numbers::Amount;

use crate::dungeon::{self, Treasure, Works};
use crate::sounds;
use crate::stage::{self, facts};
use crate::things::{self, Thing, What};

/// One of the weapons. `what` it sends out says how it works.
#[derive(Clone, Copy, Debug)]
pub struct Weapon {
    pub what: What,
    /// The name of its picture on the panel.
    pub picture: &'static str,
    /// The magic it takes.
    pub cost: i64,
    /// Turns until the hero can use a weapon again.
    pub wait: u64,
    pub damage: i64,
    /// What to say when the hero finds it.
    pub found: u16,
}

/// Its bolts burn foes and thorns, and light cold braziers.
pub const BOW: Weapon = Weapon {
    what: What::Bolt,
    picture: "bow",
    cost: 3,
    wait: 16,
    damage: 4,
    found: 0,
};
/// It turns foes and water to ice.
pub const STAR: Weapon = Weapon {
    what: What::Frost,
    picture: "frost",
    cost: 3,
    wait: 20,
    damage: 2,
    found: 0,
};
/// Its blow shakes all around, and breaks cracked walls.
pub const HAMMER: Weapon = Weapon {
    what: What::Quake,
    picture: "hammer",
    cost: 8,
    wait: 34,
    damage: 8,
    found: 0,
};
/// It flies out and comes back, and brings what it finds.
pub const DISC: Weapon = Weapon {
    what: What::Disc,
    picture: "disc",
    cost: 0,
    wait: 12,
    damage: 1,
    found: 0,
};

/// Which of the quest's numbers and clocks keep what the hero has.
#[derive(Clone, Copy, Debug)]
pub struct Numbers {
    /// A bit for each weapon.
    pub weapons: u64,
    pub chosen: u64,
    /// How often the sword was made sharper.
    pub edge: u64,
    pub potions: u64,
    /// A clock that runs while a weapon is used.
    pub busy: u64,
}

#[derive(Debug)]
pub struct Gear {
    pub weapons: &'static [Weapon],
    pub numbers: Numbers,
    /// The most magic there is.
    pub magic: i64,
    /// Does what the quest wants with a find of its own.
    pub find: fn(&mut GameState, What),
}

/// What a quest says to what was in a chest.
#[derive(Clone, Copy, Debug)]
pub struct Spoils {
    pub heart: u16,
    pub coins: u16,
    pub potion: u16,
    /// The sword got sharper, which it does up to so many times.
    pub sharper: u16,
    pub most_edge: i64,
    /// The coins for a weapon after that.
    pub worth: i64,
}

/// A tile that burns.
#[derive(Clone, Copy, Debug)]
pub struct Fuel {
    pub tile: Tile,
    /// Whether the fire spreads to others like it.
    pub spreads: bool,
    /// What is left of it.
    pub ash: Tile,
}

/// A land as weapons see it.
#[derive(Clone, Copy, Debug)]
pub struct Field<'a> {
    pub land: &'a dyn Land,
    /// Tiles that stop walkers but not what flies.
    pub low: &'a [Tile],
    pub water: &'a [Tile],
    /// What water turns into.
    pub ice: Tile,
    pub burns: &'a [Fuel],
    pub dungeon: Option<(usize, &'a Works)>,
}

impl<'a> Field<'a> {
    /// A dungeon as weapons see it.
    #[must_use]
    pub fn of_dungeon(number: usize, works: &'a Works) -> Self {
        Self {
            land: &works.grid,
            low: &works.grid.low,
            water: &works.tiles.water,
            ice: works.tiles.ice,
            burns: &[],
            dungeon: Some((number, works)),
        }
    }

    /// Whether what flies stops at a place.
    #[must_use]
    pub fn stops(&self, state: &GameState, place: TilePlace) -> bool {
        let is_solid = |tile: Tile| {
            matches!(
                self.land.look(tile).ground,
                Ground::Wall | Ground::Stone | Ground::HeavyStone
            )
        };
        let tile = state.land_tile(place);
        tile.is_none_or(|tile| is_solid(tile) && !self.low.contains(&tile))
    }

    /// Whether a place is on the land, which may have no end.
    fn is_inside(&self, (column, row): TilePlace) -> bool {
        let bounds = self.land.bounds();
        bounds.is_none_or(|[columns, rows]| columns.contains(&column) && rows.contains(&row))
    }

    /// Whether something at a place caught fire.
    fn kindle(&self, state: &mut GameState, place: TilePlace) -> bool {
        let Some((_, works)) = self.dungeon else {
            return self.burn(state, place);
        };
        let is_cold = state.land_tile(place) == Some(works.tiles.cold);
        if is_cold {
            dungeon::kindle(state, works, place);
        }
        is_cold
    }

    fn burn(&self, state: &mut GameState, place: TilePlace) -> bool {
        let burning = state.land_tile(place);
        let found = self.burns.iter().find(|fuel| Some(fuel.tile) == burning);
        let Some((fuel, land)) = found.zip(state.current_land()) else {
            return false;
        };
        let mut waiting = vec![place];
        while let Some((column, row)) = waiting.pop() {
            if state.land_tile((column, row)) != burning {
                continue;
            }
            state.set_land_tile(land, (column, row), fuel.ash);
            things::add(state, What::Flame, stage::middle_of((column, row)), RISES);
            if fuel.spreads {
                waiting.extend([
                    (column + 1, row),
                    (column - 1, row),
                    (column, row + 1),
                    (column, row - 1),
                ]);
            }
        }
        stage::play(state, sounds::KINDLED);
        true
    }

    /// Turns the water below something into ice, two tiles wide.
    fn freeze(&self, state: &mut GameState, thing: &Thing) {
        let (x, y) = thing.dot();
        let (column, row) = stage::tile_of((x, y));
        let side = |dot: i64| {
            if dot.rem_euclid(TILE_SIZE) < TILE_SIZE / 2 {
                -1
            } else {
                1
            }
        };
        let beside = if thing.speed.0 == 0 {
            (column + side(x), row)
        } else {
            (column, row + side(y))
        };
        let Some(land) = state.current_land() else {
            return;
        };
        for place in [(column, row), beside] {
            let is_water = state
                .land_tile(place)
                .is_some_and(|tile| self.water.contains(&tile));
            // Nobody walks off the edge of the map.
            if is_water && self.is_inside(place) {
                state.set_land_tile(land, place, self.ice);
            }
        }
    }
}

/// A blow by one of the weapons.
#[derive(Clone, Copy, Debug)]
pub struct Blow {
    pub what: What,
    pub damage: i64,
    pub from: WidePlace,
}

/// How a shot begins.
#[derive(Clone, Copy)]
struct Start {
    /// How far ahead of the hero, in dots.
    ahead: i64,
    speed: i64,
    sound: u64,
}

const fn start_of(what: What) -> Start {
    const BOLT: Start = Start {
        ahead: 10,
        speed: 60,
        sound: sounds::BOLT,
    };
    const FROST: Start = Start {
        ahead: 8,
        speed: 52,
        sound: sounds::FREEZE,
    };
    const QUAKE: Start = Start {
        ahead: 18,
        speed: 0,
        sound: sounds::QUAKE,
    };
    const DISC: Start = Start {
        ahead: 8,
        speed: 56,
        sound: sounds::DISC,
    };
    match what {
        What::Bolt => BOLT,
        What::Frost => FROST,
        What::Quake => QUAKE,
        _ => DISC,
    }
}

/// How far from its middle a shot hits.
const fn reach_of(thing: &Thing) -> i64 {
    const BOLT: i64 = 5;
    const FROST: i64 = 6;
    const DISC: i64 = 7;
    match thing.what {
        What::Bolt => BOLT,
        What::Frost => FROST,
        What::Quake => things::quake_reach(thing.age),
        _ => DISC,
    }
}

/// How what is only to see rises.
const RISES: (i64, i64) = (0, -4);
const RISES_FAST: (i64, i64) = (0, -8);

/// A disc comes back after so many turns.
const DISC_TURNS: i64 = 26;

impl Gear {
    #[must_use]
    pub fn has(&self, state: &GameState, weapon: u8) -> bool {
        state.number(self.numbers.weapons) >> weapon & 1 != 0
    }

    /// The weapon that sends something out, if the hero has it.
    #[must_use]
    pub fn sending(&self, state: &GameState, what: What) -> Option<u8> {
        let weapon = self.weapons.iter().position(|weapon| weapon.what == what)? as u8;
        self.has(state, weapon).then_some(weapon)
    }

    #[must_use]
    pub fn chosen(&self, state: &GameState) -> Option<u8> {
        let chosen = state.number(self.numbers.chosen) as u8;
        self.has(state, chosen).then_some(chosen)
    }

    /// Gives a weapon to the hero, and all magic. Returns what to say.
    pub fn learn(&self, state: &mut GameState, weapon: u8) -> u16 {
        let all = state.number(self.numbers.weapons) | 1 << weapon;
        state.set_number(self.numbers.weapons, all);
        state.set_number(self.numbers.chosen, i64::from(weapon));
        state.set_amount(Amount::Magic, self.magic);
        self.weapons[usize::from(weapon)].found
    }

    /// Gives the hero what was in a chest, and returns what to say. A weapon
    /// that they have makes the sword sharper instead, or is worth coins.
    ///
    /// # Panics
    /// Panics at keys and maps, which a dungeon keeps itself.
    pub fn take(&self, state: &mut GameState, treasure: Treasure, spoils: &Spoils) -> u16 {
        match treasure {
            Treasure::Weapon(weapon) if !self.has(state, weapon) => self.learn(state, weapon),
            Treasure::Weapon(_) => {
                if state.number(self.numbers.edge) < spoils.most_edge {
                    state.add_number(self.numbers.edge, 1);
                    return spoils.sharper;
                }
                stage::earn(state, spoils.worth);
                spoils.coins
            }
            Treasure::Heart => {
                stage::grow(state);
                spoils.heart
            }
            Treasure::Coins(coins) => {
                stage::earn(state, coins);
                spoils.coins
            }
            Treasure::Potion => {
                state.add_number(self.numbers.potions, 1);
                spoils.potion
            }
            Treasure::Key | Treasure::GreatKey | Treasure::Map => {
                unreachable!("the dungeon keeps its keys")
            }
        }
    }

    /// What a blow with the sword takes.
    #[must_use]
    pub fn sword(&self, state: &GameState) -> i64 {
        2 + 2 * state.number(self.numbers.edge)
    }

    /// Lets the hero choose and use what they carry, and moves everything that
    /// flies or lies around. `is_free` says whether the hero's hands are.
    pub fn run(&self, state: &mut GameState, field: &Field<'_>, is_free: bool) {
        /// Magic comes back on its own, one part in so many turns.
        const MAGIC_RETURNS: i64 = 12;
        if stage::turns(state) % MAGIC_RETURNS == 0 && state.amount(Amount::Magic) < self.magic {
            state.add_amount(Amount::Magic, 1);
        }
        if is_free {
            self.choose(state);
        }
        self.drink(state);
        let free = is_free && !stage::is_swinging(state) && state.clock(self.numbers.busy) == 0;
        if free
            && stage::presses(state, stage::USE)
            && let Some(weapon) = self.chosen(state)
        {
            self.use_weapon(state, weapon);
        }
        self.run_things(state, field);
    }

    fn choose(&self, state: &mut GameState) {
        let count = self.weapons.len() as u8;
        for (button, step) in [(stage::NEXT, 1), (stage::BACK, count.saturating_sub(1))] {
            if !stage::presses(state, button) {
                continue;
            }
            let chosen = state.number(self.numbers.chosen) as u8;
            let mut others = (1..count).map(|steps| (chosen + step * steps) % count);
            if let Some(weapon) = others.find(|weapon| self.has(state, *weapon)) {
                state.set_number(self.numbers.chosen, i64::from(weapon));
                stage::play(state, sounds::TICK);
            }
        }
    }

    fn drink(&self, state: &mut GameState) {
        let hearts = state.amount(Amount::MaxHealth);
        let thirsty = state.amount(Amount::Health) < hearts;
        let has_some = state.number(self.numbers.potions) > 0;
        if stage::presses(state, stage::DRINK) && has_some && thirsty {
            state.add_number(self.numbers.potions, -1);
            stage::heal(state, hearts);
            stage::play(state, sounds::FOUND);
            things::add(state, What::Chill, stage::middle(state), RISES_FAST);
        }
    }

    fn use_weapon(&self, state: &mut GameState, weapon: u8) {
        let own = self.weapons[usize::from(weapon)];
        if state.amount(Amount::Magic) < own.cost {
            stage::play(state, sounds::TICK);
            return;
        }
        // There is only one disc.
        let is_out = |(_, thing): &(u64, Thing)| thing.what == What::Disc;
        if own.what == What::Disc && things::all(state).iter().any(is_out) {
            return;
        }
        state.add_amount(Amount::Magic, -own.cost);
        state.set_clock(self.numbers.busy, own.wait);
        let (across, down) = stage::facing(state);
        let (x, y) = stage::middle(state);
        let Start {
            ahead,
            speed,
            sound,
        } = start_of(own.what);
        stage::play(state, sound);
        things::add(
            state,
            own.what,
            (x + across * ahead, y + down * ahead),
            (across * speed, down * speed),
        );
    }

    /// What hits someone of some size at a place just now.
    pub fn blow_at(&self, state: &mut GameState, place: WidePlace, size: i64) -> Option<Blow> {
        for (number, mut thing) in things::all(state) {
            let what = thing.what;
            let Some(weapon) = self.weapons.iter().find(|weapon| weapon.what == what) else {
                continue;
            };
            if !thing.is_near(place, reach_of(&thing) + size) {
                continue;
            }
            let from = thing.dot();
            let leaves = match what {
                What::Bolt => Some(What::Flame),
                What::Frost => Some(What::Chill),
                _ => None,
            };
            if let Some(left) = leaves {
                things::set(state, number, None);
                things::add(state, left, from, (0, 0));
            } else if what == What::Disc {
                thing.age = thing.age.max(DISC_TURNS);
                things::set(state, number, Some(thing));
            }
            return Some(Blow {
                what,
                damage: weapon.damage + state.number(self.numbers.edge),
                from,
            });
        }
        None
    }

    fn run_things(&self, state: &mut GameState, field: &Field<'_>) {
        for (number, mut thing) in things::all(state) {
            thing.age += 1;
            thing.place.0 += thing.speed.0;
            thing.place.1 += thing.speed.1;
            let done = thing.what.lasts().is_some_and(|turns| thing.age > turns);
            let stays = !done && self.run_thing(state, field, &mut thing);
            things::set(state, number, stays.then_some(thing));
        }
    }

    /// False once it is gone.
    fn run_thing(&self, state: &mut GameState, field: &Field<'_>, thing: &mut Thing) -> bool {
        /// When the hammer shakes the walls, and how far.
        const SHAKES_AT: i64 = 6;
        const SHAKES: i64 = 44;
        /// How far ahead the sword is, and how far from it it cuts.
        const SWORD: i64 = 14;
        const CUTS: i64 = 13;
        /// How close a shot hits, and what it takes.
        const HITS: i64 = 9;
        const LIGHT: u8 = 4;
        const HEAVY: u8 = 8;
        /// A find can be picked up once it has landed, from so close.
        const LANDED: i64 = 14;
        const TOUCH: i64 = 13;
        let dot = thing.dot();
        let tile = stage::tile_of(dot);
        let hero = stage::middle(state);
        match thing.what {
            What::Bolt => {
                if field.kindle(state, tile) {
                    return false;
                }
                if field.stops(state, tile) {
                    things::add(state, What::Spark, dot, (0, 0));
                    return false;
                }
            }
            What::Frost => {
                field.freeze(state, thing);
                if field.stops(state, tile) {
                    things::add(state, What::Chill, dot, (0, 0));
                    return false;
                }
            }
            What::Quake if thing.age == SHAKES_AT => {
                if let Some(place) = field.dungeon {
                    dungeon::shake(state, place, dot, SHAKES);
                }
            }
            What::Disc => return run_disc(state, field, thing),
            what if what.hurts_hero() => {
                // A swing cuts what comes from the front.
                let (across, down) = stage::facing(state);
                let front = (hero.0 + across * SWORD, hero.1 + down * SWORD);
                if stage::is_swinging(state) && thing.is_near(front, CUTS) {
                    things::add(state, What::Spark, dot, (0, 0));
                    stage::play(state, sounds::TICK);
                    return false;
                }
                if thing.is_near(hero, HITS) {
                    stage::hurt(state, dot, if what == What::Rock { LIGHT } else { HEAVY });
                    return false;
                }
                if field.stops(state, tile) {
                    things::add(state, What::Spark, dot, (0, 0));
                    return false;
                }
            }
            what if what.is_find() && thing.age > LANDED && thing.is_near(hero, TOUCH) => {
                self.pick_up(state, what);
                return false;
            }
            _ => {}
        }
        true
    }

    fn pick_up(&self, state: &mut GameState, what: What) {
        const RED_COIN: i64 = 5;
        /// So many jars fill up all magic.
        const JARS: i64 = 4;
        let sound = match what {
            What::Coin | What::RedCoin => {
                stage::earn(state, if what == What::Coin { 1 } else { RED_COIN });
                sounds::COIN
            }
            What::Heart => {
                stage::heal(state, stage::HEART);
                sounds::FOUND
            }
            What::Jar => {
                let magic = state.amount(Amount::Magic) + self.magic / JARS;
                state.set_amount(Amount::Magic, magic.min(self.magic));
                sounds::FOUND
            }
            _ => {
                if what == What::BigHeart {
                    stage::grow(state);
                }
                (self.find)(state, what);
                state.set_flag(facts::SAVE, true);
                sounds::WON
            }
        };
        stage::play(state, sound);
    }
}

/// A disc turns around at walls and brings what it finds.
fn run_disc(state: &mut GameState, field: &Field<'_>, thing: &mut Thing) -> bool {
    /// How fast it comes back, and from how close it takes something along.
    const BACK: i64 = 60;
    const TAKES: i64 = 14;
    /// It is caught so close to the hero, but not right after it turned.
    const CAUGHT: i64 = 10;
    const LEAVES: i64 = 4;
    let dot = thing.dot();
    let hero = stage::middle(state);
    if thing.age < DISC_TURNS && field.stops(state, stage::tile_of(dot)) {
        things::add(state, What::Spark, dot, (0, 0));
        thing.age = DISC_TURNS;
    }
    if thing.age >= DISC_TURNS {
        thing.speed = stage::toward(dot, hero, BACK);
    }
    for (number, mut find) in things::all(state) {
        if find.what.is_find() && find.is_near(dot, TAKES) {
            find.place = thing.place;
            things::set(state, number, Some(find));
        }
    }
    thing.age < DISC_TURNS + LEAVES || !thing.is_near(hero, CAUGHT)
}

/// Leaves something behind, now and then.
pub fn drop_prize(state: &mut GameState, place: WidePlace, chance: u64) {
    let low = state.amount(Amount::Health) * 2 < state.amount(Amount::MaxHealth);
    /// Each of twelve is as likely as any other.
    const PRIZES: [Option<What>; 12] = [
        Some(What::Heart),
        Some(What::Heart),
        Some(What::Heart),
        Some(What::Jar),
        Some(What::Jar),
        Some(What::Coin),
        Some(What::Coin),
        Some(What::Coin),
        Some(What::RedCoin),
        None,
        None,
        None,
    ];
    let what = match PRIZES[(chance % PRIZES.len() as u64) as usize] {
        Some(What::Jar) if low => What::Heart,
        Some(what) => what,
        None => return,
    };
    things::add(state, what, place, (0, 0));
}
