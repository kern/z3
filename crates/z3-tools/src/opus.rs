//! The encoder of libopus.

use std::ffi::{c_int, c_void};
use std::ptr::NonNull;

use crate::Result;
use crate::resample::CHANNELS;

#[expect(unsafe_code, reason = "libopus is a C library")]
mod native {
    use super::{c_int, c_void};

    unsafe extern "C" {
        pub fn opus_encoder_create(
            rate: c_int,
            channels: c_int,
            use_for: c_int,
            error: *mut c_int,
        ) -> *mut c_void;
        pub fn opus_encoder_destroy(encoder: *mut c_void);
        pub fn opus_encode_float(
            encoder: *mut c_void,
            waves: *const f32,
            count: c_int,
            data: *mut u8,
            size: c_int,
        ) -> c_int;
        pub fn opus_encoder_ctl(encoder: *mut c_void, request: c_int, ...) -> c_int;
    }
}

/// How many waves are packed together.
pub const FRAME: usize = 960;
const RATE: c_int = 48000;
const BITS_PER_SECOND: c_int = 128_000;

/// Numbers that libopus has for what can be set and asked.
mod request {
    use super::c_int;

    pub const MUSIC: c_int = 2049;
    pub const SET_BITRATE: c_int = 4002;
    pub const SET_VARIABLE: c_int = 4006;
    pub const SET_COMPLEXITY: c_int = 4010;
    pub const GET_LOOKAHEAD: c_int = 4027;
    /// This one is not public.
    pub const FORCE_MODE: c_int = 11002;
    /// The mode for music, which is the only one that the game can play.
    pub const CELT: c_int = 1002;
}

#[derive(Debug)]
pub struct Encoder {
    own: NonNull<c_void>,
    /// How many waves come out before the first that went in.
    pub lookahead: usize,
}

fn check(result: c_int) -> Result<usize> {
    usize::try_from(result).map_err(|_| format!("libopus fails with {result}"))
}

#[expect(unsafe_code, reason = "libopus is a C library")]
impl Encoder {
    pub fn new() -> Result<Self> {
        const BEST: c_int = 10;
        let mut error = 0;
        // SAFETY: `error` is there for the whole call.
        let own = unsafe {
            native::opus_encoder_create(RATE, CHANNELS as c_int, request::MUSIC, &raw mut error)
        };
        check(error)?;
        let own = NonNull::new(own).ok_or("libopus has no encoder")?;
        let mut encoder = Self { own, lookahead: 0 };
        for (request, value) in [
            (request::SET_VARIABLE, 1),
            (request::SET_COMPLEXITY, BEST),
            (request::SET_BITRATE, BITS_PER_SECOND),
            (request::FORCE_MODE, request::CELT),
        ] {
            // SAFETY: the encoder is open, and each of these takes one number.
            check(unsafe { native::opus_encoder_ctl(own.as_ptr(), request, value) })?;
        }
        let mut lookahead: c_int = 0;
        // SAFETY: the encoder is open, and this writes one number.
        check(unsafe {
            native::opus_encoder_ctl(own.as_ptr(), request::GET_LOOKAHEAD, &raw mut lookahead)
        })?;
        encoder.lookahead = check(lookahead)?;
        Ok(encoder)
    }

    pub fn encode(&mut self, waves: &[[f32; CHANNELS]; FRAME]) -> Result<Vec<u8>> {
        /// More than any frame needs.
        const SIZE: usize = size_of::<[[f32; CHANNELS]; FRAME]>();
        let mut data = vec![0; SIZE];
        // SAFETY: the encoder is open, `waves` has `FRAME` waves of all channels and
        // `data` has `SIZE` bytes.
        let size = unsafe {
            native::opus_encode_float(
                self.own.as_ptr(),
                waves.as_ptr().cast(),
                FRAME as c_int,
                data.as_mut_ptr(),
                SIZE as c_int,
            )
        };
        data.truncate(check(size)?);
        Ok(data)
    }
}

#[expect(unsafe_code, reason = "libopus is a C library")]
impl Drop for Encoder {
    fn drop(&mut self) {
        // SAFETY: the encoder was made by libopus, and is not used after this.
        unsafe { native::opus_encoder_destroy(self.own.as_ptr()) };
    }
}
