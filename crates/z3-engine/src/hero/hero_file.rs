//! Heroes of the players' own, in the ZSPR format that many are shared in.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ZsprError {
    InvalidHeader,
    Truncated,
    InvalidPixelLength,
    InvalidTargetLengths,
}

/// Where the numbers of the file's head are, and its length.
mod head {
    pub const PICTURES_AT: usize = 9;
    pub const PICTURES_LENGTH: usize = 13;
    pub const COLORS_AT: usize = 15;
    pub const COLORS_LENGTH: usize = 19;
    pub const END: usize = 27;
}

const MARK: &[u8] = b"ZSPR";
/// Bytes of all pictures of a hero.
const PICTURES: usize = 0x7000;
/// Bytes of the colours: of the clothes in a file and in the game, and of the gloves.
const CLOTHES: usize = 120;
const CLOTHES_IN_GAME: usize = 150;
const GLOVES: usize = 4;

/// Applies a ZSPR file to the mutable Link graphics/palette assets, preserving
/// the C parser's optional palette suffix behavior.
pub fn parse_link_graphics(
    file: &[u8],
    graphics: &mut [u8],
    armor_and_gloves: &mut [u8],
    gloves_color: &mut [u8],
) -> Result<(), ZsprError> {
    if file.len() < head::END || !file.starts_with(MARK) {
        return Err(ZsprError::InvalidHeader);
    }
    if graphics.len() != PICTURES
        || armor_and_gloves.len() != CLOTHES_IN_GAME
        || gloves_color.len() != GLOVES
    {
        return Err(ZsprError::InvalidTargetLengths);
    }
    let pixel_offset = read_u32(file, head::PICTURES_AT).ok_or(ZsprError::Truncated)? as usize;
    let pixel_length =
        usize::from(read_u16(file, head::PICTURES_LENGTH).ok_or(ZsprError::Truncated)?);
    let palette_offset = read_u32(file, head::COLORS_AT).ok_or(ZsprError::Truncated)? as usize;
    let palette_length =
        usize::from(read_u16(file, head::COLORS_LENGTH).ok_or(ZsprError::Truncated)?);
    if pixel_length != PICTURES {
        return Err(ZsprError::InvalidPixelLength);
    }
    let pixels = file
        .get(
            pixel_offset
                ..pixel_offset
                    .checked_add(pixel_length)
                    .ok_or(ZsprError::Truncated)?,
        )
        .ok_or(ZsprError::Truncated)?;
    let palette = file
        .get(
            palette_offset
                ..palette_offset
                    .checked_add(palette_length)
                    .ok_or(ZsprError::Truncated)?,
        )
        .ok_or(ZsprError::Truncated)?;
    graphics.copy_from_slice(pixels);
    if palette_length >= CLOTHES {
        armor_and_gloves[..CLOTHES].copy_from_slice(&palette[..CLOTHES]);
    }
    if palette_length >= CLOTHES + GLOVES {
        gloves_color.copy_from_slice(&palette[CLOTHES..CLOTHES + GLOVES]);
    }
    Ok(())
}

fn read_u16(bytes: &[u8], offset: usize) -> Option<u16> {
    Some(u16::from_le_bytes(*bytes.get(offset..)?.first_chunk()?))
}

fn read_u32(bytes: &[u8], offset: usize) -> Option<u32> {
    Some(u32::from_le_bytes(*bytes.get(offset..)?.first_chunk()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zspr_parser_applies_optional_palette_ranges() {
        let mut file = vec![0; 27 + 0x7000 + 124];
        file[..4].copy_from_slice(b"ZSPR");
        file[9..13].copy_from_slice(&27_u32.to_le_bytes());
        file[13..15].copy_from_slice(&0x7000_u16.to_le_bytes());
        file[15..19].copy_from_slice(&(27_u32 + 0x7000).to_le_bytes());
        file[19..21].copy_from_slice(&124_u16.to_le_bytes());
        file[27..27 + 0x7000].fill(0x5a);
        file[27 + 0x7000..].fill(0xa5);
        let mut graphics = [0; 0x7000];
        let mut palettes = [0; 150];
        let mut gloves = [0; 4];
        parse_link_graphics(&file, &mut graphics, &mut palettes, &mut gloves).unwrap();
        assert!(graphics.iter().all(|&byte| byte == 0x5a));
        assert!(palettes[..120].iter().all(|&byte| byte == 0xa5));
        assert_eq!(gloves, [0xa5; 4]);
    }
}
