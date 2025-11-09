use wordle_map::{Board, KeyColor, Tile, TileColor};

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

    // Example of KeyColor usage
    println!("KeyColor examples:");
    let key_black = KeyColor::Black;
    let key_white = KeyColor::White;
    let key_green = KeyColor::Green('W');
    let key_yellow = KeyColor::Yellow(vec!['R', 'I', 'T']);

    println!("Black key: {:?}", key_black);
    println!("White key: {:?}", key_white);
    println!("Green key with 'W': {:?}", key_green);
    println!("Yellow key with ['R', 'I', 'T']: {:?}", key_yellow);
}
