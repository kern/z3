//! The rooms of houses, caves and dungeons, the ways into them, and who is there.

use std::collections::BTreeMap;

use crate::assets::{Assets, Kind};
use crate::land::{door, door_tile, named, number_of, place_of, secrets};
use crate::names::{
    BACKGROUNDS, CHARACTERS, COLLISIONS, EFFECTS, ENTRANCES, FIRST_OBJECTS, PALACES,
    SECOND_OBJECTS, SECRETS, SONGS, TAGS, THIRD_OBJECTS,
};
use crate::rom::Rom;
use crate::yaml::{self, Value, map};
use crate::{Folder, Result, ensure};

const ROOMS: u32 = 320;
/// Rooms have a place in a large map, of so many across.
const ACROSS: i64 = 16;
/// From this room on they are caves and houses.
const HOUSES: i64 = 242;

/// Rooms that others are made from, and parts that are put over others.
const DEFAULTS: Shared = Shared {
    file: "default_rooms",
    name: "Default",
    count: 8,
    places: 0x84_ef2f,
};
const OVERLAYS: Shared = Shared {
    file: "overlay_rooms",
    name: "Overlay",
    count: 19,
    places: 0x84_ecc0,
};

struct Shared {
    file: &'static str,
    name: &'static str,
    count: u32,
    places: u32,
}

fn file(name: &str) -> String {
    format!("dungeon/{name}.yaml")
}

fn room_file(room: u32) -> String {
    file(&format!("dungeon-{room}"))
}

/// Writes a file for each room.
pub fn take(rom: &Rom, folder: &Folder) -> Result {
    let entrances = ways(rom, &ENTRANCE_PLACES);
    let starts = ways(rom, &START_PLACES);
    for room in 0..ROOMS {
        let mut all = map! {
            "Header": header(rom, room),
            "Sprites": inhabitants(rom, room),
            "Secrets": secrets(rom, 0x81_0000 | u32::from(rom.word(0x81_db69 + room * 2))),
            "Chests": chests(rom, room),
            "Entrances": entrances.get(&room).cloned().unwrap_or_default(),
        };
        if let Some(starts) = starts.get(&room) {
            all.add("StartingPoints", starts.clone());
        }
        let mut at = rom.address(0x1f_8000 + room * 3) + 2;
        for layer in 1..=3 {
            let (objects, doors) = objects(rom, &mut at);
            all.add(&format!("Layer{layer}"), objects);
            if !doors.is_empty() {
                all.add(&format!("Layer{layer}.doors"), doors);
            }
        }
        folder.write(&room_file(room), all.write())?;
    }
    for Shared {
        file,
        name,
        count,
        places,
    } in [DEFAULTS, OVERLAYS]
    {
        let one = |number: u32| {
            let (objects, _) = objects(rom, &mut rom.address(places + number * 3));
            (format!("{name}{number}"), Value::List(objects))
        };
        folder.write(
            &self::file(file),
            Value::Map((0..count).map(one).collect()).write(),
        )?;
    }
    Ok(())
}

fn header(rom: &Rom, room: u32) -> Value {
    /// This header is not in the ROM. Zeros are taken for it.
    const MISSING: u32 = 0x4_ffef;
    const ZEROS: u32 = 0x82_edc5;
    const HURTING: u32 = 57;
    let at = match 0x4_0000 | u32::from(rom.word(0x4_f502 + room * 2)) {
        MISSING => ZEROS,
        place => place,
    };
    let start = rom.address(0x1f_8000 + room * 3);
    let (floor, layout) = (rom.byte(start), rom.byte(start + 1));
    let byte = |more: u32| rom.byte(at + more);
    let flags = byte(0);
    // The layers that holes and stairs lead to have two bits each.
    let layers = u16::from_le_bytes([byte(7), byte(8)]);
    let way = |number: u32| {
        Value::List(vec![
            byte(9 + number).into(),
            (layers >> (number * 2) & 3).into(),
        ])
    };
    let mut hurting = (0..HURTING).map(|number| rom.word(0x80_990c + number * 2));
    map! {
        "floor1": floor & 0xf,
        "floor2": floor >> 4,
        "layout": layout >> 2,
        "start_quadrant": layout & 3,
        "bg2": BACKGROUNDS[usize::from(flags >> 5)],
        "collision": COLLISIONS[usize::from(flags >> 2 & 7)],
        "lights_out": flags & 1,
        "palette": byte(1),
        "blockset": byte(2),
        "enemyblk": byte(3),
        "effect": EFFECTS[usize::from(byte(4))],
        "tag0": TAGS[usize::from(byte(5))],
        "tag1": TAGS[usize::from(byte(6))],
        "hole0_dest": way(0),
        "stair0_dest": way(1),
        "stair1_dest": way(2),
        "stair2_dest": way(3),
        "stair3_dest": way(4),
        "tele_msg": rom.word(0x87_f61d + room * 2),
        "sort_sprites": rom.byte(characters_at(rom, room)),
        "pits_hurt_player": hurting.any(|hurting| u32::from(hurting) == room),
    }
}

