//! What the hero gathers, makes and builds.

use z3_kit::blocks::{Block, Grain};
use z3_kit::crafts::{Amount, Crafts, Makes, Material, Recipe, Source, Yield};
use z3_kit::dungeon::Treasure;
use z3_kit::wilds::{Build, Shape};

use super::{cast, words};

const WOOD: usize = 0;
const STONE: usize = 1;
const FIBER: usize = 2;
const ORE: usize = 3;
const CRYSTAL: usize = 4;
const MUSHROOM: usize = 5;

const fn material(name: &'static str, picture: &'static str) -> Material {
    Material { name, picture }
}

const AXE: u8 = 0;
const PICK: u8 = 1;

const fn gives(material: usize, least: i64, most: i64) -> Yield {
    Yield {
        material,
        count: [least, most],
        often: 100,
    }
}

const fn sometimes(material: usize, often: i64) -> Yield {
    Yield {
        often,
        ..gives(material, 1, 1)
    }
}

/// Something that the sword is enough for, if slowly.
const fn soft(
    of: &'static [&'static str],
    gives: &'static [Yield],
    by_hand: i64,
    with: (u8, i64),
) -> Source {
    Source {
        of,
        gives,
        by_hand: Some(by_hand),
        with: Some(with),
    }
}

const fn recipe(
    name: &'static str,
    picture: &'static str,
    costs: &'static [Amount],
    makes: Makes,
) -> Recipe {
    Recipe {
        name,
        picture,
        costs,
        makes,
    }
}

const fn built(name: &'static str, costs: &'static [Amount], build: usize) -> Recipe {
    recipe(name, "", costs, Makes::Build(build))
}

const PLANKS: Block = Block {
    name: "planks",
    top: [182, 132, 80],
    front: [140, 94, 54],
    grain: Grain::Boards,
};
const MASONRY: Block = Block {
    name: "masonry",
    top: [170, 168, 182],
    front: [126, 122, 142],
    grain: Grain::Bricks,
};

pub const BUILDS: [Build; 6] = [
    Build {
        block: PLANKS,
        shape: Shape::Wall,
    },
    Build {
        block: MASONRY,
        shape: Shape::Wall,
    },
    Build {
        block: Block {
            name: "plank door",
            ..PLANKS
        },
        shape: Shape::Door,
    },
    Build {
        block: Block {
            name: "plank floor",
            ..PLANKS
        },
        shape: Shape::Floor,
    },
    Build {
        block: Block {
            name: "stone floor",
            ..MASONRY
        },
        shape: Shape::Floor,
    },
    Build {
        block: Block {
            name: "plank bridge",
            ..PLANKS
        },
        shape: Shape::Bridge,
    },
];

/// Everything that can be gathered, made and built.
pub static CRAFTS: Crafts = Crafts {
    materials: &[
        material("Wood", "log"),
        material("Stone", "pebbles"),
        material("Fiber", "fiber"),
        material("Ore", "ore"),
        material("Crystal", "ice-shard"),
        material("Mushroom", "mushroom"),
    ],
    sources: &[
        soft(&["big-tree"], &[gives(WOOD, 5, 8)], 8, (AXE, 3)),
        soft(
            &["round-tree", "pine", "snowy-pine", "dead-tree"],
            &[gives(WOOD, 3, 5)],
            5,
            (AXE, 2),
        ),
        soft(&["rock"], &[gives(STONE, 1, 2)], 2, (PICK, 1)),
        soft(&["stone"], &[gives(STONE, 4, 6)], 7, (PICK, 3)),
        Source {
            by_hand: None,
            ..soft(
                &["boulder", "crag"],
                &[gives(STONE, 1, 3), sometimes(ORE, 22)],
                0,
                (PICK, 2),
            )
        },
        soft(
            &["cactus", "small-cactus", "reeds", "bush"],
            &[gives(FIBER, 1, 2)],
            1,
            (AXE, 1),
        ),
        soft(&["ice-shard"], &[gives(CRYSTAL, 1, 2)], 3, (PICK, 1)),
        soft(&["mushroom"], &[gives(MUSHROOM, 1, 1)], 1, (AXE, 1)),
    ],
    recipes: &[
        recipe("Axe", "axe", &[(WOOD, 3), (STONE, 2)], Makes::Tool(AXE)),
        recipe("Pick", "pick", &[(WOOD, 4), (STONE, 4)], Makes::Tool(PICK)),
        built("Plank wall", &[(WOOD, 1)], 0),
        built("Stone wall", &[(STONE, 1)], 1),
        built("Door", &[(WOOD, 2)], 2),
        built("Plank floor", &[(WOOD, 1)], 3),
        built("Stone floor", &[(STONE, 1)], 4),
        built("Bridge", &[(WOOD, 1)], 5),
        recipe(
            "Potion",
            "potion-1",
            &[(MUSHROOM, 2), (FIBER, 2)],
            Makes::Treasure(Treasure::Potion),
        ),
        recipe(
            "Sharper sword",
            "ore",
            &[(ORE, 5), (CRYSTAL, 2)],
            Makes::Edge(cast::MOST_EDGE),
        ),
    ],
    give: cast::give,
    sharper: words::SHARPENED,
    first: cast::CRAFTS,
};

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::endless::NATURE;

    /// Everything that is gathered is of use, and everything that is needed can
    /// be gathered with what the hero has by then.
    #[test]
    fn materials_come_from_somewhere_and_are_good_for_something() {
        let biomes = NATURE.biomes.iter();
        let on_land: BTreeSet<&str> = biomes
            .flat_map(|biome| {
                let plants = biome.plants.iter().map(|plant| plant.name);
                let large = biome.landmarks.iter().map(|one| one.name);
                plants.chain(large).chain(biome.crags.map(|crag| crag.name))
            })
            .chain(NATURE.landmarks.iter().map(|one| one.name))
            .collect();
        for source in CRAFTS.sources {
            for name in source.of {
                assert!(on_land.contains(name), "there is no {name}");
            }
        }
        for material in 0..CRAFTS.materials.len() {
            let mut gives = CRAFTS.sources.iter().flat_map(|source| source.gives);
            assert!(gives.any(|one| one.material == material));
            let mut costs = CRAFTS.recipes.iter().flat_map(|recipe| recipe.costs);
            assert!(costs.any(|cost| cost.0 == material));
        }
        // The first tools need nothing that is too hard for a sword.
        for recipe in CRAFTS.recipes {
            if matches!(recipe.makes, Makes::Tool(_)) {
                for (material, _) in recipe.costs {
                    let mut soft = CRAFTS.sources.iter();
                    assert!(soft.any(|source| source.by_hand.is_some()
                        && source.gives.iter().any(|one| one.material == *material)));
                }
            }
        }
    }

    #[test]
    fn every_build_has_a_recipe() {
        for build in 0..BUILDS.len() {
            let mut all = CRAFTS.recipes.iter();
            assert!(all.any(|recipe| matches!(recipe.makes, Makes::Build(own) if own == build)));
        }
    }
}
