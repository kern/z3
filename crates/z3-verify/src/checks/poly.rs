use std::io::Read;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use z3_verify::image_session::ImageSession;
use z3_verify::mapping::OriginalAccess;

use z3_game::poly;
use z3_verify::memory::{LegacyMemory, WRAM_SIZE};

pub fn main(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let oracle = args.first().cloned()
        .map(PathBuf::from)
        .ok_or("usage: verify poly POLY_ORACLE")?;
    let mut child = Command::new(oracle).stdout(Stdio::piped()).spawn()?;

    let mut memory = LegacyMemory::default();
    memory.wram_mut().fill(0xaa);
    {
        let mut session = ImageSession::new(memory.wram_mut());
        let mut ram = session.ram();
        ram.write_u8(0x1f02, 0);
        ram.write_u8(0x1f03, 0);
        ram.write_u8(0x1f04, 0);
        ram.write_u8(0x1f05, 0);
        ram.write_u8(0x1f06, 64);
        ram.write_u8(0x1f07, 64);
        poly::run_frame(&mut ram);
    }

    let mut reference = vec![0; WRAM_SIZE];
    child
        .stdout
        .take()
        .ok_or("missing poly oracle stdout")?
        .read_exact(&mut reference)?;
    let status = child.wait()?;
    if !status.success() {
        return Err(format!("poly oracle exited with {status}").into());
    }
    if reference != memory.wram()[..] {
        let offset = reference
            .iter()
            .zip(memory.wram().iter())
            .position(|(c, rust)| c != rust)
            .unwrap();
        return Err(format!(
            "poly state mismatch at WRAM {offset:#07x}: C={:02x}, Rust={:02x}",
            reference[offset],
            memory.wram()[offset]
        )
        .into());
    }
    println!("polyhedral frame matches compiled C across full WRAM");
    Ok(())
}