fn characters_at(rom: &Rom, room: u32) -> u32 {
    0x89_0000 + u32::from(rom.word(0x89_d62e + room * 2))
}

const END: u8 = 0xff;
/// The one before has a key, if this is at one of two places.
const KEY: u8 = 0xe4;
const KEYS: [(u8, &str); 2] = [(0xfe, "drop_key"), (0xfd, "drop_big_key")];
const FLOORS: [&str; 2] = ["upper", "lower"];
/// Those who are not seen have this kind, and their own number from here on.
const UNSEEN_KIND: u8 = 7;
const UNSEEN: usize = 0x100;

fn inhabitants(rom: &Rom, room: u32) -> Vec<Value> {
    let mut at = characters_at(rom, room) + 1;
    let mut all = Vec::<Vec<Value>>::new();
    while rom.byte(at) != END {
        let [down, across, number] = [0, 1, 2].map(|more| rom.byte(at + more));
        at += 3;
        let key = KEYS.iter().find(|key| number == KEY && key.0 == down);
        if let (Some((_, name)), Some(last)) = (key, all.last_mut()) {
            last.push((*name).into());
            continue;
        }
        let kind = (across >> 5) | (down >> 5 & 3) << 3;
        let name = if number != KEY && across >> 5 == UNSEEN_KIND {
            CHARACTERS[UNSEEN + usize::from(number)].to_string()
        } else {
            let name = CHARACTERS[usize::from(number)];
            match name.split_once('-') {
                Some((number, name)) if kind != 0 => format!("{number}.{kind}-{name}"),
                _ => name.to_string(),
            }
        };
        let floor = FLOORS[usize::from(down >> 7)];
        all.push(vec![
            (across & 0x1f).into(),
            (down & 0x1f).into(),
            floor.into(),
            name.into(),
        ]);
    }
    all.into_iter().map(Value::List).collect()
}

/// What is in chests. Large ones have a mark.
fn chests(rom: &Rom, room: u32) -> Vec<Value> {
    const CHESTS: u32 = 168;
    const LARGE: u16 = 0x8000;
    let all = (0..CHESTS).map(|number| 0x81_e96e + number * 3);
    let own = all.filter(|at| u32::from(rom.word(*at) & !LARGE) == room);
    own.map(|at| match rom.byte(at + 2) {
        what if rom.word(at) & LARGE != 0 => format!("{what}!").into(),
        what => what.into(),
    })
    .collect()
}

/// What a layer is made of, and its doors.
fn objects(rom: &Rom, at: &mut u32) -> (Vec<Value>, Vec<Value>) {
    const END: u16 = 0xffff;
    const DOORS: u16 = 0xfff0;
    let (mut all, mut doors) = (Vec::new(), Vec::new());
    loop {
        let word = rom.word(*at);
        if word == END || word == DOORS {
            *at += 2;
            if word == END {
                return (all, doors);
            }
            break;
        }
        all.push(object([0, 1, 2].map(|more| rom.byte(*at + more))));
        *at += 3;
    }
    while rom.word(*at) != END {
        let [low, high] = rom.word(*at).to_le_bytes();
        doors.push(map! { "type": high, "pos": low >> 4, "dir": low & 3 });
        *at += 2;
    }
    *at += 2;
    (all, doors)
}

