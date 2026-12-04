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

pub fn part_one(input: &str) -> Option<u64> {
    let mut total = 0;
    for barcode in input.lines() {
        let mut masks = [ANY_COLOR; 16];
        for (mask, byte) in masks.iter_mut().zip(barcode.bytes()) {
            *mask = COLOR_MASKS[usize::from(byte)];
        }
        total += shortest_period(&masks[..barcode.len()]) as u64;
    }
    Some(total)
}

pub fn part_two(input: &str) -> Option<u64> {
    let masks: Vec<u8> = input
        .bytes()
        .filter(|&byte| byte != b'\n')
        .map(|byte| COLOR_MASKS[usize::from(byte)])
        .collect();
    Some(shortest_period(&masks) as u64)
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
