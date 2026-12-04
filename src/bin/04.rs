advent_of_code::solution!(4);

const ANY_COLOR: u8 = 0b11_1111;

/// One bit per color, every bit set for `?` (and any other byte).
const COLOR_MASKS: [u8; 256] = {
    let mut masks = [ANY_COLOR; 256];
    masks[b'r' as usize] = 1 << 0;
    masks[b'o' as usize] = 1 << 1;
    masks[b'y' as usize] = 1 << 2;
    masks[b'g' as usize] = 1 << 3;
    masks[b'b' as usize] = 1 << 4;
    masks[b'v' as usize] = 1 << 5;
    masks
};

/// True when repeating `masks[..period]` can reproduce the barcode, unknowns matching anything.
/// Positions sharing the same residue modulo `period` must have a color in common.
fn is_valid_period(masks: &[u8], period: usize) -> bool {
    (0..period).all(|offset| {
        masks[offset..]
            .iter()
            .step_by(period)
            .fold(ANY_COLOR, |common, &mask| common & mask)
            != 0
    })
}

fn shortest_period(masks: &[u8]) -> usize {
    (1..=masks.len())
        .find(|&period| is_valid_period(masks, period))
        .unwrap_or(0)
}

const BITS_PER_COLOR_SLOT: usize = 6;
const MAX_LINE_LENGTH: usize = 10;

const SLOT_STARTS: u64 = {
    let mut starts = 0;
    let mut slot = 0;
    while slot < MAX_LINE_LENGTH {
        starts |= 1 << (BITS_PER_COLOR_SLOT * slot);
        slot += 1;
    }
    starts
};

const EXCLUDED_COLORS: [u64; 256] = {
    let mut excluded = [0; 256];
    let mut byte = 0;
    while byte < 256 {
        excluded[byte] = (!COLOR_MASKS[byte] & ANY_COLOR) as u64;
        byte += 1;
    }
    excluded
};

fn pack(barcode: &str) -> u64 {
    let mut packed = 0u64;
    for (position, byte) in barcode.bytes().enumerate() {
        packed |= EXCLUDED_COLORS[usize::from(byte)] << (BITS_PER_COLOR_SLOT * position);
    }
    packed
}

fn period_conflicts(packed: u64, period: usize) -> bool {
    let mut class_excluded = packed;
    let mut offset = period;
    while offset < MAX_LINE_LENGTH {
        class_excluded |= packed >> (BITS_PER_COLOR_SLOT * offset);
        offset += period;
    }
    let all_excluded = class_excluded
        & (class_excluded >> 1)
        & (class_excluded >> 2)
        & (class_excluded >> 3)
        & (class_excluded >> 4)
        & (class_excluded >> 5);
    let class_starts = SLOT_STARTS & ((1 << (BITS_PER_COLOR_SLOT * period)) - 1);
    all_excluded & class_starts != 0
}

fn shortest_packed_period(packed: u64) -> u64 {
    (1..=MAX_LINE_LENGTH)
        .find(|&period| !period_conflicts(packed, period))
        .unwrap_or(0) as u64
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut total = 0;
    let mut packed = 0u64;
    let mut length = 0;
    for byte in input.bytes() {
        if byte == b'\n' {
            if length > 0 {
                total += shortest_packed_period(packed);
            }
            packed = 0;
            length = 0;
        } else {
            packed |= EXCLUDED_COLORS[usize::from(byte)] << (BITS_PER_COLOR_SLOT * length);
            length += 1;
        }
    }
    if length > 0 {
        total += shortest_packed_period(packed);
    }
    Some(total)
}

const LANE_LOW_BITS: u128 = 0x7F7F_7F7F_7F7F_7F7F_7F7F_7F7F_7F7F_7F7F;
const LANE_HIGH_BITS: u128 = 0x8080_8080_8080_8080_8080_8080_8080_8080;
const QUESTION_LANES: u128 = 0x3F3F_3F3F_3F3F_3F3F_3F3F_3F3F_3F3F_3F3F;
const SWAR_PADDING: usize = 32;

/// High bit set in every lane that is nonzero (lanes must be below 0x80).
fn nonzero_lanes(word: u128) -> u128 {
    (((word & LANE_LOW_BITS) + LANE_LOW_BITS) | word) & LANE_HIGH_BITS
}

fn load_word(bytes: &[u8], position: usize) -> u128 {
    u128::from_le_bytes(bytes[position..position + 16].try_into().unwrap())
}

/// Exact check on raw bytes: every class of `period` holds at most one known color.
fn is_valid_raw_period(bytes: &[u8], length: usize, period: usize) -> bool {
    (0..period).all(|offset| {
        let mut known_color = b'?';
        bytes[offset..length].iter().step_by(period).all(|&color| {
            if color == b'?' {
                return true;
            }
            if known_color == b'?' {
                known_color = color;
            }
            color == known_color
        })
    })
}

fn shortest_raw_period(bytes: &[u8], length: usize) -> usize {
    (1..=length)
        .find(|&period| {
            let mut position = 0;
            while position + period < length {
                let left = load_word(bytes, position);
                let right = load_word(bytes, position + period);
                let unknown_left = !nonzero_lanes(left ^ QUESTION_LANES);
                let unknown_right = !nonzero_lanes(right ^ QUESTION_LANES);
                let conflicts = nonzero_lanes(left ^ right) & !unknown_left & !unknown_right;
                if conflicts & LANE_HIGH_BITS != 0 {
                    return false;
                }
                position += 16;
            }
            is_valid_raw_period(bytes, length, period)
        })
        .unwrap_or(0)
}

pub fn part_two(input: &str) -> Option<u64> {
    // Branch-free newline strip: always write, only advance on non-newline.
    let mut bytes = vec![b'?'; input.len() + SWAR_PADDING];
    let mut length = 0;
    for byte in input.bytes() {
        bytes[length] = byte;
        length += usize::from(byte != b'\n');
    }
    bytes[length..].fill(b'?');
    Some(shortest_raw_period(&bytes, length) as u64)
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
        let result = part_two(
            "rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n????r?o\n??\n?????\n?r??v?r\n",
        );
        assert_eq!(result, Some(16));
    }
}