/// The third sort of objects has these bits set in the first byte.
const THIRD: u8 = 0xfc;
/// The second sort starts here in the third byte.
const SECOND: u8 = 0xf8;

fn object([first, second, third]: [u8; 3]) -> Value {
    if first & THIRD == THIRD {
        let x = (first << 4 | second >> 4) & 0x3f;
        let y = (second << 2 | third >> 6) & 0x3f;
        return map! { "x": x, "y": y, "n": THIRD_OBJECTS[usize::from(third & 0x3f)] };
    }
    let (x, y, across, down) = (first >> 2, second >> 2, first & 3, second & 3);
    if third < SECOND {
        let size = format!("{across}*{down}");
        map! { "x": x, "y": y, "s": size, "n": FIRST_OBJECTS[usize::from(third)] }
    } else {
        let number = (third & 7) << 4 | down << 2 | across;
        map! { "x": x, "y": y, "n": SECOND_OBJECTS[usize::from(number)] }
    }
}

/// Where the ROM has what belongs to entrances, or to where a game starts.
struct WayPlaces {
    count: u32,
    index: &'static str,
    room: u32,
    bounds: u32,
    scroll: [u32; 2],
    hero: [u32; 2],
    camera: [u32; 2],
    blocks: u32,
    music: u32,
    palace: u32,
    orientation: Option<u32>,
    plane: u32,
    doubles: u32,
    quadrant: u32,
    floor: u32,
    door: u32,
    /// The entrance that goes with a start.
    entrance: Option<u32>,
}

const ENTRANCE_PLACES: WayPlaces = WayPlaces {
    count: 133,
    index: "entrance_index",
    room: 0x82_c813,
    bounds: 0x82_c91d,
    scroll: [0x82_cd45, 0x82_ce4f],
    hero: [0x82_d063, 0x82_cf59],
    camera: [0x82_d277, 0x82_d16d],
    blocks: 0x82_d381,
    music: 0x82_d82e,
    palace: 0x82_d48b,
    orientation: Some(0x82_d510),
    plane: 0x82_d595,
    doubles: 0x82_d61a,
    quadrant: 0x82_d69f,
    floor: 0x82_d406,
    door: 0x82_d724,
    entrance: None,
};

const START_PLACES: WayPlaces = WayPlaces {
    count: 7,
    index: "starting_point_index",
    room: 0x82_db6e,
    bounds: 0x82_db7c,
    scroll: [0x82_dbb4, 0x82_dbc2],
    hero: [0x82_dbde, 0x82_dbd0],
    camera: [0x82_dbfa, 0x82_dbec],
    blocks: 0x82_dc08,
    music: 0x82_dc4e,
    palace: 0x82_dc16,
    orientation: None,
    plane: 0x82_dc1d,
    doubles: 0x82_dc24,
    quadrant: 0x82_dc2b,
    floor: 0x82_dc0f,
    door: 0x82_dc32,
    entrance: Some(0x82_dc40),
};

const QUADRANTS: [(i64, &str); 4] = [
    (0, "upper_left"),
    (2, "lower_left"),
    (16, "upper_right"),
    (18, "lower_right"),
];
const WIDTHS: [&str; 2] = ["single_x", "double_x"];
const HEIGHTS: [&str; 2] = ["single_y", "double_y"];
const DOUBLE_X: u8 = 0x20;
const DOUBLE_Y: u8 = 2;
const NO_DOOR: &str = "none";
const NO_DOOR_AT_ALL: &str = "none_0xffff";

/// Where a room is in the large map, in dots.
const fn corner(room: i64) -> [i64; 2] {
    [(room % ACROSS) << 9, (room / ACROSS) << 9]
}

