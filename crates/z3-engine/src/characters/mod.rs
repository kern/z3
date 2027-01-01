//! What the engine has to know about a kind of character.
//!
//! The engine runs fights, tiles and deaths for characters it has never heard
//! of. It asks the quest for a [`CharacterRules`] and never compares a kind
//! with a number of its own, except for the few [`props`] it makes itself.

pub mod bodies;
pub mod cast;
pub mod garnish_state;
pub mod groups;
pub mod overlord_state;
pub mod residents;
pub mod sprite;
pub mod sprite_effects;
pub mod sprite_state;

use crate::game::Game;

/// Kinds the engine creates by itself. A quest draws and runs them like any
/// other character but may not give the numbers another meaning.
pub mod props {
    pub const EXPLOSION: u8 = 0x1c;
    pub const STUCK_ARROW: u8 = 0x1b;
    pub const BOMB: u8 = 0x4a;
    /// Where the mirror can take the hero back.
    pub const PORTAL: u8 = 0x6c;
    pub const FISH: u8 = 0xd2;
    /// First of the things picked up by touch, up to [`LAST_PICKUP`].
    pub const FIRST_PICKUP: u8 = 0xd8;
    pub const HEART: u8 = 0xd8;
    pub const GREEN_RUPEE: u8 = 0xd9;
    pub const SMALL_MAGIC: u8 = 0xdf;
    pub const FAIRY: u8 = 0xe3;
    pub const KEY: u8 = 0xe4;
    pub const BIG_KEY: u8 = 0xe5;
    pub const SHIELD: u8 = 0xe6;
    pub const LAST_PICKUP: u8 = 0xe6;
    pub const HEART_CONTAINER: u8 = 0xea;
    /// A pot, bush, stone or splash.
    pub const SCENERY: u8 = 0xec;
    pub const PLATFORM: u8 = 0xed;
}

/// How a kind of character departs from an ordinary one.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CharacterRules {
    pub sword: SwordContact,
    pub shock: Shock,
    pub shield: ShieldContact,
    pub water: WaterRule,
    pub victory: Victory,
    pub heart: HeartPlace,
    /// Frames of being thrown back by a hit.
    pub knockback: u8,
    /// Stage (field C) at which its armor is gone; until then nothing hurts it.
    pub armor_stages: u8,
    /// Explodes over a wider area, and bombs are drawn in front of it.
    pub huge: bool,
    /// The hammer passes through it.
    pub ignores_hammer: bool,
    /// Things thrown at it bounce off.
    pub deflects_throws: bool,
    /// Bursts when it touches the hero.
    pub bursts_on_contact: bool,
    /// Carries the hero along when it hits while field C is set.
    pub pushes_when_charged: bool,
    /// Breaks apart, to form again, when it is hit.
    pub breaks_when_hit: bool,
    /// Keeps acting while it is thrown back.
    pub acts_while_recoiling: bool,
    /// Swings something wide that also reaches past a parry.
    pub swings_wide: bool,
    /// Turns around when a missile hits it.
    pub turns_when_shot: bool,
    /// The hookshot tears it loose.
    pub hookshot_pulls: bool,
    /// A magic block pushed against it does nothing.
    pub ignores_magic_block: bool,
    /// The strongest arrows hold it for a while.
    pub held_by_best_arrows: bool,
    /// Spikes hurt it more than others.
    pub fears_spikes: bool,
    /// What it becomes when it is stunned.
    pub stunned_form: Option<u8>,
    /// Pictures used while falling down a hole, for those with their own.
    pub fall_pictures: Option<usize>,
    /// Lives on when the leader of the fight dies.
    pub outlives_leader: bool,
    /// One of several bosses: the last one alive leaves the prize.
    pub shares_boss_fight: bool,
    /// Its death opens the way on this screen for good, and its remains stay.
    pub blocks_the_way: bool,
    /// Animates its own death.
    pub animates_death: bool,
    /// Comes back in another form out of a cloud of dust.
    pub returns_from_dust: bool,
    /// Goes up in smoke when it is dropped.
    pub breaks_when_dropped: bool,
    /// Can be lifted while it moves.
    pub lifted_while_moving: bool,
    /// Last slot it may take when it appears outdoors.
    pub last_outdoor_slot: usize,
    /// Gives up its slot to newcomers while field C is set.
    pub yields_slot: bool,
}

