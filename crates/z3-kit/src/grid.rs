//! Lands whose tiles are all worked out once.

use std::ops::Range;
use std::sync::Arc;

use z3_engine::drawing::artwork::Image;
use z3_engine::overworld::land::{
    Ground, Inhabitant, Land, TILE_SIZE, Tile, TileLook, TilePlace, WidePlace,
};

use crate::terrain::Looks;

#[derive(Debug, Default)]
pub struct Grid {
    pub looks: Looks,
    pub size: (i64, i64),
    pub tiles: Vec<Tile>,
    /// The tile beyond the edges.
    pub outside: Tile,
    /// Tiles that stop walkers but not what flies.
    pub low: Vec<Tile>,
    pub inhabitants: Vec<Inhabitant>,
}

impl Grid {
    pub fn is_inside(&self, (column, row): TilePlace) -> bool {
        (0..self.size.0).contains(&column) && (0..self.size.1).contains(&row)
    }

    /// Adds a tile that stops walkers but not what flies.
    pub fn low(&mut self, image: Arc<Image>) -> Tile {
        let tile = self.looks.still(Ground::Wall, image);
        self.low.push(tile);
        tile
    }

    pub fn stops_shots(&self, tile: Tile) -> bool {
        let solid = matches!(
            self.look(tile).ground,
            Ground::Wall | Ground::Stone | Ground::HeavyStone
        );
        solid && !self.low.contains(&tile)
    }

    pub fn live_at(&mut self, kind: u8, (x, y): WidePlace, returns: bool) {
        self.inhabitants.push(Inhabitant {
            number: self.inhabitants.len() as u64,
            kind,
            place: (x, y),
            returns,
        });
    }
}

impl Land for Grid {
    fn tile(&self, place: TilePlace) -> Tile {
        if !self.is_inside(place) {
            return self.outside;
        }
        self.tiles[(place.1 * self.size.0 + place.0) as usize]
    }
    fn look(&self, tile: Tile) -> &TileLook {
        self.looks.get(tile)
    }
    fn name(&self, tile: Tile) -> Option<u64> {
        self.looks.name(tile)
    }
    fn named(&self, name: u64) -> Option<Tile> {
        self.looks.named(name)
    }
    fn bounds(&self) -> Option<[Range<i64>; 2]> {
        Some([0..self.size.0, 0..self.size.1])
    }
    fn inhabitants(&self, [columns, rows]: [Range<i64>; 2]) -> Vec<Inhabitant> {
        let all = self.inhabitants.iter().copied();
        all.filter(|someone| {
            let (x, y) = someone.place;
            columns.contains(&(x / TILE_SIZE)) && rows.contains(&(y / TILE_SIZE))
        })
        .collect()
    }
}