/// How far the picture may move in a room, as it mostly is: first up and down,
/// then across.
fn usual_bounds(room: i64, hero: [i64; 2], width: &str) -> [i64; 8] {
    let half = hero.map(|at| at >> 8 & 1);
    let [x, y] = [room % ACROSS * 2, room / ACROSS * 2];
    let more = if room >= HOUSES && width == WIDTHS[0] {
        half[0]
    } else {
        0
    };
    [
        y + half[1],
        y,
        y + half[1],
        y + 1,
        x + half[0],
        x + more,
        x + half[0],
        x + more + 1,
    ]
}

/// Entrances, or places to start, by the room they lead to.
fn ways(rom: &Rom, places: &WayPlaces) -> BTreeMap<u32, Vec<Value>> {
    let mut all = BTreeMap::<_, Vec<_>>::new();
    for number in 0..places.count {
        let room = rom.word(places.room + number * 2);
        all.entry(room.into())
            .or_default()
            .push(way(rom, places, number, room.into()));
    }
    all
}

fn way(rom: &Rom, places: &WayPlaces, number: u32, room: i64) -> Value {
    let corner = corner(room);
    let byte = |place: u32| rom.byte(place + number);
    let pair = |place: [u32; 2]| place.map(|place| i64::from(rom.word(place + number * 2)));
    let inside = |place: [u32; 2]| {
        let [x, y] = pair(place);
        [x - corner[0], y - corner[1]]
    };
    let name = match places.entrance {
        None => ENTRANCES[number as usize].to_string(),
        Some(_) => format!("Starting Location {number}"),
    };
    let hero = inside(places.hero);
    let doubles = byte(places.doubles);
    let quadrant = i64::from(byte(places.quadrant));
    let quadrant = QUADRANTS
        .iter()
        .find(|own| own.0 == quadrant)
        .expect("there are only four")
        .1;
    let width = WIDTHS[usize::from(doubles & DOUBLE_X != 0)];
    let palace = (rom.signed(places.palace + number) + 2) >> 1;
    let mut way = map! {
        (places.index): number,
        "name": name,
        "scroll_xy": inside(places.scroll),
        "player_xy": hero,
        "camera_xy": pair(places.camera),
        "blockset": byte(places.blocks),
        "music": named(&SONGS, byte(places.music)),
        "palace": PALACES[palace as usize],
        "doorway_orientation": places.orientation.map_or(0, |place| rom.signed(place + number)),
        "plane": byte(places.plane) & 0xf,
        "ladder_level": byte(places.plane) >> 4,
        "quadrants": [width, HEIGHTS[usize::from(doubles & DOUBLE_Y != 0)], quadrant],
        "floor": rom.signed(places.floor + number),
    };
    let mut bounds = usual_bounds(room, hero, width).map(|usual| -usual);
    for (more, bound) in (0..).zip(&mut bounds) {
        *bound += i64::from(rom.byte(places.bounds + number * 8 + more));
    }
    if bounds != [0; 8] {
        way.add("repair_scroll_bounds", bounds);
    }
    way.add(
        "house_exit_door",
        match rom.word(places.door + number * 2) {
            0 => vec![NO_DOOR].into(),
            u16::MAX => vec![NO_DOOR_AT_ALL].into(),
            word => door(word, ["bombable", "wooden"]),
        },
    );
    if let Some(place) = places.entrance {
        way.add("associated_entrance_index", rom.word(place + number * 2));
    }
    way
}

/// Reads a file with what is wrong in it in the message.
fn read(folder: &Folder, name: &str) -> Result<Value> {
    yaml::read(&folder.text(name)?).map_err(|error| format!("{name}, {error}"))
}

/// Everything about rooms that is added to the file, as it grows.
#[derive(Default)]
struct Rooms {
    objects: Vec<i64>,
    places: Vec<i64>,
    doors: Vec<i64>,
    headers: Vec<i64>,
    header_places: Vec<i64>,
    chests: Vec<i64>,
    texts: Vec<i64>,
    hurting: Vec<i64>,
    entrances: BTreeMap<i64, (i64, Value)>,
    starts: BTreeMap<i64, (i64, Value)>,
}

