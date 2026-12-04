advent_of_code::solution!(3);

use advent_of_code::util::bitset::BiteratorExt;
use std::ops::BitAnd;

const WORDS: usize = 3;

/// Set of up to 192 positions along a column or a row, one bit each.
#[derive(Clone, Copy, Default)]
struct Mask([u64; WORDS]);

impl Mask {
    fn set(&mut self, position: usize) {
        self.0[position / 64] |= 1 << (position % 64);
    }

    fn contains(self, position: usize) -> bool {
        self.0[position / 64] >> (position % 64) & 1 == 1
    }

    fn count(self) -> u64 {
        self.0.iter().map(|word| u64::from(word.count_ones())).sum()
    }

    /// Bit `n` of the result is bit `n + shift` of the mask.
    fn shift_down(self, shift: usize) -> Self {
        let (word_shift, bit_shift) = (shift / 64, shift % 64);
        let word = |index: usize| self.0.get(index).copied().unwrap_or(0);
        Self(std::array::from_fn(|index| {
            // The high word goes in two shifts so a zero `bit_shift` needs no special case.
            word(index + word_shift) >> bit_shift
                | (word(index + word_shift + 1) << 1) << (63 - bit_shift)
        }))
    }

    /// Keeps only the positions below `limit`.
    fn below(self, limit: usize) -> Self {
        Self(std::array::from_fn(|index| {
            let kept_bits = limit.saturating_sub(index * 64).min(64);
            let keep = u64::MAX.checked_shr(64 - kept_bits as u32).unwrap_or(0);
            self.0[index] & keep
        }))
    }

    fn positions(self) -> impl Iterator<Item = usize> {
        (0..WORDS).flat_map(move |index| self.0[index].biterator().map(move |bit| index * 64 + bit))
    }
}

impl BitAnd for Mask {
    type Output = Self;

    fn bitand(self, other: Self) -> Self {
        Self(std::array::from_fn(|index| self.0[index] & other.0[index]))
    }
}

struct Forest {
    width: usize,
    height: usize,
    /// Per column, the rows holding a tree.
    columns: Vec<Mask>,
}

impl Forest {
    fn parse(input: &str) -> Self {
        let rows: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
        let width = rows.first().map_or(0, |row| row.len());
        let height = rows.len();
        debug_assert!(width <= WORDS * 64 && height <= WORDS * 64);

        let mut columns = vec![Mask::default(); width];
        for (y, row) in rows.iter().enumerate() {
            let (word, bit) = (y / 64, y % 64);
            for (column, &byte) in columns.iter_mut().zip(*row) {
                // Branch-free: trees are too irregular to predict.
                column.0[word] |= u64::from(byte == b'#') << bit;
            }
        }

        Self {
            width,
            height,
            columns,
        }
    }

    /// Per row, the columns holding a tree, counted from the right edge.
    fn mirrored_rows(&self) -> Vec<Mask> {
        let mut rows = vec![Mask::default(); self.height];
        for (x, column) in self.columns.iter().enumerate() {
            for y in column.positions() {
                rows[y].set(self.width - 1 - x);
            }
        }
        rows
    }

    /// Per anti-diagonal `x + y`, the rows holding a tree.
    fn anti_diagonals(&self) -> Vec<Mask> {
        let mut diagonals = vec![Mask::default(); self.width + self.height - 1];
        for (x, column) in self.columns.iter().enumerate() {
            for y in column.positions() {
                diagonals[x + y].set(y);
            }
        }
        diagonals
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let forest = Forest::parse(input);

    // For two columns `side` apart, a square starts at each row where both have a tree and both
    // have one again `side` rows lower.
    let mut squares = 0;
    for left in 0..forest.width {
        for side in 1..forest.width - left {
            let shared = forest.columns[left] & forest.columns[left + side];
            squares += (shared & shared.shift_down(side)).count();
        }
    }
    Some(squares)
}

pub fn part_two(input: &str) -> Option<u64> {
    let forest = Forest::parse(input);
    let mirrored_rows = forest.mirrored_rows();
    let anti_diagonals = forest.anti_diagonals();

    // Walk each square along its sides in one turning direction. Exactly one of its four sides
    // points right and not up, so only look at those: each square is found once.
    let mut squares = 0;
    let mut shifted_columns = vec![Mask::default(); forest.width];
    for first_y in 0..forest.height {
        let row = mirrored_rows[first_y];
        if row.count() == 0 {
            continue;
        }
        // Shared by every tree of this row.
        for (shifted, column) in shifted_columns.iter_mut().zip(&forest.columns) {
            *shifted = column.shift_down(first_y);
        }
        for mirrored_x in row.positions() {
            let first_x = forest.width - 1 - mirrored_x;
            // The other two corners sit a quarter turn away: (-side_y, +side_x). To stay in the
            // grid, side_y <= first_x and side_x + side_y <= rows left below the first tree.
            let reach = forest.height - 1 - first_y;
            let last_second_x = (first_x + reach).min(forest.width - 1);
            for second_x in first_x + 1..=last_second_x {
                let side_x = second_x - first_x;
                let second_corners = shifted_columns[second_x];
                let fourth_corners =
                    mirrored_rows[first_y + side_x].shift_down(forest.width - 1 - first_x);
                let third_corners =
                    anti_diagonals[second_x + first_y + side_x].shift_down(first_y + side_x);
                squares += (second_corners & fourth_corners & third_corners).count();
            }
        }
    }
    Some(squares)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 1,
        ));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_one_second_example() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_one_third_example() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 3,
        ));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_one_fourth_example() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 4,
        ));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 1,
        ));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_two_fourth_example() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 4,
        ));
        assert_eq!(result, Some(5));
    }
}
