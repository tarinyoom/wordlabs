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
    pub count: u8,
    pub exact: Vec<u8>,
    pub near: Vec<u8>,
}

/// Key hints, according to where the key has been seen on the board
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyHint {
    Unknown,
    Miss,
    Hit(Locations),
}

/// A keyboard with hints for all 26 letters A-Z.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Keyboard {
    /// Key hints indexed by letter (A=0, B=1, ..., Z=25)
    pub keys: [KeyHint; 26],
}

impl Keyboard {
    /// Create a new keyboard with all keys in Unknown state.
    pub fn new() -> Self {
        const INIT: KeyHint = KeyHint::Unknown;
        Keyboard { keys: [INIT; 26] }
    }

    /// Get the hint for a specific letter (A-Z).
    pub fn get(&self, letter: char) -> Option<&KeyHint> {
        if !letter.is_ascii_uppercase() {
            return None;
        }
        let index = (letter as u8 - b'A') as usize;
        self.keys.get(index)
    }

    /// Merge a new hint with the existing hint for a letter.
    fn merge_hint(&mut self, letter: char, new_hint: KeyHint) {
        let index = (letter as u8 - b'A') as usize;
        if index >= 26 {
            return;
        }

        let current = &self.keys[index];
        let merged = match (current, new_hint) {
            // Unknown can be replaced by anything
            (KeyHint::Unknown, hint) => hint,
            // Miss can be upgraded to Hit
            (KeyHint::Miss, KeyHint::Hit(loc)) => KeyHint::Hit(loc),
            (KeyHint::Miss, _) => KeyHint::Miss,
            // Hit merges with Hit
            (KeyHint::Hit(old_loc), KeyHint::Hit(new_loc)) => {
                let mut merged_loc = old_loc.clone();

                // Merge exact positions
                for &pos in &new_loc.exact {
                    if !merged_loc.exact.contains(&pos) {
                        merged_loc.exact.push(pos);
                    }
                }

                // Merge near positions
                for &pos in &new_loc.near {
                    if !merged_loc.near.contains(&pos) {
                        merged_loc.near.push(pos);
                    }
                }

                // Update count to maximum seen
                merged_loc.count = merged_loc.count.max(new_loc.count);

                KeyHint::Hit(merged_loc)
            }
            // Hit stays Hit even if we see Miss later
            (KeyHint::Hit(_), _) => current.clone(),
        };

        self.keys[index] = merged;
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

impl From<Board> for Keyboard {
    /// Convert a Board to a Keyboard by analyzing all tiles.
    ///
    /// The conversion iterates through the board row by row, updating keyboard
    /// state based on tile colors:
    /// - Green tiles: Add to exact positions (letter is at this position)
    /// - Yellow tiles: Add to near positions (letter is in word, but not here)
    /// - Black/White tiles: Mark as Miss (unless already marked as Hit)
    fn from(board: Board) -> Self {
        let mut keyboard = Keyboard::new();

        // Iterate through each row
        for row in &board.rows {
            // Process each tile in the row
            for (position, tile) in row.iter().enumerate() {
                let letter = tile.letter;
                let position = position as u8;

                match tile.color {
                    TileColor::Green => {
                        // Letter is at exact position
                        let hint = KeyHint::Hit(Locations {
                            count: 1,
                            exact: vec![position],
                            near: vec![],
                        });
                        keyboard.merge_hint(letter, hint);
                    }
                    TileColor::Yellow => {
                        // Letter is in word but not at this position
                        let hint = KeyHint::Hit(Locations {
                            count: 1,
                            exact: vec![],
                            near: vec![position],
                        });
                        keyboard.merge_hint(letter, hint);
                    }
                    TileColor::Black | TileColor::White => {
                        // Letter is not in word (or this occurrence is not in word)
                        keyboard.merge_hint(letter, KeyHint::Miss);
                    }
                }
            }
        }

        keyboard
    }
}
