//! What each kind of room object is. The data of a room has three lists of
//! kinds: what stretches, what has one size, and the single things.

/// What gets longer with the size that the room gives it. Names end in `Down` for
/// those that go down and not across.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Stretched {
    Unknown,
    Nothing,
    Ceiling,
    NorthWall,
    LowNorthWall,
    WallColumns,
    WallPit,
    SlopesUp,
    SlopesDown,
    LowSlopesUp,
    LowSlopesDown,
    Steps,
    ThinRail,
    LongRail,
    PitEdge,
    UpperRail,
    LowerRail,
    Carpet,
    CarpetTrim,
    CaneRail,
    Curtains,
    Statues,
    Columns,
    WallDecor,
    Chairs,
    WallColumnTops,
    Waterfall,
    WaterfallTop,
    FloorTiles,
    WallTorches,
    Bar,
    Shelves,
    CannonHoles,
    WideRail,
    Blocks,
    CeilingDown,
    WestWall,
    LowWestWall,
    WestWallColumns,
    PitDown,
    ThinRailDown,
    LongRailDown,
    EdgeDown,
    LeftRail,
    RightRail,
    CarpetDown,
    CarpetTrimDown,
    CurtainsDown,
    ColumnsDown,
    WallDecorDown,
    WallColumnTopsDown,
    CaneRailDown,
    WallTorchesDown,
    WallPicturesDown,
    CannonHolesDown,
    WideRailDown,
    BlocksDown,
    JumpEdgeDown,
    StripDown,
    PotsDown,
    PegsDown,
    CeilingNorthWest,
    CeilingSouthWest,
    CeilingNorthEast,
    CeilingSouthEast,
    Hole,
    JumpEdge,
    Pillars,
    Pots,
    Pegs,
    WideCeiling,
    ChestPedestal,
    EdgeMask,
    FloorOfFront,
    FloorOfBack,
    Floor,
    MovingWallRight,
    MovingWallLeft,
    Pool,
    ShallowPool,
    ChestPlatform,
    Table,
    SpikeBlocks,
}

/// What has one size.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Solid {
    Unknown,
    Block,
    LowCorner,
    LowBendAcross,
    LowBendDown,
    Small,
    Statue,
    StarSwitch,
    LitTorch,
    Bed,
    Dresser,
    Painting,
    Pew,
    StairsUp,
    StairsDown,
    LayerStairs,
    DryStairs,
    WetStairs,
    WetLadder,
    DryLadder,
    WaterGate,
    DoorStairsUp,
    DoorStairsDown,
    LowDoorStairsUp,
    LowDoorStairsDown,
    ByTheQuest,
    Opening,
}

/// The single things.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Single {
    Unknown,
    WaterFace,
    Waterfall,
    LongWaterfall,
    CaneBlock,
    CaneNode,
    PrisonCell,
    Small,
    MoneyFloor,
    Wide,
    IceShell,
    Peg,
    CellLock,
    Chest,
    StepsUp,
    StepsDown,
    WetStairs,
    StairsUpNorth,
    StairsDownNorth,
    StairsUpSouth,
    StairsDownSouth,
    LowStairsUpNorth,
    LowStairsDownNorth,
    LowStairsUpSouth,
    LowStairsDownSouth,
    LampLight,
    Stone,
    LargeStone,
    ByTheQuest,
    Pot,
    HeavyStone,
    BigChest,
    OpenBigChest,
    SunkenStairs,
    PipeMouth,
    WidePipeMouth,
    BombFloor,
    Block,
    LongShelf,
    WindowWall,
    Forge,
    Trough,
    Plate,
    WarpDoor,
    Arch,
    CrackedWall,
    WindowLight,
    FloorLight,
    TurtleShell,
    PitEverywhere,
    RulersDoor,
    Emblem,
    Slime,
}

