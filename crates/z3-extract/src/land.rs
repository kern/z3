//! Both worlds outdoors: who lives where, what lies there and where its ways go.

use std::collections::BTreeMap;
use std::ops::Range;

use crate::assets::{Assets, Kind};
use crate::names::{AMBIENCES, AREAS, CHARACTERS, SECRETS, SONGS};
use crate::rom::Rom;
use crate::yaml::{self, Value, map};
use crate::{Folder, Result, ensure};

/// All areas: 64 of each world, and the special ones.
const AREAS_IN_ALL: u32 = 160;
const WORLD: u32 = 64;
/// The special areas start here.
const SPECIAL: u32 = 2 * WORLD;
/// Where someone lives from.
const INHABITED: u32 = 144;

/// A large area is as four small ones. Its first has all that is written down.
fn is_head(rom: &Rom, area: u32) -> bool {
    area >= SPECIAL || u32::from(rom.byte(0x82_a5ec + area % WORLD)) == area % WORLD
}

fn heads(rom: &Rom) -> impl Iterator<Item = u32> {
    (0..AREAS_IN_ALL).filter(move |&area| is_head(rom, area))
}

fn file(area: u32) -> String {
    format!("overworld/overworld-{area}.yaml")
}

/// Where an area is, in dots.
const fn corner(area: i64) -> [i64; 2] {
    [(area & 7) << 9, (area & 56) << 6]
}

