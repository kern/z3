//! How C reads settings and patches.

/// C's `NextDelim`, represented without writing NUL bytes into the input.
pub fn next_delim<'a>(input: &mut Option<&'a str>, separator: char) -> Option<&'a str> {
    let text = input.take()?;
    let text = text.trim_start_matches([' ', '\t']);
    if let Some(offset) = text.find(separator) {
        let after = offset + separator.len_utf8();
        *input = Some(&text[after..]);
        Some(&text[..offset])
    } else {
        *input = None;
        Some(text)
    }
}

/// C's line parser: `#` starts a comment and only space, tab, and carriage
/// return count as removable whitespace.
pub fn next_line_strip_comments<'a>(input: &mut Option<&'a str>) -> Option<&'a str> {
    let text = input.take()?;
    let (line, remainder) = match text.find('\n') {
        Some(offset) => (&text[..offset], Some(&text[offset + 1..])),
        None => (text, None),
    };
    *input = remainder;
    let line = line.split_once('#').map_or(line, |(before, _)| before);
    Some(
        line.trim_end_matches(['\r', ' ', '\t'])
            .trim_start_matches([' ', '\t']),
    )
}

/// Returns the next space-separated token, honoring the C helper's simple
/// double-quote convention, and advances `input` to the remaining text.
pub fn next_possibly_quoted_string<'a>(input: &mut &'a str) -> &'a str {
    let text = input.trim_start_matches([' ', '\t']);
    let (token, remainder) = if let Some(quoted) = text.strip_prefix('"') {
        match quoted.find('"') {
            Some(offset) => (&quoted[..offset], &quoted[offset + 1..]),
            None => (quoted, ""),
        }
    } else {
        match text.find([' ', '\t']) {
            Some(offset) => (&text[..offset], &text[offset + 1..]),
            None => (text, ""),
        }
    };
    *input = remainder.trim_start_matches([' ', '\t']);
    token
}

#[must_use]
pub fn replace_filename_with_new_path(old_path: &str, new_path: &str) -> String {
    match old_path.rfind(['/', '\\']) {
        Some(offset) => format!("{}{}", &old_path[..=offset], new_path),
        None => new_path.to_owned(),
    }
}

#[must_use]
pub fn split_key_value(text: &str) -> Option<(&str, &str)> {
    let (key, value) = text.split_once('=')?;
    Some((
        key.trim_end_matches([' ', '\t']),
        value.trim_start_matches([' ', '\t']),
    ))
}

fn read_u32_le(bytes: &[u8], offset: usize) -> Option<u32> {
    Some(u32::from_le_bytes(
        bytes.get(offset..offset + 4)?.try_into().ok()?,
    ))
}

fn bps_decode_int(input: &[u8], cursor: &mut usize, end: usize) -> Option<u64> {
    let mut data = 0_u64;
    let mut shift = 1_u64;
    loop {
        if *cursor >= end {
            return None;
        }
        let value = input[*cursor];
        *cursor += 1;
        data = data.checked_add(u64::from(value & 0x7f).checked_mul(shift)?)?;
        if value & 0x80 != 0 {
            return Some(data);
        }
        shift = shift.checked_shl(7)?;
        data = data.checked_add(shift)?;
    }
}

const CRC32_POLYNOMIAL: u32 = 0xedb8_8320;

fn crc32(data: &[u8]) -> u32 {
    let mut crc = u32::MAX;
    for &byte in data {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ ((crc & 1).wrapping_mul(CRC32_POLYNOMIAL));
        }
    }
    crc ^ u32::MAX
}

