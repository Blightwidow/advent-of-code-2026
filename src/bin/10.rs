use advent_of_code::util::grid::*;

advent_of_code::solution!(10);

/// Hasher for a single packed `u64`: one multiply, then fold the strong high bits into the low bits.
#[derive(Default)]
struct PackedHasher(u64);

impl std::hash::Hasher for PackedHasher {
    fn write(&mut self, _bytes: &[u8]) {
        unreachable!("only u64 keys are hashed");
    }

    fn write_u64(&mut self, value: u64) {
        let product = value.wrapping_mul(0x517c_c1b7_2722_0a95);
        self.0 = product ^ (product >> 32);
    }

    fn finish(&self) -> u64 {
        self.0
    }
}

/// Distance of every tile from the nearest of `starts`. Walls fence each region, so no bounds checks needed.
fn distances_from(grid: &Grid<u8>, starts: &[usize]) -> Vec<u32> {
    let width = grid.width as usize;
    let mut distances = vec![u32::MAX; grid.bytes.len()];
    let mut queue = Vec::with_capacity(grid.bytes.len());
    for &start in starts {
        distances[start] = 0;
        queue.push(start);
    }

    let mut head = 0;
    while head < queue.len() {
        let current = queue[head];
        head += 1;
        for next in [current - 1, current + 1, current - width, current + width] {
            if grid.bytes[next] != b'#' && distances[next] == u32::MAX {
                distances[next] = distances[current] + 1;
                queue.push(next);
            }
        }
    }
    distances
}

/// Grid plus the indices of every robot and every shelter.
fn parse_region(region: &str) -> (Grid<u8>, Vec<usize>, Vec<usize>) {
    let grid = Grid::parse(region.trim_end());
    let find_all = |needle: u8| -> Vec<usize> {
        (0..grid.bytes.len())
            .filter(|&index| grid.bytes[index] == needle)
            .collect()
    };
    let robots = find_all(b'@');
    let shelters = find_all(b'S');
    (grid, robots, shelters)
}

/// Fewest instructions to put every robot on its own shelter.
fn region_cost(region: &str) -> Option<u64> {
    let (grid, robots, shelters) = parse_region(region);

    let distance_table: Vec<Vec<u32>> = robots
        .iter()
        .map(|&robot| {
            let distances = distances_from(&grid, &[robot]);
            shelters.iter().map(|&shelter| distances[shelter]).collect()
        })
        .collect();

    // best[mask]: cheapest way to send the first `mask.count_ones()` robots to the shelters in `mask`.
    let mut best = vec![u64::MAX; 1 << shelters.len()];
    best[0] = 0;
    for mask in 0..best.len() {
        if best[mask] == u64::MAX {
            continue;
        }
        let robot = mask.count_ones() as usize;
        if robot == robots.len() {
            continue;
        }
        for (shelter, &distance) in distance_table[robot].iter().enumerate() {
            if mask & (1 << shelter) == 0 && distance != u32::MAX {
                let next_mask = mask | (1 << shelter);
                best[next_mask] = best[next_mask].min(best[mask] + u64::from(distance));
            }
        }
    }

    (0..best.len())
        .filter(|mask| mask.count_ones() as usize == robots.len())
        .map(|mask| best[mask])
        .filter(|&cost| cost != u64::MAX)
        .min()
}

pub fn part_one(input: &str) -> Option<u64> {
    input
        .split("\n\n")
        .try_fold(1, |product, region| Some(product * region_cost(region)?))
}

/// Set of packed positions: a bitset when the key space is small, hashed otherwise.
enum VisitedSet {
    Bits(Vec<u64>),
    Hashed(std::collections::HashSet<u64, std::hash::BuildHasherDefault<PackedHasher>>),
}

impl VisitedSet {
    fn new(key_bits: u32) -> Self {
        if key_bits <= 25 {
            Self::Bits(vec![0; 1 << key_bits.saturating_sub(6)])
        } else {
            Self::Hashed(Default::default())
        }
    }

    fn contains(&self, key: u64) -> bool {
        match self {
            Self::Bits(words) => words[(key >> 6) as usize] >> (key & 63) & 1 != 0,
            Self::Hashed(keys) => keys.contains(&key),
        }
    }

    /// Returns whether the key was newly added.
    fn insert(&mut self, key: u64) -> bool {
        match self {
            Self::Bits(words) => {
                let word = &mut words[(key >> 6) as usize];
                let bit = 1u64 << (key & 63);
                let is_new = *word & bit == 0;
                *word |= bit;
                is_new
            }
            Self::Hashed(keys) => keys.insert(key),
        }
    }
}

