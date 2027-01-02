//! Quests show other pictures without playing any differently.

use std::path::Path;

use z3_engine::drawing::artwork::Image;
use z3_engine::drawing::screen::Margins;
use z3_kit::files::{Wish, read_png, write_png};
use z3_kit::session::Session;
use z3_kit::sheet::{Artwork, POSES};
use z3_quests::shelf::{SHELF, choose};

const PINK: [u8; 4] = [255, 0, 200, 255];

fn plain(width: usize, height: usize, color: [u8; 4]) -> Image {
    Image::new(width, vec![color; width * height])
}

#[test]
fn a_sheet_gives_back_what_was_put_on_it() {
    let mut artwork = Artwork::drawn();
    let hero = format!("hero 0 0 {} {}", POSES.0, POSES.1);
    let poses = plain(POSES.0, POSES.1, PINK);
    artwork.use_sheet(&poses, Some(&hero)).expect("a hero");
    let (sheet, map) = artwork.to_sheet();
    let folder = std::env::temp_dir().join(format!("z3-sheet-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("a folder");
    let file = folder.join("sheet.png");
    write_png(&file, &sheet).expect("written");
    let read = read_png(&file).expect("read");
    std::fs::remove_dir_all(&folder).expect("removed");
    assert_eq!(read, sheet);
    for map in [None, Some(&map[..])] {
        let mut again = Artwork::drawn();
        again.use_sheet(&read, map).expect("the same sheet");
        let (same, _) = again.to_sheet();
        assert!(same == sheet, "with a map: {}", map.is_some());
    }
}

#[test]
fn a_sheet_changes_only_what_it_has() {
    let mut artwork = Artwork::drawn();
    let map = "# a comment\n\nslime-2 4 0 30 20\nbush 0 0 32 32\n";
    let sheet = plain(64, 64, PINK);
    artwork.use_sheet(&sheet, Some(map)).expect("two pictures");
    let get = |name| artwork.get(name).expect("a picture");
    // Characters may have any size, and tiles are made to fit.
    assert_eq!((get("slime-2").width(), get("slime-2").height()), (30, 20));
    assert_eq!((get("bush").width(), get("bush").height()), (16, 16));
    assert_eq!(get("bush").row(3)[3], PINK);
    let before = Artwork::drawn();
    assert_eq!(artwork.get("slime-1"), before.get("slime-1"));
    assert_eq!(artwork.get("plate-down"), before.get("plate-down"));
}

#[test]
fn a_wrong_map_is_explained() {
    let sheet = plain(16, 16, PINK);
    let wrong = |map| {
        let mut artwork = Artwork::drawn();
        artwork.use_sheet(&sheet, Some(map)).expect_err("wrong")
    };
    assert!(wrong("dragon 0 0 16 16").contains("dragon"));
    assert!(wrong("bush 0 0 16").contains("four numbers"));
    assert!(wrong("bush 8 0 16 16").contains("inside"));
    assert!(wrong("bush 0 0 0 16").contains("size"));
    assert!(Artwork::extracted(b"nothing").is_err());
    let own = (SHELF[0].content)();
    assert!(Artwork::extracted(&own).is_err(), "not the original's file");
}

/// Plays every quest to its end with a hero of one color and with the
/// original's pictures where they are at hand.
#[test]
fn quests_can_be_won_with_other_pictures() {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../zelda3_assets.dat");
    let wish = Wish {
        drawn: !assets.is_file(),
        assets: Some(assets),
        ..Wish::default()
    };
    let (mut artwork, _) = wish.gather(Path::new("nowhere")).expect("pictures");
    let hero = format!("hero 0 0 {} {}", POSES.0, POSES.1);
    let poses = plain(POSES.0, POSES.1, PINK);
    artwork.use_sheet(&poses, Some(&hero)).expect("a hero");
    assert!(choose(artwork));
    assert!(!choose(Artwork::drawn()), "too late");
    std::thread::scope(|scope| {
        // The wilds have no end.
        for entry in SHELF.into_iter().filter(|entry| entry.name != "wilds") {
            scope.spawn(move || {
                let mut session = Session::new(entry, Margins::default());
                let mut seen = 0;
                let won = (0..60_000).position(|turn| {
                    session.turn((entry.autopilot)(&session.player.state, turn));
                    if turn % 16 == 0 {
                        let shown = &session.player.draw().dots;
                        seen += usize::from(shown.contains(&[PINK[0], PINK[1], PINK[2]]));
                    }
                    (entry.is_won)(&session.player.state)
                });
                let turns = won.unwrap_or_else(|| panic!("{} is not won", entry.name));
                // The hero blinks when hurt and is away while a land opens.
                let drawn = turns / 16;
                assert!(seen * 10 > drawn * 7, "{}: {seen} of {drawn}", entry.name);
            });
        }
    });
}

#[test]
fn all_pictures_are_on_the_sheet() {
    let (_, map) = Artwork::drawn().to_sheet();
    let names = map
        .lines()
        .skip(1)
        .map(|line| line.split(' ').next().expect("a name"));
    let artwork = Artwork::drawn();
    let missing: Vec<_> = names.filter(|name| artwork.get(name).is_none()).collect();
    assert_eq!(missing, ["hero", "sword"]);
    let taken = map.lines().skip(1).map(|line| {
        let place = line
            .split(' ')
            .skip(1)
            .map(|word| word.parse().expect("a number"));
        place.collect::<Vec<usize>>()
    });
    let taken: Vec<_> = taken.collect();
    for (number, a) in taken.iter().enumerate() {
        for b in &taken[..number] {
            let apart =
                |axis: usize| a[axis] >= b[axis] + b[axis + 2] || b[axis] >= a[axis] + a[axis + 2];
            assert!(apart(0) || apart(1), "{a:?} and {b:?} overlap");
        }
    }
}
