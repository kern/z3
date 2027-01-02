//! The original's ROM, by the addresses that its program uses.

use std::fs;
use std::path::Path;

use sha1::{Digest, Sha1};

use crate::languages::{Language, language};
use crate::{Result, ensure};

/// Known ROMs: their SHA-1, language and name.
const KNOWN: [(&str, &str, &str); 12] = [
    (
        "6D4F10A8B10E10DBE624CB23CF03B88BB8252973",
        "us",
        "Legend of Zelda, The - A Link to the Past (USA)",
    ),
    (
        "2E62494967FB0AFDF5DA1635607F9641DF7C6559",
        "de",
        "Legend of Zelda, The - A Link to the Past (Germany)",
    ),
    (
        "229364A1B92A05167CD38609B1AA98F7041987CC",
        "fr",
        "Legend of Zelda, The - A Link to the Past (France)",
    ),
    (
        "C1C6C7F76FFF936C534FF11F87A54162FC0AA100",
        "fr-c",
        "Legend of Zelda, The - A Link to the Past (Canada)",
    ),
    (
        "7C073A222569B9B8E8CA5FCB5DFEC3B5E31DA895",
        "en",
        "Legend of Zelda, The - A Link to the Past (Europe)",
    ),
    (
        "461FCBD700D1332009C0E85A7A136E2A8E4B111E",
        "es",
        "Spanish - https://www.romhacking.net/translations/2195/",
    ),
    (
        "3C4D605EEFDA1D76F101965138F238476655B11D",
        "pl",
        "Polish - https://www.romhacking.net/translations/5760/",
    ),
    (
        "D0D09ED41F9C373FE6AFDCCAFBF0DA8C88D3D90D",
        "pt",
        "Portuguese - https://www.romhacking.net/translations/6530/",
    ),
    (
        "B2A07A59E64C498BC1B2F28728F9BF4014C8D582",
        "redux",
        "English Redux - https://www.romhacking.net/translations/6657/",
    ),
    (
        "9325C22EB0A2A1F0017157C8B620BC3A605CEDE1",
        "redux",
        "English Redux - https://www.romhacking.net/hacks/2594/",
    ),
    (
        "FA8ADFDBA2697C9A54D583A1284A22AC764C7637",
        "nl",
        "Dutch - https://www.romhacking.net/translations/1124/",
    ),
    (
        "43CD3438469B2C3FE879EA2F410B3EF3CB3F1CA4",
        "sv",
        "Swedish - https://www.romhacking.net/translations/982/",
    ),
];

/// A header that some programs put before the ROM itself.
const HEADER: usize = 0x200;
/// Half a bank can be seen at once, in the upper half of its addresses.
const WINDOW: u32 = 0x8000;
const BANK: u32 = 0x1_0000;

#[derive(Debug)]
pub struct Rom {
    bytes: Vec<u8>,
    pub language: &'static Language,
    pub name: String,
}

impl Rom {
    /// Reads a ROM that is known, or any for one of a language.
    pub fn load(path: &Path, own: Option<&'static Language>) -> Result<Self> {
        const MEGABYTE: usize = 0x10_0000;
        /// The Swedish translation with the header in it has an odd size.
        const SWEDISH: (&str, usize) = ("sv", 0x10_083b);
        let mut bytes = fs::read(path).map_err(|error| format!("{}: {error}", path.display()))?;
        if bytes.len() % MEGABYTE == HEADER {
            bytes.drain(..HEADER);
        }
        let hash = Sha1::digest(&bytes);
        let hash: String = hash.iter().map(|byte| format!("{byte:02X}")).collect();
        let known = KNOWN.iter().find(|known| known.0 == hash);
        let (language, name) = match (own, known) {
            (Some(own), _) => (own, hash),
            (None, Some(&(_, own, name))) => (language(own)?, name.to_string()),
            (None, None) => return Err(unknown(&hash)),
        };
        if (language.name, bytes.len()) == SWEDISH {
            bytes.drain(..HEADER);
        }
        Ok(Self {
            bytes,
            language,
            name,
        })
    }

