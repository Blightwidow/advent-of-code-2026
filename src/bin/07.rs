use advent_of_code::util::hash::*;
use advent_of_code::util::math::*;
use advent_of_code::util::point::*;
use std::ops::{Add, Div, Mul, Sub};

advent_of_code::solution!(7);

/// A relation between locations. Each one also determines its operands backwards.
enum Relation {
    /// `target = from + delta`
    Offset {
        target: u16,
        from: u16,
        delta: Point,
    },
    /// `2 * target = first + second`
    Between {
        target: u16,
        first: u16,
        second: u16,
    },
}

impl Relation {
    /// Distinct locations this relation mentions.
    fn mentioned(&self) -> ([u16; 3], usize) {
        let candidates = match *self {
            Relation::Offset { target, from, .. } => [target, from, from],
            Relation::Between {
                target,
                first,
                second,
            } => [target, first, second],
        };
        let mut distinct = [0; 3];
        let mut count = 0;
        for location in candidates {
            if !distinct[..count].contains(&location) {
                distinct[count] = location;
                count += 1;
            }
        }
        (distinct, count)
    }
}

/// For each location, the relations that mention it (compressed rows: `starts` delimit `list`).
struct RelationIndex {
    starts: Vec<u32>,
    list: Vec<u16>,
}

impl RelationIndex {
    fn build(location_count: usize, relations: &[Relation]) -> Self {
        let mut starts = vec![0u32; location_count + 1];
        for relation in relations {
            let (mentioned, count) = relation.mentioned();
            for &location in &mentioned[..count] {
                starts[usize::from(location) + 1] += 1;
            }
        }
        for location in 0..location_count {
            starts[location + 1] += starts[location];
        }

        let mut next = starts.clone();
        let mut list = vec![0u16; starts[location_count] as usize];
        for (index, relation) in relations.iter().enumerate() {
            let (mentioned, count) = relation.mentioned();
            for &location in &mentioned[..count] {
                let slot = &mut next[usize::from(location)];
                list[*slot as usize] = index as u16;
                *slot += 1;
            }
        }
        Self { starts, list }
    }

    fn of(&self, location: u16) -> &[u16] {
        let location = usize::from(location);
        &self.list[self.starts[location] as usize..self.starts[location + 1] as usize]
    }
}

struct Locations {
    ids: FastMap<u64, u16>,
    positions: Vec<Option<Point>>,
    relations: Vec<Relation>,
    relations_of: RelationIndex,
}

impl Locations {
    fn id_of(&mut self, key: u64) -> u16 {
        let next_id = self.positions.len() as u16;
        let id = *self.ids.entry(key).or_insert(next_id);
        if id == next_id {
            self.positions.push(None);
        }
        id
    }
}

/// Names are capital letters, at most 12 of them: five bits per letter fit a `u64`.
fn name_key(name: &str) -> u64 {
    name.bytes()
        .fold(0, |key, letter| (key << 5) | u64::from(letter & 31))
}

/// Reads the fixed-shape instruction lines straight from the bytes.
struct Scanner<'a> {
    bytes: &'a [u8],
    position: usize,
}

impl Scanner<'_> {
    fn is_done(&self) -> bool {
        self.position >= self.bytes.len()
    }

    fn peek(&self) -> u8 {
        self.bytes[self.position]
    }

    fn skip(&mut self, count: usize) {
        self.position += count;
    }

    fn name(&mut self) -> u64 {
        let mut key = 0;
        while self.peek().is_ascii_uppercase() {
            key = (key << 5) | u64::from(self.peek() & 31);
            self.position += 1;
        }
        key
    }

    fn number(&mut self) -> i32 {
        let negative = self.peek() == b'-';
        if matches!(self.peek(), b'+' | b'-') {
            self.position += 1;
        }
        let mut value = 0;
        while self.position < self.bytes.len() && self.peek().is_ascii_digit() {
            value = value * 10 + i32::from(self.peek() - b'0');
            self.position += 1;
        }
        if negative { -value } else { value }
    }

    fn point(&mut self) -> Point {
        let x = self.number();
        self.skip(1);
        Point::new(x, self.number())
    }
}

