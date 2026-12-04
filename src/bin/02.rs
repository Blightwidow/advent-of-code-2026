advent_of_code::solution!(2);

const LOOP_SIZE: u64 = 6;

fn waypoint_position(color: u8) -> Option<u64> {
    match color {
        b'r' => Some(LOOP_SIZE),
        b'o' => Some(1),
        b'y' => Some(2),
        b'g' => Some(3),
        b'b' => Some(4),
        b'v' => Some(5),
        _ => None,
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut position = LOOP_SIZE;
    let mut total_distance = 0;
    for target in input.bytes().filter_map(waypoint_position) {
        // Shift by one so same color gives a full loop, not zero.
        total_distance += (target + LOOP_SIZE - position - 1) % LOOP_SIZE + 1;
        position = target;
    }
    Some(total_distance)
}

pub fn part_two(input: &str) -> Option<u64> {
    // Indexed by waypoint position (1..=LOOP_SIZE), slot 0 unused.
    let mut counts = [0u64; LOOP_SIZE as usize + 1];
    for position in input.bytes().filter_map(waypoint_position) {
        counts[position as usize] += 1;
    }

    let mut remaining: u64 = counts.iter().sum();
    let mut position = LOOP_SIZE;
    let mut total_distance = 0;
    while remaining > 0 {
        // Furthest reachable color first: a full loop, then one short, and so on.
        let (distance, target) = (1..=LOOP_SIZE)
            .rev()
            .map(|distance| (distance, (position + distance - 1) % LOOP_SIZE + 1))
            .find(|&(_, target)| counts[target as usize] > 0)?;
        let count = counts[target as usize];
        // One move of `distance` to get there, then a full loop per repeat.
        total_distance += distance + LOOP_SIZE * (count - 1);
        remaining -= count;
        counts[target as usize] = 0;
        position = target;
    }
    Some(total_distance)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(25));
    }
}
