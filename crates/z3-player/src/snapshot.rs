//! A running quest as a file, to go on from exactly there later.
//!
//! The state, what is shown and what is heard are in it. The saved games are
//! not, so that an old snapshot never takes away a newer one.

use z3_engine::drawing::canvas::Canvas;
use z3_engine::drawing::screen::{CelList, LayerMap, PICTURE_WORDS, View};
use z3_synth::Synth;

use crate::lines::{LineState, Lines};
use crate::player::Player;
use crate::sound::Notes;

/// The last byte is the version of what follows.
const MARK: &[u8; 8] = b"Z3SNAP\0\x01";

/// Parts, each after its length.
struct Parts<'a>(&'a [u8]);

impl<'a> Parts<'a> {
    fn next(&mut self) -> Option<&'a [u8]> {
        let (length, rest) = self.0.split_first_chunk()?;
        let length = u32::from_le_bytes(*length) as usize;
        let (part, rest) = rest.split_at_checked(length)?;
        self.0 = rest;
        Some(part)
    }
}

fn add(bytes: &mut Vec<u8>, part: &[u8]) {
    bytes.extend((part.len() as u32).to_le_bytes());
    bytes.extend(part);
}

fn words_of(picture: &(Canvas, Lines, LineState)) -> Vec<u16> {
    let (canvas, lines, lines_state) = picture;
    let view = &canvas.view;
    let pairs = |pairs: &[(u16, u16)]| pairs.iter().flat_map(|&(a, b)| [a, b]).collect::<Vec<_>>();
    let mut words = canvas.pictures.to_vec();
    words.extend(canvas.colors);
    for map in canvas.maps {
        words.extend([map.start as u16, u16::from(map.large)]);
    }
    let [a, b, c] = view.windows;
    let [red, green, blue] = view.tints;
    let bytes = [
        [
            a,
            b,
            c,
            view.blend_control,
            view.blend_mode,
            red,
            green,
            blue,
        ],
        [
            view.visible,
            view.blended,
            view.windowed_visible,
            view.windowed_blended,
            view.brightness,
            view.mosaic,
            u8::from(view.flat_map.is_some()),
            0,
        ],
    ];
    words.extend(bytes.as_flattened().iter().map(|&byte| u16::from(byte)));
    words.extend(pairs(&view.scroll));
    words.extend(pairs(&[view.flat_map.unwrap_or_default()]));
    words.extend(lines.numbers());
    words.extend(pairs(&lines_state.scroll));
    words.extend(pairs(
        &lines_state.windows.map(|(a, b)| (a.into(), b.into())),
    ));
    words.extend([lines_state.scale.0, lines_state.scale.1].map(i16::cast_unsigned));
    words.extend(canvas.cels.iter().flatten());
    words
}

