use advent_of_code::util::parse::*;

advent_of_code::solution!(8);

const PASSWORD_START_OFFSET: usize = 100_000_000_000_000;

struct Parameters<'a> {
    seed: &'a str,
    password_start: usize,
    password_length: usize,
}

fn parse(input: &str) -> Option<Parameters<'_>> {
    let mut lines = input.lines();
    Some(Parameters {
        seed: lines.next()?.strip_prefix("Seed: ")?,
        password_start: lines.next()?.unsigned(),
        password_length: lines.next()?.unsigned(),
    })
}

/// Extend the seed until it holds at least `length` letters, stopping copying once full.
fn extend(seed: &str, length: usize) -> Vec<u8> {
    let mut buffer = Vec::with_capacity(length.max(seed.len()));
    buffer.extend_from_slice(seed.as_bytes());

    let mut step = 1;
    while buffer.len() < length {
        let copy_count = step.min(length - buffer.len());
        for offset in 0..copy_count {
            buffer.push(buffer[2 * step - 2 - offset]);
        }
        step += 1;
    }
    buffer
}

/// Letter at 0-indexed `position` of the extended string, followed back to the seed.
/// Offset `j` in the chunk of step `k` is a copy of index `2k - 2 - j`.
fn letter_at(seed: &[u8], mut position: usize) -> u8 {
    while position >= seed.len() {
        let offset = position - seed.len();
        let completed_steps = (usize::isqrt(8 * offset + 1) - 1) / 2;
        let chunk_offset = offset - completed_steps * (completed_steps + 1) / 2;
        let step = completed_steps + 1;
        position = 2 * step - 2 - chunk_offset;
    }
    seed[position]
}

pub fn part_one(input: &str) -> Option<String> {
    let parameters = parse(input)?;
    let password_end = parameters.password_start - 1 + parameters.password_length;
    let buffer = extend(parameters.seed, password_end);
    String::from_utf8(buffer[parameters.password_start - 1..password_end].to_vec()).ok()
}

pub fn part_two(input: &str) -> Option<String> {
    let parameters = parse(input)?;
    let password_start = parameters.password_start - 1 + PASSWORD_START_OFFSET;
    let letters = (password_start..password_start + parameters.password_length)
        .map(|position| letter_at(parameters.seed.as_bytes(), position))
        .collect();
    String::from_utf8(letters).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("dceacbed".to_string()));
    }

    #[test]
    fn test_letter_at_matches_extend() {
        let seed = "abcde";
        let extended = extend(seed, 5000);
        for (position, &letter) in extended.iter().enumerate() {
            assert_eq!(letter_at(seed.as_bytes(), position), letter);
        }
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("edebcaac".to_string()));
    }
}
