use advent_of_code::util::point::*;

advent_of_code::solution!(6);

type Neighbors = Vec<Vec<u16>>;

fn parse(input: &str) -> Neighbors {
    let mut neighbors: Neighbors = Vec::new();
    for line in input.lines() {
        let Some((light, connected)) = line.split_once('-') else {
            continue;
        };
        let light: usize = light.parse().unwrap();
        for other in connected.split(',') {
            let other: usize = other.parse().unwrap();
            let needed = light.max(other) + 1;
            if neighbors.len() < needed {
                neighbors.resize(needed, Vec::new());
            }
            neighbors[light].push(other as u16);
            neighbors[other].push(light as u16);
        }
    }
    neighbors
}

const NO_LIGHT: u16 = u16::MAX;

/// Step one row inward from the side-by-side pair (`left`, `current`).
/// `current` has two unknown neighbors left: its right one and the one below.
/// Same for `left`: its far-left one and the one below.
/// Only the two lights below are adjacent to each other.
fn step_inward(
    neighbors: &Neighbors,
    left: u16,
    current: u16,
    above_left: u16,
    above_current: u16,
) -> Option<(u16, u16)> {
    for &below_current in &neighbors[usize::from(current)] {
        if below_current == above_current || below_current == left {
            continue;
        }
        for &below_left in &neighbors[usize::from(left)] {
            if below_left == above_left || below_left == current {
                continue;
            }
            if neighbors[usize::from(below_current)].contains(&below_left) {
                return Some((below_left, below_current));
            }
        }
    }
    None
}

pub fn part_one(input: &str) -> Option<u64> {
    let neighbors = parse(input);
    let light_count = neighbors.iter().filter(|list| !list.is_empty()).count();
    let side = light_count.isqrt();
    let half = side / 2;

    // Corner = only light with two wires.
    let corner = neighbors.iter().position(|list| list.len() == 2)? as u16;

    // Walk along the edge until the middle one. Edge lights have at most three wires,
    // inner lights have four.
    let mut current = *neighbors[usize::from(corner)].first()?;
    let mut previous = corner;
    // `current` at edge index 1, `previous` at index 0.
    for _ in 1..half {
        let next = *neighbors[usize::from(current)].iter().find(|&&candidate| {
            candidate != previous && neighbors[usize::from(candidate)].len() <= 3
        })?;
        previous = current;
        current = next;
    }
    let mut left = previous;

    // Step inward row by row, keeping the pair (left, current) side by side.
    let mut above_left = NO_LIGHT;
    let mut above_current = NO_LIGHT;
    for _ in 0..half {
        let (below_left, below_current) =
            step_inward(&neighbors, left, current, above_left, above_current)?;
        above_left = left;
        above_current = current;
        left = below_left;
        current = below_current;
    }
    Some(u64::from(current))
}

const TARGET_LIGHT: u16 = 2026;
const ANCHORS: [(u16, Point); 3] = [
    (1, Point::new(47, 30)),
    (2, Point::new(29, 59)),
    (3, Point::new(56, 35)),
];

/// Wire count from `start` to every light.
fn wire_distances(neighbors: &Neighbors, start: u16) -> Vec<i32> {
    let mut distance = vec![-1; neighbors.len()];
    let mut queue = vec![start];
    distance[usize::from(start)] = 0;
    let mut head = 0;
    while head < queue.len() {
        let light = queue[head];
        head += 1;
        for &other in &neighbors[usize::from(light)] {
            if distance[usize::from(other)] < 0 {
                distance[usize::from(other)] = distance[usize::from(light)] + 1;
                queue.push(other);
            }
        }
    }
    distance
}

/// Wire distance equals Manhattan distance. Every point at the given distance from all the
/// known points, scanned on the diamond around the nearest one.
fn candidates(known: &[(Point, i32)]) -> Vec<Point> {
    let &(center, radius) = known.iter().min_by_key(|(_, wires)| wires).unwrap();
    let mut found = Vec::new();
    for offset_x in -radius..=radius {
        let offset_y = radius - offset_x.abs();
        let signs: &[i32] = if offset_y == 0 { &[1] } else { &[1, -1] };
        for &sign in signs {
            let point = Point::new(center.x + offset_x, center.y + sign * offset_y);
            if known
                .iter()
                .all(|&(other, wires)| point.manhattan(other) == wires)
            {
                found.push(point);
            }
        }
    }
    found
}

/// Three anchors can leave a diagonal of candidates. A light that is itself located without
/// ambiguity acts as a fourth anchor and cuts the diagonal down.
fn locate(neighbors: &Neighbors, anchors: [(u16, Point); 3], target: u16) -> Option<Point> {
    if usize::from(target) >= neighbors.len() {
        return None;
    }
    let from_anchors = anchors.map(|(light, _)| wire_distances(neighbors, light));
    let from_target = wire_distances(neighbors, target);

    let known_for = |light: usize| -> Vec<(Point, i32)> {
        (0..3)
            .map(|index| (anchors[index].1, from_anchors[index][light]))
            .collect()
    };
    let target_candidates = candidates(&known_for(usize::from(target)));
    if let [only] = target_candidates[..] {
        return Some(only);
    }

    for helper in (0..neighbors.len()).filter(|&light| !neighbors[light].is_empty()) {
        let helper_candidates = candidates(&known_for(helper));
        let [helper_point] = helper_candidates[..] else {
            continue;
        };
        let mut remaining = target_candidates
            .iter()
            .filter(|point| point.manhattan(helper_point) == from_target[helper]);
        if let (Some(&only), None) = (remaining.next(), remaining.next()) {
            return Some(only);
        }
    }
    None
}

pub fn part_two(input: &str) -> Option<String> {
    let point = locate(&parse(input), ANCHORS, TARGET_LIGHT)?;
    Some(format!("{},{}", point.x, point.y))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let neighbors = parse(&advent_of_code::template::read_file("examples", DAY));
        let anchors = [
            (1, Point::new(11, 20)),
            (2, Point::new(10, 22)),
            (3, Point::new(12, 20)),
        ];
        assert_eq!(locate(&neighbors, anchors, 7), Some(Point::new(12, 22)));
    }
}
