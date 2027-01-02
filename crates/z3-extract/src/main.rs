//! Takes the original's pictures, rooms, lands, texts and music out of its ROM,
//! into files that can be looked at and changed, and builds `zelda3_assets.dat`
//! from those.

mod assets;
mod colors;
mod entries;
mod font;
mod land;
mod languages;
mod music;
mod names;
mod pictures;
mod rom;
mod rooms;
mod sheets;
mod text;
mod tiles;
mod yaml;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use assets::Assets;
use languages::{AMERICAN, Language, language};
use rom::Rom;

/// What is wrong, in words.
type Result<T = ()> = std::result::Result<T, String>;

/// Returns with a message unless something holds.
macro_rules! ensure {
    ($holds:expr, $($message:tt)+) => {
        if !$holds {
            return Err(format!($($message)+));
        }
    };
}
use ensure;

const HELP: &str = "\
Builds zelda3_assets.dat from the files in the folder `extract`.

  -e, --extract-from-rom   first take those files out of the ROM, and replace them
  -r, --rom ROM            another ROM than zelda3.sfc or zelda3.smc
      --extract-dialogue   only take the texts and letters out of a translated ROM
      --languages L1,L2    also build these: de, fr, fr-c, en, es, pl, pt, redux, nl, sv
      --sprites-from-png   build the characters from their pictures, not from the ROM
      --no-build           leave zelda3_assets.dat as it is
      --print-strings      only print all texts
      --print-assets-header
                           print what the C version needs to know of the file
      --folder FOLDER      where the files are; zelda3_assets.dat is beside it
      --language LANGUAGE  take a ROM that is not known for one of this language";

#[derive(Debug, Default)]
struct Options {
    extract: bool,
    dialogue: bool,
    keep: bool,
    print_texts: bool,
    print_header: bool,
    from_pictures: bool,
    rom: Option<PathBuf>,
    folder: Option<PathBuf>,
    languages: Vec<&'static Language>,
    language: Option<&'static Language>,
}

