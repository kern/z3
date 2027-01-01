//! Planar conversion kernels over explicit, disjoint source/destination slices.

use crate::fields::Field;
use crate::game_state::GameState;

use super::{convert_3_to_4, expand_3_to_4_high};

/// Write converted little-endian words directly, retaining the public C
/// adapters' short-destination behavior and leaving any suffix untouched.
pub(super) fn convert_words(destination: &mut [u16], source: &[u8], count: usize, high: bool) {
    let source = &source[..count * 24];
    for (index, word) in destination.iter_mut().take(count * 16).enumerate() {
        let tile = index / 16;
        let row = index % 8;
        let input = tile * 24;
        let p0 = source[input + row * 2];
        let p1 = source[input + row * 2 + 1];
        *word = if index % 16 < 8 {
            u16::from_le_bytes([p0, p1])
        } else {
            let p2 = source[input + 16 + row];
            u16::from_le_bytes([p2, if high { p0 | p1 | p2 } else { 0 }])
        };
    }
}

/// C leaves eight reverse-ordered plane OR masks in the scene's working bytes. Compute only
/// that observable result before releasing a source borrow, not a source copy.
pub(super) fn high_plane_scratch(source: &[u8]) -> [u8; 16] {
    let final_tile = &source[63 * 24..63 * 24 + 16];
    let mut scratch = [0; 16];
    for (index, pair) in final_tile.as_chunks::<2>().0.iter().enumerate() {
        scratch[(7 - index) * 2] = pair[0] | pair[1];
    }
    scratch
}

pub(super) fn planar_buffer(
    memory: &mut GameState,
    destination: Field,
    source: Field,
    count: usize,
    high: bool,
) {
    memory.with_buffers(
        (source, count * 24),
        (destination, count * 32),
        |destination, source| convert_3_to_4(destination, source, count, high, false),
    );
}

pub(super) fn expand_pair_in_memory(
    memory: &mut GameState,
    destination: Field,
    source: (Field, usize),
    base: usize,
    count: usize,
) {
    memory.with_buffers(source, (destination, count * 64), |destination, source| {
        expand_pair(destination, source, base, count)
    });
}

pub(super) fn expand_pair(destination: &mut [u8], source: &[u8], base: usize, count: usize) {
    expand_3_to_4_high(destination, source, base, count);
    expand_3_to_4_high(
        &mut destination[count * 32..],
        &source[0x180..],
        base + 0x180,
        count,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::z3_mapping::{OriginalImage, OriginalPlace};

    #[test]
    fn direct_word_conversion_matches_byte_planes_for_every_byte_pattern() {
        for high in [false, true] {
            for seed in 0..=u8::MAX {
                for count in [0, 1, 2, 64, 128] {
                    let source = (0..count * 24)
                        .map(|index| (index as u8).wrapping_mul(37).wrapping_add(seed))
                        .collect::<Vec<_>>();
                    let mut expected = vec![0; count * 32];
                    convert_3_to_4(&mut expected, &source, count, high, true);
                    let mut actual = vec![0xa5a5; count * 16 + 3];
                    convert_words(&mut actual, &source, count, high);
                    assert_eq!(
                        actual[..count * 16],
                        expected
                            .as_chunks::<2>()
                            .0
                            .iter()
                            .map(|bytes| u16::from_le_bytes([bytes[0], bytes[1]]))
                            .collect::<Vec<_>>()
                    );
                    assert_eq!(&actual[count * 16..], &[0xa5a5; 3]);
                }
            }
        }
    }

    #[test]
    fn partial_canvas_destinations_keep_the_legacy_prefix_contract() {
        let source = (0..0x600).map(|index| index as u8).collect::<Vec<_>>();
        for high in [false, true] {
            let mut expected = [0; 0x800];
            convert_3_to_4(&mut expected, &source, 64, high, true);
            let expected = expected
                .as_chunks::<2>()
                .0
                .iter()
                .map(|bytes| u16::from_le_bytes([bytes[0], bytes[1]]))
                .collect::<Vec<_>>();
            for length in [0, 1, 7, 8, 9, 0x3ff, 0x400, 0x403] {
                let mut actual = vec![0xdead; length];
                convert_words(&mut actual, &source, 64, high);
                let written = length.min(0x400);
                assert_eq!(actual[..written], expected[..written]);
                assert!(actual[written..].iter().all(|&word| word == 0xdead));
            }
        }
    }

    #[test]
    fn disjoint_regions_borrow_the_original_allocations_in_either_order() {
        let mut memory = GameState::default();
        for (source, destination) in [
            (0x1_5000..0x1_5010, 0x1_5040..0x1_5060),
            (0x1_5040..0x1_5050, 0x1_5000..0x1_5020),
        ] {
            let (from, to) = (
                Field::original(source.start),
                Field::original(destination.start),
            );
            let expected_source = memory.bytes_at(from, 1).as_ptr();
            let expected_destination = memory.bytes_at(to, 1).as_ptr();
            memory.with_buffers(
                (from, source.len()),
                (to, destination.len()),
                |destination, source| {
                    assert_eq!(source.as_ptr(), expected_source);
                    assert_eq!(destination.as_ptr(), expected_destination);
                },
            );
        }
    }

    #[test]
    fn planar_conversion_preserves_snapshot_behavior_when_regions_overlap() {
        for high in [false, true] {
            for (destination, source) in [
                (0x1_5020, 0x1_5200),
                (0x1_5200, 0x1_5020),
                (0x1_5080, 0x1_5080),
                (0x1_5080, 0x1_5090),
            ] {
                let mut actual =
                    GameState::from_image(&std::array::from_fn(|index| (index % 0x800 * 37) as u8));
                let mut expected = actual.to_image();
                let snapshot = actual.legacy_bytes(source..source + 8 * 24).to_vec();
                convert_3_to_4(
                    &mut expected[destination..destination + 8 * 32],
                    &snapshot,
                    8,
                    high,
                    false,
                );
                planar_buffer(
                    &mut actual,
                    Field::original(destination),
                    Field::original(source),
                    8,
                    high,
                );
                assert_eq!(actual.to_image(), expected);
            }
        }
    }

    #[test]
    fn paired_expansion_preserves_stride_and_a_single_snapshot_across_both_halves() {
        for destination in [0x1_7000, 0x1_5010] {
            let mut actual =
                GameState::from_image(&std::array::from_fn(|index| (index % 0x2400 * 29) as u8));
            let mut expected = actual.to_image();
            let source = actual.legacy_bytes(0x1_5018..0x1_5800).to_vec();
            expand_3_to_4_high(&mut expected[destination..], &source, 0x14018, 8);
            expand_3_to_4_high(
                &mut expected[destination + 8 * 32..],
                &source[0x180..],
                0x14198,
                8,
            );
            expand_pair_in_memory(
                &mut actual,
                Field::original(destination),
                (Field::original(0x1_5018), 0x1800 - 0x1018),
                0x14018,
                8,
            );
            assert_eq!(actual.to_image(), expected);
        }
    }
}