impl CharacterRules {
    pub const ORDINARY: Self = Self {
        sword: SwordContact::Ordinary,
        shock: Shock::Never,
        shield: ShieldContact::Vanishes,
        water: WaterRule::Ordinary,
        victory: Victory::HeartContainer,
        heart: HeartPlace::Below(3),
        knockback: 15,
        armor_stages: 0,
        huge: false,
        ignores_hammer: false,
        deflects_throws: false,
        bursts_on_contact: false,
        pushes_when_charged: false,
        breaks_when_hit: false,
        acts_while_recoiling: false,
        swings_wide: false,
        turns_when_shot: false,
        hookshot_pulls: false,
        ignores_magic_block: false,
        held_by_best_arrows: false,
        fears_spikes: false,
        stunned_form: None,
        fall_pictures: None,
        outlives_leader: false,
        shares_boss_fight: false,
        blocks_the_way: false,
        animates_death: false,
        returns_from_dust: false,
        breaks_when_dropped: false,
        lifted_while_moving: false,
        last_outdoor_slot: 13,
        yields_slot: false,
    };
}

impl Default for CharacterRules {
    fn default() -> Self {
        Self::ORDINARY
    }
}

/// What the hero's sword does to a character besides damage.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SwordContact {
    Ordinary,
    /// Only a first swing counts, not a sword held out.
    SwingsOnly,
    /// Hard all over except at the tail, where field A is set.
    TailOnly,
    /// Hard until its armor is gone, then throws the hero back.
    Armored,
    /// Throws the hero back.
    Repels,
    /// Pushes both apart. Some also turn the blow aside.
    Bumps(Parry),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Parry {
    Never,
    WhenFacing,
    Always,
}

/// When touching a character with the sword shocks the hero.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Shock {
    Never,
    Always,
    /// Unless the sword is of the best kind.
    WeakSwords,
    /// While its main timer runs.
    WhileCharged,
}

/// What happens to a missile stopped by the hero's shield.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ShieldContact {
    Vanishes,
    VanishesLoudly,
    BouncesBack,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WaterRule {
    Ordinary,
    /// Shallow water is no obstacle.
    CrossesShallows,
    /// Cannot leave the water.
    StaysIn,
    /// Cannot leave the water while field E is clear.
    StaysInUntilRoused,
}

/// What ends the fight once a boss has exploded.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Victory {
    HeartContainer,
    Song(u8),
    LeaveDungeon,
}

/// Where a boss leaves its heart container.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HeartPlace {
    /// So many pixels below the boss.
    Below(u16),
    RoomCenter,
}

/// How far a quest took over the start of a death.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DeathStart {
    /// Not at all.
    Ordinary,
    /// Completely.
    Handled,
    /// Except for silencing the fight.
    Silences,
    /// Except for silencing the fight and closing the menu.
    EndsBossFight,
}

/// What magic powder does to a character.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PowderEffect {
    Damage,
    Transforms,
    TransformsOnce,
}

/// Something found under a pot, bush or stone.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HiddenFind {
    /// Kind of character, or zero for nothing.
    pub kind: u8,
    pub ai_state: u8,
    pub x_offset: u8,
    pub ignores_projectiles: u8,
    pub rise: u8,
}

/// How an unseen object that spawns characters starts out.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct OverlordStart {
    pub timer: u8,
    /// Pixels to the right of its place in the room's list.
    pub indoor_x: i8,
    /// Pixels to the right of its place in the screen's list.
    pub outdoor_x: i8,
}

impl Game<'_> {
    #[must_use]
    pub fn character_rules(&self, slot: usize) -> CharacterRules {
        self.quest().character_rules(self.sprite(slot).kind())
    }
    /// Whether the hero keeps the usual shape in the second world.
    #[must_use]
    pub fn hero_keeps_shape(&self) -> bool {
        self.quest().hero_keeps_shape(self.memory())
    }
    /// Whether nothing can hurt this character yet.
    #[must_use]
    pub fn is_armored(&self, slot: usize) -> bool {
        self.sprite(slot).scratch_c() < self.character_rules(slot).armor_stages
    }
}
