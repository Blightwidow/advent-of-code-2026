use advent_of_code::util::point::*;

advent_of_code::solution!(6);

const MAX_WIRES: usize = 4;

/// Wires of each light, indexed by light ID. Lights sit on a square grid: four wires at most.
struct Neighbors {
    adjacent: Vec<[u16; MAX_WIRES]>,
    degree: Vec<u8>,
}

impl Neighbors {
    fn len(&self) -> usize {
        self.adjacent.len()
    }

    fn iter(&self) -> impl Iterator<Item = &[u16]> {
        (0..self.len()).map(|light| &self[light])
    }

    fn connect(&mut self, light: usize, other: usize) {
        let needed = light.max(other) + 1;
        if self.adjacent.len() < needed {
            self.adjacent.resize(needed, [0; MAX_WIRES]);
            self.degree.resize(needed, 0);
        }
        for (from, to) in [(light, other), (other, light)] {
            self.adjacent[from][usize::from(self.degree[from])] = to as u16;
            self.degree[from] += 1;
        }
    }
}

impl std::ops::Index<usize> for Neighbors {
    type Output = [u16];

    fn index(&self, light: usize) -> &[u16] {
        &self.adjacent[light][..usize::from(self.degree[light])]
    }
}

fn read_number(bytes: &[u8], mut position: usize) -> (usize, usize) {
    let mut number = 0;
    while position < bytes.len() && bytes[position].is_ascii_digit() {
        number = number * 10 + usize::from(bytes[position] - b'0');
        position += 1;
    }
    (number, position)
}

fn parse(input: &str) -> Neighbors {
    let bytes = input.as_bytes();
    let mut neighbors = Neighbors {
        adjacent: Vec::new(),
        degree: Vec::new(),
    };
    let mut position = 0;
    while position < bytes.len() {
        let (light, after_light) = read_number(bytes, position);
        position = after_light + 1; // skip '-'
        loop {
            let (other, after_other) = read_number(bytes, position);
            neighbors.connect(light, other);
            position = after_other + 1; // skip ',' or '\n'
            if after_other >= bytes.len() || bytes[after_other] == b'\n' {
                break;
            }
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

/// Wire count from `start` to every light, into `distance`. Distance equals Manhattan distance.
fn wire_distances(neighbors: &Neighbors, start: u16, distance: &mut [u16], queue: &mut Vec<u16>) {
    distance.fill(u16::MAX);
    queue.clear();
    queue.push(start);
    distance[usize::from(start)] = 0;
    let mut head = 0;
    while head < queue.len() {
        let light = queue[head];
        head += 1;
        let next_distance = distance[usize::from(light)] + 1;
        for &other in &neighbors[usize::from(light)] {
            if distance[usize::from(other)] == u16::MAX {
                distance[usize::from(other)] = next_distance;
                queue.push(other);
            }
        }
    }
}

/// Place the target using the grid's own frame, given by the distances to two adjacent corners
/// (`row + column` and `row + last - column`), then flip / rotate it onto the three anchors.
fn locate(neighbors: &Neighbors, anchors: [(u16, Point); 3], target: u16) -> Option<Point> {
    let light_count = neighbors.len();
    if usize::from(target) >= light_count {
        return None;
    }
    let side = neighbors
        .iter()
        .filter(|list| !list.is_empty())
        .count()
        .isqrt();
    let last = side as i32 - 1;

    let mut distances = vec![0; 2 * light_count];
    let (from_first, from_second) = distances.split_at_mut(light_count);
    let mut queue = Vec::with_capacity(light_count);

    let first_corner = neighbors.iter().position(|list| list.len() == 2)? as u16;
    wire_distances(neighbors, first_corner, from_first, &mut queue);
    // Of the other corners, the adjacent ones are `last` wires away, the opposite one twice that.
    let second_corner = (0..light_count)
        .find(|&light| neighbors[light].len() == 2 && i32::from(from_first[light]) == last)?
        as u16;
    wire_distances(neighbors, second_corner, from_second, &mut queue);

    let grid_position = |light: u16| {
        let from_first = i32::from(from_first[usize::from(light)]);
        let from_second = i32::from(from_second[usize::from(light)]);
        let column = (from_first - from_second + last) / 2;
        (from_first - column, column)
    };
    let anchor_positions = anchors.map(|(light, _)| grid_position(light));
    let target_position = grid_position(target);

    for swap in [false, true] {
        for row_sign in [1, -1] {
            for column_sign in [1, -1] {
                let orient = |(row, column): (i32, i32)| {
                    let (first, second) = if swap { (column, row) } else { (row, column) };
                    (row_sign * first, column_sign * second)
                };
                let (anchor_x, anchor_y) = orient(anchor_positions[0]);
                let (offset_x, offset_y) = (anchors[0].1.x - anchor_x, anchors[0].1.y - anchor_y);
                let place = |position| {
                    let (x, y) = orient(position);
                    Point::new(x + offset_x, y + offset_y)
                };
                if (1..3).all(|index| place(anchor_positions[index]) == anchors[index].1) {
                    return Some(place(target_position));
                }
            }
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
