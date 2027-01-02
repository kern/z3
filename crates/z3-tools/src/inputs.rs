//! Which buttons are held in a recording of the C version.

use crate::Result;

const BUTTONS: &str = "AXsSUDLRBY";
/// The recording starts after so many bytes.
const HEADER: usize = 32;
/// From here on a byte changes the memory, and not a button.
const PATCH: u8 = 0xc0;
const UNKNOWN: u8 = 0xd0;

pub fn list(data: &[u8]) -> Result<String> {
    let word = |place: usize| {
        let bytes = data.get(place * 4..).and_then(|rest| rest.first_chunk());
        bytes
            .map(|bytes| u32::from_le_bytes(*bytes))
            .ok_or("the file is too short")
    };
    let (size, mut held) = (word(2)? as usize, word(3)?);
    let mut bytes = data.iter().skip(HEADER).take(size).copied();
    let mut frame = 0;
    let mut text = String::new();
    // A recording can end anywhere.
    while let Some(line) = { next(&mut bytes, &mut frame, &mut held) }.transpose()? {
        text += &format!("{frame}: {line}\n");
    }
    Ok(text)
}

fn next(
    bytes: &mut impl Iterator<Item = u8>,
    frame: &mut u64,
    held: &mut u32,
) -> Option<Result<String>> {
    let code = bytes.next()?;
    // How many frames have gone by. If all bits are set there are more.
    let mask = if code < PATCH { 0xf } else { 1 };
    let mut frames = u64::from(code & mask);
    if code & mask == mask {
        loop {
            let more = bytes.next()?;
            frames += u64::from(more);
            if more != u8::MAX {
                break;
            }
        }
    }
    *frame += frames;
    if code < PATCH {
        *held ^= 1 << (code >> 4);
        let names = BUTTONS
            .chars()
            .enumerate()
            .filter(|(button, _)| *held >> button & 1 != 0);
        return Some(Ok(names.map(|(_, name)| name).collect()));
    }
    if code >= UNKNOWN {
        return Some(Err(format!("frame {frame}: {code:#x} is not known")));
    }
    let place = [code >> 1 & 1, bytes.next()?, bytes.next()?];
    let place = place
        .into_iter()
        .fold(0, |place, byte| place << 8 | u32::from(byte));
    let count = 1 + usize::from(code >> 2 & 3);
    bytes.nth(count - 1)?;
    Some(Ok(format!("patchbytes({place:#x})")))
}
