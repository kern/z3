//! Takes the answers of rules apart, so that one value at a time can be wrong.

use z3_engine::characters::sprite_state::SpriteInitialProperties;
use z3_engine::characters::*;
use z3_engine::quest::*;

/// An answer made of single values, its leaves.
pub trait Answer: Sized {
    /// Wrong versions are leaked and should be made only once each.
    const STATIC: bool = false;
    fn count(&self) -> usize;
    /// Name and value of a leaf.
    fn leaf(&self, index: usize) -> (String, String);
    /// The same answer with one leaf wrong, in one of several ways.
    fn broken(&self, index: usize, way: usize) -> Option<Self>;
    /// Some answer, for rules that said there was none.
    fn example() -> Self;
}

macro_rules! numbers {
    ($($kind:ty),*) => {$(
        impl Answer for $kind {
            fn count(&self) -> usize { 1 }
            fn leaf(&self, _: usize) -> (String, String) { (String::new(), format!("{self:#x}")) }
            fn broken(&self, _: usize, way: usize) -> Option<Self> {
                let value = match way {
                    0 => self.wrapping_add(1),
                    1 => self.wrapping_sub(1),
                    2 => self ^ 0x10,
                    3 => self ^ 0x40,
                    4 => self ^ 0x08,
                    5 => 0,
                    _ => return None,
                };
                Some(if value == *self { self ^ 0x21 } else { value })
            }
            fn example() -> Self { 1 }
        }
    )*};
}
numbers!(u8, u16, i8, i16, usize);

impl Answer for bool {
    fn count(&self) -> usize {
        1
    }
    fn leaf(&self, _: usize) -> (String, String) {
        (String::new(), self.to_string())
    }
    fn broken(&self, _: usize, way: usize) -> Option<Self> {
        (way == 0).then_some(!self)
    }
    fn example() -> Self {
        true
    }
}

/// Something done to the state, described by what it changed.
impl Answer for () {
    fn count(&self) -> usize {
        0
    }
    fn leaf(&self, _: usize) -> (String, String) {
        unreachable!("no value")
    }
    fn broken(&self, _: usize, _: usize) -> Option<Self> {
        None
    }
    fn example() -> Self {}
}

fn within(name: &str, (inner, value): (String, String)) -> (String, String) {
    let dot = if inner.is_empty() { "" } else { "." };
    (format!("{name}{dot}{inner}"), value)
}

impl<T: Answer> Answer for Option<T> {
    fn count(&self) -> usize {
        1 + self.as_ref().map_or(0, T::count)
    }
    fn leaf(&self, index: usize) -> (String, String) {
        if index == 0 {
            return ("given".into(), self.is_some().to_string());
        }
        within("", self.as_ref().unwrap().leaf(index - 1))
    }
    fn broken(&self, index: usize, way: usize) -> Option<Self> {
        match self {
            None => (way == 0).then(|| Some(T::example())),
            Some(_) if index == 0 => (way == 0).then_some(None),
            Some(value) => value.broken(index - 1, way).map(Some),
        }
    }
    fn example() -> Self {
        Some(T::example())
    }
}

fn find<T: Answer>(items: &[T], mut index: usize) -> (usize, usize) {
    for (position, item) in items.iter().enumerate() {
        if index < item.count() {
            return (position, index);
        }
        index -= item.count();
    }
    unreachable!("leaf out of range")
}

impl<T: Answer + Copy, const N: usize> Answer for [T; N] {
    fn count(&self) -> usize {
        self.iter().map(T::count).sum()
    }
    fn leaf(&self, index: usize) -> (String, String) {
        let (position, inner) = find(self, index);
        within(&position.to_string(), self[position].leaf(inner))
    }
    fn broken(&self, index: usize, way: usize) -> Option<Self> {
        let (position, inner) = find(self, index);
        let mut changed = *self;
        changed[position] = self[position].broken(inner, way)?;
        Some(changed)
    }
    fn example() -> Self {
        [T::example(); N]
    }
}

