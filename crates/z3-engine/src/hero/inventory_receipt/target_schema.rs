// Ordered item grants: exactly the original76 rows, including aliases and signed values.
target_fields! {
    Sword => at::LINK_SWORD_TYPE;
    Shield => at::LINK_SHIELD_TYPE;
    FireRod => at::LINK_ITEM_FIRE_ROD;
    IceRod => at::LINK_ITEM_ICE_ROD;
    Hammer => at::LINK_ITEM_HAMMER;
    Hookshot => at::LINK_ITEM_HOOKSHOT;
    Bow => at::LINK_ITEM_BOW;
    Boomerang => at::LINK_ITEM_BOOMERANG;
    FirstBottle => at::LINK_BOTTLE_INFO;
    Bombos => at::LINK_ITEM_BOMBOS_MEDALLION;
    Ether => at::LINK_ITEM_ETHER_MEDALLION;
    Quake => at::LINK_ITEM_QUAKE_MEDALLION;
    Lamp => at::LINK_ITEM_TORCH;
    Flute => at::LINK_ITEM_FLUTE;
    Somaria => at::LINK_ITEM_CANE_SOMARIA;
    HeartPieces => at::LINK_HEART_PIECES;
    Byrna => at::LINK_ITEM_CANE_BYRNA;
    Cape => at::LINK_ITEM_CAPE;
    Mirror => at::LINK_ITEM_MIRROR;
    Gloves => at::LINK_ITEM_GLOVES;
    Book => at::LINK_ITEM_BOOK_OF_MUDORA;
    Flippers => at::LINK_ITEM_FLIPPERS;
    Net => at::LINK_ITEM_BUG_NET;
    Armor => at::LINK_ARMOR;
    Keys => at::LINK_NUM_KEYS;
    Compass => at::LINK_COMPASS;
    MaxHealth => at::LINK_HEALTH_CAPACITY;
    BombRefill => at::LINK_BOMB_FILLER;
    Health => at::LINK_HEALTH_CURRENT;
    Magic => at::LINK_MAGIC_POWER;
    BigKey => at::LINK_BIGKEY;
    DungeonMap => at::LINK_DUNGEON_MAP;
    RupeesGoal => at::LINK_RUPEES_GOAL;
    HeartRefill => at::LINK_HEARTS_FILLER;
    ArrowRefill => at::LINK_ARROW_FILLER;
    MagicRefill => at::LINK_MAGIC_FILLER;
    Boots => at::LINK_ITEM_BOOTS;
}

