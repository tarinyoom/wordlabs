//! Wordle board data structures and serialization.

use std::fmt;

/// Color states for Wordle tiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TileColor {
    Black,
    White,
    Green,
    Yellow,
}

impl TileColor {
    /// Convert color to single-character code for serialization.
    pub fn to_code(&self) -> char {
        match self {
            TileColor::Black => 'B',
            TileColor::White => 'W',
            TileColor::Green => 'G',
            TileColor::Yellow => 'Y',
        }
    }

    /// Parse color from single-character code.
    pub fn from_code(code: char) -> Result<Self, String> {
        match code {
            'B' => Ok(TileColor::Black),
            'W' => Ok(TileColor::White),
            'G' => Ok(TileColor::Green),
            'Y' => Ok(TileColor::Yellow),
            _ => Err(format!("Invalid color code: {}", code)),
        }
    }

    /// Get the full name of the color.
    pub fn name(&self) -> &str {
        match self {
            TileColor::Black => "black",
            TileColor::White => "white",
            TileColor::Green => "green",
            TileColor::Yellow => "yellow",
        }
    }
}

/// A single tile in the Wordle board.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tile {
    pub letter: char,
    pub color: TileColor,
}

impl Tile {
    /// Create a new tile with validation.
    pub fn new(letter: char, color: TileColor) -> Result<Self, String> {
        if !letter.is_ascii_uppercase() {
            return Err(format!("Letter must be uppercase A-Z, got: {}", letter));
        }
        Ok(Tile { letter, color })
    }

    /// Create a new tile without validation (use when you're sure input is valid).
    pub fn new_unchecked(letter: char, color: TileColor) -> Self {
        Tile { letter, color }
    }
}

impl fmt::Display for Tile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}({})", self.letter, &self.color.name()[..1])
    }
}

/// A Wordle board with n rows and 5 columns.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WordleBoard {
    rows: Vec<Vec<Tile>>,
}

impl WordleBoard {
    /// Create a new Wordle board with validation.
    pub fn new(rows: Vec<Vec<Tile>>) -> Result<Self, String> {
        if rows.is_empty() {
            return Err("Board must have at least one row".to_string());
        }

        for (i, row) in rows.iter().enumerate() {
            if row.len() != 5 {
                return Err(format!("Row {} must have exactly 5 tiles, got {}", i, row.len()));
            }
        }

        Ok(WordleBoard { rows })
    }

    /// Get the number of rows in the board.
    pub fn num_rows(&self) -> usize {
        self.rows.len()
    }

    /// Get a reference to the rows.
    pub fn rows(&self) -> &[Vec<Tile>] {
        &self.rows
    }

    /// Serialize the board to a string format.
    ///
    /// Format: Each tile is encoded as letter+color_code, rows separated by '|'
    /// Color codes: B=black, W=white, G=green, Y=yellow
    /// Example: "AG|BW|CY|DG|EB|FW|GG|HY|IB|JG"
    pub fn serialize(&self) -> String {
        self.rows
            .iter()
            .map(|row| {
                row.iter()
                    .map(|tile| format!("{}{}", tile.letter, tile.color.to_code()))
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("|")
    }

    /// Deserialize a board from string format.
    ///
    /// # Arguments
    /// * `serialized` - String in format "AG|BW|..." (letter+color_code per tile)
    pub fn deserialize(serialized: &str) -> Result<Self, String> {
        let row_strings: Vec<&str> = serialized.split('|').collect();
        let mut rows = Vec::new();

        for row_str in row_strings {
            if row_str.len() != 10 {
                return Err(format!(
                    "Row must have 10 characters (5 tiles), got {}: {}",
                    row_str.len(),
                    row_str
                ));
            }

            let mut tiles = Vec::new();
            let chars: Vec<char> = row_str.chars().collect();

            for i in (0..10).step_by(2) {
                let letter = chars[i];
                let color_code = chars[i + 1];

                let color = TileColor::from_code(color_code)?;
                let tile = Tile::new(letter, color)?;
                tiles.push(tile);
            }

            rows.push(tiles);
        }

        WordleBoard::new(rows)
    }
}

impl fmt::Display for WordleBoard {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in &self.rows {
            let row_str = row
                .iter()
                .map(|tile| tile.to_string())
                .collect::<Vec<_>>()
                .join(" ");
            writeln!(f, "{}", row_str)?;
        }
        Ok(())
    }
}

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
        let board = WordleBoard::new(vec![row]).unwrap();
        assert_eq!(board.num_rows(), 1);
    }

    #[test]
    fn test_board_invalid_row_length() {
        let row = vec![
            Tile::new('W', TileColor::Green).unwrap(),
            Tile::new('O', TileColor::Yellow).unwrap(),
        ];
        assert!(WordleBoard::new(vec![row]).is_err());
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
        let board = WordleBoard::new(vec![row1, row2]).unwrap();
        let serialized = board.serialize();
        assert_eq!(serialized, "WYOBRBDBSB|WGRGIGTGEG");
    }

    #[test]
    fn test_deserialization() {
        let serialized = "WYOBRBDBSB|WGRGIGTGEG";
        let board = WordleBoard::deserialize(serialized).unwrap();
        assert_eq!(board.num_rows(), 2);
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
        let original = WordleBoard::new(vec![row]).unwrap();
        let serialized = original.serialize();
        let deserialized = WordleBoard::deserialize(&serialized).unwrap();
        assert_eq!(original, deserialized);
    }
}