pub fn build(assets: &mut Assets, rom: &Rom, folder: &Folder) -> Result {
    use Kind::{Bytes, Words};
    let mut all = Rooms::default();
    for room in 0..ROOMS {
        let name = room_file(room);
        let value = read(folder, &name)?;
        all.add(room.into(), &value)
            .map_err(|error| format!("{name}: {error}"))?;
    }
    assets.add("kDungeonRoom", Bytes, all.objects)?;
    assets.add("kDungeonRoomOffs", Words, all.places)?;
    assets.add("kDungeonRoomDoorOffs", Words, all.doors)?;
    assets.add("kDungeonRoomHeaders", Bytes, all.headers)?;
    assets.add("kDungeonRoomHeadersOffs", Words, all.header_places)?;
    assets.add("kDungeonRoomChests", Bytes, all.chests)?;
    assets.add("kDungeonRoomTeleMsg", Words, all.texts)?;
    assets.add("kDungeonPitsHurtPlayer", Words, all.hurting)?;
    build_ways(assets, "kEntranceData_", &ENTRANCE_PLACES, &all.entrances)?;
    build_ways(assets, "kStartingPoint_", &START_PLACES, &all.starts)?;
    for Shared {
        file, name, count, ..
    } in [DEFAULTS, OVERLAYS]
    {
        let file = self::file(file);
        let value = read(folder, &file)?;
        let (mut objects, mut places) = (Vec::new(), Vec::new());
        for number in 0..count {
            places.push(objects.len() as i64);
            value
                .get(&format!("{name}{number}"))
                .and_then(|own| add_objects(&mut objects, own))
                .map_err(|error| format!("{file}: {error}"))?;
            objects.extend([0xff; 2]);
        }
        assets.add(&format!("kDungeonRoom{name}"), Bytes, objects)?;
        assets.add(&format!("kDungeonRoom{name}Offs"), Words, places)?;
    }
    build_secrets(assets, folder)?;
    assets.add_parts(rom, &crate::assets::ROOMS)?;
    let (damage, _) = rom.unpack(0x83_e800, true)?;
    assets.add_bytes("kEnemyDamageData", damage)
}

impl Rooms {
    fn add(&mut self, room: i64, value: &Value) -> Result {
        let header = value.get("Header")?;
        if header.get("pits_hurt_player")?.truth()? {
            self.hurting.push(room);
        }
        self.places.push(self.objects.len() as i64);
        self.objects
            .push(header.of("floor1")? + header.of("floor2")? * 16);
        self.objects
            .push(header.of("layout")? * 4 + header.of("start_quadrant")?);
        for (layer, doors, is_last) in [
            ("Layer1", "Layer1.doors", false),
            ("Layer2", "Layer2.doors", false),
            ("Layer3", "Layer3.doors", true),
        ] {
            add_objects(&mut self.objects, value.get(layer)?)?;
            let doors = value.find(doors).map(Value::list).transpose()?;
            // The last layer always has a place for doors.
            if doors.is_some() || is_last {
                self.objects.extend([0xf0, 0xff]);
                if is_last {
                    self.doors.push(self.objects.len() as i64);
                }
                for door in doors.unwrap_or_default() {
                    self.objects
                        .extend([door.of("dir")? | door.of("pos")? << 4, door.of("type")?]);
                }
            }
            self.objects.extend([0xff; 2]);
        }
        let header_place = overlap(&mut self.headers, &header_of(header)?);
        self.header_places.push(header_place);
        self.texts.push(header.of("tele_msg")?);
        for chest in value.get("Chests")?.list()? {
            let (large, what) = match chest {
                Value::Text(text) => {
                    let number = text.strip_suffix('!').and_then(|text| text.parse().ok());
                    (
                        0x80,
                        number.ok_or_else(|| format!("{text} cannot be in a chest"))?,
                    )
                }
                _ => (0, chest.number()?),
            };
            self.chests.extend([room & 0xff, room >> 8 | large, what]);
        }
        for way in value.get("Entrances")?.list()? {
            add_way(&mut self.entrances, room, way, &ENTRANCE_PLACES)?;
        }
        for way in value
            .find("StartingPoints")
            .map_or(Ok(&[][..]), Value::list)?
        {
            add_way(&mut self.starts, room, way, &START_PLACES)?;
        }
        Ok(())
    }
}