fn main() -> ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    if words.iter().any(|word| word == "--help" || word == "-h") {
        println!("{HELP}");
        return ExitCode::SUCCESS;
    }
    match Options::read(words).and_then(|options| run(&options)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

impl Options {
    fn read(words: Vec<String>) -> Result<Self> {
        let mut options = Self::default();
        let mut words = words.into_iter();
        while let Some(word) = words.next() {
            let (word, given) = match word.split_once('=') {
                Some((word, value)) => (word.to_string(), Some(value.to_string())),
                None => (word, None),
            };
            let mut value = || {
                given
                    .clone()
                    .or_else(|| words.next())
                    .ok_or(format!("{word} needs a value"))
            };
            match &*word {
                "-e" | "--extract-from-rom" => options.extract = true,
                "--extract-dialogue" => options.dialogue = true,
                "--no-build" => options.keep = true,
                "--print-strings" => options.print_texts = true,
                "--print-assets-header" => options.print_header = true,
                "--sprites-from-png" => options.from_pictures = true,
                "-r" | "--rom" => options.rom = Some(value()?.into()),
                "--folder" => options.folder = Some(value()?.into()),
                "--language" => options.language = Some(language(&value()?)?),
                "--languages" => {
                    for name in value()?.split(',') {
                        let own = language(name)?;
                        let again = options.languages.iter().any(|other| other.name == name);
                        ensure!(
                            own.name != AMERICAN && !again,
                            "Language {name} is there twice"
                        );
                        options.languages.push(own);
                    }
                }
                _ => return Err(format!("{word} is not known\n\n{HELP}")),
            }
        }
        Ok(options)
    }

    /// The folder with the files, which is beside the ROM.
    fn folder(&self) -> Result<PathBuf> {
        const OWN: &str = "palette_usage.bin";
        if let Some(folder) = &self.folder {
            return folder
                .canonicalize()
                .map_err(|error| format!("{}: {error}", folder.display()));
        }
        let here = std::env::current_dir().map_err(|error| error.to_string())?;
        let folders = here.ancestors().map(|folder| folder.join("extract"));
        let found = { folders }.find(|folder| folder.join(OWN).is_file());
        found.ok_or_else(|| "there is no folder `extract` with palette_usage.bin".into())
    }

    fn rom(&self, beside: &Path) -> Result<PathBuf> {
        const NAMES: [&str; 2] = ["zelda3.sfc", "zelda3.smc"];
        match &self.rom {
            Some(path) => {
                let all = [beside.join(path), path.clone()];
                let found = all.into_iter().find(|path| path.is_file());
                found.ok_or_else(|| format!("No ROM found at provided path {}.", path.display()))
            }
            None => {
                let found = NAMES
                    .iter()
                    .map(|name| beside.join(name))
                    .find(|path| path.is_file());
                found.ok_or_else(|| {
                    format!(
                        "Could not find {} in {}.",
                        NAMES.join(" or "),
                        beside.display()
                    )
                })
            }
        }
    }
}

/// The folder that the files are in.
#[derive(Debug)]
struct Folder(PathBuf);

impl Folder {
    fn read(&self, name: &str) -> Result<Vec<u8>> {
        fs::read(self.0.join(name)).map_err(|error| format!("{name}: {error}"))
    }

    fn text(&self, name: &str) -> Result<String> {
        String::from_utf8(self.read(name)?).map_err(|error| format!("{name}: {error}"))
    }

    fn write(&self, name: &str, content: impl AsRef<[u8]>) -> Result {
        fs::write(self.0.join(name), content).map_err(|error| format!("{name}: {error}"))
    }
}

fn run(options: &Options) -> Result {
    let folder = Folder(options.folder()?);
    let beside = folder.0.parent().ok_or("the folder is in no other")?;
    let rom = Rom::load(&options.rom(beside)?, options.language)?;
    if options.dialogue {
        println!(
            "Identified ROM as: {} - \"{}\"",
            rom.language.name, rom.name
        );
        font::take(&rom, &folder)?;
        return folder.write(&rom.language.file("dialogue", "txt"), text::list(&rom));
    }
    ensure!(
        rom.language.name == AMERICAN,
        "This ROM is \"{}\".\n\nPlease verify your ROM is \"Legend of Zelda, The - A Link to the Past (USA)\". Only --extract-dialogue takes others.",
        rom.name
    );
    if options.extract {
        for name in ["img", "overworld", "dungeon", "sound", "sprites"] {
            fs::create_dir_all(folder.0.join(name)).map_err(|error| format!("{name}: {error}"))?;
        }
        land::take(&rom, &folder)?;
        rooms::take(&rom, &folder)?;
        folder.write(&rom.language.file("dialogue", "txt"), text::list(&rom))?;
        land::take_tiles(&rom, &folder)?;
        music::take::all(&rom, &folder)?;
        pictures::take(&rom, &folder)?;
        sheets::take(&rom, &folder)?;
        font::take(&rom, &folder)?;
    }
    if options.print_texts {
        print!("{}", text::list(&rom));
        return Ok(());
    }
    if options.keep {
        return Ok(());
    }
    let mut assets = Assets::default();
    music::build::all(&mut assets, &folder)?;
    rooms::build(&mut assets, &rom, &folder)?;
    pictures::build_hero(&mut assets, &folder)?;
    rooms::build_characters(&mut assets, &folder)?;
    land::build_tiles(&mut assets, &folder)?;
    sheets::build(&mut assets, &rom, &folder, options.from_pictures)?;
    assets.add_parts(&rom, &assets::PICTURES)?;
    text::build(&mut assets, &folder, &options.languages)?;
    rooms::build_maps(&mut assets, &rom)?;
    assets.add_tile_maps(&rom)?;
    land::build(&mut assets, &rom, &folder)?;
    assets.add_parts(&rom, &assets::GROUND)?;
    if options.print_header {
        print!("{}", assets.header());
    }
    let path = beside.join("zelda3_assets.dat");
    fs::write(&path, assets.file()).map_err(|error| format!("{}: {error}", path.display()))
}

#[cfg(test)]
mod tests {
    use sha2::{Digest, Sha256};

    use super::*;

    /// What the scripts that came with the C version made of the same ROM.
    const ORIGINAL: &str = "0fe2e4bd75d70f06fb9a74cd3a9cb336c838149b831b56e8792114a89292c793";

    /// The same with characters from their pictures, which are not packed again.
    const FROM_PICTURES: &str = "d0e98399dec537ea79ad68bb0862a4ea7f6f2f41292de0875caed64b5160d624";

    fn hash(beside: &Path) -> String {
        let file = fs::read(beside.join("zelda3_assets.dat")).expect("it was written");
        Sha256::digest(file)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    }

    #[test]
    #[ignore = "needs the ROM"]
    fn the_file_is_that_of_the_original_scripts() {
        let main = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let beside = std::env::temp_dir().join(format!("z3-extract-{}", std::process::id()));
        let folder = beside.join("extract");
        fs::create_dir_all(&folder).expect("there is room");
        for name in ["3x5_font.png", "palette_usage.bin"] {
            fs::copy(main.join("extract").join(name), folder.join(name)).expect("it is there");
        }
        let rom = Some(
            main.join("zelda3.sfc")
                .canonicalize()
                .expect("the ROM is there"),
        );
        let options = Options {
            extract: true,
            rom,
            folder: Some(folder),
            ..Options::default()
        };
        run(&options).expect("everything is taken out");
        assert_eq!(hash(&beside), ORIGINAL);
        fs::remove_file(beside.join("zelda3_assets.dat")).expect("it was written");
        let again = Options {
            extract: false,
            from_pictures: true,
            ..options
        };
        run(&again).expect("the characters come back from their pictures");
        assert_eq!(hash(&beside), FROM_PICTURES);
        fs::remove_dir_all(&beside).expect("it is ours");
    }
}