/// The name of a number in a list of both.
pub fn named(all: &[(u8, &'static str)], number: u8) -> &'static str {
    let found = all.iter().find(|pair| pair.0 == number);
    found
        .map(|pair| pair.1)
        .expect("everything in the original has a name")
}

pub fn number_of(all: &[(u8, &str)], name: &str) -> Result<i64> {
    let found = all.iter().rev().find(|pair| pair.1 == name);
    found
        .map(|pair| pair.0.into())
        .ok_or_else(|| format!("{name} is not known"))
}

pub fn place_of(all: &[&str], name: &str) -> Result<i64> {
    let found = all.iter().rposition(|own| *own == name);
    found
        .map(|place| place as i64)
        .ok_or_else(|| format!("{name} is not known"))
}

/// Writes a file for each area.
pub fn take(rom: &Rom, folder: &Folder) -> Result {
    let (travel, entrances, holes, exits) = (travel(rom), entrances(rom), holes(rom), exits(rom));
    let of =
        |all: &BTreeMap<u32, Vec<Value>>, area: u32| all.get(&area).cloned().unwrap_or_default();
    for area in heads(rom) {
        let mut all = map! {
            "Header": header(rom, area),
            "Travel": of(&travel, area),
            "Entrances": of(&entrances, area),
        };
        if let Some(holes) = holes.get(&area) {
            all.add("Holes", holes.clone());
        }
        all.add("Exits", of(&exits, area));
        all.add("Items", items(rom, area));
        let mut add = |name: &str, stage: u32, sprites: u32| {
            let info = if area < SPECIAL {
                let place = area % WORLD + stage * WORLD;
                map! { "gfx": rom.byte(0x80_fa41 + place), "palette": rom.byte(0x80_fb41 + place) }
            } else {
                Value::Map(Vec::new())
            };
            all.add(
                name,
                map! { "info": info, "sprites": inhabitants(rom, sprites + area * 2) },
            );
        };
        if area < WORLD {
            add("Sprites.Beginning", 0, 0x89_c881);
            add("Sprites.FirstPart", 1, 0x89_c901);
            add("Sprites.SecondPart", 2, 0x89_ca21);
        } else if area < INHABITED {
            add("Sprites", 3, 0x89_ca21);
        }
        folder.write(&file(area), all.write())?;
    }
    Ok(())
}

fn header(rom: &Rom, area: u32) -> Value {
    /// The dark world and the special areas have the same music at all times.
    const TIMES: [&str; 4] = ["beginning", "zelda", "sword", "agahnim"];
    let sounds = |name: fn(u8) -> &'static str| {
        let one = |time: &str, place| (time.to_string(), name(rom.byte(place)).into());
        Value::Map(if area < WORLD {
            let places = (0..).map(|time| 0x82_c303 + area + time * WORLD);
            TIMES
                .iter()
                .zip(places)
                .map(|(time, place)| one(time, place))
                .collect()
        } else {
            vec![one("agahnim", 0x82_c403 + area - WORLD)]
        })
    };
    let until = |end: u32, value: i64| if area < end { value } else { -1 };
    let byte = |end: u32, place| {
        until(
            end,
            if area < end {
                rom.byte(place).into()
            } else {
                0
            },
        )
    };
    let text = if area < SPECIAL {
        rom.word(0x87_f51d + area * 2).into()
    } else {
        0
    };
    map! {
        "name": AREAS[area as usize],
        "size": if rom.byte(0x82_f88d + area) != 0 { "small" } else { "big" },
        "gfx": byte(SPECIAL, 0x80_fc9c + area),
        "palette": byte(136, 0x80_fd1c + area),
        "sign_text": until(SPECIAL, text),
        "music": sounds(|byte| named(&SONGS, byte & 0xf)),
        "ambient": sounds(|byte| named(&AMBIENCES, byte >> 4)),
    }
}

/// Things under bushes and stones, until one is at no place.
pub fn secrets(rom: &Rom, mut at: u32) -> Vec<Value> {
    const END: u16 = 0xffff;
    let mut all = Vec::new();
    while rom.word(at) != END {
        let tile = rom.word(at) / 2;
        let what = named(&SECRETS, rom.byte(at + 2));
        all.push(Value::List(vec![
            (tile % 64).into(),
            (tile / 64).into(),
            what.into(),
        ]));
        at += 3;
    }
    all
}

fn items(rom: &Rom, area: u32) -> Vec<Value> {
    if area >= SPECIAL {
        return Vec::new();
    }
    secrets(rom, 0x9b_0000 | u32::from(rom.word(0x9b_c2f9 + area * 2)))
}

fn inhabitants(rom: &Rom, place: u32) -> Vec<Value> {
    const END: u8 = 0xff;
    let mut at = 0x89_0000 + u32::from(rom.word(place));
    let mut all = Vec::new();
    while rom.byte(at) != END {
        let [down, across, kind] = [0, 1, 2].map(|more| rom.byte(at + more));
        let name = CHARACTERS[usize::from(kind)];
        all.push(Value::List(vec![across.into(), down.into(), name.into()]));
        at += 3;
    }
    all
}

/// Where the hero, the picture and the camera are when they come to an area, and
/// which part of its map has to be there.
#[derive(Clone, Copy, Debug)]
struct Arrival {
    hero: [i64; 2],
    scroll: [i64; 2],
    camera: [i64; 2],
    load: i64,
    unknown: [i8; 2],
}

/// Where the ROM has those of all arrivals: down comes before across.
struct ArrivalPlaces {
    load: u32,
    scroll: [u32; 2],
    hero: [u32; 2],
    camera: [u32; 2],
    unknown: [u32; 2],
    /// How many bytes each of the last has.
    unknown_size: u32,
}

impl Arrival {
    fn read(rom: &Rom, places: &ArrivalPlaces, number: u32, area: u32) -> Self {
        let corner = corner(area.into());
        let word = |place: u32| i64::from(rom.word(place + number * 2));
        let pair = |[down, across]: [u32; 2]| [word(across) - corner[0], word(down) - corner[1]];
        Self {
            hero: pair(places.hero),
            scroll: pair(places.scroll),
            camera: pair(places.camera),
            load: word(places.load),
            unknown: places
                .unknown
                .map(|place| rom.signed(place + number * places.unknown_size)),
        }
    }

    fn add_to(&self, value: &mut Value) {
        let Self {
            hero,
            scroll,
            camera,
            load,
            unknown,
        } = *self;
        value.add("xy", hero);
        value.add("scroll_xy", scroll);
        value.add("camera_xy", camera);
        let part = |load: i64, scroll: i64| (load - (scroll >> 4)) & 0x3f;
        value.add(
            "load_xy",
            [part(load >> 1, scroll[0]), part(load >> 7, scroll[1])],
        );
        value.add("unk", unknown);
    }
}

/// Where the bird takes the hero, and where whirlpools do.
fn travel(rom: &Rom) -> BTreeMap<u32, Vec<Value>> {
    const PLACES: ArrivalPlaces = ArrivalPlaces {
        load: 0x82_eb07,
        scroll: [0x82_eb29, 0x82_eb4b],
        hero: [0x82_eb6d, 0x82_eb8f],
        camera: [0x82_ebb1, 0x82_ebd3],
        unknown: [0x82_ebf5, 0x82_ec17],
        unknown_size: 2,
    };
    let mut all = BTreeMap::<_, Vec<_>>::new();
    for number in 0..TRAVELS as u32 {
        let area = u32::from(rom.word(0x82_eae5 + number * 2));
        let mut value = match number.checked_sub(BIRD_TRAVELS) {
            None => map! { "bird_travel_id": number },
            Some(pool) => map! { "whirlpool_src_area": rom.word(0x82_ecf8 + pool * 2) },
        };
        Arrival::read(rom, &PLACES, number, area).add_to(&mut value);
        all.entry(area).or_default().push(value);
    }
    all
}

const TRAVELS: usize = 17;
const BIRD_TRAVELS: u32 = 9;
const EXITS: usize = 79;
const ENTRANCES: usize = 129;
const HOLES: usize = 19;
/// Rooms from here on lead to special areas.
const SPECIAL_ROOMS: i64 = 0x180;
const SPECIAL_EXITS: usize = 16;

/// Across and down, in tiles, of a place in the map.
fn tile(place: u16) -> [u16; 2] {
    [place >> 1 & 0x3f, place >> 7 & 0x3f]
}

fn entrances(rom: &Rom) -> BTreeMap<u32, Vec<Value>> {
    let mut all = BTreeMap::<_, Vec<_>>::new();
    for number in 0..ENTRANCES as u32 {
        let [x, y] = tile(rom.word(0x9b_ba71 + number * 2));
        let value = map! {
            "index": number, "x": x, "y": y, "entrance_id": rom.byte(0x9b_bb73 + number),
        };
        all.entry(rom.word(0x9b_b96f + number * 2).into())
            .or_default()
            .push(value);
    }
    all
}

/// Holes that the hero can fall into.
fn holes(rom: &Rom) -> BTreeMap<u32, Vec<Value>> {
    /// They are written as eight tiles higher.
    const HIGHER: u16 = 0x400;
    let mut all = BTreeMap::<_, Vec<_>>::new();
    for number in 0..HOLES as u32 {
        let [x, y] = tile(rom.word(0x9b_b800 + number * 2).wrapping_add(HIGHER));
        let value = map! { "x": x, "y": y, "entrance_id": rom.byte(0x9b_b84c + number) };
        all.entry(rom.word(0x9b_b826 + number * 2).into())
            .or_default()
            .push(value);
    }
    all
}

/// Where the hero comes out of rooms.
fn exits(rom: &Rom) -> BTreeMap<u32, Vec<Value>> {
    const PLACES: ArrivalPlaces = ArrivalPlaces {
        load: 0x82_de77,
        scroll: [0x82_df15, 0x82_dfb3],
        hero: [0x82_e051, 0x82_e0ef],
        camera: [0x82_e18d, 0x82_e22b],
        unknown: [0x82_e2c9, 0x82_e318],
        unknown_size: 1,
    };
    let mut all = BTreeMap::<_, Vec<_>>::new();
    for number in 0..EXITS as u32 {
        let room = rom.word(0x82_dd8a + number * 2);
        let area = u32::from(rom.byte(0x82_de28 + number));
        let mut value = map! { "index": number, "room": room };
        Arrival::read(rom, &PLACES, number, area).add_to(&mut value);
        let special = i64::from(room) - SPECIAL_ROOMS;
        if (0..SPECIAL_EXITS as i64).contains(&special) {
            value.add("special_exit", special_exit(rom, special as u32));
        }
        for (place, [heavy, light]) in [
            (0x82_e367, ["bombable", "wooden"]),
            (0x82_e405, ["palace", "sanctuary"]),
        ] {
            let door = rom.word(place + number * 2);
            if door != 0 {
                value.add("door", self::door(door, [heavy, light]));
            }
        }
        all.entry(area).or_default().push(value);
    }
    all
}

/// The highest bit says which of two kinds of doors it is.
pub fn door(door: u16, [heavy, light]: [&str; 2]) -> Value {
    let kind = if door & 0x8000 != 0 { heavy } else { light };
    Value::List(vec![
        kind.into(),
        (door >> 1 & 0x3f).into(),
        (door >> 7 & 0x7f).into(),
    ])
}

fn special_exit(rom: &Rom, number: u32) -> Value {
    let byte = |place: u32| rom.byte(place + number);
    let word = |place: u32| rom.word(place + number * 2);
    let signed = |place: u32| word(place).cast_signed();
    map! {
        "dir": byte(0x82_e801) >> 1,
        "spr_gfx": byte(0x82_e811),
        "aux_gfx": byte(0x82_e821),
        "pal_bg": byte(0x82_e831),
        "pal_spr": byte(0x82_e841),
        "top": word(0x82_e6e1),
        "bottom": word(0x82_e701),
        "left": word(0x82_e721),
        "right": word(0x82_e741),
        "left_edge_of_map": word(0x82_e7e1),
        "unk4": signed(0x82_e761),
        "unk6": signed(0x82_e781),
        "unk5": signed(0x82_e7a1),
        "unk7": signed(0x82_e7c1),
    }
}

/// Which four tiles of 16 dots each tile of 32 is made of.
pub fn take_tiles(rom: &Rom, folder: &Folder) -> Result {
    const GROUPS: u32 = 2218;
    const CORNERS: [u32; 4] = [0x83_8000, 0x83_b400, 0x84_8000, 0x84_b400];
    let mut text = String::new();
    for group in 0..GROUPS {
        // Four numbers of twelve bits are in six bytes: the low parts first.
        let corners = CORNERS.map(|place| {
            let byte = |more: u32| u16::from(rom.byte(place + group * 6 + more));
            let (first, second) = (byte(4), byte(5));
            let high = [first >> 4, first & 0xf, second >> 4, second & 0xf];
            [0, 1, 2, 3].map(|own| byte(own as u32) | high[own] << 8)
        });
        for own in 0..4 {
            let [a, b, c, d] = corners.map(|corner| corner[own]);
            let number = group as usize * 4 + own;
            text += &format!("{number:5}: {a:4}, {b:4}, {c:4}, {d:4}\n");
        }
    }
    folder.write(TILES, text)
}

const TILES: &str = "map32_to_map16.txt";

pub fn build_tiles(assets: &mut Assets, folder: &Folder) -> Result {
    let text = folder.text(TILES)?;
    let mut tiles = BTreeMap::new();
    for row in text.lines() {
        let read = || -> Option<(usize, [i64; 4])> {
            let (number, tiles) = row.trim().split_once(':')?;
            let mut all = tiles.split(',').map(|tile| tile.trim().parse().ok());
            let tiles = [all.next()??, all.next()??, all.next()??, all.next()??];
            Some((number.trim().parse().ok()?, tiles))
        };
        let (number, own) =
            { read }().ok_or_else(|| format!("{TILES}: this cannot be read: {row}"))?;
        tiles.insert(number, own);
    }
    for corner in 0..4 {
        let mut all = Vec::new();
        for first in (0..tiles.len()).step_by(4) {
            let mut own = [0; 4];
            for (more, tile) in own.iter_mut().enumerate() {
                let of = tiles.get(&(first + more));
                *tile = of.ok_or_else(|| format!("{TILES}: there is no {}", first + more))?[corner];
            }
            let [a, b, c, d] = own;
            all.extend(own.map(|tile| tile & 0xff));
            all.extend([(a >> 8) << 4 | b >> 8, (c >> 8) << 4 | d >> 8]);
        }
        assets.add(&format!("kMap32ToMap16_{corner}"), Kind::Bytes, all)?;
    }
    Ok(())
}

/// Tables that are filled bit by bit.
#[derive(Debug, Default)]
struct Tables(Vec<(&'static str, Kind, Vec<Option<i64>>)>);

impl Tables {
    /// Adds a table with nothing in it yet.
    fn add(&mut self, kind: Kind, name: &'static str, size: usize) {
        self.0.push((name, kind, vec![None; size]));
    }

    /// Adds a table of zeros.
    fn add_zeros(&mut self, kind: Kind, name: &'static str, size: usize) {
        self.0.push((name, kind, vec![Some(0); size]));
    }

    fn get(&mut self, name: &str) -> &mut Vec<Option<i64>> {
        let found = self.0.iter_mut().find(|table| table.0 == name);
        &mut found.expect("the table was added").2
    }

    fn set(&mut self, name: &str, place: i64, value: i64) -> Result {
        let table = self.get(name);
        let size = table.len();
        let own = usize::try_from(place)
            .ok()
            .and_then(|place| table.get_mut(place));
        *own.ok_or_else(|| format!("{name} has {size} places, and {place} is none of them"))? =
            Some(value);
        Ok(())
    }

    /// Sets what has to be there only once.
    fn set_new(&mut self, name: &str, place: i64, value: i64) -> Result {
        let own = usize::try_from(place)
            .ok()
            .and_then(|place| self.get(name).get(place).copied());
        ensure!(own.flatten().is_none(), "{name}: {place} is there twice");
        self.set(name, place, value)
    }

    /// Sets something for all four parts of a large area.
    fn set_area(&mut self, name: &str, area: u32, place: i64, value: i64) -> Result {
        self.set(name, place, value)?;
        if area < SPECIAL && self.get(SMALL)[area as usize] == Some(0) {
            for more in [1, 8, 9] {
                self.set(name, place + more, value)?;
            }
        }
        Ok(())
    }

    fn write(self, assets: &mut Assets) -> Result {
        for (name, kind, values) in self.0 {
            let mut all = Vec::new();
            for (place, value) in values.into_iter().enumerate() {
                all.push(value.ok_or_else(|| format!("{name}: there is nothing for {place}"))?);
            }
            assets.add(name, kind, all)?;
        }
        Ok(())
    }
}

const SMALL: &str = "kOverworldMapIsSmall";

pub fn build(assets: &mut Assets, rom: &Rom, folder: &Folder) -> Result {
    for (name, places) in [
        ("kOverworld_Hibytes_Comp", 0x82_f94d),
        ("kOverworld_Lobytes_Comp", 0x82_fb2d),
    ] {
        let mut all = Vec::new();
        for area in 0..AREAS_IN_ALL {
            let address = rom.address(places + area * 3);
            let (_, length) = rom.unpack(address, true)?;
            all.push(rom.bytes(address, length));
        }
        assets.add_packed(name, &all)?;
    }
    let mut areas = Vec::new();
    for area in heads(rom) {
        let name = file(area);
        let value = yaml::read(&folder.text(&name)?).map_err(|error| format!("{name}, {error}"))?;
        areas.push((area, value));
    }
    let mut tables = Tables::default();
    type Step = fn(&mut Tables, u32, &Value) -> Result;
    let each = |tables: &mut Tables, step: Step| {
        areas.iter().try_for_each(|(area, value)| {
            step(tables, *area, value).map_err(|error| format!("{}: {error}", file(*area)))
        })
    };
    add_headers(&mut tables);
    each(&mut tables, header_of)?;
    add_travels(&mut tables);
    let mut pools = 0;
    for (area, value) in &areas {
        travels_of(&mut tables, *area, value, &mut pools)
            .map_err(|error| format!("{}: {error}", file(*area)))?;
    }
    add_entrances(&mut tables);
    each(&mut tables, entrances_of)?;
    build_holes(&mut tables, &areas)?;
    add_exits(&mut tables);
    each(&mut tables, exits_of)?;
    tables.add(Kind::Words, "kOverworldSecrets_Offs", SPECIAL as usize);
    tables.add(Kind::Bytes, "kOverworldSecrets", 0);
    each(&mut tables, items_of)?;
    // Areas with nothing share the end of the last one.
    let end = tables.get("kOverworldSecrets").len() as i64 - 2;
    for place in tables.get("kOverworldSecrets_Offs") {
        *place = place.or(Some(end));
    }
    build_inhabitants(&mut tables, &areas)?;
    tables.write(assets)
}

fn add_headers(tables: &mut Tables) {
    tables.add_zeros(Kind::Bytes, SMALL, 192);
    tables.add(Kind::Bytes, "kOverworldAuxTileThemeIndexes", 128);
    tables.add(Kind::Bytes, "kOverworldBgPalettes", 136);
    tables.add(Kind::Words, "kOverworld_SignText", 128);
    tables.add(Kind::Bytes, "kOwMusicSets", 256);
    tables.add(Kind::Bytes, "kOwMusicSets2", 96);
}

fn header_of(tables: &mut Tables, area: u32, value: &Value) -> Result {
    let header = value.get("Header")?;
    let place = i64::from(area);
    let is_small = match header.get("size")?.text()? {
        "small" => 1,
        "big" => 0,
        other => return Err(format!("the size is {other}, and not small or big")),
    };
    tables.set(SMALL, place, is_small)?;
    for (table, name) in [
        ("kOverworldAuxTileThemeIndexes", "gfx"),
        ("kOverworldBgPalettes", "palette"),
        ("kOverworld_SignText", "sign_text"),
    ] {
        if (area as usize) < tables.get(table).len() {
            tables.set_area(table, area, place, header.of(name)?)?;
        }
    }
    let sound = |time: &str| -> Result<i64> {
        let music = number_of(&SONGS, header.get("music")?.get(time)?.text()?)?;
        let ambient = number_of(&AMBIENCES, header.get("ambient")?.get(time)?.text()?)?;
        Ok(music | ambient << 4)
    };
    if area < WORLD {
        for (stage, time) in (0..).zip(["beginning", "zelda", "sword", "agahnim"]) {
            let place = place + stage * i64::from(WORLD);
            tables.set_area("kOwMusicSets", area, place, sound(time)?)?;
        }
    } else {
        let place = place - i64::from(WORLD);
        tables.set_area("kOwMusicSets2", area, place, sound("agahnim")?)?;
    }
    Ok(())
}

/// The names of the tables for arrivals, in the order of [`arrival`].
type ArrivalTables = [&'static str; 9];

/// Sets where someone arrives.
fn arrival(
    tables: &mut Tables,
    names: ArrivalTables,
    place: i64,
    area: u32,
    value: &Value,
) -> Result {
    let corner = corner(area.into());
    let pair = |name: &str| {
        value
            .get(name)?
            .numbers::<2>()
            .map_err(|error| format!("{name}: {error}"))
    };
    let (scroll, load) = (pair("scroll_xy")?, pair("load_xy")?);
    let (hero, camera, unknown) = (pair("xy")?, pair("camera_xy")?, pair("unk")?);
    let part = |own: usize| ((scroll[own] >> 4) + load[own]) & 0x3f;
    let values = [
        part(1) << 7 | part(0) << 1,
        scroll[0] + corner[0],
        scroll[1] + corner[1],
        hero[0] + corner[0],
        hero[1] + corner[1],
        camera[0] + corner[0],
        camera[1] + corner[1],
        unknown[0],
        unknown[1],
    ];
    names
        .into_iter()
        .zip(values)
        .try_for_each(|(name, value)| tables.set(name, place, value))
}

const TRAVEL_TABLES: ArrivalTables = [
    "kBirdTravel_Map16LoadSrcOff",
    "kBirdTravel_ScrollX",
    "kBirdTravel_ScrollY",
    "kBirdTravel_LinkXCoord",
    "kBirdTravel_LinkYCoord",
    "kBirdTravel_CameraXScroll",
    "kBirdTravel_CameraYScroll",
    "kBirdTravel_Unk1",
    "kBirdTravel_Unk3",
];

/// The last two are signed.
fn add_arrivals(tables: &mut Tables, names: ArrivalTables, size: usize) {
    for name in names {
        let is_signed = name.contains("_Unk");
        tables.add(
            if is_signed { Kind::Signed } else { Kind::Words },
            name,
            size,
        );
    }
}

fn add_travels(tables: &mut Tables) {
    tables.add(Kind::Words, "kBirdTravel_ScreenIndex", TRAVELS);
    add_arrivals(tables, TRAVEL_TABLES, TRAVELS);
    tables.add(
        Kind::Words,
        "kWhirlpoolAreas",
        TRAVELS - BIRD_TRAVELS as usize,
    );
}

/// Whirlpools have no numbers of their own: they are counted.
fn travels_of(tables: &mut Tables, area: u32, value: &Value, pools: &mut i64) -> Result {
    for travel in value.get("Travel")?.list()? {
        let place = if let Some(number) = travel.find("bird_travel_id") {
            number.number()?
        } else {
            tables.set("kWhirlpoolAreas", *pools, travel.of("whirlpool_src_area")?)?;
            *pools += 1;
            *pools - 1 + i64::from(BIRD_TRAVELS)
        };
        tables.set("kBirdTravel_ScreenIndex", place, area.into())?;
        arrival(tables, TRAVEL_TABLES, place, area, travel)?;
    }
    Ok(())
}

fn add_entrances(tables: &mut Tables) {
    tables.add(Kind::Words, "kOverworld_Entrance_Area", ENTRANCES);
    tables.add(Kind::Words, "kOverworld_Entrance_Pos", ENTRANCES);
    tables.add(Kind::Bytes, "kOverworld_Entrance_Id", ENTRANCES);
}

fn entrances_of(tables: &mut Tables, area: u32, value: &Value) -> Result {
    for entrance in value.get("Entrances")?.list()? {
        let place = entrance.of("index")?;
        tables.set_new("kOverworld_Entrance_Id", place, entrance.of("entrance_id")?)?;
        tables.set("kOverworld_Entrance_Area", place, area.into())?;
        let tile = entrance.of("x")? << 1 | entrance.of("y")? << 7;
        tables.set("kOverworld_Entrance_Pos", place, tile)?;
    }
    Ok(())
}

fn build_holes(tables: &mut Tables, areas: &[(u32, Value)]) -> Result {
    tables.add(Kind::Words, "kFallHole_Area", HOLES);
    tables.add(Kind::Words, "kFallHole_Pos", HOLES);
    tables.add(Kind::Bytes, "kFallHole_Entrances", HOLES);
    let mut holes = Vec::new();
    for (area, value) in areas {
        for hole in value.find("Holes").map_or(Ok(&[][..]), Value::list)? {
            let (x, y) = (hole.of("x")?, hole.of("y")?);
            holes.push((
                hole.of("entrance_id")?,
                x << 1 | ((y - 8) & 0x3f) << 7,
                i64::from(*area),
            ));
        }
    }
    holes.sort_unstable();
    for (place, (entrance, tile, area)) in (0..).zip(holes) {
        tables.set("kFallHole_Area", place, area)?;
        tables.set("kFallHole_Pos", place, tile)?;
        tables.set("kFallHole_Entrances", place, entrance)?;
    }
    Ok(())
}

const EXIT_TABLES: ArrivalTables = [
    "kExitData_Map16LoadSrcOff",
    "kExitData_ScrollX",
    "kExitData_ScrollY",
    "kExitData_XCoord",
    "kExitData_YCoord",
    "kExitData_CameraXScroll",
    "kExitData_CameraYScroll",
    "kExitData_Unk1",
    "kExitData_Unk3",
];

/// The tables for exits to special areas, and the names of what is in them.
const SPECIAL_TABLES: [(&str, Kind, &str); 14] = [
    ("kSpExit_Top", Kind::Words, "top"),
    ("kSpExit_Bottom", Kind::Words, "bottom"),
    ("kSpExit_Left", Kind::Words, "left"),
    ("kSpExit_Right", Kind::Words, "right"),
    ("kSpExit_Tab4", Kind::SignedWords, "unk4"),
    ("kSpExit_Tab5", Kind::SignedWords, "unk5"),
    ("kSpExit_Tab6", Kind::SignedWords, "unk6"),
    ("kSpExit_Tab7", Kind::SignedWords, "unk7"),
    ("kSpExit_LeftEdgeOfMap", Kind::Words, "left_edge_of_map"),
    ("kSpExit_Dir", Kind::Bytes, "dir"),
    ("kSpExit_SprGfx", Kind::Bytes, "spr_gfx"),
    ("kSpExit_AuxGfx", Kind::Bytes, "aux_gfx"),
    ("kSpExit_PalBg", Kind::Bytes, "pal_bg"),
    ("kSpExit_PalSpr", Kind::Bytes, "pal_spr"),
];

fn add_exits(tables: &mut Tables) {
    let (arrivals, unknown) = EXIT_TABLES.split_at(7);
    tables.add(Kind::Bytes, "kExitData_ScreenIndex", EXITS);
    tables.add(Kind::Words, "kExitDataRooms", EXITS);
    arrivals
        .iter()
        .for_each(|name| tables.add(Kind::Words, name, EXITS));
    tables.add_zeros(Kind::Words, "kExitData_NormalDoor", EXITS);
    tables.add_zeros(Kind::Words, "kExitData_FancyDoor", EXITS);
    unknown
        .iter()
        .for_each(|name| tables.add(Kind::Signed, name, EXITS));
    for (name, kind, _) in SPECIAL_TABLES {
        tables.add_zeros(kind, name, SPECIAL_EXITS);
    }
}

fn exits_of(tables: &mut Tables, area: u32, value: &Value) -> Result {
    for exit in value.get("Exits")?.list()? {
        let (place, room) = (exit.of("index")?, exit.of("room")?);
        tables.set_new("kExitData_ScreenIndex", place, area.into())?;
        tables.set("kExitDataRooms", place, room)?;
        arrival(tables, EXIT_TABLES, place, area, exit)?;
        if let Some(door) = exit.find("door") {
            let (table, heavy) = match door.list()?.first().map_or(Ok(""), Value::text)? {
                "bombable" => ("kExitData_NormalDoor", 0x8000),
                "wooden" => ("kExitData_NormalDoor", 0),
                "palace" => ("kExitData_FancyDoor", 0x8000),
                "sanctuary" => ("kExitData_FancyDoor", 0),
                other => return Err(format!("there is no kind of door {other}")),
            };
            tables.set(table, place, door_tile(door)? | heavy)?;
        }
        if let Some(special) = exit.find("special_exit") {
            for (table, _, name) in SPECIAL_TABLES {
                let value = special.of(name)? * if name == "dir" { 2 } else { 1 };
                tables.set(table, room - SPECIAL_ROOMS, value)?;
            }
        }
    }
    Ok(())
}

/// Where a door is, after its kind.
pub fn door_tile(door: &Value) -> Result<i64> {
    match door.list()? {
        [_, x, y, ..] => Ok(x.number()? << 1 | y.number()? << 7),
        _ => Err("a door has a kind, and a place across and down".into()),
    }
}

/// Across, down and what it is.
pub fn placed(value: &Value) -> Result<(i64, i64, &str)> {
    match value.list()? {
        [x, y, what, ..] => Ok((x.number()?, y.number()?, what.text()?)),
        _ => Err(format!(
            "{value:?} is not a place across and down, and a name"
        )),
    }
}

fn items_of(tables: &mut Tables, area: u32, value: &Value) -> Result {
    let items = value.get("Items")?.list()?;
    if items.is_empty() {
        return Ok(());
    }
    ensure!(area < SPECIAL, "nothing can lie in a special area");
    let start = tables.get("kOverworldSecrets").len() as i64;
    tables.set_area("kOverworldSecrets_Offs", area, area.into(), start)?;
    let mut all = Vec::new();
    for item in items {
        let (x, y, what) = placed(item)?;
        let place = x << 1 | y << 7;
        all.extend([place & 0xff, place >> 8, number_of(&SECRETS, what)?]);
    }
    all.extend([0xff; 2]);
    tables
        .get("kOverworldSecrets")
        .extend(all.into_iter().map(Some));
    Ok(())
}

fn build_inhabitants(tables: &mut Tables, areas: &[(u32, Value)]) -> Result {
    const END: Option<i64> = Some(0xff);
    /// Areas, their part in the files, the times it is for and where its pictures are.
    const PARTS: [(Range<u32>, &str, &[u32], u32); 4] = [
        (0..WORLD, "Sprites.Beginning", &[0], 0),
        (0..WORLD, "Sprites.FirstPart", &[1], 1),
        (0..WORLD, "Sprites.SecondPart", &[2], 2),
        (WORLD..INHABITED, "Sprites", &[1, 2], 3),
    ];
    const ALL: &str = "kOverworldSprites";
    tables.add_zeros(Kind::Words, "kOverworldSpriteOffs", INHABITED as usize * 3);
    tables.add(Kind::Bytes, ALL, 0);
    tables.add(Kind::Bytes, "kOverworldSpriteGfx", 256);
    tables.add(Kind::Bytes, "kOverworldSpritePalettes", 256);
    tables.get(ALL).push(END);
    for (part, name, times, pictures) in PARTS {
        for (area, value) in areas.iter().filter(|(area, _)| part.contains(area)) {
            let own = value.get(name)?;
            if *area < SPECIAL {
                let (info, place) = (own.get("info")?, i64::from(area % WORLD + pictures * WORLD));
                tables.set_area("kOverworldSpriteGfx", *area, place, info.of("gfx")?)?;
                tables.set_area(
                    "kOverworldSpritePalettes",
                    *area,
                    place,
                    info.of("palette")?,
                )?;
            }
            let sprites = own.get("sprites")?.list()?;
            if sprites.is_empty() {
                continue;
            }
            let start = tables.get(ALL).len() as i64;
            for time in times {
                tables.set(
                    "kOverworldSpriteOffs",
                    (time * INHABITED + area).into(),
                    start,
                )?;
            }
            for sprite in sprites {
                let (x, y, name) = placed(sprite)?;
                let kind = place_of(&CHARACTERS, name)?;
                tables.get(ALL).extend([y, x, kind].map(Some));
            }
            tables.get(ALL).push(END);
        }
    }
    Ok(())
}