/// A table with the shape of each kind, out of a list of the kinds of each shape.
const fn table<S: Copy, const N: usize>(unknown: S, shapes: &[(S, &[u8])]) -> [S; N] {
    let mut table = [unknown; N];
    let mut next = 0;
    while next < shapes.len() {
        let (shape, kinds) = shapes[next];
        let mut at = 0;
        while at < kinds.len() {
            table[kinds[at] as usize] = shape;
            at += 1;
        }
        next += 1;
    }
    table
}

const STRETCHED: [Stretched; 0x100] = {
    use Stretched::*;
    table(
        Unknown,
        &[
            (Ceiling, &[0x00, 0xb8, 0xb9]),
            (NorthWall, &[0x01, 0x02, 0xb6, 0xb7]),
            (LowNorthWall, &[0x03, 0x04]),
            (WallColumns, &[0x05, 0x06]),
            (WallPit, &[0x07, 0x08, 0x53]),
            (SlopesUp, &[0x09, 0x0c, 0x0d, 0x10, 0x11, 0x14]),
            (SlopesDown, &[0x0a, 0x0b, 0x0e, 0x0f, 0x12, 0x13]),
            (LowSlopesUp, &[0x15, 0x18, 0x19, 0x1c, 0x1d, 0x20]),
            (LowSlopesDown, &[0x16, 0x17, 0x1a, 0x1b, 0x1e, 0x1f]),
            (Steps, &[0x21]),
            (ThinRail, &[0x22]),
            (LongRail, &[0x5f]),
            (
                PitEdge,
                &[
                    0x23, 0x24, 0x25, 0x26, 0x27, 0x28, 0x29, 0x2a, 0x2b, 0x2c, 0x2d, 0x2e, 0x3f,
                    0x40, 0x41, 0x42, 0x43, 0x44, 0x45, 0x46, 0xb3, 0xb4,
                ],
            ),
            (UpperRail, &[0x2f]),
            (LowerRail, &[0x30]),
            (
                Nothing,
                &[
                    0x31, 0x32, 0x35, 0x54, 0x57, 0x58, 0x59, 0x5a, 0x6e, 0x6f, 0x72, 0x7e, 0x97,
                    0x98, 0x99, 0x9a, 0x9b, 0x9c, 0x9d, 0x9e, 0x9f, 0xad, 0xae, 0xaf, 0xbe, 0xbf,
                ],
            ),
            (Carpet, &[0x33, 0xb2, 0xba]),
            (CarpetTrim, &[0x34]),
            (CaneRail, &[0x50]),
            (Curtains, &[0x36, 0x37]),
            (Statues, &[0x38]),
            (Columns, &[0x39, 0x3d]),
            (WallDecor, &[0x3a, 0x3b]),
            (Chairs, &[0x3c]),
            (WallColumnTops, &[0x3e, 0x4b]),
            (Waterfall, &[0x47]),
            (WaterfallTop, &[0x48]),
            (FloorTiles, &[0x49, 0x4a]),
            (WallTorches, &[0x55, 0x56]),
            (Bar, &[0x4c]),
            (Shelves, &[0x4d, 0x4e, 0x4f]),
            (CannonHoles, &[0x51, 0x52, 0x5b, 0x5c]),
            (WideRail, &[0x5d]),
            (Blocks, &[0x5e, 0xbb]),
            (CeilingDown, &[0x60, 0x92, 0x93]),
            (WestWall, &[0x61, 0x62, 0x90, 0x91]),
            (LowWestWall, &[0x63, 0x64]),
            (WestWallColumns, &[0x65, 0x66]),
            (PitDown, &[0x67, 0x68, 0x7d]),
            (ThinRailDown, &[0x69]),
            (LongRailDown, &[0x8a]),
            (EdgeDown, &[0x6a, 0x6b, 0x79, 0x7a, 0x8d, 0x8e]),
            (LeftRail, &[0x6c]),
            (RightRail, &[0x6d]),
            (CarpetDown, &[0x70, 0x94]),
            (CarpetTrimDown, &[0x71]),
            (CurtainsDown, &[0x73, 0x74]),
            (ColumnsDown, &[0x75, 0x87]),
            (WallDecorDown, &[0x76, 0x77]),
            (WallColumnTopsDown, &[0x78, 0x7b]),
            (CaneRailDown, &[0x7c]),
            (WallTorchesDown, &[0x7f, 0x80]),
            (WallPicturesDown, &[0x81, 0x82, 0x83, 0x84]),
            (CannonHolesDown, &[0x85, 0x86]),
            (WideRailDown, &[0x88]),
            (BlocksDown, &[0x89]),
            (JumpEdgeDown, &[0x8b, 0x8c]),
            (StripDown, &[0x8f]),
            (PotsDown, &[0x95]),
            (PegsDown, &[0x96]),
            (CeilingNorthWest, &[0xa0, 0xa5, 0xa9]),
            (CeilingSouthWest, &[0xa1, 0xa6, 0xaa]),
            (CeilingNorthEast, &[0xa2, 0xa7, 0xab]),
            (CeilingSouthEast, &[0xa3, 0xa8, 0xac]),
            (Hole, &[0xa4]),
            (JumpEdge, &[0xb0, 0xb1]),
            (Pillars, &[0xb5]),
            (Pots, &[0xbc]),
            (Pegs, &[0xbd]),
            (WideCeiling, &[0xc0, 0xc2]),
            (ChestPedestal, &[0xc1]),
            (EdgeMask, &[0xc3, 0xd7]),
            (FloorOfFront, &[0xc4]),
            (FloorOfBack, &[0xdb]),
            (
                Floor,
                &[
                    0xc5, 0xc6, 0xc7, 0xc8, 0xc9, 0xca, 0xd1, 0xd2, 0xd9, 0xdf, 0xe0, 0xe1, 0xe2,
                    0xe3, 0xe4, 0xe5, 0xe6, 0xe7, 0xe8,
                ],
            ),
            (MovingWallRight, &[0xcd]),
            (MovingWallLeft, &[0xce]),
            (Pool, &[0xd8]),
            (ShallowPool, &[0xda]),
            (ChestPlatform, &[0xdc]),
            (Table, &[0xdd]),
            (SpikeBlocks, &[0xde]),
        ],
    )
};

