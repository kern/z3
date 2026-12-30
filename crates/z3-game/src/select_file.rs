//! File selection, copy/erase, and player-name entry.
//!
//! Addresses intentionally match `select_file.c`: the original aliases this
//! scratch storage with variables used by other modules.

use crate::fields as at;
use crate::{cel, game::Game};

pub const SAVE_SIZE: usize = 0x500;
pub const SAVE_COUNT: usize = 3;
pub const BACKUP_OFFSET: usize = 0xf00;
pub const SAVE_FILE_SIZE: usize = 0x2000;
pub const SAVE_FILE_SWORD: usize = 0x359;
pub const SAVE_FILE_SHIELD: usize = 0x35a;
pub const SAVE_FILE_HEALTH: usize = 0x36c;
pub const SAVE_FILE_NAME: usize = 0x3d9;
pub const SAVE_FILE_VALID: usize = 0x3e5;
pub const SAVE_FILE_DIED_COUNTER: usize = 0x405;

const SAVE_FILE_VAR1: usize = 0x1ffe;

/// Side effects owned by graphics, persistence, and the game loader.
pub trait FileSelectRuntime {
    fn force_blank(&mut self, game: &mut Game<'_>);
    fn erase_triforce_tilemaps(&mut self, game: &mut Game<'_>);
    fn load_file_select_palettes(&mut self, game: &mut Game<'_>, save_file: &[u8]);
    fn load_file_select_graphics(&mut self, game: &mut Game<'_>);
    fn copy_selected_save_to_memory(&mut self, game: &mut Game<'_>, save_file: &[u8], slot: usize);
    fn persist_save_file(&mut self, save_file: &[u8]);
    /// Performs the graphics/palette setup calls made by `Module_SelectFile_0`.
    fn initialize_file_select_graphics(&mut self, game: &mut Game<'_>);
}

#[must_use]
pub fn check_checksum(save: &[u8]) -> bool {
    assert!(save.len() >= SAVE_SIZE);
    save[..SAVE_SIZE]
        .as_chunks::<2>()
        .0
        .iter()
        .fold(0_u16, |sum, word| {
            sum.wrapping_add(u16::from_le_bytes([word[0], word[1]]))
        })
        == 0x5a5a
}

pub fn fix_checksum(save: &mut [u8]) {
    assert!(save.len() >= SAVE_SIZE);
    let sum = save[..SAVE_SIZE - 2]
        .as_chunks::<2>()
        .0
        .iter()
        .fold(0_u16, |sum, word| {
            sum.wrapping_add(u16::from_le_bytes([word[0], word[1]]))
        });
    save[SAVE_SIZE - 2..SAVE_SIZE].copy_from_slice(&0x5a5a_u16.wrapping_sub(sum).to_le_bytes());
}

pub fn validate_save_file(game: &mut Game<'_>, save_file: &mut [u8]) {
    assert!(save_file.len() >= BACKUP_OFFSET + SAVE_COUNT * SAVE_SIZE);
    for slot in 0..SAVE_COUNT {
        let primary = slot * SAVE_SIZE;
        let backup = primary + BACKUP_OFFSET;
        if !check_checksum(&save_file[primary..primary + SAVE_SIZE]) {
            if check_checksum(&save_file[backup..backup + SAVE_SIZE]) {
                save_file.copy_within(backup..backup + SAVE_SIZE, primary);
            } else {
                save_file[primary..primary + SAVE_SIZE].fill(0);
                save_file[backup..backup + SAVE_SIZE].fill(0);
            }
        }
    }
    game.clear_character_fields();
}

fn read_u16(bytes: &[u8], address: usize) -> u16 {
    u16::from_le_bytes([bytes[address], bytes[address + 1]])
}
fn write_u16(bytes: &mut [u8], address: usize, value: u16) {
    bytes[address..address + 2].copy_from_slice(&value.to_le_bytes());
}

pub fn copy_save(save_file: &mut [u8], source: usize, target: usize) {
    assert!(source < SAVE_COUNT && target < SAVE_COUNT);
    save_file.copy_within(
        source * SAVE_SIZE..(source + 1) * SAVE_SIZE,
        target * SAVE_SIZE,
    );
}

pub fn erase_save(save_file: &mut [u8], slot: usize) {
    assert!(slot < SAVE_COUNT);
    let primary = slot * SAVE_SIZE;
    save_file[primary..primary + SAVE_SIZE].fill(0);
    let backup = primary + BACKUP_OFFSET;
    save_file[backup..backup + SAVE_SIZE].fill(0);
}

pub struct FileSelect<'a, 'r, R: FileSelectRuntime> {
    pub game: &'a mut Game<'r>,
    pub save_file: &'a mut [u8],
    pub runtime: &'a mut R,
}

impl<R: FileSelectRuntime> FileSelect<'_, '_, R> {
    fn write_stripe_hex(&mut self, byte_offset: usize, hex: &str) {
        debug_assert_eq!(hex.len() & 1, 0);
        for (i, pair) in hex.as_bytes().as_chunks::<2>().0.iter().enumerate() {
            let digit = |c: u8| match c {
                b'0'..=b'9' => c - b'0',
                b'a'..=b'f' => c - b'a' + 10,
                _ => unreachable!("stripe literals contain lowercase hexadecimal only"),
            };
            self.game.set_u8(
                at::TILE_EDITS + byte_offset + i,
                (digit(pair[0]) << 4) | digit(pair[1]),
            );
        }
    }

    /// `SelectFile_Func1`: build the 32x32 checkerboard tilemap stripe and
    /// return the byte offset immediately after it.
    fn build_checkerboard_stripe(&mut self) -> usize {
        self.game.set_u16(at::TILE_EDITS, 0x10);
        self.game.set_u16(at::TILE_EDITS + 2, 0xff07);
        const TILE: [u16; 4] = [0x3581, 0x3582, 0x3591, 0x3592];
        for i in 0..1024 {
            self.game.set_u16(
                at::TILE_EDITS + 4 + i * 2,
                TILE[((i & 0x20) >> 4) + (i & 1)],
            );
        }
        4 + 1024 * 2
    }
    fn arr1(&self, slot: usize) -> u16 {
        self.game.get_u16(at::SELECTFILE_ARR1 + slot * 2)
    }
    fn set_arr1(&mut self, slot: usize, value: u16) {
        self.game.set_u16(at::SELECTFILE_ARR1 + slot * 2, value);
    }
    fn joy(&self, mask: u8) -> u8 {
        ((self.game.get_u8(at::BUTTONS_PRESSED_2) & 0xc0) | self.game.get_u8(at::BUTTONS_PRESSED))
            & mask
    }
    fn sound1(&mut self, value: u8) {
        self.game.set_u8(at::SOUND_EFFECT_1, value);
    }
    fn sound2(&mut self, value: u8) {
        self.game.set_u8(at::SOUND_EFFECT_2, value);
    }

    /// `Module01_FileSelect`.
    pub fn run_file_select_module(&mut self) {
        self.game.set_u16(at::TEXT_SCROLL_X, 0);
        self.game.set_u16(at::TEXT_SCROLL_Y, 0);
        match self.game.get_u8(at::SUBMODULE_INDEX) {
            0 => self.initialize_file_select(),
            1 => {
                self.game.bytes_at_mut(at::SELECTFILE_ARR1, 6).fill(0);
                self.erase_triforce();
            }
            2 => self.build_file_select_screen(),
            3 => self.trigger_file_select_stripes(),
            4 => self.trigger_name_stripes(),
            5 => self.file_select_main(),
            _ => {}
        }
    }

    pub fn initialize_file_select(&mut self) {
        self.runtime.force_blank(self.game);
        self.game.set_u8(at::POLYHEDRAL_ACTIVE, 0);
        self.game.set_u8(at::POLYHEDRAL_CHANGED, 0);
        self.game.set_u8(at::MUSIC_CONTROL, 11);
        self.game.set_u8(at::SUBMODULE_INDEX, 1);
        self.game.set_u16(at::OVERWORLD_PALETTE_AUX_OR_MAIN, 0x200);
        self.game.set_u8(at::PALETTE_MAIN_INDOORS, 6);
        self.game.set_u8(at::HOLD_SCREEN_UPDATES, 6);
        self.game.set_u8(at::HUD_PALETTE, 0);
        self.game.set_u8(at::HUD_CUR_ITEM, 0);
        self.game.set_u8(at::MISC_SPRITES_GRAPHICS_INDEX, 1);
        self.game.set_u8(at::MAIN_TILE_THEME_INDEX, 35);
        self.game.set_u8(at::AUX_TILE_THEME_INDEX, 81);
        self.runtime.initialize_file_select_graphics(self.game);
        self.runtime.load_file_select_graphics(self.game);
        validate_save_file(self.game, self.save_file);
    }

    pub fn build_file_select_screen(&mut self) {
        let mut offset = self.build_checkerboard_stripe();
        self.write_stripe_hex(offset, "1042002789358a358b358c358b358c358b358c358b358c358b358c358b358c358b358c358b358c358a7589751062000399359a351064401e7f34107400039a75997510820003a935aa351084401e7f3410940003aa75a97510a200279d35ad359b359c359b359c359b359c359b359c359b359c359b359c359b359c359b359c35ad759d7510c20027ab35ac35ab35ac35ab35ac35ab35ac35ab35ac35ab35ac35ab35ac35ab35ac35ab35ac35ab75ac7510e20001833510e34032853510fd000184351102c0228635111dc0229635134200019335134340329535135d00019435");
        offset += 224;
        let mut tile = 0x1103_u16;
        for _ in 0..18 {
            self.game
                .set_u16(at::TILE_EDITS + offset, tile.swap_bytes());
            self.game.set_u16(at::TILE_EDITS + offset + 2, 0x3240);
            self.game.set_u16(at::TILE_EDITS + offset + 4, 0x347f);
            tile = tile.wrapping_add(0x20);
            offset += 6;
        }
        self.game.set_u8(at::TILE_EDITS + offset, 0xff);
        self.game.set_u8(
            at::SUBMODULE_INDEX,
            self.game.get_u8(at::SUBMODULE_INDEX).wrapping_add(1),
        );
        self.game.set_u8(at::PENDING_MAP_STRIPES, 1);
    }

    pub fn trigger_file_select_stripes(&mut self) {
        self.game.set_u8(
            at::SEQUENCE_COUNTER,
            self.game.get_u8(at::PREVIOUS_SELECTION),
        );
        self.game.set_u8(
            at::SUBMODULE_INDEX,
            self.game.get_u8(at::SUBMODULE_INDEX).wrapping_add(1),
        );
        self.game.set_u8(at::PENDING_MAP_STRIPES, 6);
    }

    pub fn trigger_name_stripes(&mut self) {
        self.write_stripe_hex(0, "61290025e718a918a918a918a918a918a918a918a918a918a918a918a918a918a918a918a918a918a91861490025f7189118a918a918a918a918a918a918a918a918a918a918a918a918a918a918a918a918a91861a90025e818a918a918a918a918a918a918a918a918a918a918a918a918a918a918a918a918a918a91861c90025f8189118a918a918a918a918a918a918a918a918a918a918a918a918a918a918a918a918a91862290025e918a918a918a918a918a918a918a918a918a918a918a918a918a918a918a918a918a918a91862490025f9189118a918a918a918a918a918a918a918a918a918a918a918a918a918a918a918a918a918ff");
        self.game.set_u8(at::BRIGHTNESS, 0xf);
        self.game.set_u8(at::HOLD_SCREEN_UPDATES, 0);
        self.game.set_u8(
            at::SUBMODULE_INDEX,
            self.game.get_u8(at::SUBMODULE_INDEX).wrapping_add(1),
        );
        self.game.set_u8(at::PENDING_MAP_STRIPES, 6);
    }

    pub fn return_to_file_select(&mut self) {
        self.game.set_u8(at::MAIN_MODULE_INDEX, 1);
        self.game.set_u8(at::SUBMODULE_INDEX, 1);
        self.game.set_u8(at::SUBSUBMODULE_INDEX, 0);
        self.game.set_u8(at::SEQUENCE_COUNTER, 0);
    }

    pub fn draw_fairy(&mut self, x: u8, y: u8) {
        let chr = if self.game.get_u8(at::FRAME_COUNTER) & 8 != 0 {
            0xaa
        } else {
            0xa8
        };
        cel::set_plain(self.game, 0, x, y, chr, 0x7e, 2);
    }

    pub fn draw_file_cel(&mut self, slot: usize) {
        const OI: [usize; 3] = [10, 15, 20];
        const Y: [u8; 3] = [0x43, 0x63, 0x83];
        const SWORD: [u8; 4] = [0x85, 0xa1, 0xa1, 0xa1];
        const SHIELD: [u8; 3] = [0xc4, 0xca, 0xe0];
        const F1: [u8; 3] = [0x72, 0x76, 0x7a];
        const F2: [u8; 3] = [0x32, 0x36, 0x3a];
        const F3: [u8; 3] = [0x30, 0x34, 0x38];
        self.game.set_u16(at::LINK_TRANSFER_GRAPHICS_INDEX, 0x22c);
        let save = slot * SAVE_SIZE;
        let sword = self.save_file[save + SAVE_FILE_SWORD].wrapping_sub(1);
        let sword_chr = SWORD[if (sword as i8) < 0 {
            0
        } else {
            usize::from(sword.min(3))
        }];
        cel::set_plain(
            self.game,
            OI[slot],
            0x40,
            Y[slot] - 5,
            sword_chr,
            F1[slot],
            0,
        );
        cel::set_plain(
            self.game,
            OI[slot] + 1,
            0x40,
            Y[slot] + 3,
            sword_chr + 16,
            F1[slot],
            0,
        );
        if (sword as i8) < 0 {
            for i in 0..2 {
                let mut e = cel::read(self.game, OI[slot] + i);
                e.y = 0xf0;
                cel::write(self.game, OI[slot] + i, e);
            }
        }
        let shield = self.save_file[save + SAVE_FILE_SHIELD].wrapping_sub(1);
        let shield_chr = SHIELD[if (shield as i8) < 0 {
            0
        } else {
            usize::from(shield.min(2))
        }];
        cel::set_plain(
            self.game,
            OI[slot] + 2,
            0x2f,
            Y[slot] + 10,
            shield_chr,
            F2[slot],
            2,
        );
        if (shield as i8) < 0 {
            let mut e = cel::read(self.game, OI[slot] + 2);
            e.y = 0xf0;
            cel::write(self.game, OI[slot] + 2, e);
        }
        cel::set_plain(self.game, OI[slot] + 3, 0x34, Y[slot], 0, F3[slot], 2);
        cel::set_plain(
            self.game,
            OI[slot] + 4,
            0x34,
            Y[slot] + 8,
            2,
            F3[slot] | 0x40,
            2,
        );
    }

    pub fn draw_death_counter(&mut self, slot: usize) {
        const CHR: [u8; 10] = [0xd0, 0xac, 0xad, 0xbc, 0xbd, 0xae, 0xaf, 0xbe, 0xbf, 0xc0];
        const OI: [usize; 3] = [1, 4, 7];
        const DX: [i8; 3] = [12, 4, -4];
        const Y: [u8; 3] = [0x43, 0x63, 0x83];
        let mut n = read_u16(self.save_file, slot * SAVE_SIZE + SAVE_FILE_DIED_COUNTER);
        if n == 0xffff {
            return;
        }
        n = n.min(999);
        let d = [n % 10, n / 10 % 10, n / 100];
        let mut i = if d[2] != 0 {
            2
        } else if d[1] != 0 {
            1
        } else {
            0
        };
        let mut oi = OI[slot];
        loop {
            cel::set_plain(
                self.game,
                oi,
                0x34_u8.wrapping_add_signed(DX[i]),
                Y[slot] + 0x10,
                CHR[usize::from(d[i])],
                0x3c,
                0,
            );
            if i == 0 {
                break;
            }
            i -= 1;
            oi += 1;
        }
    }

    pub fn draw_name_and_health(&mut self, slot: usize) {
        const ND: [usize; 3] = [8, 0x5c, 0xb0];
        const HD: [usize; 3] = [0x16, 0x6a, 0xbe];
        let save = slot * SAVE_SIZE;
        for i in 0..6 {
            let tile = read_u16(self.save_file, save + SAVE_FILE_NAME + i * 2) + 0x1800;
            let dst = at::TILE_EDITS + ND[slot] + i * 2;
            self.game.set_u16(dst, tile);
            self.game.set_u16(dst + 42, tile + 0x10);
        }
        for i in 0..usize::from(self.save_file[save + SAVE_FILE_HEALTH] >> 3) {
            self.game.set_u16(
                at::TILE_EDITS + HD[slot] + (i / 10) * 42 + (i % 10) * 2,
                0x520,
            );
        }
    }

    pub fn erase_triforce(&mut self) {
        self.game.set_u8(at::HOLD_SCREEN_UPDATES, 128);
        self.runtime.force_blank(self.game);
        self.runtime.erase_triforce_tilemaps(self.game);
        self.runtime
            .load_file_select_palettes(self.game, self.save_file);
        self.game.set_u8(
            at::COLORS_CHANGED,
            self.game.get_u8(at::COLORS_CHANGED).wrapping_add(1),
        );
        self.game.set_u8(
            at::SUBMODULE_INDEX,
            self.game.get_u8(at::SUBMODULE_INDEX).wrapping_add(1),
        );
    }

    pub fn file_select_main(&mut self) {
        const FY: [u8; 5] = [0x4a, 0x6a, 0x8a, 0xaf, 0xbf];
        let selected = usize::from(self.game.get_u8(at::SEQUENCE_COUNTER));
        if selected < 3 {
            self.game.set_u8(at::PREVIOUS_SELECTION, selected as u8);
        }
        for slot in 0..3 {
            if read_u16(self.save_file, slot * SAVE_SIZE + SAVE_FILE_VALID) == 0x55aa {
                self.set_arr1(slot, 1);
                self.draw_file_cel(slot);
                self.draw_death_counter(slot);
                self.draw_name_and_health(slot);
            }
        }
        let selected = usize::from(self.game.get_u8(at::SEQUENCE_COUNTER));
        self.draw_fairy(0x1c, FY[selected]);
        self.game.set_u8(at::PENDING_MAP_STRIPES, 1);
        let a = self.joy(0xfc);
        if a & 0x2c != 0 {
            let k = self.game.get_u8(at::SEQUENCE_COUNTER);
            self.game.set_u8(
                at::SEQUENCE_COUNTER,
                if a & 8 != 0 {
                    if k == 0 { 4 } else { k - 1 }
                } else {
                    (k + 1) % 5
                },
            );
            self.sound2(0x20);
        } else if a != 0 {
            self.sound1(0x2c);
            let selected = usize::from(self.game.get_u8(at::SEQUENCE_COUNTER));
            if selected < 3 {
                self.game.set_u8(at::SEQUENCE_COUNTER + 0x1, 0);
                if self.arr1(selected) == 0 {
                    self.game.set_u8(at::MAIN_MODULE_INDEX, 4);
                    self.game.set_u8(at::SUBMODULE_INDEX, 0);
                    self.game.set_u8(at::SUBSUBMODULE_INDEX, 0);
                } else {
                    self.game.set_u8(at::MUSIC_CONTROL, 0xf1);
                    write_u16(self.save_file, SAVE_FILE_VAR1, selected as u16 * 2 + 2);
                    self.game
                        .set_u16(at::WORK, selected as u16 * SAVE_SIZE as u16);
                    self.runtime
                        .copy_selected_save_to_memory(self.game, self.save_file, selected);
                }
            } else if (0..3).any(|slot| self.arr1(slot) != 0) {
                self.game
                    .set_u8(at::MAIN_MODULE_INDEX, if selected == 3 { 2 } else { 3 });
                self.game.set_u8(at::SEQUENCE_COUNTER, 0);
                self.game.set_u8(at::SUBMODULE_INDEX, 0);
                self.game.set_u8(at::SUBSUBMODULE_INDEX, 0);
            } else {
                self.sound1(0x3c);
            }
        }
    }

    pub fn choose_copy_source(&mut self) {
        const X: [u8; 4] = [36, 36, 36, 28];
        const Y: [u8; 4] = [87, 111, 135, 191];
        self.write_stripe_hex(0, "61040015851826180718af18021807186f188618a918a918a91861240015951836181718bf18121817187f189618a918a918a9186167000fe718a918a918a918a918a918a918a9186187000ff7189118a918a918a918a918a918a91861c7000fe818a918a918a918a918a918a918a91861e7000ff8189118a918a918a918a918a918a9186227000fe918a918a918a918a918a918a918a9186247000ff9189118a918a918a918a918a918a918ff");
        self.game.set_u16(at::TILE_EDITS_LENGTH, 0xac);
        for slot in 0..3 {
            if self.arr1(slot) & 1 != 0 {
                self.draw_picker_name(slot, [0x3c, 0x64, 0x8c][slot]);
            }
        }
        let selected = usize::from(self.game.get_u8(at::SEQUENCE_COUNTER));
        self.draw_fairy(X[selected], Y[selected]);
        let a = self.joy(0xfc);
        if a & 0x2c != 0 {
            let mut k = self.game.get_u8(at::SEQUENCE_COUNTER);
            loop {
                k = if a & 8 == 0 {
                    if k >= 3 { 0 } else { k + 1 }
                } else if k == 0 {
                    3
                } else {
                    k - 1
                };
                if k == 3 || self.arr1(usize::from(k)) != 0 {
                    break;
                }
            }
            self.game.set_u8(at::SEQUENCE_COUNTER, k);
            self.sound2(0x20);
        } else if a != 0 {
            self.sound1(0x2c);
            let k = self.game.get_u8(at::SEQUENCE_COUNTER);
            if k == 3 {
                self.return_to_file_select();
                return;
            }
            self.game.set_u16(at::R20, u16::from(k) * 2);
            self.write_stripe_hex(52, "6167400ea9006187400ea90061c7400ea90061e7400ea900113000018335113140148535113c000184351150c00e8635115cc00e9635125000019335125140149535125c00019435ff");
            if k != 2 {
                let offset = usize::from(k) * 12;
                self.game.set_u16(at::TILE_EDITS + offset + 52, 0x2762);
                self.game.set_u16(at::TILE_EDITS + offset + 58, 0x4762);
            }
            self.game.set_u8(
                at::SUBMODULE_INDEX,
                self.game.get_u8(at::SUBMODULE_INDEX) + 1,
            );
            self.game.set_u8(at::SEQUENCE_COUNTER, 0);
        }
    }

    pub fn choose_copy_target(&mut self) {
        let source = self.game.get_u16(at::R20);
        let mut targets = [0_u8; 2];
        let mut j = 0;
        for t in [0_u8, 2, 4] {
            if u16::from(t) != source {
                targets[j] = t;
                j += 1;
            }
        }
        self.game.set_u8(at::SEQUENCE_TIMER, targets[0]);
        self.game.set_u8(at::SEQUENCE_TIMER + 1, targets[1]);
        self.write_stripe_hex(0, "61510015851823180e18a91826180718af18021807186f18861861710015951833181e18b91836181718bf18121817187f18961861b4000fa918a918a918a918a918a918a918a91861d4000fa9189118a918a918a918a918a918a9186214000fa918a918a918a918a918a918a918a9186234000fa9189118a918a918a918a918a918a918ff");
        for (j, slot) in (0..3).filter(|&slot| slot as u16 * 2 != source).enumerate() {
            let dst = [0x38, 0x60][j];
            let tile = [0x18e7, 0x18e8, 0x18e9][slot];
            self.game.set_u16(at::TILE_EDITS + dst, tile);
            self.game.set_u16(at::TILE_EDITS + dst + 20, tile + 0x10);
            if self.arr1(slot) != 0 {
                self.draw_picker_name(slot, dst + 4);
            }
        }
        self.game.set_u16(at::TILE_EDITS_LENGTH, 132);
        let selected = usize::from(self.game.get_u8(at::SEQUENCE_COUNTER));
        self.draw_fairy([0x8c, 0x8c, 0x1c][selected], [0x67, 0x7f, 0xbf][selected]);
        let a = self.joy(0xfc);
        if a & 0x2c != 0 {
            let k = self.game.get_u8(at::SEQUENCE_COUNTER);
            self.game.set_u8(
                at::SEQUENCE_COUNTER,
                if a & 8 != 0 {
                    if k == 0 { 2 } else { k - 1 }
                } else {
                    (k + 1) % 3
                },
            );
            self.sound2(0x20);
        } else if a != 0 {
            self.sound1(0x2c);
            let k = self.game.get_u8(at::SEQUENCE_COUNTER);
            if k == 2 {
                self.return_to_file_select();
                return;
            }
            self.game
                .set_u16(at::SEQUENCE_TIMER, u16::from(targets[usize::from(k)]));
            self.write_stripe_hex(52, "61b4400ea90061d4400ea90062c6000d02180e180f182818a9180e180a1862e6000d12181e181f183818a9181e181a18ff");
            if k == 0 {
                self.game.set_u16(at::TILE_EDITS + 52, 0x1462);
                self.game.set_u16(at::TILE_EDITS + 58, 0x3462);
            }
            self.game.set_u8(
                at::SUBMODULE_INDEX,
                self.game.get_u8(at::SUBMODULE_INDEX) + 1,
            );
            self.game.set_u8(at::SEQUENCE_COUNTER, 0);
        }
    }

    pub fn confirm_copy(&mut self) {
        self.draw_fairy(
            0x1c,
            [0xaf, 0xbf][usize::from(self.game.get_u8(at::SEQUENCE_COUNTER))],
        );
        let a = self.joy(0xfc);
        if a & 0x2c != 0 {
            self.game.set_u8(
                at::SEQUENCE_COUNTER,
                self.game.get_u8(at::SEQUENCE_COUNTER) ^ 1,
            );
            self.sound2(0x20);
        } else if a != 0 {
            self.sound1(0x2c);
            if self.game.get_u8(at::SEQUENCE_COUNTER) == 0 {
                let source = usize::from(self.game.get_u16(at::R20) >> 1);
                let target = usize::from(self.game.get_u16(at::SEQUENCE_TIMER) >> 1);
                copy_save(self.save_file, source, target);
                self.set_arr1(target, 1);
                self.runtime.persist_save_file(self.save_file);
            }
            self.return_to_file_select();
        }
    }

    pub fn confirm_erase(&mut self) {
        self.draw_fairy(
            0x1c,
            [175, 191][usize::from(self.game.get_u8(at::SEQUENCE_COUNTER))],
        );
        if self.game.get_u8(at::BUTTONS_PRESSED) & 0x2c != 0 {
            self.game.set_u8(
                at::SEQUENCE_COUNTER,
                self.game.get_u8(at::SEQUENCE_COUNTER) ^ 1,
            );
            self.sound2(0x20);
        }
        if self.joy(0xd0) != 0 {
            self.sound1(0x2c);
            if self.game.get_u8(at::SEQUENCE_COUNTER) == 0 {
                self.sound2(0x22);
                self.sound1(0);
                let slot = usize::from(self.game.get_u8(at::SUBSUBMODULE_INDEX));
                self.set_arr1(slot, 0);
                erase_save(self.save_file, slot);
                self.runtime.persist_save_file(self.save_file);
            }
            self.return_to_file_select();
            self.game.set_u8(at::SUBSUBMODULE_INDEX, 0);
        }
    }

    pub fn choose_erase_target(&mut self) {
        const X: [u8; 4] = [36, 36, 36, 28];
        const Y: [u8; 4] = [103, 127, 151, 191];
        self.write_stripe_hex(0, "61a70025e718a918a918a918a918a918a918a918a918a918a918a918a918a918a918a918a918a918a91861c70025f7189118a918a918a918a918a918a918a918a918a918a918a918a918a918a918a918a918a91862070025e818a918a918a918a918a918a918a918a918a918a918a918a918a918a918a918a918a918a91862270025f8189118a918a918a918a918a918a918a918a918a918a918a918a918a918a918a918a918a91862670025e918a918a918a918a918a918a918a918a918a918a918a918a918a918a918a918a918a918a91862870025f9189118a918a918a918a918a918a918a918a918a918a918a918a918a918a918a918a918a918ff");
        for slot in 0..3 {
            if self.arr1(slot) != 0 {
                self.draw_name_and_health(slot);
            }
        }
        let mut k = self.game.get_u8(at::SEQUENCE_COUNTER);
        self.draw_fairy(X[usize::from(k)], Y[usize::from(k)]);
        if self.game.get_u8(at::BUTTONS_PRESSED) & 0x2c != 0 {
            if self.game.get_u8(at::BUTTONS_PRESSED) & 0x24 == 0 {
                loop {
                    if k == 0 {
                        k = 3;
                        break;
                    }
                    k -= 1;
                    if self.arr1(usize::from(k)) != 0 {
                        break;
                    }
                }
            } else {
                loop {
                    k = k.wrapping_add(1);
                    if k >= 4 {
                        k = 0;
                    }
                    if k == 3 || self.arr1(usize::from(k)) != 0 {
                        break;
                    }
                }
            }
            self.sound2(0x20);
        }
        self.game.set_u8(at::SEQUENCE_COUNTER, k);
        if self.joy(0xd0) != 0 {
            self.sound1(0x2c);
            if k == 3 {
                self.return_to_file_select();
                return;
            }
            self.game.set_u8(
                at::SUBMODULE_INDEX,
                self.game.get_u8(at::SUBMODULE_INDEX).wrapping_add(1),
            );
            self.write_stripe_hex(0, "61a74024a90061c74024a90062074024a90062274024a90062c6002104182118001822180418a91823180718af182218a9180f180b18001828180418211862e6002114183118101832181418a91833181718bf183218a9181f181b181018381814183118ff");
            if k != 2 {
                let offset = usize::from(k) * 12;
                self.game.set_u16(at::TILE_EDITS + offset, 0x6762);
                self.game.set_u16(at::TILE_EDITS + offset + 6, 0x8762);
            }
            self.game.set_u8(at::SUBSUBMODULE_INDEX, k);
            self.game.set_u8(at::SEQUENCE_COUNTER, 0);
        }
    }

    pub fn run_copy_module(&mut self) {
        self.game.set_u8(at::PREVIOUS_SELECTION, 0);
        let entry_submodule = self.game.get_u8(at::SUBMODULE_INDEX);
        match entry_submodule {
            0 => self.erase_triforce(),
            1 => self.build_file_select_screen(),
            2 => self.setup_picker(7),
            3 => self.choose_copy_source(),
            4 => self.choose_copy_target(),
            5 => self.confirm_copy(),
            _ => {}
        }
        if (3..=5).contains(&entry_submodule) {
            self.game.set_u8(at::PENDING_MAP_STRIPES, 1);
        }
        if (entry_submodule == 3 || entry_submodule == 4)
            && self.game.get_u8(at::SUBMODULE_INDEX) == entry_submodule
            && self.game.get_u8(at::FRAME_COUNTER) & 0x30 == 0
        {
            self.delete_picker_header_stripe();
        }
    }

    pub fn run_erase_module(&mut self) {
        match self.game.get_u8(at::SUBMODULE_INDEX) {
            0 => self.erase_triforce(),
            1 => self.build_file_select_screen(),
            2 => self.setup_picker(8),
            3 => {
                if self.game.get_u8(at::SEQUENCE_COUNTER) < 3 {
                    self.game.set_u8(
                        at::PREVIOUS_SELECTION,
                        self.game.get_u8(at::SEQUENCE_COUNTER),
                    );
                }
                self.choose_erase_target();
                self.game.set_u8(at::PENDING_MAP_STRIPES, 1);
            }
            4 => {
                self.confirm_erase();
                self.game.set_u8(at::PENDING_MAP_STRIPES, 1);
            }
            _ => {}
        }
    }

    fn setup_picker(&mut self, bg_index: u8) {
        self.game.set_u8(at::PENDING_MAP_STRIPES, bg_index);
        self.game.set_u8(
            at::SUBMODULE_INDEX,
            self.game.get_u8(at::SUBMODULE_INDEX).wrapping_add(1),
        );
        self.game.set_u8(at::BRIGHTNESS, 0xf);
        self.game.set_u8(at::HOLD_SCREEN_UPDATES, 0);
        let slot = (0..3).find(|&slot| self.arr1(slot) != 0).unwrap_or(0);
        self.game.set_u8(at::SEQUENCE_COUNTER, slot as u8);
    }

    pub fn delete_picker_header_stripe(&mut self) {
        for byte_offset in [4, 0x1e] {
            for i in 0..11 {
                self.game
                    .set_u16(at::TILE_EDITS + byte_offset + i * 2, 0xa9);
            }
        }
    }

    fn draw_picker_name(&mut self, slot: usize, byte_offset: usize) {
        for i in 0..6 {
            let tile = read_u16(self.save_file, slot * SAVE_SIZE + SAVE_FILE_NAME + i * 2) + 0x1800;
            self.game
                .set_u16(at::TILE_EDITS + byte_offset + i * 2, tile);
            self.game
                .set_u16(at::TILE_EDITS + byte_offset + 20 + i * 2, tile + 0x10);
        }
    }

    pub fn erase_save_for_naming(&mut self) {
        self.erase_triforce();
        self.game.set_u8(at::SPLIT_LINE_FLAG, 1);
        self.game.set_u8(at::NAME_COLUMN, 0);
        self.game.set_u8(at::NAME_POSITION, 0);
        self.game.set_u8(at::NAME_ROW, 0);
        self.game.set_u8(at::SEQUENCE_TIMER, 0);
        self.game.set_u8(at::R20, 0);
        self.game.set_u8(at::NAME_CURSOR_Y, 0x83);
        self.game.set_u16(at::NAME_SCROLL_X, 0x1f0);
        self.game.set_u16(at::TEXT_SCROLL_X, 0);
        let offset = usize::from(self.game.get_u8(at::SEQUENCE_COUNTER)) * SAVE_SIZE;
        self.game.set_u16(at::NAME_SAVE_OFFSET, offset as u16);
        self.save_file[offset..offset + SAVE_SIZE].fill(0);
        for i in 0..6 {
            write_u16(self.save_file, offset + SAVE_FILE_NAME + i * 2, 0xa9);
        }
    }

    pub fn run_name_module(&mut self) {
        match self.game.get_u8(at::SUBMODULE_INDEX) {
            0 => self.erase_save_for_naming(),
            1 => {
                let offset = self.build_checkerboard_stripe();
                self.game.set_u16(at::TILE_EDITS + offset, 0xffff);
                self.game.set_u8(at::PENDING_MAP_STRIPES, 1);
                self.game.set_u8(at::SUBMODULE_INDEX, 2);
            }
            2 => {
                self.game.set_u8(at::PENDING_MAP_STRIPES, 5);
                self.game.set_u8(at::SUBMODULE_INDEX, 3);
                self.game.set_u8(at::BRIGHTNESS, 15);
                self.game.set_u8(at::HOLD_SCREEN_UPDATES, 0);
            }
            3 => self.do_the_naming(),
            _ => {}
        }
    }

    pub fn do_the_naming(&mut self) {
        const X_STEP: [i16; 26] = [
            -1, 1, -1, 1, -1, 1, -1, 1, -1, 1, -1, 1, -1, 1, -1, 1, -2, 2, -2, 2, -2, 2, -2, 2, -4,
            4,
        ];
        const ROW_Y: [u8; 4] = [131, 147, 163, 179];
        const CURSOR_X: [u8; 6] = [31, 47, 63, 79, 95, 111];
        const COLUMN_X: [u16; 32] = [
            0x1f0, 0, 0x10, 0x20, 0x30, 0x40, 0x50, 0x60, 0x70, 0x80, 0x90, 0xa0, 0xb0, 0xc0, 0xd0,
            0xe0, 0xf0, 0x100, 0x110, 0x120, 0x130, 0x140, 0x150, 0x160, 0x170, 0x180, 0x190,
            0x1a0, 0x1b0, 0x1c0, 0x1d0, 0x1e0,
        ];
        const CHARACTERS: [u8; 128] = [
            6, 7, 0x5f, 9, 0x59, 0x59, 0x1a, 0x1b, 0x1c, 0x1d, 0x1e, 0x1f, 0x20, 0x21, 0x60, 0x23,
            0x59, 0x59, 0x76, 0x77, 0x78, 0x79, 0x7a, 0x59, 0x59, 0x59, 0, 1, 2, 3, 4, 5, 0x10,
            0x11, 0x12, 0x13, 0x59, 0x59, 0x24, 0x5f, 0x26, 0x27, 0x28, 0x29, 0x2a, 0x2b, 0x2c,
            0x2d, 0x59, 0x59, 0x7b, 0x7c, 0x7d, 0x7e, 0x7f, 0x59, 0x59, 0x59, 0x0a, 0x0b, 0x0c,
            0x0d, 0x0e, 0x0f, 0x40, 0x41, 0x42, 0x59, 0x59, 0x59, 0x2e, 0x2f, 0x30, 0x31, 0x32,
            0x33, 0x40, 0x41, 0x42, 0x59, 0x59, 0x59, 0x61, 0x3f, 0x45, 0x46, 0x59, 0x59, 0x59,
            0x59, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x44, 0x59, 0x6f, 0x6f, 0x59, 0x59, 0x59,
            0x59, 0x59, 0x59, 0x59, 0x5a, 0x44, 0x59, 0x6f, 0x6f, 0x59, 0x59, 0x5a, 0x44, 0x59,
            0x6f, 0x6f, 0x59, 0x59, 0x59, 0x59, 0x59, 0x59, 0x59, 0x59, 0x5a,
        ];

        loop {
            let mut j = self.game.get_u8(at::NAME_X_MOTION);
            if j == 0 {
                self.name_scroll_input_x();
                break;
            }
            if j != 0x31 {
                self.game.set_u8(at::NAME_X_MOTION, j.wrapping_add(4));
            }
            j = j.wrapping_sub(1);
            let column = usize::from(self.game.get_u8(at::NAME_COLUMN));
            if COLUMN_X[column] == self.game.get_u16(at::NAME_SCROLL_X) {
                self.game.set_u8(
                    at::NAME_X_MOTION,
                    if self.game.get_u8(at::BUTTONS_HELD) & 3 != 0 {
                        0x30
                    } else {
                        0
                    },
                );
                self.name_scroll_input_x();
                continue;
            }
            if self.game.get_u8(at::NAME_X_DIRECTION) == 0 {
                j = j.wrapping_add(2);
            }
            let step = X_STEP[usize::from(j) / 2];
            self.game.set_u16(
                at::NAME_SCROLL_X,
                self.game
                    .get_u16(at::NAME_SCROLL_X)
                    .wrapping_add_signed(step)
                    & 0x1ff,
            );
            break;
        }

        loop {
            if self.game.get_u8(at::NAME_Y_MOTION) == 0 {
                self.name_scroll_input_y();
                break;
            }
            let row = usize::from(self.game.get_u8(at::NAME_ROW));
            let y = self.game.get_u8(at::NAME_CURSOR_Y);
            let diff = y.wrapping_sub(ROW_Y[row]);
            if diff != 0 {
                self.game.set_u8(
                    at::NAME_CURSOR_Y,
                    if (diff as i8) < 0 {
                        y.wrapping_add(2)
                    } else {
                        y.wrapping_sub(2)
                    },
                );
                break;
            }
            self.game.set_u8(at::NAME_Y_MOTION, 0);
            self.name_scroll_input_y();
        }

        let cursor_y = self.game.get_u8(at::NAME_CURSOR_Y);
        for i in 0..26 {
            cel::set_plain(self.game, i, 0x18 + i as u8 * 8, cursor_y, 0x2e, 0x3c, 0);
        }
        let position = usize::from(self.game.get_u8(at::NAME_POSITION));
        cel::set_plain(self.game, 26, CURSOR_X[position], 0x58, 0x29, 0x0c, 0);

        if self.game.get_u8(at::NAME_X_MOTION) | self.game.get_u8(at::NAME_Y_MOTION) != 0 {
            return;
        }
        if self.game.get_u8(at::BUTTONS_PRESSED) & 0x10 == 0 {
            if self.game.get_u8(at::BUTTONS_PRESSED) & 0xc0 == 0
                && self.game.get_u8(at::BUTTONS_PRESSED_2) & 0xc0 == 0
            {
                return;
            }
            self.sound1(0x2b);
            let index = usize::from(self.game.get_u8(at::NAME_COLUMN))
                + usize::from(self.game.get_u8(at::NAME_ROW)) * 0x20;
            let tile = CHARACTERS[index];
            match tile {
                0x5a => self.game.set_u8(
                    at::NAME_POSITION,
                    if position == 0 { 5 } else { position as u8 - 1 },
                ),
                0x44 => self
                    .game
                    .set_u8(at::NAME_POSITION, ((position + 1) % 6) as u8),
                0x6f => {
                    self.finish_name();
                }
                _ => {
                    let chr = u16::from(tile & 0xf0) * 2 + u16::from(tile & 0x0f);
                    let offset = usize::from(self.game.get_u16(at::NAME_SAVE_OFFSET));
                    write_u16(self.save_file, offset + SAVE_FILE_NAME + position * 2, chr);
                    self.draw_selected_character(position, chr);
                    self.game
                        .set_u8(at::NAME_POSITION, ((position + 1) % 6) as u8);
                }
            }
        } else {
            self.finish_name();
        }
    }

    pub fn name_scroll_input_x(&mut self) {
        let input = self.game.get_u8(at::BUTTONS_HELD) & 3;
        if input == 0 {
            return;
        }
        let direction = input - 1;
        self.game.set_u8(at::NAME_X_DIRECTION, direction);
        self.game.set_u8(
            at::NAME_X_MOTION,
            self.game.get_u8(at::NAME_X_MOTION).wrapping_add(1),
        );
        let column = self.game.get_u8(at::NAME_COLUMN);
        self.game.set_u8(
            at::NAME_COLUMN,
            if direction == 0 {
                (column + 1) & 0x1f
            } else {
                column.wrapping_sub(1) & 0x1f
            },
        );
    }

    pub fn name_scroll_input_y(&mut self) {
        let input = self.game.get_u8(at::BUTTONS_HELD) & 0x0c;
        if input == 0 {
            self.game.set_u8(at::SEQUENCE_TIMER, 0);
            return;
        }
        let row = self.game.get_u8(at::NAME_ROW);
        if ((input * 2) | row) == 0x10 || ((input * 4) | row) == 0x13 {
            self.game.set_u8(at::SEQUENCE_TIMER + 1, input);
            return;
        }
        let direction = (input >> 2) - 1;
        self.game.set_u8(
            at::NAME_ROW,
            if direction == 0 {
                (row + 1) & 3
            } else {
                row.wrapping_sub(1) & 3
            },
        );
        self.game.set_u8(
            at::NAME_Y_MOTION,
            self.game.get_u8(at::NAME_Y_MOTION).wrapping_add(1),
        );
        self.game.set_u8(at::SEQUENCE_TIMER + 1, direction + 1);
    }

    pub fn draw_selected_character(&mut self, position: usize, chr: u16) {
        let a = [0x84_u16, 0x86, 0x88, 0x8a, 0x8c, 0x8e][position] | 0x6100;
        for (offset, value) in [
            a.swap_bytes(),
            0x100,
            0x1800 | chr,
            (a + 0x20).swap_bytes(),
            0x100,
            (0x1800 | chr) + 0x10,
        ]
        .into_iter()
        .enumerate()
        {
            self.game.set_u16(at::TILE_EDITS + offset * 2, value);
        }
        self.game.set_u8(at::TILE_EDITS + 12, 0xff);
        self.game.set_u8(at::PENDING_MAP_STRIPES, 1);
    }

    pub fn finish_name(&mut self) -> bool {
        let slot = usize::from(self.game.get_u8(at::SEQUENCE_COUNTER));
        let save = slot * SAVE_SIZE;
        if (0..6).all(|i| read_u16(self.save_file, save + SAVE_FILE_NAME + i * 2) == 0xa9) {
            self.sound1(0x3c);
            return false;
        }
        write_u16(self.save_file, save + SAVE_FILE_VALID, 0x55aa);
        write_u16(self.save_file, save + 0x20c, 0xf000);
        write_u16(self.save_file, save + 0x20e, 0xf000);
        write_u16(self.save_file, save + SAVE_FILE_DIED_COUNTER, 0xffff);
        write_u16(self.save_file, SAVE_FILE_VAR1, slot as u16 * 2 + 2);
        const INIT: [u8; 60] = [
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x18, 0x18, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0xf8, 0, 0,
        ];
        self.save_file[save + 0x340..save + 0x340 + 60].copy_from_slice(&INIT);
        fix_checksum(&mut self.save_file[save..save + SAVE_SIZE]);
        self.runtime.persist_save_file(self.save_file);
        self.return_to_file_select();
        self.game.set_u8(at::SPLIT_LINE_FLAG, 0xff);
        self.sound1(0x2c);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct TestRuntime {
        persisted: usize,
    }
    impl FileSelectRuntime for TestRuntime {
        fn force_blank(&mut self, _game: &mut Game<'_>) {}
        fn erase_triforce_tilemaps(&mut self, _game: &mut Game<'_>) {}
        fn load_file_select_palettes(&mut self, _game: &mut Game<'_>, _save_file: &[u8]) {}
        fn load_file_select_graphics(&mut self, _game: &mut Game<'_>) {}
        fn copy_selected_save_to_memory(
            &mut self,
            _game: &mut Game<'_>,
            _save_file: &[u8],
            _slot: usize,
        ) {
        }
        fn persist_save_file(&mut self, _save_file: &[u8]) {
            self.persisted += 1;
        }
        fn initialize_file_select_graphics(&mut self, _game: &mut Game<'_>) {}
    }
    #[test]
    fn checksum_fix_and_corruption() {
        let mut s = [0xff; SAVE_SIZE];
        fix_checksum(&mut s);
        assert!(check_checksum(&s));
        s[19] ^= 0x80;
        assert!(!check_checksum(&s));
    }
    #[test]
    fn validation_restores_or_clears() {
        let mut b = crate::new_memory();
        let mut r = Game::new(&mut b);
        let mut s = [0_u8; SAVE_FILE_SIZE];
        s[BACKUP_OFFSET + 7] = 0x42;
        fix_checksum(&mut s[BACKUP_OFFSET..BACKUP_OFFSET + SAVE_SIZE]);
        s[SAVE_SIZE + 8] = 9;
        validate_save_file(&mut r, &mut s);
        assert_eq!(s[7], 0x42);
        assert!(check_checksum(&s[..SAVE_SIZE]));
        assert!(s[SAVE_SIZE..2 * SAVE_SIZE].iter().all(|&x| x == 0));
    }
    #[test]
    fn copy_and_erase_match_primary_backup_rules() {
        let mut s = [0_u8; SAVE_FILE_SIZE];
        for (i, b) in s[..SAVE_SIZE].iter_mut().enumerate() {
            *b = i as u8;
        }
        copy_save(&mut s, 0, 1);
        assert_eq!(&s[..SAVE_SIZE], &s[SAVE_SIZE..2 * SAVE_SIZE]);
        s[BACKUP_OFFSET + SAVE_SIZE] = 7;
        erase_save(&mut s, 1);
        assert!(s[SAVE_SIZE..2 * SAVE_SIZE].iter().all(|&x| x == 0));
        assert!(
            s[BACKUP_OFFSET + SAVE_SIZE..BACKUP_OFFSET + 2 * SAVE_SIZE]
                .iter()
                .all(|&x| x == 0)
        );
    }
    #[test]
    fn naming_movement_wraps_and_guards_vertical_repeat() {
        let mut b = crate::new_memory();
        let mut r = Game::new(&mut b);
        let mut s = [0; SAVE_FILE_SIZE];
        let mut rt = TestRuntime::default();
        r.set_u8(at::NAME_COLUMN, 31);
        r.set_u8(at::BUTTONS_HELD, 1);
        let mut f = FileSelect {
            game: &mut r,
            save_file: &mut s,
            runtime: &mut rt,
        };
        f.name_scroll_input_x();
        assert_eq!(f.game.get_u8(at::NAME_COLUMN), 0);
        f.game.set_u8(at::NAME_ROW, 3);
        f.game.set_u8(at::BUTTONS_HELD, 4);
        f.name_scroll_input_y();
        assert_eq!(f.game.get_u8(at::NAME_ROW), 3);
        f.game.set_u8(at::NAME_ROW, 0);
        f.game.set_u8(at::BUTTONS_HELD, 8);
        f.name_scroll_input_y();
        assert_eq!(f.game.get_u8(at::NAME_ROW), 0);
        assert_eq!(f.game.get_u8(at::SEQUENCE_TIMER + 1), 8);
    }

    #[test]
    fn naming_horizontal_animation_reaches_exact_c_target() {
        let mut b = crate::new_memory();
        let mut r = Game::new(&mut b);
        let mut s = [0; SAVE_FILE_SIZE];
        let mut rt = TestRuntime::default();
        r.set_u8(at::NAME_COLUMN, 0);
        r.set_u16(at::NAME_SCROLL_X, 0x1f0);
        r.set_u8(at::BUTTONS_HELD, 1);
        let mut f = FileSelect {
            game: &mut r,
            save_file: &mut s,
            runtime: &mut rt,
        };
        for _ in 0..20 {
            f.do_the_naming();
            f.game.set_u8(at::BUTTONS_HELD, 0);
        }
        assert_eq!(f.game.get_u8(at::NAME_COLUMN), 1);
        assert_eq!(f.game.get_u16(at::NAME_SCROLL_X), 0);
        assert_eq!(f.game.get_u8(at::NAME_X_MOTION), 0);
    }

    #[test]
    fn naming_character_write_uses_saved_slot_offset() {
        let mut b = crate::new_memory();
        let mut r = Game::new(&mut b);
        let mut s = [0; SAVE_FILE_SIZE];
        let mut rt = TestRuntime::default();
        r.set_u16(at::NAME_SAVE_OFFSET, SAVE_SIZE as u16);
        r.set_u8(at::NAME_COLUMN, 0);
        r.set_u8(at::NAME_ROW, 0);
        r.set_u8(at::BUTTONS_PRESSED, 0x80);
        let mut f = FileSelect {
            game: &mut r,
            save_file: &mut s,
            runtime: &mut rt,
        };
        f.do_the_naming();
        assert_eq!(read_u16(f.save_file, SAVE_SIZE + SAVE_FILE_NAME), 6);
        assert_eq!(f.game.get_u8(at::NAME_POSITION), 1);
    }

    #[test]
    fn copy_targets_keep_the_c_picker_order() {
        let mut b = crate::new_memory();
        let mut r = Game::new(&mut b);
        let mut s = [0; SAVE_FILE_SIZE];
        let mut rt = TestRuntime::default();
        r.set_u16(at::R20, 2);
        let mut f = FileSelect {
            game: &mut r,
            save_file: &mut s,
            runtime: &mut rt,
        };
        f.choose_copy_target();
        assert_eq!(f.game.get_u8(at::SEQUENCE_TIMER), 0);
        assert_eq!(f.game.get_u8(at::SEQUENCE_TIMER + 1), 4);
    }

    #[test]
    fn checkerboard_builder_matches_c_layout() {
        let mut b = crate::new_memory();
        let mut r = Game::new(&mut b);
        let mut s = [0; SAVE_FILE_SIZE];
        let mut rt = TestRuntime::default();
        let mut f = FileSelect {
            game: &mut r,
            save_file: &mut s,
            runtime: &mut rt,
        };
        let end = f.build_checkerboard_stripe();
        assert_eq!(end, 2052);
        assert_eq!(f.game.get_u16(at::TILE_EDITS), 0x10);
        assert_eq!(f.game.get_u16(at::TILE_EDITS + 2), 0xff07);
        assert_eq!(f.game.get_u16(at::TILE_EDITS + 4), 0x3581);
        assert_eq!(f.game.get_u16(at::TILE_EDITS + 6), 0x3582);
        assert_eq!(f.game.get_u16(at::TILE_EDITS + 68), 0x3591);
        assert_eq!(f.game.get_u16(at::TILE_EDITS + 70), 0x3592);
    }

    #[test]
    fn file_select_screen_contains_exact_static_and_generated_tail() {
        let mut b = crate::new_memory();
        let mut r = Game::new(&mut b);
        let mut s = [0; SAVE_FILE_SIZE];
        let mut rt = TestRuntime::default();
        let mut f = FileSelect {
            game: &mut r,
            save_file: &mut s,
            runtime: &mut rt,
        };
        f.build_file_select_screen();
        let static_offset = at::TILE_EDITS + 2052;
        assert_eq!(&f.game.bytes_at(static_offset, 4), &[0x10, 0x42, 0, 0x27]);
        let tail = static_offset + 224;
        assert_eq!(f.game.get_u16(tail), 0x0311);
        assert_eq!(f.game.get_u16(tail + 2), 0x3240);
        assert_eq!(f.game.get_u16(tail + 4), 0x347f);
        assert_eq!(f.game.get_u8(tail + 18 * 6), 0xff);
        assert_eq!(f.game.get_u8(at::SUBMODULE_INDEX), 1);
        assert_eq!(f.game.get_u8(at::PENDING_MAP_STRIPES), 1);
    }

    #[test]
    fn name_and_picker_stripes_are_materialized_locally() {
        let mut b = crate::new_memory();
        let mut r = Game::new(&mut b);
        let mut s = [0; SAVE_FILE_SIZE];
        let mut rt = TestRuntime::default();
        let mut f = FileSelect {
            game: &mut r,
            save_file: &mut s,
            runtime: &mut rt,
        };
        f.trigger_name_stripes();
        assert_eq!(&f.game.bytes_at(at::TILE_EDITS, 4), &[0x61, 0x29, 0, 0x25]);
        assert_eq!(f.game.get_u8(at::TILE_EDITS + 252), 0xff);

        f.game.set_u16(at::SELECTFILE_ARR1, 1);
        f.game.set_u8(at::SEQUENCE_COUNTER, 0);
        f.choose_copy_source();
        assert_eq!(&f.game.bytes_at(at::TILE_EDITS, 4), &[0x61, 0x04, 0, 0x15]);
        assert_eq!(f.game.get_u8(at::TILE_EDITS + 172), 0xff);
    }

    #[test]
    fn finishing_name_sets_signature_init_and_checksum() {
        let mut b = crate::new_memory();
        let mut r = Game::new(&mut b);
        let mut s = [0; SAVE_FILE_SIZE];
        let mut rt = TestRuntime::default();
        r.set_u8(at::SEQUENCE_COUNTER, 2);
        write_u16(&mut s, 2 * SAVE_SIZE + SAVE_FILE_NAME, 6);
        let mut f = FileSelect {
            game: &mut r,
            save_file: &mut s,
            runtime: &mut rt,
        };
        assert!(f.finish_name());
        let save = &f.save_file[2 * SAVE_SIZE..3 * SAVE_SIZE];
        assert_eq!(read_u16(save, SAVE_FILE_VALID), 0x55aa);
        assert_eq!(read_u16(save, SAVE_FILE_DIED_COUNTER), 0xffff);
        assert_eq!(read_u16(f.save_file, SAVE_FILE_VAR1), 6);
        assert!(check_checksum(save));
        assert_eq!(f.runtime.persisted, 1);
    }
}
