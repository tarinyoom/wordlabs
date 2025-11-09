//! Wordle board data structures and serialization.

mod types;

pub use types::{Tile, TileColor, WordleBoard};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tile_creation() {
        let tile = Tile::new('A', TileColor::Green).unwrap();
        assert_eq!(tile.letter, 'A');
        assert_eq!(tile.color, TileColor::Green);
    }

    #[test]
    fn test_tile_invalid_letter() {
        assert!(Tile::new('a', TileColor::Green).is_err());
        assert!(Tile::new('1', TileColor::Green).is_err());
    }

    #[test]
    fn test_board_creation() {
        let row = vec![
            Tile::new('W', TileColor::Green).unwrap(),
            Tile::new('O', TileColor::Yellow).unwrap(),
            Tile::new('R', TileColor::Black).unwrap(),
            Tile::new('D', TileColor::White).unwrap(),
            Tile::new('S', TileColor::Green).unwrap(),
        ];
        let board = WordleBoard {
            rows: vec![row],
        };
        assert_eq!(board.rows.len(), 1);
    }

    #[test]
    fn test_serialization() {
        let row1 = vec![
            Tile::new('W', TileColor::Yellow).unwrap(),
            Tile::new('O', TileColor::Black).unwrap(),
            Tile::new('R', TileColor::Black).unwrap(),
            Tile::new('D', TileColor::Black).unwrap(),
            Tile::new('S', TileColor::Black).unwrap(),
        ];
        let row2 = vec![
            Tile::new('W', TileColor::Green).unwrap(),
            Tile::new('R', TileColor::Green).unwrap(),
            Tile::new('I', TileColor::Green).unwrap(),
            Tile::new('T', TileColor::Green).unwrap(),
            Tile::new('E', TileColor::Green).unwrap(),
        ];
        let board = WordleBoard {
            rows: vec![row1, row2],
        };
        let serialized = board.serialize();
        assert_eq!(serialized, "WYOBRBDBSB|WGRGIGTGEG");
    }

    #[test]
    fn test_deserialization() {
        let serialized = "WYOBRBDBSB|WGRGIGTGEG";
        let board = WordleBoard::deserialize(serialized).unwrap();
        assert_eq!(board.rows.len(), 2);
        assert_eq!(board.serialize(), serialized);
    }

    #[test]
    fn test_round_trip() {
        let row = vec![
            Tile::new('H', TileColor::Green).unwrap(),
            Tile::new('E', TileColor::Yellow).unwrap(),
            Tile::new('L', TileColor::Black).unwrap(),
            Tile::new('L', TileColor::White).unwrap(),
            Tile::new('O', TileColor::Green).unwrap(),
        ];
        let original = WordleBoard { rows: vec![row] };
        let serialized = original.serialize();
        let deserialized = WordleBoard::deserialize(&serialized).unwrap();
        assert_eq!(original, deserialized);
    }
}