fn add_way(
    all: &mut BTreeMap<i64, (i64, Value)>,
    room: i64,
    way: &Value,
    places: &WayPlaces,
) -> Result {
    let number = way.of(places.index)?;
    ensure!(
        (0..places.count.into()).contains(&number),
        "there is no {} {number}",
        places.index
    );
    ensure!(
        !all.contains_key(&number),
        "{} {number} is there twice",
        places.index
    );
    all.insert(number, (room, way.clone()));
    Ok(())
}

/// Adds something, or finds its start at the end of what is there. Returns where
/// it is.
fn overlap(all: &mut Vec<i64>, new: &[i64]) -> i64 {
    let shared = (0..=new.len())
        .rev()
        .find(|&count| all.ends_with(&new[..count]));
    let shared = shared.unwrap_or_default();
    let place = all.len() - shared;
    all.extend(&new[shared..]);
    place as i64
}

fn header_of(header: &Value) -> Result<Vec<i64>> {
    let name = |all: &[&str], name: &str| place_of(all, header.get(name)?.text()?);
    let mut ways = [[0; 2]; 5];
    let names = [
        "hole0_dest",
        "stair0_dest",
        "stair1_dest",
        "stair2_dest",
        "stair3_dest",
    ];
    for (way, name) in ways.iter_mut().zip(names) {
        *way = header.get(name)?.numbers()?;
    }
    let [hole, first, second, third, fourth] = ways.map(|way| way[1]);
    let flags = name(&BACKGROUNDS, "bg2")? << 5 | name(&COLLISIONS, "collision")? << 2;
    let mut all = vec![
        flags | header.of("lights_out")?,
        header.of("palette")?,
        header.of("blockset")?,
        header.of("enemyblk")?,
        name(&EFFECTS, "effect")?,
        name(&TAGS, "tag0")?,
        name(&TAGS, "tag1")?,
        hole | first << 2 | second << 4 | third << 6,
        fourth,
    ];
    all.extend(ways.map(|way| way[0]));
    Ok(all)
}

fn add_objects(all: &mut Vec<i64>, objects: &Value) -> Result {
    for object in objects.list()? {
        let (name, x, y) = (object.get("n")?.text()?, object.of("x")?, object.of("y")?);
        if let Ok(number) = place_of(&FIRST_OBJECTS, name) {
            let size = object.get("s")?.text()?;
            let digit = |place: usize| {
                let digit = size
                    .as_bytes()
                    .get(place)
                    .filter(|digit| (b'0'..=b'3').contains(digit));
                let digit = digit.ok_or_else(|| format!("{name}: the size {size} is wrong"));
                digit.map(|digit| i64::from(digit - b'0'))
            };
            all.extend([x * 4 + digit(0)?, y * 4 + digit(2)?, number]);
        } else if let Ok(number) = place_of(&SECOND_OBJECTS, name) {
            all.extend([
                x * 4 + (number & 3),
                y * 4 + (number >> 2 & 3),
                (number >> 4) + 0xf8,
            ]);
        } else {
            let number = place_of(&THIRD_OBJECTS, name)?;
            all.extend([
                0xfc + (x >> 4 & 3),
                x << 4 & 0xf0 | y >> 2 & 0xf,
                number | y << 6 & 0xc0,
            ]);
        }
    }
    Ok(())
}

