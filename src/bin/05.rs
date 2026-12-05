use advent_of_code::util::hash::*;
use std::collections::VecDeque;

advent_of_code::solution!(5);

const PART_ONE_PRESSES: u32 = 3;
const DISPLAY_LIMIT: usize = 10_000;

#[derive(Clone, Copy)]
enum Button {
    /// `scale` is `10^(digit count of the appended number)`.
    Append {
        digits: u64,
        scale: u64,
    },
    Multiply(u64),
    Divide(u64),
    Replace {
        from: u64,
        to: u64,
    },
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
                    Self::Replace {
                        from: parse_digit(from)?,
                        to: parse_digit(to)?,
                    }
                } else {
                    Self::Append {
                        digits: inner.parse().ok()?,
                        scale: 10u64.checked_pow(u32::try_from(inner.len()).ok()?)?,
                    }
                }
            }
        })
    }

    fn press(self, value: u64) -> Option<u64> {
        match self {
            Self::Append { digits, scale } => value.checked_mul(scale)?.checked_add(digits),
            Self::Multiply(factor) => value.checked_mul(factor),
            Self::Divide(divisor) => value.checked_div(divisor),
            Self::Replace { from, to } => Some(replace_digit(value, from, to)),
            Self::Octal => octal_digits(value),
            Self::Backspace => Some(value / 10),
        }
    }
}

fn parse_digit(token: &str) -> Option<u64> {
    token.parse().ok().filter(|&digit| digit < 10)
}

/// Replaces every decimal digit `from` of `value` by the digit `to`.
fn replace_digit(mut value: u64, from: u64, to: u64) -> u64 {
    let mut result = 0;
    let mut place = 1;
    loop {
        let digit = value % 10;
        result += place * if digit == from { to } else { digit };
        value /= 10;
        if value == 0 {
            return result;
        }
        place *= 10;
    }
}

/// Octal representation of `value`, read as a decimal number.
fn octal_digits(mut value: u64) -> Option<u64> {
    let mut result = 0u64;
    let mut place = 1u64;
    loop {
        result = result.checked_add((value % 8).checked_mul(place)?)?;
        value /= 8;
        if value == 0 {
            return Some(result);
        }
        place = place.checked_mul(10)?;
    }
}

fn parse_buttons(input: &str) -> Option<Vec<Button>> {
    input.split_whitespace().map(Button::parse).collect()
}

pub fn part_one(input: &str) -> Option<u64> {
    let buttons = parse_buttons(input)?;
    let mut reachable = FastSet::build([0u64]);
    let mut queue = VecDeque::from([(0u64, 0u32)]);

    while let Some((value, presses)) = queue.pop_front() {
        if presses == PART_ONE_PRESSES {
            continue;
        }
        for button in &buttons {
            if let Some(next) = button.press(value)
                && reachable.insert(next)
            {
                queue.push_back((next, presses + 1));
            }
        }
    }

    Some(reachable.iter().sum())
}

impl Button {
    /// `press` for values below `DISPLAY_LIMIT`, on `u32`.
    fn press_small(self, value: u32) -> Option<u32> {
        match self {
            Self::Append { digits, scale } => {
                u32::try_from(u64::from(value).checked_mul(scale)?.checked_add(digits)?).ok()
            }
            Self::Multiply(factor) => u32::try_from(u64::from(value).checked_mul(factor)?).ok(),
            Self::Divide(divisor) => match u32::try_from(divisor) {
                Ok(divisor) => value.checked_div(divisor),
                Err(_) => Some(0),
            },
            Self::Replace { from, to } => Some(replace_digit_small(value, from as u32, to as u32)),
            Self::Octal => Some(octal_digits_small(value)),
            Self::Backspace => Some(value / 10),
        }
    }
}

fn overflow_cutoff(button: Button) -> u32 {
    let limit = DISPLAY_LIMIT as u64;
    let cutoff = match button {
        Button::Append { scale, .. } => limit.div_ceil(scale),
        Button::Multiply(factor) if factor >= 2 => limit.div_ceil(factor),
        _ => return u32::MAX,
    };
    cutoff as u32
}

fn replace_digit_small(mut value: u32, from: u32, to: u32) -> u32 {
    let mut result = 0;
    let mut place = 1;
    loop {
        let digit = value % 10;
        result += place * if digit == from { to } else { digit };
        value /= 10;
        if value == 0 {
            return result;
        }
        place *= 10;
    }
}

fn octal_digits_small(mut value: u32) -> u32 {
    let mut result = 0;
    let mut place = 1;
    loop {
        result += (value % 8) * place;
        value /= 8;
        if value == 0 {
            return result;
        }
        place *= 10;
    }
}

pub fn part_two(input: &str) -> Option<u64> {
    let buttons: Vec<(Button, u32)> = parse_buttons(input)?
        .into_iter()
        .map(|button| (button, overflow_cutoff(button)))
        .collect();
    let mut visited = [false; DISPLAY_LIMIT];
    visited[0] = true;
    let mut stack = vec![0u32];
    let mut sum = 0u64;

    while let Some(value) = stack.pop() {
        for &(button, cutoff) in &buttons {
            if value >= cutoff {
                continue;
            }
            if let Some(next) = button.press_small(value)
                && let Some(seen) = visited.get_mut(next as usize)
                && !*seen
            {
                *seen = true;
                sum += u64::from(next);
                stack.push(next);
            }
        }
    }

    Some(sum)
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