/// Cells reachable from `start`, in BFS order.
fn reachable_cells(grid: &Grid<u8>, start: usize) -> Vec<usize> {
    let width = grid.width as usize;
    let mut seen = vec![false; grid.bytes.len()];
    seen[start] = true;
    let mut cells = vec![start];
    let mut head = 0;
    while head < cells.len() {
        let current = cells[head];
        head += 1;
        for next in [current - 1, current + 1, current - width, current + width] {
            if grid.bytes[next] != b'#' && !seen[next] {
                seen[next] = true;
                cells.push(next);
            }
        }
    }
    cells
}

/// Largest number of position pairs for which the exact pair table is still worth building.
const PAIR_TABLE_LIMIT: usize = 150_000;

/// Exact fewest instructions that take each pair of robots onto their shelters together.
/// A lower bound for the whole group, since a word that solves everyone solves every pair.
struct PairHeuristic {
    cell_counts: Vec<usize>,
    // (first robot, second robot, offset into `distances`)
    pairs: Vec<(usize, usize, usize)>,
    distances: Vec<u16>,
}

impl PairHeuristic {
    /// Backward BFS from the shelters over each pair's joint positions.
    fn new(
        cell_counts: &[usize],
        stride: usize,
        transitions: &[u16],
        shelter_locals: &[Vec<u16>],
    ) -> Self {
        let robot_count = cell_counts.len();
        // predecessors[((robot * 4 + direction) * stride + local) * 2 + slot]: cells that move
        // onto `local`. Only the cell behind it and `local` itself (against a wall) can.
        let mut predecessors = vec![u16::MAX; robot_count * 4 * stride * 2];
        for robot in 0..robot_count {
            for direction in 0..4 {
                for local in 0..cell_counts[robot] {
                    let target = usize::from(transitions[(robot * 4 + direction) * stride + local]);
                    let base = ((robot * 4 + direction) * stride + target) * 2;
                    let slot = usize::from(predecessors[base] != u16::MAX);
                    predecessors[base + slot] = local as u16;
                }
            }
        }

        let mut pairs = Vec::new();
        let mut distances: Vec<u16> = Vec::new();
        let mut queue: Vec<u32> = Vec::new();
        for first in 0..robot_count {
            for second in first + 1..robot_count {
                let second_count = cell_counts[second];
                let offset = distances.len();
                distances.resize(offset + cell_counts[first] * second_count, u16::MAX);
                let table = &mut distances[offset..];
                queue.clear();
                for &first_goal in &shelter_locals[first] {
                    for &second_goal in &shelter_locals[second] {
                        let index =
                            usize::from(first_goal) * second_count + usize::from(second_goal);
                        table[index] = 0;
                        queue.push(index as u32);
                    }
                }
                let mut head = 0;
                while head < queue.len() {
                    let state = queue[head] as usize;
                    head += 1;
                    let (first_local, second_local) = (state / second_count, state % second_count);
                    let next_distance = table[state] + 1;
                    for direction in 0..4 {
                        let first_base = ((first * 4 + direction) * stride + first_local) * 2;
                        let second_base = ((second * 4 + direction) * stride + second_local) * 2;
                        for first_slot in 0..2 {
                            let before_first = predecessors[first_base + first_slot];
                            if before_first == u16::MAX {
                                continue;
                            }
                            for second_slot in 0..2 {
                                let before_second = predecessors[second_base + second_slot];
                                if before_second == u16::MAX {
                                    continue;
                                }
                                let index = usize::from(before_first) * second_count
                                    + usize::from(before_second);
                                if table[index] == u16::MAX {
                                    table[index] = next_distance;
                                    queue.push(index as u32);
                                }
                            }
                        }
                    }
                }
                pairs.push((first, second, offset));
            }
        }
        Self {
            cell_counts: cell_counts.to_vec(),
            pairs,
            distances,
        }
    }

    /// Lower bound for the positions `locals`; `u32::MAX` when some pair can never finish.
    fn bound(&self, locals: &[usize]) -> u32 {
        let mut bound = 0;
        for &(first, second, offset) in &self.pairs {
            let distance =
                self.distances[offset + locals[first] * self.cell_counts[second] + locals[second]];
            if distance == u16::MAX {
                return u32::MAX;
            }
            bound = bound.max(u32::from(distance));
        }
        bound
    }
}