/// One pass: absolute locations are stored, relations are indexed by every location they mention.
fn parse(input: &str) -> Locations {
    let line_count = input.bytes().filter(|&byte| byte == b'\n').count();
    let mut locations = Locations {
        ids: FastMap::with_capacity(line_count),
        positions: Vec::with_capacity(line_count),
        relations: Vec::with_capacity(line_count),
        relations_of: RelationIndex {
            starts: Vec::new(),
            list: Vec::new(),
        },
    };
    let mut scanner = Scanner {
        bytes: input.as_bytes(),
        position: 0,
    };

    while !scanner.is_done() {
        let target = locations.id_of(scanner.name());
        scanner.skip(" is ".len());
        match scanner.peek() {
            b'a' => {
                scanner.skip("at ".len());
                locations.positions[usize::from(target)] = Some(scanner.point());
            }
            b'b' => {
                scanner.skip("between ".len());
                let first = locations.id_of(scanner.name());
                scanner.skip(" and ".len());
                let second = locations.id_of(scanner.name());
                locations.relations.push(Relation::Between {
                    target,
                    first,
                    second,
                });
            }
            _ => {
                let delta = scanner.point();
                scanner.skip(" from ".len());
                let from = locations.id_of(scanner.name());
                locations.relations.push(Relation::Offset {
                    target,
                    from,
                    delta,
                });
            }
        }
        scanner.skip("\n".len());
    }

    locations.relations_of = RelationIndex::build(locations.positions.len(), &locations.relations);
    locations
}

struct Solver<'a> {
    relations: &'a [Relation],
    relations_of: &'a RelationIndex,
    positions: Vec<Option<Point>>,
    in_progress: Vec<bool>,
}

impl Solver<'_> {
    /// Find `location` on demand, only exploring the relations it needs.
    fn solve(&mut self, location: u16) -> Option<Point> {
        if let Some(position) = self.positions[usize::from(location)] {
            return Some(position);
        }
        if self.in_progress[usize::from(location)] {
            return None;
        }
        self.in_progress[usize::from(location)] = true;

        let relations_of = self.relations_of;
        let relations = self.relations;
        let position = relations_of
            .of(location)
            .iter()
            .find_map(|&index| self.derive(&relations[usize::from(index)], location));

        self.in_progress[usize::from(location)] = false;
        self.positions[usize::from(location)] = position;
        position
    }

    /// Deduce `unknown` from the other locations of one relation.
    fn derive(&mut self, relation: &Relation, unknown: u16) -> Option<Point> {
        match *relation {
            Relation::Offset {
                target,
                from,
                delta,
            } => {
                if unknown == target {
                    Some(self.solve(from)? + delta)
                } else {
                    Some(self.solve(target)? - delta)
                }
            }
            Relation::Between {
                target,
                first,
                second,
            } => {
                if unknown == target {
                    let (a, b) = (self.solve(first)?, self.solve(second)?);
                    Some(Point::new((a.x + b.x) / 2, (a.y + b.y) / 2))
                } else {
                    let other = if unknown == first { second } else { first };
                    let (middle, known) = (self.solve(target)?, self.solve(other)?);
                    Some(middle * 2 - known)
                }
            }
        }
    }
}

fn locate(input: &str, name: &str) -> Option<Point> {
    let locations = parse(input);
    let target = *locations.ids.get(&name_key(name))?;
    let mut solver = Solver {
        relations: &locations.relations,
        relations_of: &locations.relations_of,
        in_progress: vec![false; locations.positions.len()],
        positions: locations.positions.clone(),
    };
    solver.solve(target)
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Rational {
    numerator: i64,
    denominator: i64,
}

impl Rational {
    const ZERO: Self = Self::whole(0);

    const fn whole(numerator: i64) -> Self {
        Self {
            numerator,
            denominator: 1,
        }
    }

    /// Reduced fraction with a positive denominator.
    fn new(numerator: i64, denominator: i64) -> Self {
        if denominator == 1 {
            return Self::whole(numerator);
        }
        let divisor = numerator.unsigned_abs().gcd(denominator.unsigned_abs()) as i64;
        let sign = denominator.signum();
        Self {
            numerator: sign * (numerator / divisor),
            denominator: sign * (denominator / divisor),
        }
    }

    fn is_zero(self) -> bool {
        self.numerator == 0
    }

    fn to_integer(self) -> Option<i32> {
        if self.denominator == 1 {
            i32::try_from(self.numerator).ok()
        } else {
            None
        }
    }
}

/// Overflow would silently corrupt the answer, so fail loudly instead.
fn exact(value: Option<i64>) -> i64 {
    value.expect("rational overflow")
}

impl Add for Rational {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        if self.denominator == 1 && other.denominator == 1 {
            return Self::whole(exact(self.numerator.checked_add(other.numerator)));
        }
        Self::new(
            exact(
                exact(self.numerator.checked_mul(other.denominator))
                    .checked_add(exact(other.numerator.checked_mul(self.denominator))),
            ),
            exact(self.denominator.checked_mul(other.denominator)),
        )
    }
}