const RECEIPTS: [ReceiptSpec; 76] = [
    ReceiptSpec {
        target: InventoryTarget::Sword,
        initial_value: 1,
    }, // 00
    ReceiptSpec {
        target: InventoryTarget::Sword,
        initial_value: 2,
    }, // 01
    ReceiptSpec {
        target: InventoryTarget::Sword,
        initial_value: 3,
    }, // 02
    ReceiptSpec {
        target: InventoryTarget::Sword,
        initial_value: 4,
    }, // 03
    ReceiptSpec {
        target: InventoryTarget::Shield,
        initial_value: 1,
    }, // 04
    ReceiptSpec {
        target: InventoryTarget::Shield,
        initial_value: 2,
    }, // 05
    ReceiptSpec {
        target: InventoryTarget::Shield,
        initial_value: 3,
    }, // 06
    ReceiptSpec {
        target: InventoryTarget::FireRod,
        initial_value: 1,
    }, // 07
    ReceiptSpec {
        target: InventoryTarget::IceRod,
        initial_value: 1,
    }, // 08
    ReceiptSpec {
        target: InventoryTarget::Hammer,
        initial_value: 1,
    }, // 09
    ReceiptSpec {
        target: InventoryTarget::Hookshot,
        initial_value: 1,
    }, // 0a
    ReceiptSpec {
        target: InventoryTarget::Bow,
        initial_value: 1,
    }, // 0b
    ReceiptSpec {
        target: InventoryTarget::Boomerang,
        initial_value: 1,
    }, // 0c
    ReceiptSpec {
        target: InventoryTarget::Story,
        initial_value: -1,
    }, // 0d
    ReceiptSpec {
        target: InventoryTarget::FirstBottle,
        initial_value: -1,
    }, // 0e
    ReceiptSpec {
        target: InventoryTarget::Bombos,
        initial_value: 1,
    }, // 0f
    ReceiptSpec {
        target: InventoryTarget::Ether,
        initial_value: 1,
    }, // 10
    ReceiptSpec {
        target: InventoryTarget::Quake,
        initial_value: 1,
    }, // 11
    ReceiptSpec {
        target: InventoryTarget::Lamp,
        initial_value: 1,
    }, // 12
    ReceiptSpec {
        target: InventoryTarget::Flute,
        initial_value: 1,
    }, // 13
    ReceiptSpec {
        target: InventoryTarget::Flute,
        initial_value: 2,
    }, // 14
    ReceiptSpec {
        target: InventoryTarget::Somaria,
        initial_value: 1,
    }, // 15
    ReceiptSpec {
        target: InventoryTarget::FirstBottle,
        initial_value: -1,
    }, // 16
    ReceiptSpec {
        target: InventoryTarget::HeartPieces,
        initial_value: -1,
    }, // 17
    ReceiptSpec {
        target: InventoryTarget::Byrna,
        initial_value: 1,
    }, // 18
    ReceiptSpec {
        target: InventoryTarget::Cape,
        initial_value: 1,
    }, // 19
    ReceiptSpec {
        target: InventoryTarget::Mirror,
        initial_value: 2,
    }, // 1a
    ReceiptSpec {
        target: InventoryTarget::Gloves,
        initial_value: 1,
    }, // 1b
    ReceiptSpec {
        target: InventoryTarget::Gloves,
        initial_value: 2,
    }, // 1c
    ReceiptSpec {
        target: InventoryTarget::Book,
        initial_value: 1,
    }, // 1d
    ReceiptSpec {
        target: InventoryTarget::Flippers,
        initial_value: 1,
    }, // 1e
    ReceiptSpec {
        target: InventoryTarget::Story,
        initial_value: -1,
    }, // 1f
    ReceiptSpec {
        target: InventoryTarget::Story,
        initial_value: -1,
    }, // 20
    ReceiptSpec {
        target: InventoryTarget::Net,
        initial_value: 1,
    }, // 21
    ReceiptSpec {
        target: InventoryTarget::Armor,
        initial_value: -1,
    }, // 22
    ReceiptSpec {
        target: InventoryTarget::Armor,
        initial_value: 2,
    }, // 23
    ReceiptSpec {
        target: InventoryTarget::Keys,
        initial_value: -1,
    }, // 24
    ReceiptSpec {
        target: InventoryTarget::Compass,
        initial_value: -1,
    }, // 25
    ReceiptSpec {
        target: InventoryTarget::MaxHealth,
        initial_value: -1,
    }, // 26
    ReceiptSpec {
        target: InventoryTarget::BombRefill,
        initial_value: -1,
    }, // 27
    ReceiptSpec {
        target: InventoryTarget::BombRefill,
        initial_value: -1,
    }, // 28
    ReceiptSpec {
        target: InventoryTarget::Story,
        initial_value: -1,
    }, // 29
    ReceiptSpec {
        target: InventoryTarget::Boomerang,
        initial_value: 2,
    }, // 2a
    ReceiptSpec {
        target: InventoryTarget::FirstBottle,
        initial_value: -1,
    }, // 2b
    ReceiptSpec {
        target: InventoryTarget::FirstBottle,
        initial_value: -1,
    }, // 2c
    ReceiptSpec {
        target: InventoryTarget::FirstBottle,
        initial_value: -1,
    }, // 2d
    ReceiptSpec {
        target: InventoryTarget::Health,
        initial_value: -1,
    }, // 2e
    ReceiptSpec {
        target: InventoryTarget::Magic,
        initial_value: -1,
    }, // 2f
    ReceiptSpec {
        target: InventoryTarget::Magic,
        initial_value: -1,
    }, // 30
    ReceiptSpec {
        target: InventoryTarget::BombRefill,
        initial_value: -1,
    }, // 31
    ReceiptSpec {
        target: InventoryTarget::BigKey,
        initial_value: -1,
    }, // 32
    ReceiptSpec {
        target: InventoryTarget::DungeonMap,
        initial_value: -1,
    }, // 33
    ReceiptSpec {
        target: InventoryTarget::RupeesGoal,
        initial_value: -1,
    }, // 34
    ReceiptSpec {
        target: InventoryTarget::RupeesGoal,
        initial_value: -5,
    }, // 35
    ReceiptSpec {
        target: InventoryTarget::RupeesGoal,
        initial_value: -20,
    }, // 36
    ReceiptSpec {
        target: InventoryTarget::Story,
        initial_value: -1,
    }, // 37
    ReceiptSpec {
        target: InventoryTarget::Story,
        initial_value: -1,
    }, // 38
    ReceiptSpec {
        target: InventoryTarget::Story,
        initial_value: -1,
    }, // 39
    ReceiptSpec {
        target: InventoryTarget::Bow,
        initial_value: 1,
    }, // 3a
    ReceiptSpec {
        target: InventoryTarget::Bow,
        initial_value: 3,
    }, // 3b
    ReceiptSpec {
        target: InventoryTarget::FirstBottle,
        initial_value: -1,
    }, // 3c
    ReceiptSpec {
        target: InventoryTarget::FirstBottle,
        initial_value: -1,
    }, // 3d
    ReceiptSpec {
        target: InventoryTarget::MaxHealth,
        initial_value: -1,
    }, // 3e
    ReceiptSpec {
        target: InventoryTarget::MaxHealth,
        initial_value: -1,
    }, // 3f
    ReceiptSpec {
        target: InventoryTarget::RupeesGoal,
        initial_value: -100,
    }, // 40
    ReceiptSpec {
        target: InventoryTarget::RupeesGoal,
        initial_value: -50,
    }, // 41
    ReceiptSpec {
        target: InventoryTarget::HeartRefill,
        initial_value: -1,
    }, // 42
    ReceiptSpec {
        target: InventoryTarget::ArrowRefill,
        initial_value: 1,
    }, // 43
    ReceiptSpec {
        target: InventoryTarget::ArrowRefill,
        initial_value: 10,
    }, // 44
    ReceiptSpec {
        target: InventoryTarget::MagicRefill,
        initial_value: -1,
    }, // 45
    ReceiptSpec {
        target: InventoryTarget::RupeesGoal,
        initial_value: -1,
    }, // 46
    ReceiptSpec {
        target: InventoryTarget::RupeesGoal,
        initial_value: -1,
    }, // 47
    ReceiptSpec {
        target: InventoryTarget::FirstBottle,
        initial_value: -1,
    }, // 48
    ReceiptSpec {
        target: InventoryTarget::Sword,
        initial_value: 1,
    }, // 49
    ReceiptSpec {
        target: InventoryTarget::Flute,
        initial_value: 3,
    }, // 4a
    ReceiptSpec {
        target: InventoryTarget::Boots,
        initial_value: 1,
    }, // 4b
];
