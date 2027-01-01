use std::fs;

use z3_snes::system::Snes;

pub fn main(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let path = args.first().cloned().ok_or("usage: verify inspect-rom ROM")?;
    let bytes = fs::read(path)?;
    let mut snes = Snes::new();
    let info = snes.load_rom(&bytes)?;
    println!(
        "mapping={} name={:?} expanded-rom={} pal={}",
        info.mapping, info.name, info.rom_size, info.pal
    );
    println!(
        "reset-vector={:02x}{:02x} pc={:04x}",
        snes.read(0x00fffd),
        snes.read(0x00fffc),
        snes.cpu.pc
    );
    Ok(())
}
