//! Everything that is said.

z3_kit::words! {
    GREETING = "This world has no end, and nobody has seen it before you. Go and look!";
    NORTH = "To the north there is a way down that nobody has come back from.";
    NORTHEAST = "To the northeast there is a way down. Take a light!";
    EAST = "To the east there is a way down into the dark.";
    SOUTHEAST = "To the southeast there is a way down. I would not go.";
    SOUTH = "To the south there is a way down that nobody has come back from.";
    SOUTHWEST = "To the southwest there is a way down. Take a light!";
    WEST = "To the west there is a way down into the dark.";
    NORTHWEST = "To the northwest there is a way down. I would not go.";
    TREES = "Hit a tree with your sword until it falls. With wood and stone you can make an axe!";
    SATCHEL = "Press Start to open your satchel. You can make tools there, and walls, and bridges.";
    NIGHT = "When it gets dark, others come out. They do not come near torches, so light some!";
    BEDS = "Build a bed and sleep in it until the morning. That is where you will wake up when you faint.";
    KING = "In the deepest keeps, two thousand steps from here, sits the Hollow King. Nobody has beaten him.";
    BED = "A good bed! If you faint out here, you will wake up beside it. Come back when it gets dark.";
    MORNING = "You slept until the morning, and feel as good as new.";
    WON = "The Hollow King has fallen, and his night is over! But this world still has no end. Go and look!";
    SHOP = "Stand before my goods and press the talk button. Coins first, please!";
    POOR = "You do not have enough coins for that.";
    FULL = "You cannot carry another one of those.";
    FAR = "The farther from home, the worse what lives below. And the better what it guards!";
    RUINS = "Who lived in the ruins? Nobody knows. But they left chests behind.";
    BUSHES = "Cut the bushes! There are coins in some, and hearts in others.";
    SIGNS = "Read the signs! They always point to somewhere that you have not been.";
    HOODED = "Cracked walls fall to a heavy blow. Old places hide more than you think.";
    SUN_BOW = "The Sun Bow! Its bolts burn foes and grass, and light cold braziers.";
    FROST_STAR = "The Frost Star! It turns foes and water to ice. Walk where you could not.";
    QUAKE_HAMMER = "The Quake Hammer! Its blow shakes all around and breaks cracked walls.";
    GALE_DISC = "The Gale Disc! It flies out and comes back, and brings what it finds.";
    SHARPER = "You have one of these. Its edge makes your sword sharper instead!";
    SHARPENED = "You put a new edge on your sword. It is sharper than before!";
    GOT_KEY = "A small key! It opens one locked door in here.";
    GOT_GREAT_KEY = "The great key! It opens the way to the ruler of this place.";
    GOT_MAP = "A map of this place! Press Select to unfold it, and again to put it away.";
    GOT_HEART = "A heart vessel! You can take one more heart of hurt from now on.";
    GOT_COINS = "Coins! There is a shop in every village.";
    GOT_POTION = "A red potion! Press L to drink it. It fills up all of your hearts.";
}

/// From the north on clockwise.
pub const WAYS: [u16; 8] = [
    NORTH, NORTHEAST, EAST, SOUTHEAST, SOUTH, SOUTHWEST, WEST, NORTHWEST,
];

pub const GOSSIP: [u16; 9] = [TREES, FAR, NIGHT, SATCHEL, KING, RUINS, BEDS, BUSHES, SIGNS];
