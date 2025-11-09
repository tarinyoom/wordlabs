use wordle_map::{Board, KeyHint, Tile, TileColor};

fn main() {
    // Create a sample board
    let row1 = vec![
        Tile::new('W', TileColor::Yellow).unwrap(),
        Tile::new('O', TileColor::Black).unwrap(),
        Tile::new('R', TileColor::Black).unwrap(),
        Tile::new('D', TileColor::Black).unwrap(),
        Tile::new('S', TileColor::Black).unwrap(),
    ];

    let row2 = vec![
        Tile::new('T', TileColor::Black).unwrap(),
        Tile::new('R', TileColor::Yellow).unwrap(),
        Tile::new('A', TileColor::Black).unwrap(),
        Tile::new('I', TileColor::Black).unwrap(),
        Tile::new('N', TileColor::Black).unwrap(),
    ];

    let row3 = vec![
        Tile::new('W', TileColor::Green).unwrap(),
        Tile::new('R', TileColor::Green).unwrap(),
        Tile::new('I', TileColor::Green).unwrap(),
        Tile::new('T', TileColor::Green).unwrap(),
        Tile::new('E', TileColor::Green).unwrap(),
    ];

    let board = Board {
        rows: vec![row1, row2, row3],
    };

    println!("Board:");
    print!("{}", board);
    println!();

    // Serialize
    let serialized = board.serialize();
    println!("Serialized: {}", serialized);
    println!();

    // Deserialize
    let deserialized = Board::deserialize(&serialized).unwrap();
    println!("Deserialized board:");
    print!("{}", deserialized);
    println!();

    // Verify they match
    println!("Match: {}", board.serialize() == deserialized.serialize());
    println!();

    // Example of KeyHint usage
    println!("KeyHint examples:");
    let key_unknown = KeyHint::Unknown;
    let key_miss = KeyHint::Miss;
    let key_hit_exact = KeyHint::Hit(wordle_map::Locations {
        exact: Some(0),
        near: vec![],
    });
    let key_hit_near = KeyHint::Hit(wordle_map::Locations {
        exact: None,
        near: vec![1, 3],
    });

    println!("Unknown key: {:?}", key_unknown);
    println!("Miss key: {:?}", key_miss);
    println!("Hit key (exact position 0): {:?}", key_hit_exact);
    println!("Hit key (near positions 1,3): {:?}", key_hit_near);
}
