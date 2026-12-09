use advent_of_code::util::grid::*;

advent_of_code::solution!(9);

// Tile code is a 4-bit mask of connected directions.
const UP: u8 = 0b0001;
const DOWN: u8 = 0b0010;
const LEFT: u8 = 0b0100;
const RIGHT: u8 = 0b1000;

const UNKNOWN: u8 = 0;
// Four connections never occurs for a trace, so it marks an obstruction.
const WALL: u8 = UP | DOWN | LEFT | RIGHT;

const SHAPES: [u8; 6] = [
    UP | DOWN,
    LEFT | RIGHT,
    DOWN | RIGHT,
    DOWN | LEFT,
    UP | RIGHT,
    UP | LEFT,
];

// (direction, opposite direction, column offset, row offset)
const DIRECTIONS: [(u8, u8, i32, i32); 4] = [
    (UP, DOWN, 0, -1),
    (DOWN, UP, 0, 1),
    (LEFT, RIGHT, -1, 0),
    (RIGHT, LEFT, 1, 0),
];

fn parse(input: &str) -> Grid<u8> {
    let mut grid = Grid::parse(input);
    for tile in &mut grid.bytes {
        *tile = match *tile {
            b'#' => WALL,
            b'|' => UP | DOWN,
            b'-' => LEFT | RIGHT,
            b'F' => DOWN | RIGHT,
            b'7' => DOWN | LEFT,
            b'L' => UP | RIGHT,
            b'J' => UP | LEFT,
            _ => UNKNOWN,
        };
    }
    grid
}

/// Returns `(must, can)` direction masks for the tile at `(column, row)`.
fn connections(grid: &Grid<u8>, column: i32, row: i32) -> (u8, u8) {
    let mut must = 0;
    let mut can = 0;
    for (direction, opposite, column_offset, row_offset) in DIRECTIONS {
        let neighbor_column = column + column_offset;
        let neighbor_row = row + row_offset;
        if neighbor_column < 0
            || neighbor_row < 0
            || neighbor_column >= grid.width
            || neighbor_row >= grid.height
        {
            continue;
        }
        let neighbor = grid.bytes[(neighbor_row * grid.width + neighbor_column) as usize];
        if neighbor == WALL {
            continue;
        }
        if neighbor == UNKNOWN {
            can |= direction;
        } else if neighbor & opposite != 0 {
            must |= direction;
            can |= direction;
        }
    }
    (must, can)
}

/// Shapes that fit the tile at `(column, row)`, as `(shapes, count)`.
fn candidates(grid: &Grid<u8>, column: i32, row: i32) -> ([u8; 6], usize) {
    let (must, can) = connections(grid, column, row);
    let mut shapes = [UNKNOWN; 6];
    let mut count = 0;
    for shape in SHAPES {
        if shape & must == must && shape & !can == 0 {
            shapes[count] = shape;
            count += 1;
        }
    }
    (shapes, count)
}

/// Queues the damaged neighbors of `index`: only they can be affected by its shape.
fn push_unknown_neighbors(grid: &Grid<u8>, index: usize, pending: &mut Vec<usize>) {
    let column = index as i32 % grid.width;
    let row = index as i32 / grid.width;
    for (_, _, column_offset, row_offset) in DIRECTIONS {
        let neighbor_column = column + column_offset;
        let neighbor_row = row + row_offset;
        if neighbor_column < 0
            || neighbor_row < 0
            || neighbor_column >= grid.width
            || neighbor_row >= grid.height
        {
            continue;
        }
        let neighbor = (neighbor_row * grid.width + neighbor_column) as usize;
        if grid.bytes[neighbor] == UNKNOWN {
            pending.push(neighbor);
        }
    }
}

fn push_all_unknown(grid: &Grid<u8>, pending: &mut Vec<usize>) {
    pending.extend((0..grid.bytes.len()).filter(|&index| grid.bytes[index] == UNKNOWN));
}

/// Places every forced shape, starting from the tiles in `pending` and re-queueing the neighbors of
/// each placement. Records placed indices in `trail`.
/// With `trace_count` set, also fails when a placement closes a loop that misses some traces.
/// Returns `false` when some damaged trace has no possible shape left.
fn deduce(
    grid: &mut Grid<u8>,
    trail: &mut Vec<usize>,
    pending: &mut Vec<usize>,
    trace_count: Option<usize>,
) -> bool {
    while let Some(index) = pending.pop() {
        if grid.bytes[index] != UNKNOWN {
            continue;
        }
        let (shapes, count) =
            candidates(grid, index as i32 % grid.width, index as i32 / grid.width);
        match count {
            0 => {
                pending.clear();
                return false;
            }
            1 => {
                grid.bytes[index] = shapes[0];
                trail.push(index);
                if trace_count.is_some_and(|count| closes_short_loop(grid, index, count)) {
                    pending.clear();
                    return false;
                }
                push_unknown_neighbors(grid, index, pending);
            }
            _ => {}
        }
    }
    true
}