impl Sub for Rational {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        if self.denominator == 1 && other.denominator == 1 {
            return Self::whole(exact(self.numerator.checked_sub(other.numerator)));
        }
        Self::new(
            exact(
                exact(self.numerator.checked_mul(other.denominator))
                    .checked_sub(exact(other.numerator.checked_mul(self.denominator))),
            ),
            exact(self.denominator.checked_mul(other.denominator)),
        )
    }
}

impl Mul for Rational {
    type Output = Self;

    fn mul(self, other: Self) -> Self {
        if self.denominator == 1 && other.denominator == 1 {
            return Self::whole(exact(self.numerator.checked_mul(other.numerator)));
        }
        Self::new(
            exact(self.numerator.checked_mul(other.numerator)),
            exact(self.denominator.checked_mul(other.denominator)),
        )
    }
}

impl Div for Rational {
    type Output = Self;

    fn div(self, other: Self) -> Self {
        Self::new(
            exact(self.numerator.checked_mul(other.denominator)),
            exact(self.denominator.checked_mul(other.numerator)),
        )
    }
}

/// `sum(coefficient * location) = constant`, one constant per axis.
#[derive(Clone)]
struct Equation {
    /// Sorted by location.
    terms: Vec<(u16, Rational)>,
    constant: [Rational; 2],
}

impl Equation {
    fn new() -> Self {
        Self {
            terms: Vec::with_capacity(4),
            constant: [Rational::ZERO; 2],
        }
    }

    /// Add `coefficient * location`, or move it to the constant side when its position is known.
    fn add_term(&mut self, location: u16, coefficient: i64, known: Option<Point>) {
        if let Some(point) = known {
            self.constant[0] = self.constant[0] - Rational::whole(coefficient * i64::from(point.x));
            self.constant[1] = self.constant[1] - Rational::whole(coefficient * i64::from(point.y));
        } else {
            self.add_to_term(location, Rational::whole(coefficient));
        }
    }

    fn add_to_term(&mut self, location: u16, amount: Rational) {
        match self.terms.binary_search_by_key(&location, |&(key, _)| key) {
            Ok(index) => {
                let sum = self.terms[index].1 + amount;
                if sum.is_zero() {
                    self.terms.remove(index);
                } else {
                    self.terms[index].1 = sum;
                }
            }
            Err(index) => {
                if !amount.is_zero() {
                    self.terms.insert(index, (location, amount));
                }
            }
        }
    }

    /// Substitute `pivot` using `pivot_equation`, which reads `pivot = constant - sum(terms)`.
    fn substitute(&mut self, pivot: u16, pivot_equation: &Self) {
        let Ok(index) = self.terms.binary_search_by_key(&pivot, |&(key, _)| key) else {
            return;
        };
        let factor = self.terms.remove(index).1;
        for &(location, coefficient) in &pivot_equation.terms {
            self.add_to_term(location, Rational::ZERO - factor * coefficient);
        }
        for axis in 0..2 {
            self.constant[axis] = self.constant[axis] - factor * pivot_equation.constant[axis];
        }
    }
}

/// Substitute solved pivots out of `equation` until none of its terms is a pivot.
fn reduce(equation: &mut Equation, solved: &[Option<Equation>]) {
    while let Some((pivot, pivot_equation)) = equation.terms.iter().find_map(|&(location, _)| {
        solved[usize::from(location)]
            .as_ref()
            .map(|row| (location, row))
    }) {
        equation.substitute(pivot, pivot_equation);
    }
}

