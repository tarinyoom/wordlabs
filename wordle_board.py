"""Wordle board data structures and serialization."""

from dataclasses import dataclass
from enum import Enum
from typing import List


class TileColor(Enum):
    """Color states for Wordle tiles."""
    BLACK = "black"
    WHITE = "white"
    GREEN = "green"
    YELLOW = "yellow"


@dataclass
class Tile:
    """A single tile in the Wordle board."""
    letter: str
    color: TileColor

    def __post_init__(self):
        """Validate tile data."""
        if not isinstance(self.letter, str) or len(self.letter) != 1:
            raise ValueError(f"Letter must be a single character, got: {self.letter}")
        if not self.letter.isupper() or not self.letter.isalpha():
            raise ValueError(f"Letter must be uppercase A-Z, got: {self.letter}")
        if not isinstance(self.color, TileColor):
            raise ValueError(f"Color must be a TileColor enum, got: {self.color}")


@dataclass
class WordleBoard:
    """A Wordle board with n rows and 5 columns."""
    rows: List[List[Tile]]

    def __post_init__(self):
        """Validate board structure."""
        if not self.rows:
            raise ValueError("Board must have at least one row")

        for i, row in enumerate(self.rows):
            if len(row) != 5:
                raise ValueError(f"Row {i} must have exactly 5 tiles, got {len(row)}")
            for j, tile in enumerate(row):
                if not isinstance(tile, Tile):
                    raise ValueError(f"Position ({i},{j}) must be a Tile, got {type(tile)}")

    @property
    def num_rows(self) -> int:
        """Return the number of rows in the board."""
        return len(self.rows)

    def serialize(self) -> str:
        """
        Serialize the board to a string format.

        Format: Each tile is encoded as letter+color_code, rows separated by '|'
        Color codes: B=black, W=white, G=green, Y=yellow
        Example: "AG|BW|CY|DG|EB|FW|GG|HY|IB|JG"
        """
        color_map = {
            TileColor.BLACK: 'B',
            TileColor.WHITE: 'W',
            TileColor.GREEN: 'G',
            TileColor.YELLOW: 'Y'
        }

        serialized_rows = []
        for row in self.rows:
            serialized_tiles = [f"{tile.letter}{color_map[tile.color]}" for tile in row]
            serialized_rows.append(''.join(serialized_tiles))

        return '|'.join(serialized_rows)

    @classmethod
    def deserialize(cls, serialized: str) -> 'WordleBoard':
        """
        Deserialize a board from string format.

        Args:
            serialized: String in format "AG|BW|..." (letter+color_code per tile)

        Returns:
            WordleBoard instance
        """
        color_map = {
            'B': TileColor.BLACK,
            'W': TileColor.WHITE,
            'G': TileColor.GREEN,
            'Y': TileColor.YELLOW
        }

        row_strings = serialized.split('|')
        rows = []

        for row_str in row_strings:
            if len(row_str) != 10:  # 5 tiles * 2 chars each
                raise ValueError(f"Row must have 10 characters (5 tiles), got {len(row_str)}: {row_str}")

            tiles = []
            for i in range(0, 10, 2):
                letter = row_str[i]
                color_code = row_str[i + 1]

                if color_code not in color_map:
                    raise ValueError(f"Invalid color code: {color_code}")

                tiles.append(Tile(letter=letter, color=color_map[color_code]))

            rows.append(tiles)

        return cls(rows=rows)

    def __str__(self) -> str:
        """Return a human-readable string representation."""
        lines = []
        for row in self.rows:
            row_str = ' '.join(f"{tile.letter}({tile.color.value[0]})" for tile in row)
            lines.append(row_str)
        return '\n'.join(lines)


# Example usage
if __name__ == "__main__":
    # Create a sample board
    board = WordleBoard(rows=[
        [
            Tile('W', TileColor.YELLOW),
            Tile('O', TileColor.BLACK),
            Tile('R', TileColor.BLACK),
            Tile('D', TileColor.BLACK),
            Tile('S', TileColor.BLACK),
        ],
        [
            Tile('T', TileColor.BLACK),
            Tile('R', TileColor.YELLOW),
            Tile('A', TileColor.BLACK),
            Tile('I', TileColor.BLACK),
            Tile('N', TileColor.BLACK),
        ],
        [
            Tile('W', TileColor.GREEN),
            Tile('R', TileColor.GREEN),
            Tile('I', TileColor.GREEN),
            Tile('T', TileColor.GREEN),
            Tile('E', TileColor.GREEN),
        ],
    ])

    print("Board:")
    print(board)
    print()

    # Serialize
    serialized = board.serialize()
    print(f"Serialized: {serialized}")
    print()

    # Deserialize
    deserialized = WordleBoard.deserialize(serialized)
    print("Deserialized board:")
    print(deserialized)
    print()

    # Verify they match
    print(f"Match: {board.serialize() == deserialized.serialize()}")
