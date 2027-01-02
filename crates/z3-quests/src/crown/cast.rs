//! Everyone on the isle and below it: who they are, how strong, and what they do.

use z3_engine::characters::bodies::Gait;
use z3_engine::game_state::GameState;
use z3_engine::overworld::land::WidePlace;
use z3_kit::adventure::Adventure;
use z3_kit::bestiary;
use z3_kit::cast::{Act, Cast, Kind, person};
use z3_kit::dungeon::{fact as kept, fall};
use z3_kit::partner::Partner;
use z3_kit::things::{self, What};

use super::dungeon::DUNGEONS;
use super::hero::GEAR;
use super::{fact, talk, words};

const KINDS: &[Kind] = &[
    bestiary::SPITTER,
    bestiary::BOAR,
    bestiary::SKELETON,
    bestiary::MUMMY,
    bestiary::GUARD,
    bestiary::BEETLE,
    bestiary::HOPPER,
    bestiary::BAT,
    bestiary::FIREBAT,
    bestiary::PENGUIN,
    bestiary::TRAP,
    bestiary::LOOSE_TILE,
    bestiary::WIZARD,
    bestiary::WARDEN,
    bestiary::CAPTAIN,
    bestiary::MOTH,
    bestiary::EYE,
    bestiary::BEAST,
    bestiary::KING,
    person(ELDER, "elder", Act::Talk(&talk::ELDER)),
    person(SMITH, "smith", Act::Talk(&talk::SMITH)),
    person(MERCHANT, "merchant", Act::Talk(&talk::MERCHANT)),
    person(VILLAGER, "villager", Act::Talk(&talk::VILLAGER)),
    person(HOODED, "hooded", Act::Talk(&talk::HOODED)),
    person(WANDERER, "villager", Act::Talk(&talk::WANDERER)),
    person(STRAY, "penguin", Act::Join(&PIP, words::PIP)),
];

/// The letters of the village, which no plan of a dungeon has.
pub const ELDER: u8 = b'1';
pub const SMITH: u8 = b'2';
pub const MERCHANT: u8 = b'3';
pub const VILLAGER: u8 = b'4';
pub const HOODED: u8 = b'5';
pub const WANDERER: u8 = b'6';
pub const STRAY: u8 = b'7';

/// A penguin far from home, in colors of its own.
pub static PIP: Partner = Partner::new(("penguin", 2), &Gait::LOOKS_LEFT, fact::PIP);

pub static CAST: Cast = Cast::armed(KINDS, &GEAR, Some(&DUNGEONS));

/// A ruler fell, and leaves what the story needs.
pub fn on_ruler_fallen(state: &mut GameState, ruler: &Kind, place: WidePlace) {
    if ruler.pictures == "king" {
        state.set_flag(fact::KING_FELL, true);
        return;
    }
    let Some((dungeon, works)) = DUNGEONS.current(state) else {
        return;
    };
    if ruler.pictures == "beast" {
        Adventure::say_next(state, words::BEAST_FELL);
        // The way on is a door, and there is nothing to leave by.
        state.set_flag(kept::fell(dungeon), true);
        let heart = CAST.floor_near(state, place);
        things::add(state, What::BigHeart, heart, (0, 0));
        return;
    }
    let finds = [What::BigHeart, What::Shard];
    fall(state, &CAST, (dungeon, works), place, &finds);
}
