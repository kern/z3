//! Raw access to the common store, only for tests with frozen translations.

use crate::fields::Field;
use crate::game::Game;

macro_rules! raw_access {
    ($($read:ident, $write:ident, $kind:ty;)*) => {
        impl Game<'_> {
            $(
                #[must_use]
                #[track_caller]
                pub fn $read(&self, field: Field) -> $kind {
                    <$kind>::from_le_bytes(core::array::from_fn(|i| self.memory().raw_byte(field + i)))
                }

                #[track_caller]
                pub fn $write(&mut self, field: Field, value: $kind) {
                    for (i, byte) in value.to_le_bytes().into_iter().enumerate() {
                        self.bytes_mut().set_raw_byte(field + i, byte);
                    }
                }
            )*
        }
    };
}

raw_access! {
    raw_u8, set_raw_u8, u8;
    raw_i8, set_raw_i8, i8;
    raw_u16, set_raw_u16, u16;
    raw_i16, set_raw_i16, i16;
}
