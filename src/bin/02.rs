advent_of_code::solution!(2);

const LOOP_SIZE: u8 = 6;
const NOT_A_WAYPOINT: u8 = 0;
const HISTOGRAM_COUNT: usize = 4;

/// Waypoint position per byte (1..=LOOP_SIZE), `NOT_A_WAYPOINT` for every other byte.
const WAYPOINT_POSITIONS: [u8; 256] = {
    let mut positions = [NOT_A_WAYPOINT; 256];
    positions[b'r' as usize] = LOOP_SIZE;
    positions[b'o' as usize] = 1;
    positions[b'y' as usize] = 2;
    positions[b'g' as usize] = 3;
    positions[b'b' as usize] = 4;
    positions[b'v' as usize] = 5;
    positions
};

pub fn part_one(input: &str) -> Option<u64> {
    // Each move is `target - position`, plus a full loop when target <= position.
    // The differences telescope to `last - LOOP_SIZE`, so only count the loop wraps.
    let mut position = LOOP_SIZE;
    let mut loop_wraps = 0u64;
    for byte in input.trim_end().bytes() {
        let target = WAYPOINT_POSITIONS[usize::from(byte)];
        loop_wraps += u64::from(target <= position);
        position = target;
    }
    Some(u64::from(LOOP_SIZE) * loop_wraps + u64::from(position) - u64::from(LOOP_SIZE))
}

pub fn part_two(input: &str) -> Option<u64> {
    // Indexed by waypoint position. Slot `NOT_A_WAYPOINT` soaks up other bytes, branch-free.
    // Four histograms filled in turn, so consecutive equal letters don't wait on each other.
    let mut histograms = [[0u16; LOOP_SIZE as usize + 1]; HISTOGRAM_COUNT];
    let chunks = input.as_bytes().chunks_exact(HISTOGRAM_COUNT);
    let remainder = chunks.remainder();
    for chunk in chunks {
        for (histogram, &byte) in histograms.iter_mut().zip(chunk) {
            histogram[usize::from(WAYPOINT_POSITIONS[usize::from(byte)])] += 1;
        }
    }
    for (histogram, &byte) in histograms.iter_mut().zip(remainder) {
        histogram[usize::from(WAYPOINT_POSITIONS[usize::from(byte)])] += 1;
    }

    let mut counts = [0u16; LOOP_SIZE as usize + 1];
    for histogram in &histograms {
        for (count, partial_count) in counts.iter_mut().zip(histogram) {
            *count += partial_count;
        }
    }
    counts[usize::from(NOT_A_WAYPOINT)] = 0;

    let mut remaining: u16 = counts.iter().sum();
    let mut position = LOOP_SIZE;
    let mut total_distance = 0;
    while remaining > 0 {
        // Furthest reachable color first: a full loop, then one short, and so on.
        let (distance, target) = (1..=LOOP_SIZE)
            .rev()
            .map(|distance| (distance, (position + distance - 1) % LOOP_SIZE + 1))
            .find(|&(_, target)| counts[usize::from(target)] > 0)?;
        let count = counts[usize::from(target)];
        // One move of `distance` to get there, then a full loop per repeat.
        total_distance += u64::from(distance) + u64::from(LOOP_SIZE) * u64::from(count - 1);
        remaining -= count;
        counts[usize::from(target)] = 0;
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