/// Applies a BPS patch with the same four command modes as the C reference.
/// Invalid patches return `None` instead of invoking C undefined behavior.
#[must_use]
pub fn apply_bps(source: &[u8], patch: &[u8]) -> Option<Vec<u8>> {
    if patch.len() < 16 || patch.get(..4)? != b"BPS1" {
        return None;
    }
    let commands_end = patch.len() - 12;
    if crc32(source) != read_u32_le(patch, commands_end)?
        || crc32(&patch[..patch.len() - 4]) != read_u32_le(patch, commands_end + 8)?
    {
        return None;
    }

    let mut cursor = 4;
    let source_size = usize::try_from(bps_decode_int(patch, &mut cursor, commands_end)?).ok()?;
    let target_size = usize::try_from(bps_decode_int(patch, &mut cursor, commands_end)?).ok()?;
    let _metadata_size = bps_decode_int(patch, &mut cursor, commands_end)?;
    if source_size != source.len() {
        return None;
    }

    let mut output = Vec::with_capacity(target_size);
    let mut source_relative = 0_i64;
    let mut target_relative = 0_i64;

    while cursor < commands_end {
        let command = bps_decode_int(patch, &mut cursor, commands_end)?;
        let length = usize::try_from((command >> 2).checked_add(1)?).ok()?;
        match command & 3 {
            0 => {
                let start = output.len();
                let end = start.checked_add(length)?;
                output.extend_from_slice(source.get(start..end)?);
            }
            1 => {
                let end = cursor.checked_add(length)?;
                output.extend_from_slice(patch.get(cursor..end)?);
                cursor = end;
            }
            2 => {
                let relative = bps_decode_int(patch, &mut cursor, commands_end)?;
                source_relative = apply_relative_offset(source_relative, relative)?;
                for _ in 0..length {
                    let position = usize::try_from(source_relative).ok()?;
                    output.push(*source.get(position)?);
                    source_relative = source_relative.checked_add(1)?;
                }
            }
            3 => {
                let relative = bps_decode_int(patch, &mut cursor, commands_end)?;
                target_relative = apply_relative_offset(target_relative, relative)?;
                for _ in 0..length {
                    let position = usize::try_from(target_relative).ok()?;
                    // Copying one byte at a time deliberately permits overlap.
                    output.push(*output.get(position)?);
                    target_relative = target_relative.checked_add(1)?;
                }
            }
            _ => unreachable!(),
        }
        if output.len() > target_size {
            return None;
        }
    }

    if output.len() != target_size || crc32(&output) != read_u32_le(patch, commands_end + 4)? {
        return None;
    }
    Some(output)
}

fn apply_relative_offset(current: i64, encoded: u64) -> Option<i64> {
    let magnitude = i64::try_from(encoded >> 1).ok()?;
    if encoded & 1 != 0 {
        current.checked_sub(magnitude)
    } else {
        current.checked_add(magnitude)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parsers_match_c_whitespace_and_comment_rules() {
        let mut fields = Some("\t alpha , beta");
        assert_eq!(next_delim(&mut fields, ','), Some("alpha "));
        assert_eq!(next_delim(&mut fields, ','), Some("beta"));
        assert_eq!(fields, None);

        let mut lines = Some(" \tvalue  # comment\r\nnext\r\n");
        assert_eq!(next_line_strip_comments(&mut lines), Some("value"));
        assert_eq!(next_line_strip_comments(&mut lines), Some("next"));
        assert_eq!(next_line_strip_comments(&mut lines), Some(""));
        assert_eq!(next_line_strip_comments(&mut lines), None);

        let mut words = " \t\"two words\"  tail";
        assert_eq!(next_possibly_quoted_string(&mut words), "two words");
        assert_eq!(words, "tail");
        assert_eq!(next_possibly_quoted_string(&mut words), "tail");
        assert_eq!(words, "");
    }

    #[test]
    fn string_and_path_helpers_match_reference() {
        assert_eq!(split_key_value("key \t=  value"), Some(("key", "value")));
        assert_eq!(
            replace_filename_with_new_path("a/b/file.ini", "new.dat"),
            "a/b/new.dat"
        );
        assert_eq!(
            replace_filename_with_new_path("file.ini", "new.dat"),
            "new.dat"
        );
    }

    fn encode_bps_int(mut value: u64, output: &mut Vec<u8>) {
        loop {
            let byte = (value & 0x7f) as u8;
            value >>= 7;
            if value == 0 {
                output.push(byte | 0x80);
                return;
            }
            output.push(byte);
            value -= 1;
        }
    }

    fn finish_patch(mut patch: Vec<u8>, source: &[u8], target: &[u8]) -> Vec<u8> {
        patch.extend_from_slice(&crc32(source).to_le_bytes());
        patch.extend_from_slice(&crc32(target).to_le_bytes());
        let patch_crc = crc32(&patch);
        patch.extend_from_slice(&patch_crc.to_le_bytes());
        patch
    }

    #[test]
    fn bps_source_read_and_target_read_match_expected_bytes() {
        let source = b"abc";

        let mut source_read = b"BPS1".to_vec();
        encode_bps_int(3, &mut source_read);
        encode_bps_int(3, &mut source_read);
        encode_bps_int(0, &mut source_read);
        encode_bps_int(8, &mut source_read); // length 3, mode 0
        let source_read = finish_patch(source_read, source, source);
        assert_eq!(apply_bps(source, &source_read).unwrap(), source);

        let mut target_read = b"BPS1".to_vec();
        encode_bps_int(3, &mut target_read);
        encode_bps_int(3, &mut target_read);
        encode_bps_int(0, &mut target_read);
        encode_bps_int(9, &mut target_read); // length 3, mode 1
        target_read.extend_from_slice(b"xyz");
        let target_read = finish_patch(target_read, source, b"xyz");
        assert_eq!(apply_bps(source, &target_read).unwrap(), b"xyz");
    }

    #[test]
    fn crc32_matches_standard_vector_and_bad_patch_is_rejected() {
        assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
        assert!(apply_bps(b"abc", b"not a patch").is_none());
    }
}