impl<T: Answer + Copy + 'static> Answer for &'static [T] {
    const STATIC: bool = true;
    fn count(&self) -> usize {
        1 + self.iter().map(T::count).sum::<usize>()
    }
    fn leaf(&self, index: usize) -> (String, String) {
        if index == 0 {
            return ("length".into(), self.len().to_string());
        }
        let (position, inner) = find(self, index - 1);
        within(&position.to_string(), self[position].leaf(inner))
    }
    fn broken(&self, index: usize, way: usize) -> Option<Self> {
        let mut changed = self.to_vec();
        if index == 0 {
            if way > 0 {
                return None;
            }
            if changed.pop().is_none() {
                changed.push(T::example());
            }
        } else {
            let (position, inner) = find(self, index - 1);
            changed[position] = self[position].broken(inner, way)?;
        }
        Some(changed.leak())
    }
    fn example() -> Self {
        vec![T::example()].leak()
    }
}

impl<T: Answer + Copy + 'static, const N: usize> Answer for &'static [T; N] {
    const STATIC: bool = true;
    fn count(&self) -> usize {
        (**self).count()
    }
    fn leaf(&self, index: usize) -> (String, String) {
        (**self).leaf(index)
    }
    fn broken(&self, index: usize, way: usize) -> Option<Self> {
        (**self)
            .broken(index, way)
            .map(|changed| &*Box::leak(Box::new(changed)))
    }
    fn example() -> Self {
        Box::leak(Box::new([T::example(); N]))
    }
}

impl Answer for (u16, u16) {
    fn count(&self) -> usize {
        2
    }
    fn leaf(&self, index: usize) -> (String, String) {
        [self.0, self.1].leaf(index)
    }
    fn broken(&self, index: usize, way: usize) -> Option<Self> {
        [self.0, self.1]
            .broken(index, way)
            .map(|pair| (pair[0], pair[1]))
    }
    fn example() -> Self {
        (1, 1)
    }
}

impl Answer for (usize, u16) {
    fn count(&self) -> usize {
        2
    }
    fn leaf(&self, index: usize) -> (String, String) {
        [self.0, usize::from(self.1)].leaf(index)
    }
    fn broken(&self, index: usize, way: usize) -> Option<Self> {
        [self.0, usize::from(self.1)]
            .broken(index, way)
            .map(|pair| (pair[0], pair[1] as u16))
    }
    fn example() -> Self {
        (1, 1)
    }
}

impl Answer for Vec<PanelTile> {
    fn count(&self) -> usize {
        1 + self.iter().map(PanelTile::count).sum::<usize>()
    }
    fn leaf(&self, index: usize) -> (String, String) {
        if index == 0 {
            return ("length".into(), self.len().to_string());
        }
        let (position, inner) = find(self, index - 1);
        within(&position.to_string(), self[position].leaf(inner))
    }
    fn broken(&self, index: usize, way: usize) -> Option<Self> {
        let mut changed = self.clone();
        if index == 0 {
            return (way == 0 && changed.pop().is_some()).then_some(changed);
        }
        let (position, inner) = find(self, index - 1);
        changed[position] = self[position].broken(inner, way)?;
        Some(changed)
    }
    fn example() -> Self {
        vec![PanelTile::example()]
    }
}

macro_rules! record {
    ($kind:ty { $($field:ident),* } $($example:expr)?) => {
        impl Answer for $kind {
            fn count(&self) -> usize { 0 $(+ Answer::count(&self.$field))* }
            fn leaf(&self, index: usize) -> (String, String) {
                let mut index = index;
                $(
                    if index < Answer::count(&self.$field) {
                        return within(stringify!($field), Answer::leaf(&self.$field, index));
                    }
                    index -= Answer::count(&self.$field);
                )*
                unreachable!("leaf {index} out of range")
            }
            #[allow(unused_assignments)]
            fn broken(&self, index: usize, way: usize) -> Option<Self> {
                let mut index = index;
                $(
                    if index < Answer::count(&self.$field) {
                        let $field = Answer::broken(&self.$field, index, way)?;
                        return Some(Self { $field, ..self.clone() });
                    }
                    index -= Answer::count(&self.$field);
                )*
                None
            }
            fn example() -> Self { Self { $($field: Answer::example()),* } }
        }
    };
}