/// Equations of every relation reachable from `target` through unknown locations.
fn component_equations(locations: &Locations, target: u16) -> Vec<Equation> {
    let mut visited = vec![false; locations.positions.len()];
    let mut seen = vec![false; locations.relations.len()];
    let mut stack = vec![target];
    let mut equations = Vec::new();
    visited[usize::from(target)] = true;

    while let Some(location) = stack.pop() {
        for &index in locations.relations_of.of(location) {
            let index = usize::from(index);
            if seen[index] {
                continue;
            }
            seen[index] = true;
            let (terms, term_count): ([(u16, i64); 3], usize) = match locations.relations[index] {
                Relation::Offset { target, from, .. } => ([(target, 1), (from, -1), (0, 0)], 2),
                Relation::Between {
                    target,
                    first,
                    second,
                } => ([(target, 2), (first, -1), (second, -1)], 3),
            };
            let mut equation = Equation::new();
            if let Relation::Offset { delta, .. } = locations.relations[index] {
                equation.constant = [
                    Rational::whole(i64::from(delta.x)),
                    Rational::whole(i64::from(delta.y)),
                ];
            }
            for &(mentioned, coefficient) in &terms[..term_count] {
                let known = locations.positions[usize::from(mentioned)];
                equation.add_term(mentioned, coefficient, known);
                if known.is_none() && !visited[usize::from(mentioned)] {
                    visited[usize::from(mentioned)] = true;
                    stack.push(mentioned);
                }
            }
            equations.push(equation);
        }
    }
    equations
}

/// Solve the component of `name` as a linear system (Gauss-Jordan on sparse equations).
fn locate_by_elimination(input: &str, name: &str) -> Option<Point> {
    let locations = parse(input);
    let target = *locations.ids.get(&name_key(name))?;
    if let Some(position) = locations.positions[usize::from(target)] {
        return Some(position);
    }

    // Forward elimination only: a row may mention pivots chosen after it, never before.
    let mut solved: Vec<Option<Equation>> = vec![None; locations.positions.len()];
    for mut equation in component_equations(&locations, target) {
        reduce(&mut equation, &solved);
        if equation.terms.is_empty() {
            continue;
        }
        let (pivot, coefficient) = equation.terms.remove(0);
        for (_, term) in &mut equation.terms {
            *term = *term / coefficient;
        }
        for axis in 0..2 {
            equation.constant[axis] = equation.constant[axis] / coefficient;
        }
        solved[usize::from(pivot)] = Some(equation);
    }

    let mut target_equation = solved[usize::from(target)].take()?;
    reduce(&mut target_equation, &solved);
    if !target_equation.terms.is_empty() {
        return None;
    }
    Some(Point::new(
        target_equation.constant[0].to_integer()?,
        target_equation.constant[1].to_integer()?,
    ))
}

fn format_point(point: Point) -> String {
    format!("{},{}", point.x, point.y)
}

pub fn part_one(input: &str) -> Option<String> {
    locate(input, "SHOVEL").map(format_point)
}

pub fn part_two(input: &str) -> Option<String> {
    locate_by_elimination(input, "X").map(format_point)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("10185,13797".to_string()));
    }

    #[test]
    fn test_part_two_reverse_offset() {
        assert_eq!(
            part_two("A is at 10,10\nA is +3,-3 from X\n"),
            Some("7,13".to_string())
        );
    }

    #[test]
    fn test_part_two_reverse_between() {
        assert_eq!(
            part_two("M is at 5,5\nP is at 0,0\nM is between P and X\n"),
            Some("10,10".to_string())
        );
    }

    #[test]
    fn test_part_two_coupled_unknowns() {
        let input =
            "G is at 10,10\nQ is between P and N\nG is between N and P\nX is +1,+1 from Q\n";
        assert_eq!(part_two(input), Some("11,11".to_string()));
    }

    #[test]
    fn test_part_two() {
        let input = format!(
            "{}X is -10,+20 from SHOVEL\n",
            advent_of_code::template::read_file("examples", DAY)
        );
        assert_eq!(part_two(&input), Some("10175,13817".to_string()));
    }
}
