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

// (direction, opposite direction), in the order of `offsets`.
const DIRECTIONS: [(u8, u8); 4] = [(UP, DOWN), (DOWN, UP), (LEFT, RIGHT), (RIGHT, LEFT)];

/// Index steps to the neighbors in `DIRECTIONS` order.
fn offsets(grid: &Grid<u8>) -> [isize; 4] {
    let width = grid.width as isize;
    [-width, width, -1, 1]
}

/// Parses into a grid with a one tile wall border, so neighbors never need bounds checks.
fn parse(input: &str) -> Grid<u8> {
    let inner = Grid::parse(input);
    let width = inner.width + 2;
    let height = inner.height + 2;
    let mut grid = Grid {
        width,
        height,
        bytes: vec![WALL; (width * height) as usize],
    };
    for row in 0..inner.height {
        for column in 0..inner.width {
            grid.bytes[((row + 1) * width + column + 1) as usize] =
                match inner.bytes[(row * inner.width + column) as usize] {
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
    }
    grid
}

/// Returns `(must, can)` direction masks for the tile at `index`.
fn connections(grid: &Grid<u8>, index: usize) -> (u8, u8) {
    let mut must = 0;
    let mut can = 0;
    for ((direction, opposite), offset) in DIRECTIONS.into_iter().zip(offsets(grid)) {
        let neighbor = grid.bytes[index.wrapping_add_signed(offset)];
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

/// Shapes that fit a tile needing the `must` directions and allowed only the `can` ones,
/// indexed by `must << 4 | can`, as `(shapes, count)`.
const CANDIDATES: [([u8; 6], usize); 256] = {
    let mut table = [([UNKNOWN; 6], 0); 256];
    let mut key = 0;
    while key < 256 {
        let must = (key >> 4) as u8;
        let can = (key & 0b1111) as u8;
        let mut shape_index = 0;
        while shape_index < SHAPES.len() {
            let shape = SHAPES[shape_index];
            if shape & must == must && shape & !can == 0 {
                let count = table[key].1;
                table[key].0[count] = shape;
                table[key].1 = count + 1;
            }
            shape_index += 1;
        }
        key += 1;
    }
    table
};

/// Shapes that fit the tile at `index`, as `(shapes, count)`.
fn candidates(grid: &Grid<u8>, index: usize) -> ([u8; 6], usize) {
    let (must, can) = connections(grid, index);
    CANDIDATES[usize::from(must << 4 | can)]
}

/// Grid being repaired, with everything needed to apply and revert placements.
struct Solver {
    grid: Grid<u8>,
    /// Damaged traces to re-check.
    pending: Vec<usize>,
    /// Placed indices, in order, so `undo` can revert them.
    trail: Vec<usize>,
    /// Total traces when loops must cover them all (part 2); `None` disables the loop tracking.
    trace_count: Option<usize>,
    /// Union-find over connected traces. No path compression, so unions can be reverted.
    parent: Vec<usize>,
    size: Vec<usize>,
    /// Roots that were attached under another root, in order.
    unions: Vec<usize>,
    /// For each trail entry, `unions.len()` before its placement.
    union_marks: Vec<usize>,
}

impl Solver {
    fn new(input: &str, require_single_loop: bool) -> Self {
        let grid = parse(input);
        let tile_count = grid.bytes.len();
        let trace_count = grid.bytes.iter().filter(|&&tile| tile != WALL).count();
        let mut solver = Self {
            pending: (0..tile_count)
                .filter(|&index| grid.bytes[index] == UNKNOWN)
                .collect(),
            grid,
            trail: Vec::new(),
            trace_count: require_single_loop.then_some(trace_count),
            parent: if require_single_loop {
                (0..tile_count).collect()
            } else {
                Vec::new()
            },
            size: if require_single_loop {
                vec![1; tile_count]
            } else {
                Vec::new()
            },
            unions: Vec::new(),
            union_marks: Vec::new(),
        };
        if require_single_loop {
            // Join the traces already known, going right and down so each link is seen once.
            let width = solver.grid.width as isize;
            for index in 0..tile_count {
                let tile = solver.grid.bytes[index];
                if tile == UNKNOWN || tile == WALL {
                    continue;
                }
                for (direction, offset) in [(DOWN, width), (RIGHT, 1)] {
                    let neighbor = index.wrapping_add_signed(offset);
                    if tile & direction != 0 && solver.grid.bytes[neighbor] != UNKNOWN {
                        solver.join(index, neighbor);
                    }
                }
            }
            solver.unions.clear();
        }
        solver
    }

    fn find(&self, mut index: usize) -> usize {
        while self.parent[index] != index {
            index = self.parent[index];
        }
        index
    }

    /// Joins the chains of both traces. Returns the loop length if they were already one chain.
    fn join(&mut self, first: usize, second: usize) -> Option<usize> {
        let first_root = self.find(first);
        let second_root = self.find(second);
        if first_root == second_root {
            return Some(self.size[first_root]);
        }
        let (root, child) = if self.size[first_root] >= self.size[second_root] {
            (first_root, second_root)
        } else {
            (second_root, first_root)
        };
        self.parent[child] = root;
        self.size[root] += self.size[child];
        self.unions.push(child);
        None
    }

    /// Sets the shape of `index`. Returns `false` when it closes a loop that misses some traces.
    fn place(&mut self, index: usize, shape: u8) -> bool {
        self.grid.bytes[index] = shape;
        self.trail.push(index);
        let Some(trace_count) = self.trace_count else {
            return true;
        };
        self.union_marks.push(self.unions.len());
        let mut covers_all = true;
        for ((direction, _), offset) in DIRECTIONS.into_iter().zip(offsets(&self.grid)) {
            if shape & direction == 0 {
                continue;
            }
            let neighbor = index.wrapping_add_signed(offset);
            if self.grid.bytes[neighbor] != UNKNOWN
                && let Some(length) = self.join(index, neighbor)
            {
                covers_all &= length == trace_count;
            }
        }
        covers_all
    }

    /// Reverts every placement after the first `length` entries of the trail.
    fn undo(&mut self, length: usize) {
        while self.trail.len() > length {
            let index = self.trail.pop().unwrap();
            self.grid.bytes[index] = UNKNOWN;
            if self.trace_count.is_none() {
                continue;
            }
            let mark = self.union_marks.pop().unwrap();
            while self.unions.len() > mark {
                let child = self.unions.pop().unwrap();
                let root = self.parent[child];
                self.size[root] -= self.size[child];
                self.parent[child] = child;
            }
        }
    }

    /// Queues the damaged neighbors of `index`: only they can be affected by its shape.
    fn push_unknown_neighbors(&mut self, index: usize) {
        for offset in offsets(&self.grid) {
            let neighbor = index.wrapping_add_signed(offset);
            if self.grid.bytes[neighbor] == UNKNOWN {
                self.pending.push(neighbor);
            }
        }
    }

    /// Places every forced shape, starting from the queued tiles.
    /// Returns `false` when a damaged trace has no possible shape left or a short loop closes.
    fn deduce(&mut self) -> bool {
        while let Some(index) = self.pending.pop() {
            if self.grid.bytes[index] != UNKNOWN {
                continue;
            }
            let (shapes, count) = candidates(&self.grid, index);
            match count {
                0 => {
                    self.pending.clear();
                    return false;
                }
                1 => {
                    if !self.place(index, shapes[0]) {
                        self.pending.clear();
                        return false;
                    }
                    self.push_unknown_neighbors(index);
                }
                _ => {}
            }
        }
        true
    }

    /// Damaged trace with the fewest possible shapes (two when any exists), scanning from `from`.
    /// Returns it with the first damaged trace seen, which bounds every later scan.
    /// `None` when no damaged trace is left.
    fn branch_tile(&self, from: usize) -> Option<(usize, [u8; 6], usize, usize)> {
        let mut best: Option<(usize, [u8; 6], usize)> = None;
        let mut first_unknown = None;
        for index in from..self.grid.bytes.len() {
            if self.grid.bytes[index] != UNKNOWN {
                continue;
            }
            first_unknown.get_or_insert(index);
            let (shapes, count) = candidates(&self.grid, index);
            if best.is_none_or(|(_, _, best_count)| count < best_count) {
                best = Some((index, shapes, count));
                if count == 2 {
                    break;
                }
            }
        }
        let (index, shapes, count) = best?;
        Some((index, shapes, count, first_unknown.unwrap()))
    }

    /// Depth-first search: deduce, branch on the tightest damaged trace, undo on failure.
    fn solve(&mut self, from: usize) -> Option<u64> {
        let start = self.trail.len();
        if self.deduce() {
            let Some((index, shapes, count, first_unknown)) = self.branch_tile(from) else {
                return Some(score(&self.grid));
            };
            let after_deduce = self.trail.len();
            for &shape in &shapes[..count] {
                if self.place(index, shape) {
                    self.push_unknown_neighbors(index);
                    if let Some(total) = self.solve(first_unknown) {
                        return Some(total);
                    }
                }
                self.undo(after_deduce);
            }
        }
        self.undo(start);
        None
    }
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
    let width = grid.width as usize;
    let mut total = 0;
    for (index, &shape) in grid.bytes.iter().enumerate() {
        let time = print_time(shape);
        if time == 0 {
            continue;
        }
        // The border is one tile wide, so the first real tile has factor 1.
        let row = index / width - 1;
        let column = index % width - 1;
        total += time * (1 + row as u64 + 1000 * column as u64);
    }
    total
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut solver = Solver::new(input, false);
    solver.deduce();
    Some(score(&solver.grid))
}

pub fn part_two(input: &str) -> Option<u64> {
    Solver::new(input, true).solve(0)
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
