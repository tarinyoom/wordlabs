//! Wordle board type definitions.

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Locations {
    pub exact: Option<u8>,
    pub near: Vec<u8>
}

/// Key hints, according to where the key has been seen on the board
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyHint {
    Unknown,
    Miss,
    Hit(Locations),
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
pub struct Board {
    pub rows: Vec<Vec<Tile>>,
}

impl Board {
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

        Ok(Board { rows })
    }
}

impl fmt::Display for Board {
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
