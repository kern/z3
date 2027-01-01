//! Maps drawn with letters.

use z3_engine::overworld::land::TilePlace;

/// A land as lines of letters, one for each tile.
#[derive(Clone, Copy, Debug)]
pub struct Sketch {
    pub lines: &'static [&'static str],
    /// The letter of everything beyond the edges.
    pub outside: u8,
}

impl Sketch {
    /// How many tiles there are across and down.
    #[must_use]
    pub const fn size(&self) -> (i64, i64) {
        (self.lines[0].len() as i64, self.lines.len() as i64)
    }

    #[must_use]
    pub fn at(&self, (column, row): TilePlace) -> u8 {
        let line = usize::try_from(row)
            .ok()
            .and_then(|row| self.lines.get(row));
        let column = usize::try_from(column).ok();
        let letter = column.and_then(|column| line?.as_bytes().get(column));
        letter.copied().unwrap_or(self.outside)
    }

    /// Every tile, row by row.
    pub fn places(&self) -> impl Iterator<Item = TilePlace> + use<> {
        let (columns, rows) = self.size();
        (0..rows).flat_map(move |row| (0..columns).map(move |column| (column, row)))
    }

    /// Where a letter is, row by row.
    #[must_use]
    pub fn all(&self, letter: u8) -> Vec<TilePlace> {
        self.places()
            .filter(|&place| self.at(place) == letter)
            .collect()
    }
}
