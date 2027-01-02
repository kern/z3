//! Small helpers for working on the game and its files.

mod dictionary;
mod inputs;
mod msu;
mod opus;
mod rename;
mod resample;

use std::path::Path;
use std::process::ExitCode;

/// What is wrong, in words.
type Result<T = ()> = std::result::Result<T, String>;

const HELP: &str = "\
  inputs RECORDING         print which buttons are held in a recording, and from when on
  dictionary TEXTS         find the parts of words that make a dialogue.txt shortest
  rename NAMES [FOLDER]    rename words in all .c and .h files of a folder. Each line
                           of the file NAMES has an old and a new name
  msu FOLDER               pack the MSU music ALttP-msu-Deluxe-*.pcm as .opuz files";

fn main() -> ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let done = match *words {
        ["inputs", file] => read(file)
            .and_then(|data| inputs::list(&data))
            .map(|text| print!("{text}")),
        ["dictionary", file] => text(file)
            .and_then(|text| dictionary::find(&text))
            .map(|text| print!("{text}")),
        ["rename", names] => text(names).and_then(|names| rename::all(&names, Path::new("."))),
        ["rename", names, folder] => {
            text(names).and_then(|names| rename::all(&names, Path::new(folder)))
        }
        ["msu", folder] => msu::all(Path::new(folder)),
        _ => Err(HELP.into()),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn read(path: impl AsRef<Path>) -> Result<Vec<u8>> {
    let path = path.as_ref();
    std::fs::read(path).map_err(|error| format!("{}: {error}", path.display()))
}

fn text(path: impl AsRef<Path>) -> Result<String> {
    String::from_utf8(read(path)?).map_err(|error| error.to_string())
}

fn write(path: &Path, content: impl AsRef<[u8]>) -> Result {
    std::fs::write(path, content).map_err(|error| format!("{}: {error}", path.display()))
}