/// Reverts every placement recorded in `trail` after its first `length` entries.
fn undo(grid: &mut Grid<u8>, trail: &mut Vec<usize>, length: usize) {
    while trail.len() > length {
        let index = trail.pop().unwrap();
        grid.bytes[index] = UNKNOWN;
    }
}

/// Damaged trace with the fewest possible shapes (two when any exists).
/// `None` when no damaged trace is left.
fn branch_tile(grid: &Grid<u8>) -> Option<(usize, [u8; 6], usize)> {
    let mut best: Option<(usize, [u8; 6], usize)> = None;
    for row in 0..grid.height {
        for column in 0..grid.width {
            let index = (row * grid.width + column) as usize;
            if grid.bytes[index] != UNKNOWN {
                continue;
            }
            let (shapes, count) = candidates(grid, column, row);
            if best.is_none_or(|(_, _, best_count)| count < best_count) {
                best = Some((index, shapes, count));
                if count == 2 {
                    return best;
                }
            }
        }
    }
    best
}

/// Length of the closed loop through `start`, or `None` when the path from it is still open.
fn loop_length(grid: &Grid<u8>, start: usize) -> Option<usize> {
    let mut index = start;
    let mut direction = grid.bytes[start] & grid.bytes[start].wrapping_neg();
    let mut length = 0;
    loop {
        let (_, opposite, column_offset, row_offset) = DIRECTIONS
            .into_iter()
            .find(|&(candidate, ..)| candidate == direction)
            .unwrap();
        let column = index as i32 % grid.width + column_offset;
        let row = index as i32 / grid.width + row_offset;
        index = (row * grid.width + column) as usize;
        let tile = grid.bytes[index];
        if tile == UNKNOWN {
            return None;
        }
        length += 1;
        if index == start {
            return Some(length);
        }
        direction = tile & !opposite;
    }
}

/// Placing `index` closed a loop that leaves some traces outside it.
fn closes_short_loop(grid: &Grid<u8>, index: usize, trace_count: usize) -> bool {
    loop_length(grid, index).is_some_and(|length| length != trace_count)
}

/// Every trace belongs to one closed loop.
fn is_single_loop(grid: &Grid<u8>, trace_count: usize) -> bool {
    grid.bytes
        .iter()
        .position(|&tile| tile != WALL)
        .is_some_and(|start| loop_length(grid, start) == Some(trace_count))
}

fn print_time(shape: u8) -> u64 {
    match shape {
        0b0011 => 2,
        0b1100 => 3,
        0b1010 => 5,
        0b0110 => 7,
        0b1001 => 11,
        0b0101 => 13,
        _ => 0,
    }
}

fn score(grid: &Grid<u8>) -> u64 {
    let mut total = 0;
    for row in 0..grid.height {
        for column in 0..grid.width {
            let shape = grid.bytes[(row * grid.width + column) as usize];
            let factor = 1 + row as u64 + 1000 * column as u64;
            total += print_time(shape) * factor;
        }
    }
    total
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut grid = parse(input);
    let mut pending = Vec::new();
    push_all_unknown(&grid, &mut pending);
    deduce(&mut grid, &mut Vec::new(), &mut pending, None);
    Some(score(&grid))
}

/// Depth-first search: deduce, branch on the tightest damaged trace, undo on failure.
fn solve(
    grid: &mut Grid<u8>,
    trail: &mut Vec<usize>,
    pending: &mut Vec<usize>,
    trace_count: usize,
) -> Option<u64> {
    let start = trail.len();
    if deduce(grid, trail, pending, Some(trace_count)) {
        match branch_tile(grid) {
            None => {
                if is_single_loop(grid, trace_count) {
                    return Some(score(grid));
                }
            }
            Some((index, shapes, count)) => {
                let after_deduce = trail.len();
                for &shape in &shapes[..count] {
                    grid.bytes[index] = shape;
                    trail.push(index);
                    if !closes_short_loop(grid, index, trace_count) {
                        push_unknown_neighbors(grid, index, pending);
                        if let Some(total) = solve(grid, trail, pending, trace_count) {
                            return Some(total);
                        }
                    }
                    undo(grid, trail, after_deduce);
                }
            }
        }
    }
    undo(grid, trail, start);
    None
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut grid = parse(input);
    let mut pending = Vec::new();
    push_all_unknown(&grid, &mut pending);
    let trace_count = grid.bytes.iter().filter(|&&tile| tile != WALL).count();
    solve(&mut grid, &mut Vec::new(), &mut pending, trace_count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(290521));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(662985));
    }
}
