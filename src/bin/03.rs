advent_of_code::solution!(3);

/// Tree positions as `x << 8 | y`, top left is (0, 0).
fn parse(input: &str) -> Vec<u16> {
    let mut trees = Vec::new();
    for (y, line) in input.lines().enumerate() {
        for (x, byte) in line.bytes().enumerate() {
            if byte == b'#' {
                trees.push((x as u16) << 8 | y as u16);
            }
        }
    }
    trees
}

/// Every pair of trees sharing a column, first tree above second. With `across_columns`, also
/// every pair of a tree with the trees of earlier columns, earlier tree first. Sorted.
fn tree_pairs(trees: &[u16], across_columns: bool) -> Vec<(u16, u16)> {
    // X sits in the high bits, so sorting makes trees of one column consecutive.
    let mut column_major = trees.to_vec();
    column_major.sort_unstable();

    let mut pairs = Vec::new();
    let mut earlier_tree_count = 0;
    for column in column_major.chunk_by(|left, right| left >> 8 == right >> 8) {
        for (first_index, &first) in column.iter().enumerate() {
            for &second in &column[first_index + 1..] {
                pairs.push((first, second));
            }
        }
        if across_columns {
            for &tree in column {
                for &earlier_tree in &column_major[..earlier_tree_count] {
                    pairs.push((earlier_tree, tree));
                }
            }
        }
        earlier_tree_count += column.len();
    }
    if across_columns {
        pairs.sort_unstable();
    }
    pairs
}

fn coordinates(tree: u16) -> (i16, i16) {
    ((tree >> 8) as i16, (tree & 0xff) as i16)
}

fn tree_at(x: i16, y: i16) -> Option<u16> {
    let in_grid = 0..=i16::from(u8::MAX);
    (in_grid.contains(&x) && in_grid.contains(&y)).then_some((x as u16) << 8 | y as u16)
}

pub fn part_one(input: &str) -> Option<u64> {
    let trees = parse(input);
    let pairs = tree_pairs(&trees, false);

    // A vertical pair is the left side of a square when the same pair, shifted right by its
    // own height, also exists.
    let squares = pairs
        .iter()
        .filter(|&&(top, bottom)| {
            let side = bottom - top;
            let shift = side << 8;
            match (top.checked_add(shift), bottom.checked_add(shift)) {
                (Some(shifted_top), Some(shifted_bottom)) => {
                    pairs.binary_search(&(shifted_top, shifted_bottom)).is_ok()
                }
                _ => false,
            }
        })
        .count();
    Some(squares as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let trees = parse(input);
    let pairs = tree_pairs(&trees, true);

    // A pair is a side. Its square exists when the same pair, moved by the side turned a
    // quarter, also exists. Each square has two pairs of opposite sides, so it is found twice.
    let matches = pairs
        .iter()
        .filter(|&&(first, second)| {
            let (first_x, first_y) = coordinates(first);
            let (second_x, second_y) = coordinates(second);
            let (turned_x, turned_y) = (first_y - second_y, second_x - first_x);
            match (
                tree_at(first_x + turned_x, first_y + turned_y),
                tree_at(second_x + turned_x, second_y + turned_y),
            ) {
                (Some(moved_first), Some(moved_second)) => {
                    pairs.binary_search(&(moved_first, moved_second)).is_ok()
                }
                _ => false,
            }
        })
        .count();
    Some(matches as u64 / 2)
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