fn build_ways(
    assets: &mut Assets,
    prefix: &str,
    places: &WayPlaces,
    ways: &BTreeMap<i64, (i64, Value)>,
) -> Result {
    use Kind::{Bytes, Signed, Words};
    for number in 0..places.count {
        ensure!(
            ways.contains_key(&number.into()),
            "{} {number} is in no room",
            places.index
        );
    }
    type Column<'a> = &'a dyn Fn(i64, &Value) -> Result<Vec<i64>>;
    let mut add = |name: &str, kind: Kind, column: Column<'_>| {
        let mut all = Vec::new();
        for (number, (room, way)) in ways {
            let own = column(*room, way);
            all.extend(own.map_err(|error| {
                format!(
                    "{}: {} {number}: {error}",
                    room_file(*room as u32),
                    places.index
                )
            })?);
        }
        assets.add(&format!("{prefix}{name}"), kind, all)
    };
    add("rooms", Words, &|room, _| Ok(vec![room]))?;
    add("relativeCoords", Bytes, &|room, way| {
        let width = quadrants(way)?[0];
        let mut bounds = usual_bounds(room, way.get("player_xy")?.numbers()?, width);
        if let Some(repair) = way.find("repair_scroll_bounds") {
            let repair = repair.numbers::<8>()?;
            bounds
                .iter_mut()
                .zip(repair)
                .for_each(|(bound, more)| *bound += more);
        }
        Ok(bounds.to_vec())
    })?;
    for (name, pair, own) in [
        ("scrollX", "scroll_xy", 0),
        ("scrollY", "scroll_xy", 1),
        ("playerX", "player_xy", 0),
        ("playerY", "player_xy", 1),
    ] {
        add(name, Words, &|room, way| {
            Ok(vec![
                way.get(pair)?.numbers::<2>()?[own] + corner(room)[own],
            ])
        })?;
    }
    for (name, own) in [("cameraX", 0), ("cameraY", 1)] {
        add(name, Words, &|_, way| {
            Ok(vec![way.get("camera_xy")?.numbers::<2>()?[own]])
        })?;
    }
    add("blockset", Bytes, &|_, way| Ok(vec![way.of("blockset")?]))?;
    add("floor", Signed, &|_, way| Ok(vec![way.of("floor")?]))?;
    add("palace", Signed, &|_, way| {
        let palace = place_of(&PALACES, way.get("palace")?.text()?)?;
        Ok(vec![if palace == 0 { -1 } else { (palace - 1) * 2 }])
    })?;
    add("doorwayOrientation", Bytes, &|_, way| {
        Ok(vec![way.of("doorway_orientation")?])
    })?;
    add("startingBg", Bytes, &|_, way| {
        Ok(vec![way.of("plane")? + way.of("ladder_level")? * 16])
    })?;
    add("quadrant1", Bytes, &|_, way| {
        let [width, height, _] = quadrants(way)?;
        let (x, y) = (place_of(&WIDTHS, width)?, place_of(&HEIGHTS, height)?);
        Ok(vec![x * i64::from(DOUBLE_X) + y * i64::from(DOUBLE_Y)])
    })?;
    add("quadrant2", Bytes, &|_, way| {
        let name = quadrants(way)?[2];
        let found = QUADRANTS.iter().find(|own| own.1 == name);
        Ok(vec![found.ok_or_else(|| format!("{name} is not known"))?.0])
    })?;
    add("doorSettings", Words, &|_, way| {
        let door = way.get("house_exit_door")?;
        Ok(vec![
            match door.list()?.first().map_or(Ok(""), Value::text)? {
                NO_DOOR => 0,
                NO_DOOR_AT_ALL => u16::MAX.into(),
                "wooden" => door_tile(door)?,
                "bombable" => door_tile(door)? | 0x8000,
                other => return Err(format!("there is no kind of door {other}")),
            },
        ])
    })?;
    if places.entrance.is_some() {
        add("entrance", Bytes, &|_, way| {
            Ok(vec![way.of("associated_entrance_index")?])
        })?;
    }
    add("musicTrack", Bytes, &|_, way| {
        Ok(vec![number_of(&SONGS, way.get("music")?.text()?)?])
    })
}

fn quadrants(way: &Value) -> Result<[&str; 3]> {
    match way.get("quadrants")?.list()? {
        [width, height, quadrant, ..] => Ok([width.text()?, height.text()?, quadrant.text()?]),
        _ => Err("`quadrants` has three names".into()),
    }
}