macro_rules! choice {
    ($kind:ident { $first:ident $(, $other:ident)* }) => {
        impl Answer for $kind {
            fn count(&self) -> usize { 1 }
            fn leaf(&self, _: usize) -> (String, String) { (String::new(), format!("{self:?}")) }
            fn broken(&self, _: usize, way: usize) -> Option<Self> {
                let all = [$kind::$first $(, $kind::$other)*];
                all.into_iter().filter(|other| other != self).nth(way)
            }
            fn example() -> Self { $kind::$first }
        }
    };
}

/// Choices that carry values: any other listed version is a wrong one.
macro_rules! rich_choice {
    ($kind:ident [ $($version:expr),* $(,)? ]) => {
        impl Answer for $kind {
            fn count(&self) -> usize { 1 }
            fn leaf(&self, _: usize) -> (String, String) { (String::new(), format!("{self:?}")) }
            fn broken(&self, _: usize, way: usize) -> Option<Self> {
                [$($version),*].into_iter().filter(|other| other != self).nth(way)
            }
            fn example() -> Self { [$($version),*].into_iter().next().unwrap() }
        }
    };
}

record!(ApparitionPalette {
    source,
    destination
});
record!(ReceiptSound { ambience, song });
record!(OverworldSongs { set, special_area });
record!(OutdoorArrival {
    song,
    animated_tiles
});
record!(ApproachSong {
    song,
    keep_if_playing,
    cleared
});
record!(FollowerArtwork { pack, offset });
record!(OverlayLook {
    veil,
    drift_x,
    drift_y,
    starts_lower
});
record!(BossExit {
    destination,
    sequence
});
record!(ScreenLook {
    backdrop,
    backdrop_on_sub_screen,
    haze
});
record!(HiddenPassage { direction, area });
record!(Destination { x, y });
record!(MapIcon { x, y, look });
record!(DungeonFacts {
    floors,
    name_icon,
    boss_room,
    boss_floor,
    boss_offset
});
record!(SpriteInitialProperties {
    flags2,
    health,
    flags4,
    flags5,
    deflection_bits,
    bump_damage,
    flags,
    flags3,
    cel_flags
});
record!(HiddenFind {
    kind,
    ai_state,
    x_offset,
    ignores_projectiles,
    rise
});
record!(OverlordStart {
    timer,
    indoor_x,
    outdoor_x
});
record!(NewItem {
    picture,
    wide,
    palette
});
record!(MenuTool { owned, icon });
record!(ItemMessage { text, sound });
record!(PanelTile { x, y, tile });
record!(EmberColors { flash, glow });
record!(CharacterRules {
    sword,
    shock,
    shield,
    water,
    victory,
    heart,
    knockback,
    armor_stages,
    huge,
    ignores_hammer,
    deflects_throws,
    bursts_on_contact,
    pushes_when_charged,
    breaks_when_hit,
    acts_while_recoiling,
    swings_wide,
    turns_when_shot,
    hookshot_pulls,
    ignores_magic_block,
    held_by_best_arrows,
    fears_spikes,
    stunned_form,
    fall_pictures,
    outlives_leader,
    shares_boss_fight,
    blocks_the_way,
    animates_death,
    returns_from_dust,
    breaks_when_dropped,
    lifted_while_moving,
    last_outdoor_slot,
    yields_slot
});

