//! How the C version lays out the sample mixer when it saves it.

use crate::dsp::Dsp;

pub const DSP_SAVE_BLOCK_LEN: usize = 3_024;

/// A saved mixer always has the same length.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WrongLength {
    pub expected: usize,
    pub actual: usize,
}

impl std::fmt::Display for WrongLength {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self { expected, actual } = self;
        write!(f, "a saved mixer has {expected} bytes, not {actual}")
    }
}

impl std::error::Error for WrongLength {}

fn bool_byte(value: bool) -> u8 {
    u8::from(value)
}

fn put_i16(bytes: &mut [u8], offset: usize, value: i16) {
    put_u16(bytes, offset, value as u16);
}

fn put_u16(bytes: &mut [u8], offset: usize, value: u16) {
    bytes[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
}

fn get_i16(bytes: &[u8], offset: usize) -> i16 {
    get_u16(bytes, offset) as i16
}

fn get_u16(bytes: &[u8], offset: usize) -> u16 {
    u16::from_le_bytes([bytes[offset], bytes[offset + 1]])
}

impl Dsp {
    pub fn write_save_block(&self, block: &mut [u8]) -> Result<(), WrongLength> {
        if block.len() != DSP_SAVE_BLOCK_LEN {
            return Err(WrongLength {
                expected: DSP_SAVE_BLOCK_LEN,
                actual: block.len(),
            });
        }
        block[..128].copy_from_slice(&self.ram);
        for (index, channel) in self.channels.iter().enumerate() {
            let at = 128 + index * 86;
            put_u16(block, at, channel.pitch);
            put_u16(block, at + 2, channel.pitch_counter);
            block[at + 4] = bool_byte(channel.pitch_modulation);
            for (sample, &value) in channel.decode_buffer.iter().enumerate() {
                put_i16(block, at + 6 + sample * 2, value);
            }
            block[at + 44] = channel.srcn;
            put_u16(block, at + 46, channel.decode_offset);
            block[at + 48] = channel.previous_flags;
            put_i16(block, at + 50, channel.old);
            put_i16(block, at + 52, channel.older);
            block[at + 54] = bool_byte(channel.use_noise);
            for (rate, &value) in channel.adsr_rates.iter().enumerate() {
                put_u16(block, at + 56 + rate * 2, value);
            }
            put_u16(block, at + 64, channel.rate_counter);
            block[at + 66] = channel.adsr_state;
            put_u16(block, at + 68, channel.sustain_level);
            block[at + 70] = bool_byte(channel.use_gain);
            block[at + 71] = channel.gain_mode;
            block[at + 72] = bool_byte(channel.direct_gain);
            put_u16(block, at + 74, channel.gain_value);
            put_u16(block, at + 76, channel.gain);
            block[at + 78] = bool_byte(channel.key_on);
            block[at + 79] = bool_byte(channel.key_off);
            put_i16(block, at + 80, channel.sample_out);
            block[at + 82] = channel.volume_l as u8;
            block[at + 83] = channel.volume_r as u8;
            block[at + 84] = bool_byte(channel.echo_enable);
        }
        put_u16(block, 816, self.dir_page);
        block[818] = bool_byte(self.even_cycle);
        block[819] = bool_byte(self.mute);
        block[820] = bool_byte(self.reset_flag);
        block[821] = self.master_volume_l as u8;
        block[822] = self.master_volume_r as u8;
        put_i16(block, 824, self.noise_sample);
        put_u16(block, 826, self.noise_rate);
        put_u16(block, 828, self.noise_counter);
        block[830] = bool_byte(self.echo_writes);
        block[831] = self.echo_volume_l as u8;
        block[832] = self.echo_volume_r as u8;
        block[833] = self.feedback_volume as u8;
        put_u16(block, 834, self.echo_buffer_address);
        put_u16(block, 836, self.echo_delay);
        put_u16(block, 838, self.echo_remain);
        put_u16(block, 840, self.echo_buffer_index);
        block[842] = self.fir_buffer_index;
        for (index, &value) in self.fir_values.iter().enumerate() {
            block[843 + index] = value as u8;
        }
        for (index, &value) in self.fir_buffer_l.iter().enumerate() {
            put_i16(block, 852 + index * 2, value);
        }
        for (index, &value) in self.fir_buffer_r.iter().enumerate() {
            put_i16(block, 868 + index * 2, value);
        }
        for (index, &value) in self.sample_buffer.iter().enumerate() {
            put_i16(block, 884 + index * 2, value);
        }
        put_u16(block, 3020, self.sample_offset);
        Ok(())
    }

    pub fn read_save_block(&mut self, block: &[u8]) -> Result<(), WrongLength> {
        if block.len() != DSP_SAVE_BLOCK_LEN {
            return Err(WrongLength {
                expected: DSP_SAVE_BLOCK_LEN,
                actual: block.len(),
            });
        }
        self.ram.copy_from_slice(&block[..128]);
        for (index, channel) in self.channels.iter_mut().enumerate() {
            let at = 128 + index * 86;
            channel.pitch = get_u16(block, at);
            channel.pitch_counter = get_u16(block, at + 2);
            channel.pitch_modulation = block[at + 4] != 0;
            for (sample, value) in channel.decode_buffer.iter_mut().enumerate() {
                *value = get_i16(block, at + 6 + sample * 2);
            }
            channel.srcn = block[at + 44];
            channel.decode_offset = get_u16(block, at + 46);
            channel.previous_flags = block[at + 48];
            channel.old = get_i16(block, at + 50);
            channel.older = get_i16(block, at + 52);
            channel.use_noise = block[at + 54] != 0;
            for (rate, value) in channel.adsr_rates.iter_mut().enumerate() {
                *value = get_u16(block, at + 56 + rate * 2);
            }
            channel.rate_counter = get_u16(block, at + 64);
            channel.adsr_state = block[at + 66];
            channel.sustain_level = get_u16(block, at + 68);
            channel.use_gain = block[at + 70] != 0;
            channel.gain_mode = block[at + 71];
            channel.direct_gain = block[at + 72] != 0;
            channel.gain_value = get_u16(block, at + 74);
            channel.gain = get_u16(block, at + 76);
            channel.key_on = block[at + 78] != 0;
            channel.key_off = block[at + 79] != 0;
            channel.sample_out = get_i16(block, at + 80);
            channel.volume_l = block[at + 82] as i8;
            channel.volume_r = block[at + 83] as i8;
            channel.echo_enable = block[at + 84] != 0;
        }
        self.dir_page = get_u16(block, 816);
        self.even_cycle = block[818] != 0;
        self.mute = block[819] != 0;
        self.reset_flag = block[820] != 0;
        self.master_volume_l = block[821] as i8;
        self.master_volume_r = block[822] as i8;
        self.noise_sample = get_i16(block, 824);
        self.noise_rate = get_u16(block, 826);
        self.noise_counter = get_u16(block, 828);
        self.echo_writes = block[830] != 0;
        self.echo_volume_l = block[831] as i8;
        self.echo_volume_r = block[832] as i8;
        self.feedback_volume = block[833] as i8;
        self.echo_buffer_address = get_u16(block, 834);
        self.echo_delay = get_u16(block, 836);
        self.echo_remain = get_u16(block, 838);
        self.echo_buffer_index = get_u16(block, 840);
        self.fir_buffer_index = block[842];
        for (index, value) in self.fir_values.iter_mut().enumerate() {
            *value = block[843 + index] as i8;
        }
        for (index, value) in self.fir_buffer_l.iter_mut().enumerate() {
            *value = get_i16(block, 852 + index * 2);
        }
        for (index, value) in self.fir_buffer_r.iter_mut().enumerate() {
            *value = get_i16(block, 868 + index * 2);
        }
        for (index, value) in self.sample_buffer.iter_mut().enumerate() {
            *value = get_i16(block, 884 + index * 2);
        }
        self.sample_offset = get_u16(block, 3020);
        Ok(())
    }
}