fn build_secrets(assets: &mut Assets, folder: &Folder) -> Result {
    let mut places = Vec::new();
    let mut all = Vec::new();
    for room in 0..ROOMS {
        let name = room_file(room);
        let value = read(folder, &name)?;
        let secrets = value.get("Secrets")?.list()?;
        places.push((!secrets.is_empty()).then_some(all.len()));
        for secret in secrets {
            let (x, y, what) =
                crate::land::placed(secret).map_err(|error| format!("{name}: {error}"))?;
            let place = (x + y * 64) * 2;
            all.extend([place & 0xff, place >> 8, number_of(&SECRETS, what)?]);
        }
        if !secrets.is_empty() {
            all.extend([0xff; 2]);
        }
    }
    // Rooms with nothing share the end of the last one.
    let (before, end) = (places.len() * 2, all.len().saturating_sub(2));
    let places = places
        .into_iter()
        .map(|place| (before + place.unwrap_or(end)) as i64);
    let all = places
        .flat_map(|place| [place & 0xff, place >> 8])
        .chain(all);
    assets.add("kDungeonSecrets", Kind::Bytes, all)
}

pub fn build_characters(assets: &mut Assets, folder: &Folder) -> Result {
    let mut places = Vec::new();
    // Rooms with nobody share the first ones.
    let mut all = vec![0, END.into()];
    for room in 0..ROOMS {
        let name = room_file(room);
        let value = read(folder, &name)?;
        let sorting = value.get("Header")?.of("sort_sprites")?;
        let own = value.get("Sprites")?.list()?;
        if own.is_empty() && sorting == 0 {
            places.push(0);
            continue;
        }
        places.push(all.len() as i64);
        all.push(sorting);
        for character in own {
            let bytes = character_of(character);
            all.extend(bytes.map_err(|error| format!("{name}: {character:?}: {error}"))?);
        }
        all.push(END.into());
    }
    assets.add("kDungeonSprites", Kind::Bytes, all)?;
    assets.add("kDungeonSpriteOffs", Kind::Words, places)
}

fn character_of(character: &Value) -> Result<Vec<i64>> {
    let [x, y, floor, name, key @ ..] = character.list()? else {
        return Err("a place across and down, a floor and a name should be here".into());
    };
    let (x, y, name) = (x.number()?, y.number()?, name.text()?);
    ensure!(
        (0..0x20).contains(&x) && (0..0x20).contains(&y),
        "the place is outside of the room"
    );
    let floor = place_of(&FLOORS, floor.text()?)?;
    let (name, kind) = match (name.as_bytes().get(2), name.split_once('-')) {
        (Some(b'.'), Some((number, name))) => {
            let kind = number[3..].parse::<i64>();
            let kind = kind.map_err(|_| format!("{number} has no number after the dot"))?;
            (format!("{}-{name}", &number[..2]), kind)
        }
        _ => (name.to_string(), 0),
    };
    let number = place_of(&CHARACTERS, &name)?;
    let (number, kind) = match number - UNSEEN as i64 {
        unseen @ 0.. => (unseen, UNSEEN_KIND.into()),
        _ => (number, kind),
    };
    let mut all = vec![
        floor << 7 | (kind >> 3) << 5 | y,
        x | (kind & 7) << 5,
        number,
    ];
    if let [key] = key {
        let key = key.text()?;
        let found = KEYS.iter().find(|own| own.1 == key);
        let (place, _) = found.ok_or_else(|| format!("{key} is not known"))?;
        all.extend([i64::from(*place), 0, KEY.into()]);
    }
    Ok(all)
}

/// The maps that are found in dungeons.
pub fn build_maps(assets: &mut Assets, rom: &Rom) -> Result {
    const SIZES: [usize; 14] = [75, 125, 50, 75, 175, 75, 50, 75, 50, 200, 150, 75, 100, 200];
    const NO_ROOM: u8 = 0xf;
    let (mut floors, mut tiles) = (Vec::new(), Vec::new());
    for (number, size) in (0..).zip(SIZES) {
        let bytes = |places: u32, count: usize| {
            rom.bytes(0xa_0000 + u32::from(rom.word(places + number * 2)), count)
        };
        let floor = bytes(0x8a_f605, size);
        let rooms = floor.iter().filter(|room| **room != NO_ROOM).count();
        tiles.push(bytes(0x8a_fbe4, rooms));
        floors.push(floor);
    }
    assets.add_packed("kDungMap_FloorLayout", &floors)?;
    assets.add_packed("kDungMap_Tiles", &tiles)
}