const SOLID: [Solid; 0x40] = {
    use Solid::*;
    table(
        Unknown,
        &[
            (Block, &[0, 1, 2, 3, 4, 5, 6, 7, 0x1c, 0x24, 0x25, 0x29]),
            (LowCorner, &[0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f]),
            (LowBendAcross, &[0x10, 0x11, 0x12, 0x13]),
            (LowBendDown, &[0x14, 0x15, 0x16, 0x17]),
            (Small, &[0x18, 0x19, 0x1a, 0x1b, 0x1e, 0x27, 0x2b, 0x34]),
            (Statue, &[0x1d, 0x21, 0x26]),
            (StarSwitch, &[0x1f]),
            (LitTorch, &[0x20]),
            (Bed, &[0x22, 0x28]),
            (Dresser, &[0x23]),
            (Painting, &[0x2a]),
            (Pew, &[0x2c, 0x3e]),
            (StairsUp, &[0x2d]),
            (StairsDown, &[0x2e, 0x2f]),
            (LayerStairs, &[0x31]),
            (DryStairs, &[0x32]),
            (WetStairs, &[0x33]),
            (WetLadder, &[0x35]),
            (DryLadder, &[0x36]),
            (WaterGate, &[0x37]),
            (DoorStairsUp, &[0x38]),
            (DoorStairsDown, &[0x39]),
            (LowDoorStairsUp, &[0x3a]),
            (LowDoorStairsDown, &[0x3b]),
            (ByTheQuest, &[0x3c]),
            (Opening, &[0x3f]),
        ],
    )
};

