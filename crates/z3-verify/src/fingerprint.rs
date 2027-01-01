//! Fingerprints of what C computes, the same function as in
//! `c/oracle/replay_fingerprints.c`.

const LANES: usize = 8;
const BLOCK: usize = LANES * 8;

/// Every step of a lane can be undone, so a difference in one place always
/// changes the result of its lane.
#[must_use]
pub fn fingerprint(data: &[u8]) -> u64 {
    let mut lanes: [u64; LANES] =
        std::array::from_fn(|lane| (lane as u64 + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15));
    let mut take = |block: &[u8; BLOCK]| {
        for (lane, word) in lanes.iter_mut().zip(block.as_chunks::<8>().0) {
            let mixed = (*lane ^ u64::from_le_bytes(*word)).wrapping_mul(0xff51_afd7_ed55_8ccd);
            *lane = mixed.rotate_left(29);
        }
    };
    let (blocks, rest) = data.as_chunks::<BLOCK>();
    blocks.iter().for_each(&mut take);
    if !rest.is_empty() {
        let mut last = [0; BLOCK];
        last[..rest.len()].copy_from_slice(rest);
        take(&last);
    }
    let all = lanes.iter().fold(data.len() as u64, |all, lane| {
        (all ^ lane)
            .wrapping_mul(0xc4ce_b9fe_1a85_ec53)
            .rotate_left(31)
    });
    all ^ all >> 32
}

/// One fingerprint of several.
#[must_use]
pub fn together(parts: &[u64]) -> u64 {
    let bytes: Vec<u8> = parts.iter().flat_map(|part| part.to_le_bytes()).collect();
    fingerprint(&bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_changed_byte_changes_it() {
        let data: Vec<u8> = (0..200u32).map(|i| (i * 7) as u8).collect();
        let whole = fingerprint(&data);
        for place in 0..data.len() {
            for bit in 0..8 {
                let mut other = data.clone();
                other[place] ^= 1 << bit;
                assert_ne!(fingerprint(&other), whole);
            }
        }
        assert_ne!(fingerprint(&data[..199]), whole);
        assert_ne!(fingerprint(&[0; 3]), fingerprint(&[0; 4]));
    }
}