/// Fewest broadcast instructions to get every robot on a shelter at the same time.
/// Each robot is walled off from the others, so robots never collide.
///
/// A* over the positions of all robots. Each robot's reachable cells are numbered locally so the
/// joint position packs into one `u64`, and a move is one table lookup per robot.
/// The heuristic is the larger of the longest single-robot distance to a shelter and, when the
/// mazes are small enough, the exact pair distances.
fn broadcast_cost(region: &str) -> Option<u64> {
    let (grid, robots, shelters) = parse_region(region);
    let width = grid.width as usize;
    let offsets = [width.wrapping_neg(), width, 1usize.wrapping_neg(), 1];
    let shelter_distances = distances_from(&grid, &shelters);

    let orders: Vec<Vec<usize>> = robots
        .iter()
        .map(|&robot| reachable_cells(&grid, robot))
        .collect();
    let stride = orders.iter().map(Vec::len).max()?;
    let bits = usize::BITS - (stride - 1).leading_zeros();
    assert!(
        robots.len() as u32 * bits <= u64::BITS,
        "joint position does not fit in a u64"
    );
    let mask = (1u64 << bits) - 1;

    // transitions[(robot * 4 + direction) * stride + local]: local cell after one move.
    let mut transitions = vec![0u16; robots.len() * 4 * stride];
    // heuristics[robot * stride + local]: distance from that cell to the nearest shelter.
    let mut heuristics = vec![0u32; robots.len() * stride];
    let mut local_of = vec![u16::MAX; grid.bytes.len()];
    for (robot, order) in orders.iter().enumerate() {
        for (local, &cell) in order.iter().enumerate() {
            local_of[cell] = local as u16;
        }
        for (local, &cell) in order.iter().enumerate() {
            heuristics[robot * stride + local] = shelter_distances[cell];
            for (direction, offset) in offsets.into_iter().enumerate() {
                let next = cell.wrapping_add(offset);
                let target = if grid.bytes[next] == b'#' { cell } else { next };
                transitions[(robot * 4 + direction) * stride + local] = local_of[target];
            }
        }
        for &cell in order {
            local_of[cell] = u16::MAX;
        }
    }

    // Every robot starts on local cell 0, so the start key is 0.
    let start_heuristic = (0..robots.len())
        .map(|robot| heuristics[robot * stride])
        .max()?;
    if start_heuristic == u32::MAX {
        return None;
    }

    let shelter_locals: Vec<Vec<u16>> = (0..robots.len())
        .map(|robot| {
            (0..orders[robot].len() as u16)
                .filter(|&local| heuristics[robot * stride + usize::from(local)] == 0)
                .collect()
        })
        .collect();
    let cell_counts: Vec<usize> = orders.iter().map(Vec::len).collect();
    let pair_heuristic = (stride * stride <= PAIR_TABLE_LIMIT)
        .then(|| PairHeuristic::new(&cell_counts, stride, &transitions, &shelter_locals));
    let mut locals = [0usize; 16];
    assert!(robots.len() <= locals.len(), "too many robots");

    // Cost and heuristic are consistent, so a state is optimal the first time it is popped.
    let mut closed = VisitedSet::new(robots.len() as u32 * bits);
    // Bucket queue indexed by `cost + heuristic`, which never decreases as states are popped.
    let mut buckets: Vec<Vec<(u32, u32, u64)>> = vec![Vec::new(); start_heuristic as usize + 1];
    buckets[start_heuristic as usize].push((0, start_heuristic, 0));
    let mut current = start_heuristic as usize;

    loop {
        while buckets[current].is_empty() {
            current += 1;
            if current == buckets.len() {
                return None;
            }
        }
        let (cost, heuristic, key) = buckets[current].pop()?;
        if heuristic == 0 {
            return Some(u64::from(cost));
        }
        if !closed.insert(key) {
            continue;
        }
        let next_cost = cost + 1;
        for direction in 0..4 {
            let mut next_key = 0u64;
            let mut next_heuristic = 0;
            for robot in 0..robots.len() {
                let shift = robot as u32 * bits;
                let local = ((key >> shift) & mask) as usize;
                let next_local = transitions[(robot * 4 + direction) * stride + local];
                next_key |= u64::from(next_local) << shift;
                locals[robot] = usize::from(next_local);
                next_heuristic =
                    next_heuristic.max(heuristics[robot * stride + usize::from(next_local)]);
            }
            if let Some(pair_heuristic) = &pair_heuristic {
                next_heuristic = next_heuristic.max(pair_heuristic.bound(&locals[..robots.len()]));
            }
            if next_heuristic != u32::MAX && !closed.contains(next_key) {
                let priority = (next_cost + next_heuristic) as usize;
                if priority >= buckets.len() {
                    buckets.resize(priority + 1, Vec::new());
                }
                buckets[priority].push((next_cost, next_heuristic, next_key));
            }
        }
    }
}

pub fn part_two(input: &str) -> Option<u64> {
    input
        .split("\n\n")
        .try_fold(1, |product, region| Some(product * broadcast_cost(region)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(48384));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(11424));
    }
}
