advent_of_code::solution!(11);

const ITEM_NUMBER: i64 = 2026;

struct Operation {
    value: i64,
    // `true`: acc = value - acc, `false`: acc = acc + value.
    subtract_from: bool,
    threshold: Option<i64>,
    // `true`: run if acc < threshold, `false`: run if acc > threshold.
    less_than: bool,
}

impl Operation {
    fn apply(&self, accumulator: i64) -> i64 {
        let should_run = match self.threshold {
            None => true,
            Some(threshold) if self.less_than => accumulator < threshold,
            Some(threshold) => accumulator > threshold,
        };
        match (should_run, self.subtract_from) {
            (false, _) => accumulator,
            (true, true) => self.value - accumulator,
            (true, false) => accumulator + self.value,
        }
    }
}

type Interval = (i64, i64);

impl Operation {
    // Inclusive range of accumulators for which the operation runs.
    fn run_range(&self) -> Interval {
        match self.threshold {
            None => (i64::MIN, i64::MAX),
            Some(threshold) if self.less_than => (i64::MIN, threshold - 1),
            Some(threshold) => (threshold + 1, i64::MAX),
        }
    }

    // Inclusive range of accumulators for which the operation is skipped.
    fn skip_range(&self) -> Interval {
        match self.threshold {
            None => (1, 0),
            Some(threshold) if self.less_than => (threshold, i64::MAX),
            Some(threshold) => (i64::MIN, threshold),
        }
    }

    // Splits `results` (sorted) into two sorted lists of accumulators before this operation:
    // `transformed` where the operation ran, `skipped` where it did not.
    fn predecessors(
        &self,
        results: &[Interval],
        transformed: &mut Vec<Interval>,
        skipped: &mut Vec<Interval>,
    ) {
        let (run_start, run_end) = self.run_range();
        let (skip_start, skip_end) = self.skip_range();
        for &(start, end) in results {
            let (before_start, before_end) = if self.subtract_from {
                (self.value - end, self.value - start)
            } else {
                (start - self.value, end - self.value)
            };
            let (before_start, before_end) = (before_start.max(run_start), before_end.min(run_end));
            if before_start <= before_end {
                transformed.push((before_start, before_end));
            }
            let (kept_start, kept_end) = (start.max(skip_start), end.min(skip_end));
            if kept_start <= kept_end {
                skipped.push((kept_start, kept_end));
            }
        }
        if self.subtract_from {
            transformed.reverse();
        }
    }
}

fn push_coalesced(output: &mut Vec<Interval>, interval: Interval) {
    match output.last_mut() {
        Some(last) if interval.0 <= last.1 + 1 => last.1 = last.1.max(interval.1),
        _ => output.push(interval),
    }
}

// Two sorted lists into one sorted list, merging touching intervals on the way.
fn merge_coalesce(first: &[Interval], second: &[Interval], output: &mut Vec<Interval>) {
    let (mut first_index, mut second_index) = (0, 0);
    while first_index < first.len() && second_index < second.len() {
        if first[first_index] <= second[second_index] {
            push_coalesced(output, first[first_index]);
            first_index += 1;
        } else {
            push_coalesced(output, second[second_index]);
            second_index += 1;
        }
    }
    for &interval in &first[first_index..] {
        push_coalesced(output, interval);
    }
    for &interval in &second[second_index..] {
        push_coalesced(output, interval);
    }
}

fn count_origins(operations: &[Operation], result: i64) -> u64 {
    let mut intervals = vec![(result, result)];
    let mut next = Vec::new();
    let mut transformed = Vec::new();
    let mut skipped = Vec::new();
    for operation in operations.iter().rev() {
        transformed.clear();
        skipped.clear();
        next.clear();
        operation.predecessors(&intervals, &mut transformed, &mut skipped);
        merge_coalesce(&transformed, &skipped, &mut next);
        std::mem::swap(&mut intervals, &mut next);
    }
    intervals
        .iter()
        .map(|&(start, end)| (end - start + 1) as u64)
        .sum()
}

fn parse(input: &str) -> Vec<Operation> {
    input
        .lines()
        .map(|line| {
            let tokens: Vec<&str> = line.split_whitespace().collect();
            let subtract_from = tokens[2] != "acc";
            let value = if subtract_from { tokens[2] } else { tokens[4] };
            let (threshold, less_than) = match tokens.get(5) {
                Some(_) => (Some(tokens[8].parse().unwrap()), tokens[7] == "<"),
                None => (None, false),
            };
            Operation {
                value: value.parse().unwrap(),
                subtract_from,
                threshold,
                less_than,
            }
        })
        .collect()
}

pub fn part_one(input: &str) -> Option<i64> {
    let operations = parse(input);
    Some(
        operations
            .iter()
            .fold(ITEM_NUMBER, |accumulator, operation| {
                operation.apply(accumulator)
            }),
    )
}

pub fn part_two(input: &str) -> Option<u64> {
    let operations = parse(input);
    Some(count_origins(&operations, ITEM_NUMBER))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(3545));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(40));
    }
}