choice!(Veil {
    Translucent,
    Behind,
    Unseen
});
choice!(Drift { Half, Quarter, Own });
choice!(BossExitSequence {
    Prize,
    GrandPrize,
    ChangeWorlds,
    FinalBattle
});
choice!(Embers {
    Steady,
    Pulsing,
    Out
});
choice!(Celebration {
    Ordinary,
    Prize,
    GrandPrize
});
choice!(Shock {
    Never,
    Always,
    WeakSwords,
    WhileCharged
});
choice!(ShieldContact {
    Vanishes,
    VanishesLoudly,
    BouncesBack
});
choice!(WaterRule {
    Ordinary,
    CrossesShallows,
    StaysIn,
    StaysInUntilRoused
});
choice!(PowderEffect {
    Damage,
    Transforms,
    TransformsOnce
});
rich_choice!(
    FloorChange[FloorChange::Down, FloorChange::Keep, FloorChange::Set(1), FloorChange::Set(2)]
);
rich_choice!(
    MirroredFollower[MirroredFollower::Same,
    MirroredFollower::Leaves,
    MirroredFollower::LeavesIfSetDown,
    MirroredFollower::Becomes(7),
    MirroredFollower::Becomes(8)]
);
rich_choice!(
    Haze[Haze::None,
    Haze::Rain,
    Haze::Layer,
    Haze::Color([0x21, 0x42, 0x81])]
);
rich_choice!(Overlay[
    Overlay::Shown(0x96),
    Overlay::Shown(0x9f),
    Overlay::Shown(0x9d),
    Overlay::Hidden { ambience: None },
    Overlay::Hidden { ambience: Some(1) },
]);
rich_choice!(
    SwordContact[SwordContact::Ordinary,
    SwordContact::SwingsOnly,
    SwordContact::TailOnly,
    SwordContact::Armored,
    SwordContact::Repels,
    SwordContact::Bumps(Parry::Never),
    SwordContact::Bumps(Parry::WhenFacing),
    SwordContact::Bumps(Parry::Always)]
);
rich_choice!(
    Victory[Victory::HeartContainer,
    Victory::LeaveDungeon,
    Victory::Song(0x1b),
    Victory::Song(0x13)]
);
rich_choice!(
    HeartPlace[HeartPlace::Below(3),
    HeartPlace::Below(19),
    HeartPlace::RoomCenter]
);

impl Answer for ChestGame {
    const STATIC: bool = true;
    fn count(&self) -> usize {
        1 + match self {
            Self::Drawn { prizes, .. } => 1 + prizes.count(),
            Self::OneGrandPrize { prizes } => prizes.count(),
        }
    }
    fn leaf(&self, index: usize) -> (String, String) {
        match self {
            Self::Drawn { .. } if index == 0 => ("kind".into(), "drawn".into()),
            Self::OneGrandPrize { .. } if index == 0 => ("kind".into(), "grand".into()),
            Self::Drawn { first, .. } if index == 1 => within("first", first.leaf(0)),
            Self::Drawn { prizes, .. } => within("prizes", prizes.leaf(index - 2)),
            Self::OneGrandPrize { prizes } => within("prizes", prizes.leaf(index - 1)),
        }
    }
    fn broken(&self, index: usize, way: usize) -> Option<Self> {
        match *self {
            Self::Drawn { prizes, .. } if index == 0 => {
                (way == 0).then_some(Self::OneGrandPrize { prizes })
            }
            Self::OneGrandPrize { prizes } if index == 0 => {
                let prizes = [prizes, prizes, prizes, prizes].concat().leak();
                (way == 0).then_some(Self::Drawn { first: 0, prizes })
            }
            Self::Drawn { first, prizes } if index == 1 => {
                let first = first.broken(0, way)?;
                Some(Self::Drawn { first, prizes })
            }
            Self::Drawn { first, prizes } => {
                let prizes = prizes.broken(index - 2, way)?;
                Some(Self::Drawn { first, prizes })
            }
            Self::OneGrandPrize { prizes } => {
                let prizes = prizes.broken(index - 1, way)?;
                Some(Self::OneGrandPrize { prizes })
            }
        }
    }
    fn example() -> Self {
        Self::OneGrandPrize { prizes: &[1; 8] }
    }
}

macro_rules! layout {
    ($($field:ident),*) => {
        impl Answer for &'static WorldLayout {
            const STATIC: bool = true;
            fn count(&self) -> usize { 0 $(+ self.$field.count())* }
            fn leaf(&self, index: usize) -> (String, String) {
                let mut index = index;
                $(
                    if index < self.$field.count() {
                        return within(stringify!($field), self.$field.leaf(index));
                    }
                    index -= self.$field.count();
                )*
                unreachable!("leaf {index} out of range")
            }
            #[allow(unused_assignments)]
            fn broken(&self, index: usize, way: usize) -> Option<Self> {
                let mut index = index;
                $(
                    if index < self.$field.count() {
                        let $field = self.$field.broken(index, way)?;
                        return Some(Box::leak(Box::new(WorldLayout { $field, ..**self })));
                    }
                    index -= self.$field.count();
                )*
                None
            }
            fn example() -> Self { &WorldLayout::SMALL_SCREENS }
        }
    };
}
layout!(
    heads,
    origin_x,
    origin_y,
    scroll_x,
    scroll_y,
    edge_offsets,
    bombed_entrances,
    sprite_sizes
);
