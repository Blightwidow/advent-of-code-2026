use advent_of_code::util::hash::*;
use std::collections::VecDeque;

advent_of_code::solution!(5);

const PART_ONE_PRESSES: u32 = 3;
const FOUR_DIGITS_LIMIT: u64 = 10_000;

enum Button {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(String, String),
    Octal,
    Backspace,
}

impl Button {
    fn parse(token: &str) -> Option<Self> {
        let inner = token.strip_prefix('[')?.strip_suffix(']')?;
        Some(match inner {
            "oct" => Self::Octal,
            "bksp" => Self::Backspace,
            _ => {
                if let Some(factor) = inner.strip_prefix('*') {
                    Self::Multiply(factor.parse().ok()?)
                } else if let Some(divisor) = inner.strip_prefix('/') {
                    Self::Divide(divisor.parse().ok()?)
                } else if let Some((from, to)) = inner.split_once("->") {
                    Self::Replace(from.to_string(), to.to_string())
                } else {
                    Self::Append(inner.parse().ok()?)
                }
            }
        })
    }

    fn press(&self, value: u64) -> Option<u64> {
        match self {
            Self::Append(digits) if value == 0 => Some(*digits),
            Self::Append(digits) => format!("{value}{digits}").parse().ok(),
            Self::Multiply(factor) => value.checked_mul(*factor),
            Self::Divide(divisor) => value.checked_div(*divisor),
            Self::Replace(from, to) => value.to_string().replace(from, to).parse().ok(),
            Self::Octal => format!("{value:o}").parse().ok(),
            Self::Backspace => Some(value / 10),
        }
    }
}

fn parse_buttons(input: &str) -> Option<Vec<Button>> {
    input.split_whitespace().map(Button::parse).collect()
}

fn reachable_sum(input: &str, max_presses: u32, display_limit: u64) -> Option<u64> {
    let buttons = parse_buttons(input)?;
    let mut reachable = FastSet::build([0u64]);
    let mut queue = VecDeque::from([(0u64, 0u32)]);

    while let Some((value, presses)) = queue.pop_front() {
        if presses == max_presses {
            continue;
        }
        for button in &buttons {
            if let Some(next) = button.press(value)
                && next < display_limit
                && reachable.insert(next)
            {
                queue.push_back((next, presses + 1));
            }
        }
    }

    Some(reachable.iter().sum())
}

pub fn part_one(input: &str) -> Option<u64> {
    reachable_sum(input, PART_ONE_PRESSES, u64::MAX)
}

pub fn part_two(input: &str) -> Option<u64> {
    reachable_sum(input, u32::MAX, FOUR_DIGITS_LIMIT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}
