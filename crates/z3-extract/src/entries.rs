//! The pictures of each character: in which sheets they are, which parts of
//! those belong to them, and which colors they have.

/// Which parts of a sheet belong to someone: a row of 16 letters for each row of
/// tiles. `x` has the usual colors, and a digit others.
pub type Parts = &'static str;

#[derive(Clone, Copy, Debug)]
pub struct Entry {
    pub name: &'static str,
    pub seen: Seen,
    /// The sheets that are used together: four at most.
    pub sheets: [Option<Parts>; 4],
    /// The number of the colors, if they are not those in the character's flags.
    pub colors: Option<u8>,
}

/// A set of sheets and one of colors.
pub type Sets = (usize, usize);

#[derive(Clone, Copy, Debug)]
pub enum Seen {
    Light(Sets),
    Dark(Sets),
    Both(Sets, Sets),
    Rooms(Sets),
    /// Only on one sheet.
    Sheet(Sets),
}

pub static ENTRIES: [Entry; 232] = [
    Entry {
        name: "00 - Raven",
        seen: Seen::Both((4, 3), (23, 13)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
....XXXXXX......
....XXXXXX......
................
................",
            ),
        ],
        colors: None,
    },
    Entry {
        name: "01 - Vulture",
        seen: Seen::Light((8, 4)),
        sheets: [
            None,
            None,
            Some(
                "\
XXXXXXXX........
XXXXXXXX........
................
................",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "04 - PullSwitch",
        seen: Seen::Rooms((6, 29)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
..............XX
..............XX
..............XX
..............XX",
            ),
        ],
        colors: None,
    },
    Entry {
        name: "07 - PullSwitch2",
        seen: Seen::Rooms((4, 0)),
        sheets: [
            None,
            None,
            Some(
                "\
................
................
..XXXX..........
..XXXX..........",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "08 - Octorok",
        seen: Seen::Both((11, 3), (22, 10)),
        sheets: [
            None,
            None,
            Some(
                "\
XXXXXX..........
XXXXXX..........
XXXX.....XXX....
XXXX....XXXXX...",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "09 - Moldorm",
        seen: Seen::Rooms((12, 6)),
        sheets: [
            None,
            None,
            Some(
                "\
5555555555666666
5555555555666666
5555555566666666
5555555566666666",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "0b - Chicken",
        seen: Seen::Both((6, 1), (21, 16)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
................
................
..........XXXX..
..........XXXX..",
            ),
        ],
        colors: None,
    },
    Entry {
        name: "0d - Buzzblob",
        seen: Seen::Light((7, 6)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
..........XXXXXX
..........XXXXXX
XXXXXX..........
XXXX............",
            ),
        ],
        colors: None,
    },
    Entry {
        name: "0e - SnapDragon",
        seen: Seen::Light((19, 14)),
        sheets: [
            Some(
                "\
................
................
........XXXX....
........XXXXXXXX",
            ),
            None,
            Some(
                "\
............XXXX
............XXXX
..........XXXXXX
..........XXXXXX",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "0f - Octoballon",
        seen: Seen::Light((4, 3)),
        sheets: [
            None,
            None,
            Some(
                "\
......XX....XX..
......XX....XX..
............XX..
.............X..",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "11 - Hinox",
        seen: Seen::Dark((19, 14)),
        sheets: [
            Some(
                "\
33333333....3333
33333333....3333
333333......3333
333333..........",
            ),
            None,
            None,
            None,
        ],
        colors: None,
    },
    Entry {
        name: "12 - Moblin",
        seen: Seen::Light((19, 14)),
        sheets: [
            None,
            None,
            Some(
                "\
XXXXXXXXXXXX....
XXXXXXXXXXXX....
XXXXXXXXXX......
XXXXXXXXXX......",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "13 - MiniHelmasaur",
        seen: Seen::Rooms((12, 26)),
        sheets: [
            None,
            Some(
                "\
..............XX
............X.XX
....XXXXXXXXXXXX
....XXXXXXXXXXXX",
            ),
            None,
            None,
        ],
        colors: None,
    },
    Entry {
        name: "15 - Antifairy",
        seen: Seen::Rooms((8, 10)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
................
................
.1.1............
................",
            ),
        ],
        colors: None,
    },
    Entry {
        name: "16 - Elder",
        seen: Seen::Rooms((16, 28)),
        sheets: [
            None,
            None,
            Some(
                "\
................
................
XXXXXX..........
XXXXXX..........",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "17 - Hoarder",
        seen: Seen::Light((4, 3)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
................
................
......XXXX......
......XXXX......",
            ),
        ],
        colors: None,
    },
    Entry {
        name: "18 - MiniMoldorm",
        seen: Seen::Rooms((19, 13)),
        sheets: [
            None,
            Some(
                "\
.............X..
.............X..
XXXX............
XXXX............",
            ),
            None,
            None,
        ],
        colors: None,
    },
    Entry {
        name: "19 - Poe",
        seen: Seen::Both((3, 2), (21, 16)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
................
................
......XX........
......XX........",
            ),
        ],
        colors: None,
    },
    Entry {
        name: "1a - Smithy",
        seen: Seen::Rooms((5, 30)),
        sheets: [
            None,
            Some(
                "\
XXXXXX..........
XXXXXX..........
XXXXXX..........
XXXXXX..........",
            ),
            None,
            None,
        ],
        colors: None,
    },
    Entry {
        name: "1a - Smithy",
        seen: Seen::Light((29, 0)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
........XX......
........XX......
................
................",
            ),
        ],
        colors: None,
    },
    Entry {
        name: "1c - Statue",
        seen: Seen::Rooms((17, 10)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
XXX.............
XX..............
................
................",
            ),
        ],
        colors: None,
    },
    Entry {
        name: "1e - CrystalSwitch",
        seen: Seen::Rooms((8, 15)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
................
................
....11..........
....11..........",
            ),
        ],
        colors: None,
    },
    Entry {
        name: "1f - SickKid",
        seen: Seen::Rooms((13, 21)),
        sheets: [
            Some(
                "\
..........6666XX
..........6666XX
.......X......XX
.......X......XX",
            ),
            None,
            None,
            None,
        ],
        colors: None,
    },
    Entry {
        name: "20 - Sluggula",
        seen: Seen::Rooms((29, 17)),
        sheets: [
            None,
            None,
            Some(
                "\
XXXXXX..........
XXXXXX..........
xx........xxxxxx
xx........xxxxxx",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "21 - PushSwitch",
        seen: Seen::Rooms((17, 10)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
..........xxxx..
..........xxxx..
..........xx....
..........xx....",
            ),
        ],
        colors: None,
    },
    Entry {
        name: "22 - Ropa",
        seen: Seen::Light((19, 14)),
        sheets: [
            Some(
                "\
........xxxx....
........xxxx....
......xx........
......xx........",
            ),
            None,
            None,
            None,
        ],
        colors: None,
    },
    Entry {
        name: "23 - RedBari",
        seen: Seen::Rooms((8, 15)),
        sheets: [
            Some(
                "\
................
................
xxxx..xx........
xxxx..xx........",
            ),
            None,
            None,
            None,
        ],
        colors: None,
    },
    Entry {
        name: "25 - TalkingTree (S27)",
        seen: Seen::Dark((19, 16)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
................
................
........xx......
........xx......",
            ),
        ],
        colors: None,
    },
    Entry {
        name: "25 - TalkingTree (S21)",
        seen: Seen::Dark((21, 16)),
        sheets: [
            Some(
                "\
................
................
........xx......
........xx......",
            ),
            None,
            None,
            None,
        ],
        colors: None,
    },
    Entry {
        name: "26 - HardhatBeetle",
        seen: Seen::Rooms((19, 13)),
        sheets: [
            None,
            Some(
                "\
xxxxxxxxxxxxx...
xxxxxxxxxxxx....
................
................",
            ),
            None,
            None,
        ],
        colors: None,
    },
    Entry {
        name: "27 - Deadrock",
        seen: Seen::Light((16, 9)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
..xxxxxx........
..xxxxxx........
..xxxx..........
..xxxx..........",
            ),
        ],
        colors: None,
    },
    Entry {
        name: "28 - DarkWorldHintNpc",
        seen: Seen::Rooms((5, 7)),
        sheets: [
            None,
            Some(
                "\
..........55....
..........55....
..............55
..............55",
            ),
            None,
            None,
        ],
        colors: None,
    },
    Entry {
        name: "28 - DarkWorldHintNpc",
        seen: Seen::Rooms((5, 7)),
        sheets: [
            Some(
                "\
................
................
....55..........
....55..........",
            ),
            None,
            None,
            None,
        ],
        colors: None,
    },
    Entry {
        name: "28 - DarkWorldHintNpc",
        seen: Seen::Rooms((5, 7)),
        sheets: [
            Some(
                "\
....44..........
....44..........
................
................",
            ),
            None,
            None,
            None,
        ],
        colors: None,
    },
    Entry {
        name: "28 - DarkWorldHintNpc",
        seen: Seen::Rooms((7, 7)),
        sheets: [
            Some(
                "\
..............55
..............55
..............55
..............55",
            ),
            None,
            None,
            None,
        ],
        colors: None,
    },
    Entry {
        name: "28 - DarkWorldHintNpc",
        seen: Seen::Rooms((5, 28)),
        sheets: [
            None,
            Some(
                "\
................
................
..........5555..
..........5555..",
            ),
            None,
            None,
        ],
        colors: None,
    },
    Entry {
        name: "29 - Human/Woman",
        seen: Seen::Rooms((15, 35)),
        sheets: [
            Some(
                "\
............xxxx
............xxxx
................
................",
            ),
            None,
            None,
            Some(
                "\
..........xxxxxx
..........xxxxxx
................
................",
            ),
        ],
        colors: None,
    },
    Entry {
        name: "29 - Human/Thief",
        seen: Seen::Rooms((40, 7)),
        sheets: [
            Some(
                "\
xxxxxxxx..xx..xx
xxxxxxxx..xx..xx
xxxxxx......xx..
xxxxxx......xx..",
            ),
            None,
            None,
            None,
        ],
        colors: Some(7),
    },
    Entry {
        name: "29 - Human/Elder",
        seen: Seen::Rooms((15, 35)),
        sheets: [
            None,
            None,
            Some(
                "\
....xxxxxx......
....xxxxxx......
..xx............
..xx............",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "2a - SweepingLady",
        seen: Seen::Light((6, 1)),
        sheets: [
            None,
            None,
            Some(
                "\
..........xxxxxx
..........xxxxxx
................
................",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "2b - Hobo",
        seen: Seen::Light((12, 8)),
        sheets: [
            None,
            None,
            Some(
                "\
........xxxx....
........xxxx....
......xxxxxxx...
......xxxxxxx...",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "2c - LumberJacks",
        seen: Seen::Light((26, 6)),
        sheets: [
            Some(
                "\
..............xx
..............xx
................
................",
            ),
            None,
            Some(
                "\
................
................
....xxxxxx......
....xxxxxx....44",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "2e - FluteKid - LW",
        seen: Seen::Light((15, 1)),
        sheets: [
            None,
            None,
            Some(
                "\
................
................
........xxxx...x
........xxxx..xx",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "2e - FluteKid - DW",
        seen: Seen::Dark((17, 11)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
........xxxx00..
........xxxx00..
......xxxx..00..
......xxxx..00..",
            ),
        ],
        colors: Some(3),
    },
    Entry {
        name: "2f - MazeGameLady",
        seen: Seen::Light((6, 1)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
xxxx............
xxxx............
xxxxxxxxxx......
xxxxxxxxxx......",
            ),
        ],
        colors: None,
    },
    Entry {
        name: "30 - MazeGameGuy",
        seen: Seen::Light((6, 1)),
        sheets: [
            Some(
                "\
xxxx............
xxxx............
xx..............
xx..............",
            ),
            None,
            None,
            None,
        ],
        colors: None,
    },
    Entry {
        name: "31 - FortuneTeller",
        seen: Seen::Rooms((5, 30)),
        sheets: [
            Some(
                "\
..........xxxx..
..........xxxx..
..........x.x...
................",
            ),
            Some(
                "\
................
................
......xxxx......
......xxxx......",
            ),
            None,
            None,
        ],
        colors: None,
    },
    Entry {
        name: "32 - QuarrelBros",
        seen: Seen::Rooms((15, 2)),
        sheets: [
            Some(
                "\
....XX..XXXX....
....XX..XXXX....
................
................",
            ),
            None,
            None,
            None,
        ],
        colors: None,
    },
    Entry {
        name: "34 - YoungSnitchLady",
        seen: Seen::Light((6, 1)),
        sheets: [
            Some(
                "\
................
................
....xxxxxx......
....xxxxxx......",
            ),
            None,
            None,
            Some(
                "\
..xx............
..xx............
....xxxxxx......
....xxxxxx......",
            ),
        ],
        colors: None,
    },
    Entry {
        name: "35 - InnKeeper",
        seen: Seen::Rooms((15, 5)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
....xxxxxxxxxxxx
....xxxxxxxxxxxx
..............xx
..............xx",
            ),
        ],
        colors: None,
    },
    Entry {
        name: "36 - Witch",
        seen: Seen::Light((13, 6)),
        sheets: [
            None,
            None,
            Some(
                "\
xxxxxx11........
xxxxxx11........
..............xx
..............xx",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "39 - Locksmith",
        seen: Seen::Light((10, 0)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
................
................
..........xxxx..
..........xxxx..",
            ),
        ],
        colors: None,
    },
    Entry {
        name: "3a - MagicBat",
        seen: Seen::Rooms((9, 32)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
................
................
..........xxxx..
..........xxxx.x",
            ),
        ],
        colors: None,
    },
    Entry {
        name: "3b - TreeTop",
        seen: Seen::Light((26, 6)),
        sheets: [
            Some(
                "\
xxxxxxxxxx......
xxxxxxxxxx......
xxxxxxxxxxxx....
xxxxxxxxxxxx....",
            ),
            None,
            None,
            None,
        ],
        colors: Some(0),
    },
    Entry {
        name: "3c - TroughBoy",
        seen: Seen::Light((6, 1)),
        sheets: [
            None,
            None,
            Some(
                "\
4444............
4444............
55........55....
55........55....",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "3d - OldSnitchLady",
        seen: Seen::Light((6, 1)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
xxxx............
xxxx............
xxxxxxxxxx......
xxxxxxxxxx......",
            ),
        ],
        colors: None,
    },
    Entry {
        name: "3e - RockCrab",
        seen: Seen::Light((10, 0)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
................
................
......xxxx......
......xxxx......",
            ),
        ],
        colors: Some(0),
    },
    Entry {
        name: "3e - RockCrab (S16)",
        seen: Seen::Light((33, 0)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
................
................
......xxxx......
......xxxx......",
            ),
        ],
        colors: Some(0),
    },
    Entry {
        name: "3f - PalaceGuard",
        seen: Seen::Light((2, 1)),
        sheets: [
            Some(
                "\
xx..............
xx..............
......xxxxx.....
......xxxxx.....",
            ),
            None,
            None,
            None,
        ],
        colors: Some(4),
    },
    Entry {
        name: "3f - PalaceGuard",
        seen: Seen::Light((2, 1)),
        sheets: [
            None,
            Some(
                "\
xxxxxxxx......xx
xxxxxxxx......xx
....xx..........
....xx..........",
            ),
            None,
            None,
        ],
        colors: None,
    },
    Entry {
        name: "40 - ElectricBarrier",
        seen: Seen::Light((2, 1)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
..........xxxx..
..........xxxx..
......xxxx......
......xxxx......",
            ),
        ],
        colors: None,
    },
    Entry {
        name: "41 - Soldier",
        seen: Seen::Rooms((3, 0)),
        sheets: [
            None,
            Some(
                "\
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx",
            ),
            None,
            None,
        ],
        colors: None,
    },
    Entry {
        name: "41 - Soldier (DW)",
        seen: Seen::Rooms((36, 37)),
        sheets: [
            None,
            Some(
                "\
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx",
            ),
            Some(
                "\
................
................
......xxxxxxxxx.
......xxxxxxxxx.",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "44 - Warrior",
        seen: Seen::Rooms((33, 38)),
        sheets: [
            Some(
                "\
xxxxxx..........
xxxxxx..........
................
................",
            ),
            None,
            None,
            None,
        ],
        colors: None,
    },
    Entry {
        name: "47 - GrassArcher",
        seen: Seen::Light((4, 3)),
        sheets: [
            Some(
                "\
..xxxxxxxxxxxxxx
..xxxxxxxxxxxxxx
11xxxx..........
11xxxx..........",
            ),
            None,
            None,
            None,
        ],
        colors: None,
    },
    Entry {
        name: "4a - RedBombKnight",
        seen: Seen::Light((1, 3)),
        sheets: [
            Some(
                "\
xxxxxxxxxxxxxxx.
xxxxxxxxxxxxxxx.
..xx........xxxx
..xx........xxx.",
            ),
            None,
            None,
            None,
        ],
        colors: None,
    },
    Entry {
        name: "4b - GreenKnifeGuard",
        seen: Seen::Light((2, 1)),
        sheets: [
            None,
            None,
            Some(
                "\
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xx....xxxxxxxxxx
xx....xxxxxxxxxx",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "4c - Geldman",
        seen: Seen::Light((8, 4)),
        sheets: [
            None,
            None,
            Some(
                "\
................
................
xxxxxxxx........
xxxxxxxxx.......",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "4d - Toppo",
        seen: Seen::Light((4, 3)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
xxxx............
xxxx............
................
................",
            ),
        ],
        colors: None,
    },
    Entry {
        name: "4e - Popo",
        seen: Seen::Rooms((8, 11)),
        sheets: [
            None,
            Some(
                "\
xxxx............
xxxx............
................
................",
            ),
            None,
            None,
        ],
        colors: None,
    },
    Entry {
        name: "51 - ArmosStatue",
        seen: Seen::Light((5, 7)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
xx..............
xx..............
xx..............
xx..............",
            ),
        ],
        colors: Some(5),
    },
    Entry {
        name: "52 - ZoraKing",
        seen: Seen::Light((14, 8)),
        sheets: [
            None,
            None,
            Some(
                "\
........2222....
........2222....
........2.......
................",
            ),
            Some(
                "\
xxxx2222........
xxxx2222........
xxxx2222..xx....
xxxx2222..xx....",
            ),
        ],
        colors: None,
    },
    Entry {
        name: "53 - ArmosKnight",
        seen: Seen::Rooms((9, 11)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
xxxxxxxxxx......
xxxxxxxxxx......
xxxxxx..........
xxxxxx..........",
            ),
        ],
        colors: None,
    },
    Entry {
        name: "54 - Lanmolas",
        seen: Seen::Rooms((11, 4)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx",
            ),
        ],
        colors: None,
    },
    Entry {
        name: "55 - FireBallZora",
        seen: Seen::Both((4, 3), (22, 10)),
        sheets: [
            None,
            None,
            Some(
                "\
........2222....
........2222....
....xxxx2.......
....xxxx........",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "56 - WalkingZora",
        seen: Seen::Light((14, 8)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
........xxxxxxxx
........xxxxxxxx
........xx..xxxx
........xx..xxxx",
            ),
        ],
        colors: None,
    },
    Entry {
        name: "57 - HyliaObstacle",
        seen: Seen::Light((8, 4)),
        sheets: [
            None,
            None,
            Some(
                "\
..............xx
..............xx
..............xx
..............xx",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "58 - Crab",
        seen: Seen::Light((4, 3)),
        sheets: [
            None,
            None,
            Some(
                "\
..............xx
..............xx
..............xx
..............xx",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "59 - LostWoodsBird",
        seen: Seen::Light((12, 1)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
................
................
...xxxx.........
...xxxx.........",
            ),
        ],
        colors: None,
    },
    Entry {
        name: "5a - LostWoodsSquirrel",
        seen: Seen::Light((12, 1)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
.....xx.........
.....xx.........
.xx.............
.xx.............",
            ),
        ],
        colors: None,
    },
    Entry {
        name: "5b - Spark",
        seen: Seen::Rooms((17, 10)),
        sheets: [
            Some(
                "\
................
................
........xx......
........xx......",
            ),
            None,
            None,
            None,
        ],
        colors: Some(2),
    },
    Entry {
        name: "5d - Roller",
        seen: Seen::Rooms((30, 24)),
        sheets: [
            None,
            None,
            Some(
                "\
........xxx.....
........xxx.....
................
................",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "5f - Roller",
        seen: Seen::Rooms((30, 24)),
        sheets: [
            None,
            None,
            Some(
                "\
..............xx
..............xx
..............xx
................",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "61 - Beamos",
        seen: Seen::Rooms((10, 9)),
        sheets: [
            None,
            Some(
                "\
........xx555...
........xx551...
........xx......
........xx......",
            ),
            None,
            None,
        ],
        colors: None,
    },
    Entry {
        name: "62 - MasterSword",
        seen: Seen::Light((12, 1)),
        sheets: [
            None,
            None,
            Some(
                "\
xxxxxxxx........
xxxxxxxx........
xxxxxx..........
xxxxxx..........",
            ),
            Some(
                "\
...xx...........
...xx...........
x......xx.......
x......xx.......",
            ),
        ],
        colors: None,
    },
    Entry {
        name: "63 - DebirandoPit",
        seen: Seen::Rooms((10, 9)),
        sheets: [
            Some(
                "\
..xxxx..........
..xxxx..........
..xx....xxxx....
..xx....xxxx....",
            ),
            None,
            None,
            None,
        ],
        colors: None,
    },
    Entry {
        name: "64 - Debirando",
        seen: Seen::Rooms((10, 9)),
        sheets: [
            Some(
                "\
xx..............
xx..............
xx..............
xx..............",
            ),
            None,
            None,
            None,
        ],
        colors: Some(3),
    },
    Entry {
        name: "65 - ArcherGame",
        seen: Seen::Rooms((5, 30)),
        sheets: [
            Some(
                "\
..xxxxxxxx......
..xxxxxxxx......
..xxxxxxxx.x....
xxxxxxxxxxxx....",
            ),
            None,
            None,
            None,
        ],
        colors: Some(4),
    },
    Entry {
        name: "66 - Cannon",
        seen: Seen::Rooms((10, 9)),
        sheets: [
            Some(
                "\
..........xxxxxx
..........xxxxxx
....44........xx
....44........xx",
            ),
            None,
            None,
            None,
        ],
        colors: None,
    },
    Entry {
        name: "6a - MorningStar",
        seen: Seen::Rooms((4, 1)),
        sheets: [
            Some(
                "\
xxxxxxxxxxxxxxx.
xxxxxxxxxxxxxxx.
..xx......xxxxxx
..xx......xxxxxx",
            ),
            Some(
                "\
......xxxxxxx.xO
......xxxxxxx.xO
xxxxxxxxxxx.....
xxxxxxxxxxx.....",
            ),
            None,
            None,
        ],
        colors: None,
    },
    Entry {
        name: "6b - CannonTrooper",
        seen: Seen::Rooms((4, 1)),
        sheets: [
            Some(
                "\
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxx.",
            ),
            None,
            None,
            None,
        ],
        colors: None,
    },
    Entry {
        name: "6d - Rat",
        seen: Seen::Rooms((1, 1)),
        sheets: [
            None,
            None,
            Some(
                "\
......xxxxxxxxxx
......xxxxxxxxxx
..xx............
..xx............",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "6d - Rat (DW)",
        seen: Seen::Rooms((33, 35)),
        sheets: [
            None,
            None,
            Some(
                "\
......xxxxxxxxxx
......xxxxxxxxxx
xxxx............
xxxx............",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "6e - Rope",
        seen: Seen::Rooms((1, 1)),
        sheets: [
            None,
            None,
            Some(
                "\
................
................
....xxxxxxxx....
....xxxxxxxx....",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "6e - Rope (DW)",
        seen: Seen::Rooms((33, 35)),
        sheets: [
            None,
            None,
            Some(
                "\
................
................
....xxxxxxxx....
....xxxxxxxx....",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "6f - Keese",
        seen: Seen::Rooms((1, 1)),
        sheets: [
            None,
            None,
            Some(
                "\
xxxxxx..........
xxxxxx..........
................
................",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "6f - Keese (DW)",
        seen: Seen::Rooms((33, 35)),
        sheets: [
            None,
            None,
            Some(
                "\
xxxxxx..........
xxxxxx..........
................
................",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "70 - KingHelmasaurFireball",
        seen: Seen::Rooms((21, 16)),
        sheets: [
            None,
            None,
            Some(
                "\
................
................
............xx..
............xx..",
            ),
            Some(
                "\
..........xxxx..
..........xxxx.x
................
................",
            ),
        ],
        colors: None,
    },
    Entry {
        name: "71 - Leever",
        seen: Seen::Rooms((10, 9)),
        sheets: [
            Some(
                "\
......xxxx......
......xxxx......
......xxx.......
......xxx.......",
            ),
            None,
            None,
            None,
        ],
        colors: None,
    },
    Entry {
        name: "72 - FairyPond",
        seen: Seen::Rooms((7, 7)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
........xxxxxxxx
........xxxxxxxx
................
................",
            ),
        ],
        colors: None,
    },
    Entry {
        name: "72 - FairyPond",
        seen: Seen::Rooms((7, 34)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
................
................
.........xxxxxxx
.........xxxxxxx",
            ),
        ],
        colors: None,
    },
    Entry {
        name: "73 - UncleAndPriest",
        seen: Seen::Rooms((6, 29)),
        sheets: [
            Some(
                "\
OOOOOOxxxxxxxxxx
OOOOOOxxxxxxxxxx
xxxxxxxxxxxx0000
xxxxxxxxxxxx0000",
            ),
            None,
            None,
            None,
        ],
        colors: Some(4),
    },
    Entry {
        name: "73 - UncleAndPriest",
        seen: Seen::Rooms((13, 21)),
        sheets: [
            Some(
                "\
xxxxxxxxxx......
xxxxxxxxxx......
xxxxxxx.xxxxxx..
xxxxxxx.xxxxxx..",
            ),
            None,
            None,
            None,
        ],
        colors: Some(4),
    },
    Entry {
        name: "74 - RunningMan",
        seen: Seen::Light((6, 1)),
        sheets: [
            Some(
                "\
................
................
..........xxxxxx
..........xxxxxx",
            ),
            None,
            None,
            Some(
                "\
..........xxxxxx
..........xxxxxx
..............xx
..............xx",
            ),
        ],
        colors: None,
    },
    Entry {
        name: "75 - BottleVendor",
        seen: Seen::Light((6, 1)),
        sheets: [
            None,
            None,
            Some(
                "\
........xx......
........xx......
..xx........xx..
..xx........xx..",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "78 - MrsSahasrahla",
        seen: Seen::Rooms((5, 2)),
        sheets: [
            Some(
                "\
................
................
........xx......
........xx......",
            ),
            None,
            Some(
                "\
..............xx
..............xx
................
................",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "7a - Agahnim",
        seen: Seen::Rooms((24, 27)),
        sheets: [
            Some(
                "\
............xxxx
............xxxx
............xxxx
............xxxx",
            ),
            Some(
                "\
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx",
            ),
            Some(
                "\
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx",
            ),
            Some(
                "\
xxxxxx..xxxx...x
xxxxxx..xxxx..xx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx",
            ),
        ],
        colors: Some(6),
    },
    Entry {
        name: "7b - AgahnimBalls",
        seen: Seen::Rooms((24, 27)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
......xx....xxx.
......xx....xx..
................
................",
            ),
        ],
        colors: Some(2),
    },
    Entry {
        name: "7c - StalfosHead",
        seen: Seen::Rooms((8, 11)),
        sheets: [
            Some(
                "\
xxxxxx..........
xxxxxx..........
................
................",
            ),
            None,
            None,
            None,
        ],
        colors: None,
    },
    Entry {
        name: "7d - BigSpikeBlock",
        seen: Seen::Rooms((12, 16)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
....xx..........
....xx..........
................
................",
            ),
        ],
        colors: None,
    },
    Entry {
        name: "7e - FireBlade",
        seen: Seen::Rooms((17, 10)),
        sheets: [
            Some(
                "\
................
................
........xx......
........xx......",
            ),
            None,
            None,
            None,
        ],
        colors: None,
    },
    Entry {
        name: "81 - WaterBug",
        seen: Seen::Rooms((17, 10)),
        sheets: [
            None,
            None,
            Some(
                "\
xxxxxx..........
xxxxxx..........
................
................",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "83 - GreenEyegore",
        seen: Seen::Rooms((10, 9)),
        sheets: [
            None,
            None,
            Some(
                "\
..........xxxxxx
..........xxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxx..",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "83 - GreenEyegore",
        seen: Seen::Rooms((8, 39)),
        sheets: [
            None,
            Some(
                "\
....xxxx......xx
....xxxx......xx
..xxxxxx..xxxxxx
..xxxxxx..xxxxxx",
            ),
            None,
            None,
        ],
        colors: None,
    },
    Entry {
        name: "85 - YellowStalfos",
        seen: Seen::Rooms((25, 15)),
        sheets: [
            Some(
                "\
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
....xx....xxxxxx
....xx....xxxxxx",
            ),
            None,
            None,
            None,
        ],
        colors: None,
    },
    Entry {
        name: "86 - Kodongo",
        seen: Seen::Rooms((25, 6)),
        sheets: [
            None,
            None,
            Some(
                "\
............xx..
............xx..
xxxxxxxxxxxxxx..
xxxxxxxxxxxxxx..",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "88 - Mothula",
        seen: Seen::Rooms((26, 14)),
        sheets: [
            None,
            None,
            Some(
                "\
xxxxxxxxxx.xxxxx
xxxxxxxxxx.xxxxx
xxxxxxxxxx..xxxx
xxxxxxxxxx..xxxx",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "89 - MothulaRing",
        seen: Seen::Rooms((26, 14)),
        sheets: [
            None,
            None,
            Some(
                "\
..........x.....
..........x.....
..........xx....
..........xx....",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "8a - SpikeBlock",
        seen: Seen::Rooms((8, 15)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
................
................
......xx........
......xx........",
            ),
        ],
        colors: None,
    },
    Entry {
        name: "8b - Gibdo",
        seen: Seen::Rooms((19, 13)),
        sheets: [
            None,
            None,
            Some(
                "\
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxx..........
xxxxxx..........",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "8c - Arrghus",
        seen: Seen::Rooms((20, 8)),
        sheets: [
            None,
            None,
            Some(
                "\
xxxxxxxxxx......
xxxxxxxxxx......
xxxxxxxxxx......
xxxxxxxxxx......",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "8e - TerrorPin",
        seen: Seen::Rooms((25, 15)),
        sheets: [
            None,
            None,
            Some(
                "\
..........xx..xx
..........xx..xx
..............xx
..............xx",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "8f - Blob",
        seen: Seen::Rooms((17, 8)),
        sheets: [
            None,
            Some(
                "\
xxxxxx..........
xxxxxx..........
x...............
x...............",
            ),
            None,
            None,
        ],
        colors: None,
    },
    Entry {
        name: "90 - WallMaster",
        seen: Seen::Rooms((19, 13)),
        sheets: [
            None,
            None,
            Some(
                "\
................
................
......xxxxxxxxxx
......xxxxxxxxxx",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "91 - StalfosKnight",
        seen: Seen::Rooms((28, 19)),
        sheets: [
            None,
            Some(
                "\
......xxxxxxxx..
......xxxxxxxx..
.xxxxxxxxxx.....
.xxxxxxxxxx.....",
            ),
            None,
            None,
        ],
        colors: None,
    },
    Entry {
        name: "92 - HelmasaurKing",
        seen: Seen::Rooms((21, 16)),
        sheets: [
            None,
            None,
            Some(
                "\
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxx66
xxxxxxxxxxxxxx66",
            ),
            Some(
                "\
6666666666xxxxxx
6666666666xxxxxx
6666xxOOOOOOOOOO
6666xxOOOOOOOOOO",
            ),
        ],
        colors: Some(5),
    },
    Entry {
        name: "93 - Bumper",
        seen: Seen::Rooms((12, 26)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
................
................
............xx..
............xx..",
            ),
        ],
        colors: None,
    },
    Entry {
        name: "94 - Pirogusu",
        seen: Seen::Rooms((17, 10)),
        sheets: [
            None,
            None,
            Some(
                "\
.......x....xxxx
.......x....xxxx
..........xxxxxx
..........xxxxxx",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "95 - LaserEye",
        seen: Seen::Rooms((29, 17)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
......xxxx......
..2...xxxx......
................
...2............",
            ),
        ],
        colors: None,
    },
    Entry {
        name: "99 - Pengator",
        seen: Seen::Rooms((28, 19)),
        sheets: [
            None,
            None,
            Some(
                "\
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxx..........
xxxxxx..........",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "9a - Kyameron",
        seen: Seen::Rooms((17, 10)),
        sheets: [
            None,
            None,
            Some(
                "\
......x.xxxx....
......x.xxxx....
xxxxxxxxxx......
xxxxxxxxxx......",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "9b - Wizzrobe",
        seen: Seen::Rooms((29, 17)),
        sheets: [
            None,
            None,
            Some(
                "\
......xxxxxxxxxx
......xxxxxxxxxx
....xx..........
..xxxx..........",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "9b - Wizzrobe (DW)",
        seen: Seen::Rooms((36, 37)),
        sheets: [
            None,
            None,
            Some(
                "\
......xxxxxxxxxx
......xxxxxxxxxx
....xx..........
..xxxx..........",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "9c - Babasu",
        seen: Seen::Rooms((17, 10)),
        sheets: [
            None,
            Some(
                "\
..............xx
..............xx
...........xxxxx
...........xxxxx",
            ),
            None,
            None,
        ],
        colors: Some(1),
    },
    Entry {
        name: "9e - HauntedGroveOstrich",
        seen: Seen::Light((15, 1)),
        sheets: [
            None,
            None,
            Some(
                "\
xxxxxx..........
xxxxxx..........
xxxxxx..........
xxxxxx..........",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "9f - HauntedGroveRabbit",
        seen: Seen::Light((15, 1)),
        sheets: [
            None,
            None,
            Some(
                "\
........xxxxxx..
........xxxxxx..
......xx........
......xx........",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "A0 - HauntedGroveBird",
        seen: Seen::Light((15, 1)),
        sheets: [
            None,
            None,
            Some(
                "\
......xx......xx
......xx......xx
............xxx.
............xx..",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "A1 - Freezor",
        seen: Seen::Rooms((28, 19)),
        sheets: [
            None,
            None,
            Some(
                "\
................
................
......xxxxxxxxxx
......xxxxxxxxxx",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "A2 - Kholdstare",
        seen: Seen::Rooms((22, 20)),
        sheets: [
            None,
            None,
            Some(
                "\
xxxxxxxx....xx..
xxxxxxxx....xx..
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "A4 - FallingIce",
        seen: Seen::Rooms((22, 20)),
        sheets: [
            None,
            None,
            Some(
                "\
........xxxx..xx
........xxxx..xx
................
................",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "A5 - Zazak",
        seen: Seen::Rooms((27, 23)),
        sheets: [
            None,
            None,
            Some(
                "\
xxxxxxxxxx......
xxxxxxxxxx......
xxxxxxxxxx......
xxxxxxxxxx......",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "A8 - GreenZirro",
        seen: Seen::Light((19, 14)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
xxxxxxxx........
xxxxxxxx........
xxxxxxxx........
xxxxxxxx.......7",
            ),
        ],
        colors: None,
    },
    Entry {
        name: "AA - Pikit",
        seen: Seen::Light((19, 14)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
........xxxxxxxx
........xxxxxxxx
..........xxxxx.
..........xxxxx.",
            ),
        ],
        colors: None,
    },
    Entry {
        name: "AD - OldMan",
        seen: Seen::Rooms((1, 7)),
        sheets: [
            None,
            None,
            Some(
                "\
................
................
............xxxx
............xxxx",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "B4 - PurpleChest",
        seen: Seen::Light((21, 16)),
        sheets: [
            Some(
                "\
................
................
..............xx
..............xx",
            ),
            None,
            None,
            Some(
                "\
................
................
..............xx
..............xx",
            ),
        ],
        colors: None,
    },
    Entry {
        name: "B5 - BombShop",
        seen: Seen::Rooms((5, 31)),
        sheets: [
            None,
            Some(
                "\
........xx..xxxx
........xx..xx44
................
................",
            ),
            None,
            None,
        ],
        colors: Some(1),
    },
    Entry {
        name: "B6 - Kiki",
        seen: Seen::Light((23, 13)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
..........xxx.xx
..........xxxxxx
............xxxx
............xxxx",
            ),
        ],
        colors: None,
    },
    Entry {
        name: "B9 - BullyAndPinkBall",
        seen: Seen::Dark((20, 12)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
....xx..........
....xx..........
xxxx............
xxxx............",
            ),
        ],
        colors: Some(6),
    },
    Entry {
        name: "B9 - BullyAndPinkBall",
        seen: Seen::Dark((20, 12)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
xxxx............
xxxx............
................
................",
            ),
        ],
        colors: None,
    },
    Entry {
        name: "BB - Shopkeeper",
        seen: Seen::Rooms((5, 7)),
        sheets: [
            Some(
                "\
xxxx............
xxxx............
xxxx............
xxxx............",
            ),
            None,
            None,
            None,
        ],
        colors: Some(5),
    },
    Entry {
        name: "BB - Shopkeeper",
        seen: Seen::Rooms((5, 7)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
11..22......4422
11..22......4422
........22......
........22......",
            ),
        ],
        colors: None,
    },
    Entry {
        name: "BB - Shopkeeper",
        seen: Seen::Rooms((15, 31)),
        sheets: [
            None,
            Some(
                "\
......xx........
......xx........
................
................",
            ),
            None,
            None,
        ],
        colors: Some(6),
    },
    Entry {
        name: "BB - Shopkeeper",
        seen: Seen::Rooms((40, 5)),
        sheets: [
            Some(
                "\
xxxxxxxx..xx..xx
xxxxxxxx..xx..xx
xxxxxx......xx..
xxxxxx......xx..",
            ),
            None,
            None,
            None,
        ],
        colors: Some(6),
    },
    Entry {
        name: "BB - Shopkeeper",
        seen: Seen::Rooms((15, 5)),
        sheets: [
            Some(
                "\
xxxx............
xxxx............
xx..............
xx..............",
            ),
            None,
            None,
            None,
        ],
        colors: Some(6),
    },
    Entry {
        name: "BB - Shopkeeper",
        seen: Seen::Rooms((42, 32)),
        sheets: [
            Some(
                "\
xxxxxxxx..xx..xx
xxxxxxxx..xx..xx
xxxxxx..........
xxxxxx..........",
            ),
            None,
            None,
            None,
        ],
        colors: Some(6),
    },
    Entry {
        name: "BC - Drunkard",
        seen: Seen::Rooms((15, 5)),
        sheets: [
            Some(
                "\
......xx........
......xx........
..xx............
..xx............",
            ),
            None,
            Some(
                "\
................
................
..............xx
................",
            ),
            None,
        ],
        colors: Some(4),
    },
    Entry {
        name: "BD - Viterous",
        seen: Seen::Rooms((22, 18)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
xxxxxxxxxxxx....
xxxxxxxxxxxx....
xxxxxxxxxxxx....
xxxxxxxxxxxx....",
            ),
        ],
        colors: None,
    },
    Entry {
        name: "BF - ViterousLightning",
        seen: Seen::Rooms((22, 18)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
............xxxx
............xxxx
............xxxx
............xxxx",
            ),
        ],
        colors: None,
    },
    Entry {
        name: "C0 - Catfish",
        seen: Seen::Light((22, 10)),
        sheets: [
            None,
            None,
            Some(
                "\
......xxxxxxxxx.
......xxxxxxxxx.
........x...xxx.
.............xx.",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "C1 - CutsceneAgahnim",
        seen: Seen::Rooms((18, 12)),
        sheets: [
            Some(
                "\
xxxxxx..........
xxxxxx..........
xxxxxxxx........
xxxxxxx.........",
            ),
            None,
            Some(
                "\
xxxx............
xxxx............
xxxx............
xxxx............",
            ),
            Some(
                "\
..............2.
...............x
............xxxx
............xxxx",
            ),
        ],
        colors: Some(5),
    },
    Entry {
        name: "C3 - Gibo",
        seen: Seen::Rooms((27, 23)),
        sheets: [
            None,
            None,
            Some(
                "\
..........xxxxxx
..........xxxxxx
..........xxxxxx
..........xxxxxx",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "C7 - Pokey",
        seen: Seen::Rooms((30, 24)),
        sheets: [
            None,
            None,
            Some(
                "\
xxxx............
xxxx............
xxxx............
xxxx............",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "C8 - BigFairy",
        seen: Seen::Rooms((7, 7)),
        sheets: [
            None,
            None,
            Some(
                "\
..........xxxxxx
..........xxxxxx
..........xxxxxx
..........xxxxxx",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "C9 - Tektite",
        seen: Seen::Dark((5, 7)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
........xxxx....
........xxxx....
..........xx....
..........xx....",
            ),
        ],
        colors: Some(4),
    },
    Entry {
        name: "CA - ChainChomp",
        seen: Seen::Rooms((30, 24)),
        sheets: [
            None,
            None,
            Some(
                "\
......xx...xxx..
......xx....xx..
......xxxxxx....
......xxxxxx....",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "CB - Trinexx",
        seen: Seen::Rooms((23, 25)),
        sheets: [
            Some(
                "\
xxxx55xx55xxxxXX
xxxx55xx55xxxxXX
xxxx55xxxxxxxxXX
xxxx55xxxxxxxxXX",
            ),
            None,
            None,
            Some(
                "\
xxxxxxXXXXXXXXXX
xxxxxxXXXXXXXXXX
xxxxxxxxxxXXXXxx
xxxxxxxxxxXXXXxx",
            ),
        ],
        colors: None,
    },
    Entry {
        name: "CE - Blind",
        seen: Seen::Rooms((32, 23)),
        sheets: [
            None,
            None,
            Some(
                "\
xxxxxxxxxxxxxx66
xxxxxxxxxxxxxx66
666666xxxxxx6666
666666xxxxxx6666",
            ),
            None,
        ],
        colors: Some(5),
    },
    Entry {
        name: "CF - Swamola",
        seen: Seen::Light((22, 15)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
xxxx............
xxxx............
xxxxxxxxxxxx....
xxxxxxxxxxxx....",
            ),
        ],
        colors: None,
    },
    Entry {
        name: "D0 - Lynel",
        seen: Seen::Light((20, 12)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
......xxxxxxxxxx
......xxxxxxxxxx
....xxxxxxxxxxxx
....xxxxxxxxxxxx",
            ),
        ],
        colors: None,
    },
    Entry {
        name: "D5 - DigGameGuy",
        seen: Seen::Light((27, 18)),
        sheets: [
            None,
            Some(
                "\
xxxxxxx.........
xxxxxxx.........
................
................",
            ),
            None,
            None,
        ],
        colors: Some(5),
    },
    Entry {
        name: "D6 - Ganon",
        seen: Seen::Rooms((34, 33)),
        sheets: [
            None,
            Some(
                "\
....xx..........
....xx..........
xxxxxx..........
xxxxxx..........",
            ),
            None,
            None,
        ],
        colors: Some(4),
    },
    Entry {
        name: "D6 - Ganon",
        seen: Seen::Rooms((34, 33)),
        sheets: [
            Some(
                "\
xx5555xxxxxxxx55
xx5555xxxxxxxx55
xx5555xxxxxxxxxx
xx5555xxxxxxxxxx",
            ),
            Some(
                "\
xxxx..xxxxxxxx55
xxxx..xxxxxxxx55
......xxxxxxxx55
......xxxxxxxx55",
            ),
            Some(
                "\
xxxx55xxxxxxxxxx
xxxx55xxxxxxxxxx
xxxx55xxxxxxxxxx
xxxx55xxxxxxxxxx",
            ),
            Some(
                "\
xxxxxx5555xxxx55
xxxxxx5555xxxx55
xxxxxx5555xxxx55
xxxxxx5555xxxx55",
            ),
        ],
        colors: Some(6),
    },
    Entry {
        name: "E7 - Mushroom",
        seen: Seen::Light((7, 5)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
................
................
..............xx
..............xx",
            ),
        ],
        colors: Some(3),
    },
    Entry {
        name: "E8 - FakeSword",
        seen: Seen::Light((7, 5)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
................
................
................
....xx..........",
            ),
        ],
        colors: None,
    },
    Entry {
        name: "E9 - PotionShop",
        seen: Seen::Rooms((5, 5)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
................
................
......xx........
......xx........",
            ),
        ],
        colors: Some(2),
    },
    Entry {
        name: "ED - SomariaPlatform",
        seen: Seen::Rooms((30, 24)),
        sheets: [
            None,
            None,
            Some(
                "\
................
................
............XX..
............XX..",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "EE - MovableMantle",
        seen: Seen::Rooms((3, 0)),
        sheets: [
            Some(
                "\
............xxxx
............xxxx
............xxxx
............xxxx",
            ),
            None,
            None,
            None,
        ],
        colors: None,
    },
    Entry {
        name: "F2 - MedallionTablet",
        seen: Seen::Light((8, 4)),
        sheets: [
            None,
            None,
            Some(
                "\
..........xxxx..
..........xxxx..
..........xxxx..
..........xxxx..",
            ),
            None,
        ],
        colors: None,
    },
    Entry {
        name: "F4 - FallingRocks",
        seen: Seen::Light((5, 7)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
............xxxx
............xxxx
............xxxx
............xxxx",
            ),
        ],
        colors: None,
    },
    Entry {
        name: "XX - Unknown Sheet 00",
        seen: Seen::Sheet((0, 1)),
        sheets: [
            Some(
                "\
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx",
            ),
            None,
            None,
            None,
        ],
        colors: Some(4),
    },
    Entry {
        name: "XX - Unknown Sheet 01",
        seen: Seen::Sheet((1, 1)),
        sheets: [
            Some(
                "\
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx",
            ),
            None,
            None,
            None,
        ],
        colors: Some(4),
    },
    Entry {
        name: "XX - Unknown Sheet 02",
        seen: Seen::Sheet((2, 1)),
        sheets: [
            Some(
                "\
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx",
            ),
            None,
            None,
            None,
        ],
        colors: Some(4),
    },
    Entry {
        name: "XX - Unknown Sheet 03",
        seen: Seen::Sheet((3, 1)),
        sheets: [
            Some(
                "\
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx",
            ),
            None,
            None,
            None,
        ],
        colors: Some(4),
    },
    Entry {
        name: "XX - Unknown Sheet 04",
        seen: Seen::Sheet((4, 1)),
        sheets: [
            Some(
                "\
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx",
            ),
            None,
            None,
            None,
        ],
        colors: Some(4),
    },
    Entry {
        name: "XX - Unknown Sheet 05",
        seen: Seen::Sheet((5, 1)),
        sheets: [
            Some(
                "\
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx",
            ),
            None,
            None,
            None,
        ],
        colors: Some(4),
    },
    Entry {
        name: "XX - Unknown Sheet 06",
        seen: Seen::Sheet((6, 1)),
        sheets: [
            Some(
                "\
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx",
            ),
            None,
            None,
            None,
        ],
        colors: Some(4),
    },
    Entry {
        name: "XX - Unknown Sheet 07",
        seen: Seen::Sheet((7, 1)),
        sheets: [
            Some(
                "\
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx",
            ),
            None,
            None,
            None,
        ],
        colors: Some(4),
    },
    Entry {
        name: "XX - Unknown Sheet 08",
        seen: Seen::Sheet((8, 1)),
        sheets: [
            Some(
                "\
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx",
            ),
            None,
            None,
            None,
        ],
        colors: Some(4),
    },
    Entry {
        name: "XX - Unknown Sheet 09",
        seen: Seen::Sheet((9, 1)),
        sheets: [
            Some(
                "\
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx",
            ),
            None,
            None,
            None,
        ],
        colors: Some(4),
    },
    Entry {
        name: "XX - Unknown Sheet 10",
        seen: Seen::Sheet((10, 1)),
        sheets: [
            Some(
                "\
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx",
            ),
            None,
            None,
            None,
        ],
        colors: Some(4),
    },
    Entry {
        name: "XX - Unknown Sheet 11",
        seen: Seen::Sheet((11, 1)),
        sheets: [
            Some(
                "\
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx",
            ),
            None,
            None,
            None,
        ],
        colors: Some(4),
    },
    Entry {
        name: "XX - Unknown Sheet 14",
        seen: Seen::Light((37, 1)),
        sheets: [
            Some(
                "\
........xx..xx..
........xx..xx..
........xxxx..xx
........xxxx..xx",
            ),
            None,
            None,
            None,
        ],
        colors: Some(4),
    },
    Entry {
        name: "XX - Unknown Sheet 15",
        seen: Seen::Light((26, 1)),
        sheets: [
            Some(
                "\
..........xxxx..
..........xxxx..
............xxxx
............xxxx",
            ),
            None,
            None,
            None,
        ],
        colors: Some(4),
    },
    Entry {
        name: "XX - Unknown Sheet 21",
        seen: Seen::Light((21, 1)),
        sheets: [
            Some(
                "\
............xx..
............xx..
................
................",
            ),
            None,
            None,
            None,
        ],
        colors: Some(4),
    },
    Entry {
        name: "XX - Unknown Sheet 27",
        seen: Seen::Light((25, 1)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
................
................
...............x
................",
            ),
        ],
        colors: Some(4),
    },
    Entry {
        name: "XX - Unknown Sheet 37",
        seen: Seen::Light((93, 1)),
        sheets: [
            None,
            None,
            Some(
                "\
................
................
..xx..xxxx......
......xxxx......",
            ),
            None,
        ],
        colors: Some(4),
    },
    Entry {
        name: "XX - Unknown Sheet 39",
        seen: Seen::Light((94, 1)),
        sheets: [
            None,
            None,
            Some(
                "\
....xx..........
....xx.....x....
....xx..........
....xx........xx",
            ),
            None,
        ],
        colors: Some(4),
    },
    Entry {
        name: "XX - Unknown Sheet 41",
        seen: Seen::Rooms((36, 1)),
        sheets: [
            None,
            None,
            Some(
                "\
xxxxxx..........
xxxxxx..........
xxxx...........x
xx.............x",
            ),
            None,
        ],
        colors: Some(4),
    },
    Entry {
        name: "XX - Unknown Sheet 42",
        seen: Seen::Light((107, 1)),
        sheets: [
            None,
            None,
            Some(
                "\
.......xxx......
.......xxx......
................
................",
            ),
            None,
        ],
        colors: Some(4),
    },
    Entry {
        name: "XX - Unknown Sheet 43",
        seen: Seen::Rooms((16, 1)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx",
            ),
        ],
        colors: Some(4),
    },
    Entry {
        name: "XX - Unknown Sheet 44",
        seen: Seen::Light((72, 1)),
        sheets: [
            None,
            Some(
                "\
.............x..
.............x..
xx..............
xx..............",
            ),
            None,
            None,
        ],
        colors: Some(4),
    },
    Entry {
        name: "XX - Unknown Sheet 45",
        seen: Seen::Light((45, 1)),
        sheets: [
            Some(
                "\
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx",
            ),
            None,
            None,
            None,
        ],
        colors: Some(4),
    },
    Entry {
        name: "XX - Unknown Sheet 46",
        seen: Seen::Light((73, 1)),
        sheets: [
            None,
            None,
            Some(
                "\
xxxxxxxxxx......
xxxxxxxxxx......
................
..............xx",
            ),
            None,
        ],
        colors: Some(4),
    },
    Entry {
        name: "XX - Intro Sheet 50",
        seen: Seen::Sheet((50, 1)),
        sheets: [
            Some(
                "\
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx",
            ),
            None,
            None,
            None,
        ],
        colors: Some(4),
    },
    Entry {
        name: "XX - Ending Sheet 52",
        seen: Seen::Sheet((52, 1)),
        sheets: [
            None,
            Some(
                "\
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx",
            ),
            None,
            None,
        ],
        colors: Some(4),
    },
    Entry {
        name: "XX - Ending Sheet 53",
        seen: Seen::Sheet((53, 1)),
        sheets: [
            Some(
                "\
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx",
            ),
            None,
            None,
            None,
        ],
        colors: Some(4),
    },
    Entry {
        name: "XX - Unknown Sheet 54",
        seen: Seen::Light((40, 1)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
xxx....x........
xxx....x........
................
................",
            ),
        ],
        colors: Some(4),
    },
    Entry {
        name: "XX - Unknown Sheet 55",
        seen: Seen::Light((12, 1)),
        sheets: [
            None,
            None,
            Some(
                "\
............xxxx
............xxxx
.............xxx
.............xxx",
            ),
            None,
        ],
        colors: Some(4),
    },
    Entry {
        name: "XX - Unknown Sheet 72",
        seen: Seen::Light((2, 1)),
        sheets: [
            Some(
                "\
................
................
...........xxxxx
...........xxxxx",
            ),
            None,
            None,
            None,
        ],
        colors: Some(4),
    },
    Entry {
        name: "XX - Unknown Sheet 75",
        seen: Seen::Light((27, 1)),
        sheets: [
            Some(
                "\
................
................
.............x..
............xx..",
            ),
            None,
            None,
            None,
        ],
        colors: Some(4),
    },
    Entry {
        name: "XX - Unknown Sheet 76",
        seen: Seen::Light((13, 1)),
        sheets: [
            None,
            None,
            Some(
                "\
..............xx
..............xx
..........xx....
..........xx....",
            ),
            None,
        ],
        colors: Some(4),
    },
    Entry {
        name: "XX - Unknown Sheet 82",
        seen: Seen::Rooms((19, 1)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
xxxx......xxxx..
xx.x......xxxx..
x.x.....xxxx....
xxx.....xxxx....",
            ),
        ],
        colors: Some(4),
    },
    Entry {
        name: "XX - Unknown Sheet 83",
        seen: Seen::Rooms((38, 1)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
...xxxxxxx....xx
..xxxxxxxx....xx
xxxxxxxxxx..xxxx
xxxxxxxxxx..xxxx",
            ),
        ],
        colors: Some(4),
    },
    Entry {
        name: "XX - Unknown Sheet 84",
        seen: Seen::Sheet((84, 1)),
        sheets: [
            None,
            None,
            Some(
                "\
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx",
            ),
            None,
        ],
        colors: Some(4),
    },
    Entry {
        name: "XX - Unknown Sheet 85",
        seen: Seen::Rooms((63, 1)),
        sheets: [
            Some(
                "\
......xxxxxx....
......xxxxxx....
........xxxx....
.......xxxxx....",
            ),
            None,
            None,
            None,
        ],
        colors: Some(4),
    },
    Entry {
        name: "XX - Map Sheet 86",
        seen: Seen::Sheet((86, 1)),
        sheets: [
            None,
            Some(
                "\
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx",
            ),
            None,
            None,
        ],
        colors: Some(4),
    },
    Entry {
        name: "XX - Map Sheet 87",
        seen: Seen::Sheet((87, 1)),
        sheets: [
            None,
            None,
            Some(
                "\
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx",
            ),
            None,
        ],
        colors: Some(4),
    },
    Entry {
        name: "XX - Unknown Sheet 88",
        seen: Seen::Sheet((88, 1)),
        sheets: [
            None,
            None,
            Some(
                "\
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx",
            ),
            None,
        ],
        colors: Some(4),
    },
    Entry {
        name: "XX - Tagalong S89",
        seen: Seen::Sheet((89, 1)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx",
            ),
        ],
        colors: Some(4),
    },
    Entry {
        name: "XX - Unknown Sheet 90",
        seen: Seen::Rooms((5, 1)),
        sheets: [
            None,
            None,
            None,
            Some(
                "\
..xx..xxxxxx....
..xx..xxxxxx....
xxxxxx....xxxxxx
xxxxxx....xxxxxx",
            ),
        ],
        colors: Some(4),
    },
    Entry {
        name: "XX - Unknown Sheet 91",
        seen: Seen::Sheet((91, 1)),
        sheets: [
            None,
            None,
            Some(
                "\
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx",
            ),
            None,
        ],
        colors: Some(4),
    },
    Entry {
        name: "XX - Unknown Sheet 92",
        seen: Seen::Sheet((92, 1)),
        sheets: [
            None,
            None,
            Some(
                "\
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx",
            ),
            None,
        ],
        colors: Some(4),
    },
    Entry {
        name: "XX - Unknown Sheet 93",
        seen: Seen::Light((43, 1)),
        sheets: [
            None,
            None,
            Some(
                "\
xxxxxxxxxxxx....
xxxxxxxxxxxx....
xxxxxxxxxxxx....
xxxxxxxxxxxx....",
            ),
            None,
        ],
        colors: Some(4),
    },
    Entry {
        name: "XX - Unknown Sheet 94",
        seen: Seen::Sheet((94, 1)),
        sheets: [
            None,
            None,
            Some(
                "\
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx",
            ),
            None,
        ],
        colors: Some(4),
    },
    Entry {
        name: "XX - Unknown Sheet 95",
        seen: Seen::Sheet((95, 1)),
        sheets: [
            None,
            None,
            Some(
                "\
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx",
            ),
            None,
        ],
        colors: Some(4),
    },
    Entry {
        name: "XX - Unknown Sheet 96",
        seen: Seen::Sheet((96, 1)),
        sheets: [
            None,
            None,
            Some(
                "\
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx",
            ),
            None,
        ],
        colors: Some(4),
    },
    Entry {
        name: "XX - Map Sheet 97",
        seen: Seen::Sheet((97, 1)),
        sheets: [
            Some(
                "\
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx",
            ),
            None,
            None,
            None,
        ],
        colors: Some(4),
    },
    Entry {
        name: "XX - Map Sheet 98",
        seen: Seen::Sheet((98, 1)),
        sheets: [
            None,
            Some(
                "\
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx",
            ),
            None,
            None,
        ],
        colors: Some(4),
    },
    Entry {
        name: "XX - Map Sheet 99",
        seen: Seen::Sheet((99, 1)),
        sheets: [
            None,
            None,
            Some(
                "\
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx",
            ),
            None,
        ],
        colors: Some(4),
    },
    Entry {
        name: "XX - Tagalong S100",
        seen: Seen::Sheet((100, 1)),
        sheets: [
            Some(
                "\
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx",
            ),
            None,
            None,
            None,
        ],
        colors: Some(4),
    },
    Entry {
        name: "XX - Tagalong S101",
        seen: Seen::Sheet((101, 1)),
        sheets: [
            Some(
                "\
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx",
            ),
            None,
            None,
            None,
        ],
        colors: Some(4),
    },
    Entry {
        name: "XX - Tagalong S102",
        seen: Seen::Sheet((102, 1)),
        sheets: [
            Some(
                "\
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx
xxxxxxxxxxxxxxxx",
            ),
            None,
            None,
            None,
        ],
        colors: Some(4),
    },
];
