//! Tiles of eight by eight dots, and pictures as PNG files.

use png::{BitDepth, ColorType, Decoder, Encoder, Transformations};

use crate::{Folder, Result, ensure};

/// How many dots a tile has in each direction.
pub const TILE: usize = 8;
/// How many dots the sheets of tiles are wide.
pub const SHEET: usize = 128;
/// How many tiles are beside each other in them.
pub const ACROSS: usize = SHEET / TILE;

pub type Color = [u8; 3];

/// Where a tile has the bits of a plane for a row. Planes are in pairs, and a third
/// one is alone.
const fn place(planes: usize, plane: usize, row: usize) -> usize {
    if planes == 3 && plane == 2 {
        16 + row
    } else {
        plane / 2 * 16 + row * 2 + plane % 2
    }
}

/// Draws a tile that has its colors in so many planes of bits.
pub fn draw(data: &[u8], planes: usize, dots: &mut [u8], start: usize, width: usize, base: u8) {
    for row in 0..TILE {
        for column in 0..TILE {
            let bit = |plane| data[place(planes, plane, row)] >> (TILE - 1 - column) & 1;
            let color = (0..planes).fold(0, |color, plane| color | bit(plane) << plane);
            dots[start + row * width + column] = base + color;
        }
    }
}

/// The reverse of [`draw`].
pub fn pack(dots: &[u8], start: usize, width: usize, planes: usize) -> Vec<u8> {
    let mut data = vec![0; planes * TILE];
    for row in 0..TILE {
        for column in 0..TILE {
            let color = dots[start + row * width + column];
            for plane in 0..planes {
                data[place(planes, plane, row)] |= (color >> plane & 1) << (TILE - 1 - column);
            }
        }
    }
    data
}

/// Draws a sheet of tiles. Each can have its own first color.
pub fn sheet(data: &[u8], planes: usize, base: impl Fn(usize) -> u8) -> Vec<u8> {
    let mut dots = vec![0; data.len() / planes * TILE];
    for (number, tile) in data.chunks_exact(planes * TILE).enumerate() {
        let start = number / ACROSS * TILE * SHEET + number % ACROSS * TILE;
        draw(tile, planes, &mut dots, start, SHEET, base(number));
    }
    dots
}

/// A color with five bits each for red, green and blue.
pub fn color(word: u16) -> Color {
    [0, 5, 10].map(|place| {
        let five = (word >> place & 0x1f) as u8;
        five << 3 | five >> 2
    })
}

pub fn write(folder: &Folder, name: &str, width: usize, dots: &[u8], colors: &[Color]) -> Result {
    /// Pictures with so few colors need only four bits for each dot.
    const FEW: usize = 16;
    let few = colors.len() <= FEW;
    let depth = if few { BitDepth::Four } else { BitDepth::Eight };
    let packed = if few {
        dots.chunks(2)
            .map(|pair| pair[0] << 4 | pair.get(1).copied().unwrap_or_default())
            .collect()
    } else {
        dots.to_vec()
    };
    save(
        folder,
        name,
        [width, dots.len() / width],
        (ColorType::Indexed, depth),
        &packed,
        colors,
    )
}

pub fn write_colors(folder: &Folder, name: &str, width: usize, dots: &[Color]) -> Result {
    let form = (ColorType::Rgb, BitDepth::Eight);
    save(
        folder,
        name,
        [width, dots.len() / width],
        form,
        dots.as_flattened(),
        &[],
    )
}

fn save(
    folder: &Folder,
    name: &str,
    [width, height]: [usize; 2],
    (kind, depth): (ColorType, BitDepth),
    data: &[u8],
    colors: &[Color],
) -> Result {
    let mut file = Vec::new();
    let mut encoder = Encoder::new(&mut file, width as u32, height as u32);
    encoder.set_color(kind);
    encoder.set_depth(depth);
    if kind == ColorType::Indexed {
        encoder.set_palette(colors.as_flattened());
    }
    let written = encoder.write_header().and_then(|mut writer| {
        writer.write_image_data(data)?;
        writer.finish()
    });
    written.map_err(|error| format!("{name}: {error}"))?;
    folder.write(name, file)
}

/// Reads the numbers of the colors of a picture, which has to have a size.
pub fn read(folder: &Folder, name: &str, size: [usize; 2]) -> Result<Vec<u8>> {
    let (info, rows) = load(folder, name, Transformations::IDENTITY)?;
    let is_plain = info.bit_depth == BitDepth::Eight && info.color_type == ColorType::Grayscale;
    ensure!(
        info.color_type == ColorType::Indexed || is_plain,
        "{name} has no table of colors: save it as an indexed picture"
    );
    let [width, height] = size;
    ensure!(
        [info.width as usize, info.height as usize] == size,
        "{name} has to be {width} dots wide and {height} high"
    );
    let bits = info.bit_depth as usize;
    let in_byte = u8::BITS as usize / bits;
    let row_of = |row: &[u8]| -> Vec<u8> {
        let dot = |at: usize| {
            let place = (in_byte - 1 - at % in_byte) * bits;
            row[at / in_byte] >> place & (u8::MAX >> (u8::BITS as usize - bits))
        };
        (0..width).map(dot).collect()
    };
    Ok(rows.chunks_exact(info.line_size).flat_map(row_of).collect())
}

/// Reads a picture as colors. Returns its width with them.
pub fn read_colors(folder: &Folder, name: &str) -> Result<(usize, Vec<Color>)> {
    let form = Transformations::EXPAND | Transformations::STRIP_16;
    let (info, data) = load(folder, name, form)?;
    let parts = info.color_type.samples();
    ensure!(parts >= 3, "{name} has no colors");
    let dots = data
        .chunks_exact(parts)
        .map(|dot| [dot[0], dot[1], dot[2]])
        .collect();
    Ok((info.width as usize, dots))
}

fn load(folder: &Folder, name: &str, form: Transformations) -> Result<(png::OutputInfo, Vec<u8>)> {
    let fail = |error: png::DecodingError| format!("{name}: {error}");
    let mut decoder = Decoder::new(std::io::Cursor::new(folder.read(name)?));
    decoder.set_transformations(form);
    let mut reader = decoder.read_info().map_err(fail)?;
    let size = reader
        .output_buffer_size()
        .ok_or_else(|| format!("{name} is too large"))?;
    let mut data = vec![0; size];
    let info = reader.next_frame(&mut data).map_err(fail)?;
    data.truncate(info.buffer_size());
    Ok((info, data))
}
