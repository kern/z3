//! Reading and writing pictures as PNG files, and choosing what to show.

use std::error::Error;
use std::fs::{self, File};
use std::io::{BufReader, BufWriter};
use std::path::{Path, PathBuf};

use z3_engine::drawing::artwork::Image;

use crate::art::Dot;
use crate::sheet::Artwork;

/// The file that the original's extraction makes.
pub const ASSET_FILE: &str = "zelda3_assets.dat";

/// Which pictures the quests show.
#[derive(Clone, Debug, Default)]
pub struct Wish {
    /// The extracted asset file. Without it, it is looked for.
    pub assets: Option<PathBuf>,
    /// Only the program's own drawings.
    pub drawn: bool,
    /// The player's own sprite sheet.
    pub sprites: Option<PathBuf>,
    /// The player's own hero, as a ZSPR file or a picture.
    pub hero: Option<PathBuf>,
}

/// Looks for the asset file here, beside the program and in the folders
/// above both, and then beside the saved games.
#[must_use]
pub fn find_assets(saves: &Path) -> Option<PathBuf> {
    let program = std::env::current_exe().ok();
    let starts = [std::env::current_dir().ok(), program];
    let above = starts.iter().flatten().flat_map(|start| start.ancestors());
    let mut folders = above.chain([saves]).map(|folder| folder.join(ASSET_FILE));
    folders.find(|file| file.is_file())
}

/// Says which file an error is about.
fn about(path: &Path, error: impl std::fmt::Display) -> String {
    format!("{}: {error}", path.display())
}

impl Wish {
    /// Gathers the pictures. Also says where they are from.
    ///
    /// # Errors
    /// Fails if a file that was asked for cannot be used.
    pub fn gather(&self, saves: &Path) -> Result<(Artwork, String), Box<dyn Error>> {
        let found = self.assets.clone().or_else(|| find_assets(saves));
        let (mut artwork, mut source) = match found.filter(|_| !self.drawn) {
            Some(path) => {
                let file = fs::read(&path).map_err(|error| about(&path, error))?;
                let artwork = Artwork::extracted(&file).map_err(|error| about(&path, error))?;
                (artwork, format!("the original's, from {}", path.display()))
            }
            None => (Artwork::drawn(), "the program's own drawings".to_owned()),
        };
        if let Some(path) = &self.sprites {
            let sheet = read_png(path)?;
            // Other sheets say in a text file where their pictures are.
            let map = fs::read_to_string(path.with_extension("txt")).ok();
            artwork
                .use_sheet(&sheet, map.as_deref())
                .map_err(|error| about(path, error))?;
            source = format!("{} and, for the rest, {source}", path.display());
        }
        if let Some(path) = &self.hero {
            let file = fs::read(path).map_err(|error| about(path, error))?;
            if file.starts_with(b"ZSPR") {
                artwork
                    .use_zspr(&file)
                    .map_err(|error| about(path, error))?;
            } else {
                let hero = read_png(path)?;
                let map = format!("hero 0 0 {} {}", hero.width(), hero.height());
                artwork
                    .use_sheet(&hero, Some(&map))
                    .map_err(|error| about(path, error))?;
            }
            source = format!("the hero from {}; {source}", path.display());
        }
        Ok((artwork, source))
    }
}

/// Reads a PNG file. If nothing in it is see-through, the color of its first
/// dot is.
///
/// # Errors
/// Fails if the file cannot be read or is not a PNG picture.
pub fn read_png(path: &Path) -> Result<Image, String> {
    let file = File::open(path).map_err(|error| about(path, error))?;
    let mut decoder = png::Decoder::new(BufReader::new(file));
    decoder.set_transformations(png::Transformations::ALPHA | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().map_err(|error| about(path, error))?;
    let size = reader
        .output_buffer_size()
        .ok_or("the picture is too big")?;
    let mut bytes = vec![0; size];
    let info = reader
        .next_frame(&mut bytes)
        .map_err(|error| about(path, error))?;
    let bytes = &bytes[..info.buffer_size()];
    let mut dots: Vec<Dot> = match info.color_type {
        png::ColorType::Rgba => bytes.as_chunks().0.to_vec(),
        png::ColorType::GrayscaleAlpha => {
            let pairs = bytes.as_chunks::<2>().0.iter();
            pairs
                .map(|&[gray, alpha]| [gray, gray, gray, alpha])
                .collect()
        }
        other => return Err(about(path, format!("cannot read {other:?} pictures"))),
    };
    if let Some(&first) = dots.first()
        && dots.iter().all(|[.., alpha]| *alpha == u8::MAX)
    {
        for dot in dots.iter_mut().filter(|dot| **dot == first) {
            *dot = Dot::default();
        }
    }
    Ok(Image::new(info.width as usize, dots))
}

/// Writes a PNG file.
///
/// # Errors
/// Fails if the file cannot be written.
pub fn write_png(path: &Path, image: &Image) -> Result<(), Box<dyn Error>> {
    let file = BufWriter::new(File::create(path).map_err(|error| about(path, error))?);
    let (width, height) = (image.width() as u32, image.height() as u32);
    let mut encoder = png::Encoder::new(file, width, height);
    encoder.set_color(png::ColorType::Rgba);
    let mut writer = encoder.write_header()?;
    let rows: Vec<_> = (0..image.height()).map(|row| image.row(row)).collect();
    writer.write_image_data(rows.concat().as_flattened())?;
    writer.finish()?;
    Ok(())
}