fn picture_of(words: &[u16]) -> Option<(Canvas, Lines, LineState)> {
    struct Words<'a>(&'a [u16]);
    impl Words<'_> {
        fn take<const N: usize>(&mut self) -> Option<[u16; N]> {
            let (words, rest) = self.0.split_first_chunk()?;
            self.0 = rest;
            Some(*words)
        }
        fn pairs<const N: usize>(&mut self) -> Option<[(u16, u16); N]> {
            let (pairs, rest) = self.0.split_at_checked(N * 2)?;
            self.0 = rest;
            let pairs = pairs.as_chunks().0;
            Some(std::array::from_fn(|index| {
                let [a, b] = pairs[index];
                (a, b)
            }))
        }
    }
    let (pictures, rest) = words.split_at_checked(PICTURE_WORDS)?;
    let mut canvas = Canvas::default();
    canvas.pictures.copy_from_slice(pictures);
    let mut words = Words(rest);
    canvas.colors = words.take()?;
    canvas.maps = words.pairs()?.map(|(start, large)| LayerMap {
        start: start.into(),
        large: large != 0,
    });
    let bytes = words.take::<16>()?.map(|word| word as u8);
    let scroll = words.pairs()?;
    let [flat_map] = words.pairs()?;
    canvas.view = View {
        windows: [bytes[0], bytes[1], bytes[2]],
        blend_control: bytes[3],
        blend_mode: bytes[4],
        tints: [bytes[5], bytes[6], bytes[7]],
        visible: bytes[8],
        blended: bytes[9],
        windowed_visible: bytes[10],
        windowed_blended: bytes[11],
        brightness: bytes[12],
        mosaic: bytes[13],
        flat_map: (bytes[14] != 0).then_some(flat_map),
        scroll,
    };
    let lines = Lines::from_numbers(words.take()?);
    let lines_state = LineState {
        scroll: words.pairs()?,
        windows: words.pairs()?.map(|(a, b)| (a as u8, b as u8)),
        scale: words.take()?.map(u16::cast_signed).into(),
    };
    let (cels, []) = words.0.as_chunks::<{ size_of::<CelList>() / 2 }>() else {
        return None;
    };
    canvas.cels = cels.to_vec();
    Some((canvas, lines, lines_state))
}

impl Player {
    /// The quest as it is now. None if it has something that a file cannot
    /// hold; a clone of the player always does.
    #[must_use]
    pub fn snapshot(&self) -> Option<Vec<u8>> {
        let notes = self.mixer.notes.as_ref()?;
        let painter = &self.painter;
        let picture = (self.canvas.clone(), painter.lines, painter.state);
        let words = words_of(&picture);
        let is_whole = self.canvas.spots.is_empty() && self.mixer.plays_only_notes();
        if !is_whole || picture_of(&words)? != picture {
            return None;
        }
        let mut bytes = MARK.to_vec();
        add(
            &mut bytes,
            self.state.active_quest().rules().name().as_bytes(),
        );
        add(&mut bytes, &self.state.snapshot()?);
        let words = words.iter().flat_map(|word| word.to_le_bytes());
        add(&mut bytes, &words.collect::<Vec<_>>());
        add(&mut bytes, &notes.synth.snapshot());
        let (number, position, [loudness, wanted]) = self.mixer.progress();
        let mut song = vec![number];
        song.extend(position.to_le_bytes());
        song.extend(
            [loudness, wanted]
                .iter()
                .flat_map(|part| part.to_le_bytes()),
        );
        add(&mut bytes, &song);
        Some(bytes)
    }

    /// Goes on from a snapshot of the same quest. Returns whether it was one;
    /// if not, nothing changes.
    pub fn restore(&mut self, bytes: &[u8]) -> bool {
        self.try_restore(bytes).is_some()
    }

    fn try_restore(&mut self, bytes: &[u8]) -> Option<()> {
        let mut parts = Parts(bytes.strip_prefix(MARK)?);
        let name = self.state.active_quest().rules().name();
        if parts.next()? != name.as_bytes() {
            return None;
        }
        let state = parts.next()?;
        let words = parts.next()?.as_chunks().0;
        let words: Vec<_> = words.iter().map(|&word| u16::from_le_bytes(word)).collect();
        let (canvas, lines, lines_state) = picture_of(&words)?;
        let synth = Synth::from_snapshot(parts.next()?)?;
        let &[number, ref song @ ..] = parts.next()? else {
            return None;
        };
        let (position, loudness) = song.split_first_chunk()?;
        let (&[loudness, wanted], []) = loudness.as_chunks() else {
            return None;
        };
        let progress = (
            number,
            f64::from_le_bytes(*position),
            [loudness, wanted].map(f32::from_le_bytes),
        );
        if !self.state.restore(state) {
            return None;
        }
        self.canvas = canvas;
        (self.painter.lines, self.painter.state) = (lines, lines_state);
        self.mixer.notes = Some(Notes::new(synth));
        self.mixer.go_on(progress);
        Some(())
    }
}