const SINGLE: [Single; 0x80] = {
    use Single::*;
    table(
        Unknown,
        &[
            (WaterFace, &[0x00]),
            (Waterfall, &[0x01]),
            (LongWaterfall, &[0x02]),
            (CaneBlock, &[0x03, 0x0e]),
            (
                CaneNode,
                &[0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0f],
            ),
            (PrisonCell, &[0x0d, 0x17]),
            (
                Small,
                &[
                    0x10, 0x11, 0x13, 0x1a, 0x22, 0x23, 0x24, 0x25, 0x3e, 0x3f, 0x40, 0x41, 0x42,
                    0x43, 0x44, 0x45, 0x46, 0x49, 0x4a, 0x4f, 0x50, 0x51, 0x52, 0x53, 0x56, 0x57,
                    0x58, 0x59, 0x5e, 0x5f, 0x63, 0x64, 0x65, 0x75, 0x7c, 0x7d, 0x7e,
                ],
            ),
            (MoneyFloor, &[0x12]),
            (Wide, &[0x14, 0x4e, 0x67, 0x68, 0x6c, 0x6d, 0x79]),
            (IceShell, &[0x15]),
            (Peg, &[0x16]),
            (CellLock, &[0x18]),
            (Chest, &[0x19]),
            (StepsUp, &[0x1b]),
            (StepsDown, &[0x1c]),
            (WetStairs, &[0x1d]),
            (StairsUpNorth, &[0x1e]),
            (StairsDownNorth, &[0x1f]),
            (StairsUpSouth, &[0x20]),
            (StairsDownSouth, &[0x21]),
            (LowStairsUpNorth, &[0x26]),
            (LowStairsDownNorth, &[0x27]),
            (LowStairsUpSouth, &[0x28]),
            (LowStairsDownSouth, &[0x29]),
            (LampLight, &[0x2a]),
            (Stone, &[0x2b]),
            (LargeStone, &[0x2c]),
            (ByTheQuest, &[0x2d, 0x2e, 0x54]),
            (Pot, &[0x2f]),
            (HeavyStone, &[0x30]),
            (BigChest, &[0x31]),
            (OpenBigChest, &[0x32]),
            (SunkenStairs, &[0x33]),
            (PipeMouth, &[0x3a, 0x3b]),
            (WidePipeMouth, &[0x3c, 0x3d, 0x5c]),
            (BombFloor, &[0x47]),
            (Block, &[0x48, 0x66, 0x6b, 0x7a]),
            (LongShelf, &[0x4b, 0x76, 0x77]),
            (WindowWall, &[0x4c]),
            (Forge, &[0x4d, 0x5d]),
            (Trough, &[0x55, 0x5b]),
            (Plate, &[0x5a]),
            (WarpDoor, &[0x60, 0x61]),
            (Arch, &[0x62]),
            (CrackedWall, &[0x69, 0x6a, 0x6e, 0x6f]),
            (WindowLight, &[0x70]),
            (FloorLight, &[0x71]),
            (TurtleShell, &[0x72]),
            (PitEverywhere, &[0x73]),
            (RulersDoor, &[0x74]),
            (Emblem, &[0x78]),
            (Slime, &[0x7b]),
        ],
    )
};

impl Stretched {
    pub(super) const fn of(kind: u8) -> Self {
        STRETCHED[kind as usize]
    }
}

impl Solid {
    pub(super) const fn of(kind: u8) -> Self {
        SOLID[kind as usize]
    }
}

impl Single {
    pub(super) const fn of(kind: u8) -> Self {
        SINGLE[kind as usize]
    }
}

