use advent_of_code::util::grid::*;
use advent_of_code::util::hash::*;
use advent_of_code::util::heap::*;

advent_of_code::solution!(10);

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

/// Fewest broadcast instructions to get every robot on a shelter at the same time.
/// Each robot is walled off from the others, so robots never collide.
/// A* over the positions of all robots; the heuristic is the largest distance to a shelter.
fn broadcast_cost(region: &str) -> Option<u64> {
    let (grid, robots, shelters) = parse_region(region);
    let width = grid.width as usize;
    let offsets = [width.wrapping_neg(), width, 1usize.wrapping_neg(), 1];
    let shelter_distances = distances_from(&grid, &shelters);
    let heuristic = |state: &[usize]| -> u32 {
        state
            .iter()
            .map(|&position| shelter_distances[position])
            .max()
            .unwrap_or(0)
    };

    let start_heuristic = heuristic(&robots);
    if start_heuristic == u32::MAX {
        return None;
    }

    let mut best_cost: FastMap<Vec<usize>, u32> = FastMap::new();
    best_cost.insert(robots.clone(), 0);
    let mut heap = MinHeap::new();
    heap.push(start_heuristic, (0, robots));

    while let Some((_, (cost, state))) = heap.pop() {
        if best_cost[&state] < cost {
            continue;
        }
        if heuristic(&state) == 0 {
            return Some(u64::from(cost));
        }
        for offset in offsets {
            let next_state: Vec<usize> = state
                .iter()
                .map(|&position| {
                    let next = position.wrapping_add(offset);
                    if grid.bytes[next] == b'#' {
                        position
                    } else {
                        next
                    }
                })
                .collect();
            let next_cost = cost + 1;
            if best_cost
                .get(&next_state)
                .is_none_or(|&known| next_cost < known)
            {
                best_cost.insert(next_state.clone(), next_cost);
                heap.push(next_cost + heuristic(&next_state), (next_cost, next_state));
            }
        }
    }
    None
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