    /// # Panics
    ///
    /// If nothing of the ROM is there. All addresses are those of ROMs whose
    /// content is known.
    pub fn byte(&self, address: u32) -> u8 {
        assert!(address & WINDOW != 0, "{address:#x} is not in the ROM");
        let bank = address >> BANK.trailing_zeros() & 0x7f;
        self.bytes[(bank * WINDOW + address % WINDOW) as usize]
    }

    pub fn signed(&self, address: u32) -> i8 {
        self.byte(address).cast_signed()
    }

    pub fn word(&self, address: u32) -> u16 {
        u16::from_le_bytes([self.byte(address), self.byte(address + 1)])
    }

    /// An address of three bytes.
    pub fn address(&self, address: u32) -> u32 {
        u32::from(self.word(address)) | u32::from(self.byte(address + 2)) << 16
    }

    pub fn bytes(&self, address: u32, count: usize) -> Vec<u8> {
        self.addresses(address, 1)
            .take(count)
            .map(|address| self.byte(address))
            .collect()
    }

    pub fn words(&self, address: u32, count: usize) -> Vec<u16> {
        self.addresses(address, 2)
            .take(count)
            .map(|address| self.word(address))
            .collect()
    }

    /// From one address on, over all banks.
    fn addresses(&self, from: u32, step: u32) -> impl Iterator<Item = u32> {
        std::iter::successors(Some(from), move |last| {
            let next = last + step;
            Some(if next & WINDOW == 0 {
                next + WINDOW
            } else {
                next
            })
        })
    }

    /// Unpacks what is at an address, and says how long it was. Places to copy
    /// from are written with the high byte first, or not.
    pub fn unpack(&self, address: u32, high_first: bool) -> Result<(Vec<u8>, usize)> {
        /// Ends the data.
        const END: u8 = 0xff;
        /// The upper bits are what to do, and the others how often. If all of
        /// them are set there is more of both.
        const DO: u8 = 0xe0;
        let mut at = address;
        let mut next = || {
            let byte = self.byte(at);
            at += 1;
            if at.is_multiple_of(BANK) {
                at += WINDOW;
            }
            byte
        };
        let mut all = Vec::new();
        loop {
            let first = next();
            if first == END {
                return Ok((all, (at.wrapping_sub(address) % WINDOW) as usize));
            }
            let (what, count) = if first & DO == DO {
                (
                    first << 3 & DO,
                    usize::from(first & 3) << 8 | usize::from(next()),
                )
            } else {
                (first & DO, usize::from(first & !DO))
            };
            let count = count + 1;
            match what >> 5 {
                0 => all.extend(std::iter::repeat_with(&mut next).take(count)),
                1 => {
                    let byte = next();
                    all.extend(std::iter::repeat_n(byte, count));
                }
                2 => {
                    let pair = [next(), next()];
                    all.extend(pair.iter().cycle().take(count));
                }
                3 => {
                    let byte = next();
                    all.extend((0..count).map(|more| byte.wrapping_add(more as u8)));
                }
                _ => {
                    let from = [next(), next()];
                    let from = if high_first {
                        u16::from_be_bytes(from)
                    } else {
                        u16::from_le_bytes(from)
                    };
                    let from = usize::from(from);
                    ensure!(from < all.len(), "the data at {address:#x} is broken");
                    // What is copied may be among what was just copied.
                    for place in from..from + count {
                        all.push(all[place]);
                    }
                }
            }
        }
    }
}

fn unknown(hash: &str) -> String {
    let all = KNOWN.map(|(hash, language, name)| format!("{language:>5}: {hash}: {name}\n"));
    format!(
        "ROM with hash {hash} not supported.\n\nYou need one of the following ROMs to extract the resources:\n{}",
        all.concat()
    )
}