/// Where the data of a room has the tiles of what does not come with its own.
pub(super) mod tiles {
    pub const PIT: usize = 0xe0;
    pub const NOTHING: usize = 0x1e0;
    pub const WATER: usize = 0x110;
    pub const BOMB_FLOOR: usize = 0x220;
    pub const MOVING_WALL: usize = 0x3d8;
    pub const CHEST_ON_PEDESTAL: usize = 0x590;
    pub const HOLE: usize = 0x5aa;
    pub const BELOW_BOMB_FLOOR: usize = 0x5ba;
    pub const HOLE_EDGES: usize = 0x63c;
    pub const HOLE_SIDES: usize = 0x648;
    pub const MOVING_WALL_RIGHT: usize = 0x72a;
    pub const MOVING_WALL_LEFT: usize = 0x75a;
    pub const CHAIRS: usize = 0x8ca;
    pub const CHEST_PLATFORM: usize = 0xab4;
    pub const PILLAR: usize = 0xb16;
    pub const STATUE: usize = 0xe26;
    pub const PUSHED_BLOCK: usize = 0xe52;
    pub const LARGE_STONE: [usize; 4] = [0xe62, 0xe6a, 0xe72, 0xe7a];
    pub const DARK_POT: usize = 0xe92;
    pub const TORCH: usize = 0xec2;
    pub const LIT_TORCH: usize = 0xeca;
    pub const STAIRS_UP: usize = 0x1088;
    pub const STAIRS_DOWN: usize = 0x10a8;
    pub const WET_STAIRS: usize = 0x10c8;
    pub const LADDER: usize = 0x1108;
    pub const DOOR_STAIRS_UP: usize = 0x1148;
    pub const DOOR_STAIRS_DOWN: usize = 0x1160;
    pub const LOW_DOOR_STAIRS_UP: usize = 0x1178;
    pub const LOW_DOOR_STAIRS_DOWN: usize = 0x1190;
    pub const OPEN_WATER_GATE: usize = 0x13e8;
    pub const WATER_INLET: usize = 0x1438;
    pub const PRISON_CELL: usize = 0x1488;
    pub const CELL_LOCK: usize = 0x1494;
    /// What is left of things that were cut.
    pub const CUT: [usize; 4] = [0x7ea, 0x80a, 0x80a, 0x82a];
    /// A block that was pushed and stays there.
    pub const STUCK_BLOCK: [u16; 4] = [0x922, 0x932, 0x923, 0x933];
    /// What is below things that were lifted.
    pub const SWITCH_BELOW: [u16; 4] = [0xd0b, 0xd1b, 0x4d0b, 0x4d1b];
    pub const STAIRS_BELOW: usize = 0x5ba;
    pub const OPEN_CURTAIN: usize = 0x78a;
    pub const LARGE_EXIT: usize = 0x2656;
    pub const CAVE_EXIT: usize = 0x26f6;
    pub const BURST_WALL: usize = 0x31ea;
    pub const CHEST: usize = 0x149c;
    pub const OPEN_CHEST: usize = 0x14a4;
    pub const BIG_CHEST: usize = 0x14ac;
    pub const OPEN_BIG_CHEST: usize = 0x14c4;
    /// Water that streams out of a wall, when it gets longer and when it is as wide as
    /// it gets.
    pub const WATER_STREAM: usize = 0x1664;
    pub const WATER_STREAM_WIDE: usize = 0x168c;
    pub const WATER_STREAM_LAST: usize = 0x16b4;
    pub const WATERFALL: usize = 0x162c;
    pub const MONEY: usize = 0x1dd6;
    pub const ICE_SHELL: usize = 0x1dfa;
    pub const WINDOW_WALL: usize = 0x1f92;
    pub const ARCH: usize = 0x20f6;
    pub const ARCH_TRIM: usize = 0x22da;
    pub const WINDOW_LIGHT: [usize; 2] = [0x2376, 0x2396];
    /// Twice the place on the front layer of each light of a lamp, and its tiles.
    pub const LAMP_LIGHTS: [(u16, usize); 4] = [
        (0x514, 0x16dc),
        (0x554, 0x17f6),
        (0x1514, 0x1914),
        (0x1554, 0x1a2a),
    ];
}
