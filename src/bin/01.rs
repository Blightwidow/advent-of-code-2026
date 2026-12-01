advent_of_code::solution!(1);

const ID_COUNT: usize = 1000;

/// Product of the three IDs with the lowest rank. Absent IDs are skipped.
fn product_of_three_best(input: &str, rank: fn(u16) -> i32) -> Option<u64> {
    let mut occurrences = [0u16; ID_COUNT];
    for line in input.lines() {
        occurrences[line.parse::<usize>().ok()?] += 1;
    }

    let mut best_three = [(i32::MAX, 0u64); 3];
    for (id, &count) in occurrences.iter().enumerate() {
        if count == 0 {
            continue;
        }
        let candidate_rank = rank(count);
        if candidate_rank < best_three[2].0 {
            best_three[2] = (candidate_rank, id as u64);
            best_three.sort_unstable_by_key(|&(rank, _)| rank);
        }
    }

    if best_three[2].0 == i32::MAX {
        return None;
    }
    Some(best_three.iter().map(|&(_, id)| id).product())
}

pub fn part_one(input: &str) -> Option<u64> {
    product_of_three_best(input, |count| -i32::from(count))
}

pub fn part_two(input: &str) -> Option<u64> {
    product_of_three_best(input, i32::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
