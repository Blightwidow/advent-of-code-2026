use advent_of_code::util::hash::*;
use advent_of_code::util::math::*;
use advent_of_code::util::point::*;
use std::collections::BTreeMap;
use std::ops::{Add, Div, Mul, Sub};

advent_of_code::solution!(7);

/// A relation between locations. Each one also determines its operands backwards.
enum Relation {
    /// `target = from + delta`
    Offset {
        target: usize,
        from: usize,
        delta: Point,
    },
    /// `2 * target = first + second`
    Between {
        target: usize,
        first: usize,
        second: usize,
    },
}

struct Locations<'a> {
    ids: FastMap<&'a str, usize>,
    positions: Vec<Option<Point>>,
    relations: Vec<Relation>,
    /// Indices into `relations` that mention each location.
    relations_of: Vec<Vec<usize>>,
}

impl<'a> Locations<'a> {
    fn id_of(&mut self, name: &'a str) -> usize {
        let next_id = self.positions.len();
        let id = *self.ids.entry(name).or_insert(next_id);
        if id == next_id {
            self.positions.push(None);
        }
        id
    }
}

fn parse_point(text: &str) -> Point {
    let (x, y) = text.split_once(',').unwrap();
    Point::new(x.parse().unwrap(), y.parse().unwrap())
}

/// One pass: absolute locations are stored, relations are indexed by every location they mention.
fn parse(input: &str) -> Locations<'_> {
    let mut locations = Locations {
        ids: FastMap::new(),
        positions: Vec::new(),
        relations: Vec::new(),
        relations_of: Vec::new(),
    };

    for line in input.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        let target = locations.id_of(words[0]);
        let relation = match words[2] {
            "at" => {
                locations.positions[target] = Some(parse_point(words[3]));
                continue;
            }
            "between" => Relation::Between {
                target,
                first: locations.id_of(words[3]),
                second: locations.id_of(words[5]),
            },
            delta => Relation::Offset {
                target,
                from: locations.id_of(words[4]),
                delta: parse_point(delta),
            },
        };
        locations.relations.push(relation);
    }

    locations.relations_of = vec![Vec::new(); locations.positions.len()];
    for (index, relation) in locations.relations.iter().enumerate() {
        let mentioned = match *relation {
            Relation::Offset { target, from, .. } => [target, from, target],
            Relation::Between {
                target,
                first,
                second,
            } => [target, first, second],
        };
        for location in mentioned {
            if locations.relations_of[location].last() != Some(&index) {
                locations.relations_of[location].push(index);
            }
        }
    }
    locations
}

struct Solver<'a> {
    relations: &'a [Relation],
    relations_of: &'a [Vec<usize>],
    positions: Vec<Option<Point>>,
    in_progress: Vec<bool>,
}

impl Solver<'_> {
    /// Find `location` on demand, only exploring the relations it needs.
    fn solve(&mut self, location: usize) -> Option<Point> {
        if let Some(position) = self.positions[location] {
            return Some(position);
        }
        if self.in_progress[location] {
            return None;
        }
        self.in_progress[location] = true;

        let relations_of = self.relations_of;
        let relations = self.relations;
        let position = relations_of[location]
            .iter()
            .find_map(|&index| self.derive(&relations[index], location));

        self.in_progress[location] = false;
        self.positions[location] = position;
        position
    }

    /// Deduce `unknown` from the other locations of one relation.
    fn derive(&mut self, relation: &Relation, unknown: usize) -> Option<Point> {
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
    let target = *locations.ids.get(name)?;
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
    numerator: i128,
    denominator: i128,
}

impl Rational {
    const ZERO: Self = Self::whole(0);

    const fn whole(numerator: i128) -> Self {
        Self {
            numerator,
            denominator: 1,
        }
    }

    fn new(numerator: i128, denominator: i128) -> Self {
        let divisor = numerator.unsigned_abs().gcd(denominator.unsigned_abs()) as i128;
        let sign = denominator.signum();
        Self {
            numerator: sign * numerator / divisor,
            denominator: sign * denominator / divisor,
        }
    }

    fn is_zero(self) -> bool {
        self.numerator == 0
    }

    fn to_integer(self) -> Option<i32> {
        (self.denominator == 1).then_some(self.numerator as i32)
    }
}

impl Add for Rational {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self::new(
            self.numerator * other.denominator + other.numerator * self.denominator,
            self.denominator * other.denominator,
        )
    }
}

impl Sub for Rational {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self::new(
            self.numerator * other.denominator - other.numerator * self.denominator,
            self.denominator * other.denominator,
        )
    }
}

impl Mul for Rational {
    type Output = Self;

    fn mul(self, other: Self) -> Self {
        Self::new(
            self.numerator * other.numerator,
            self.denominator * other.denominator,
        )
    }
}

impl Div for Rational {
    type Output = Self;

    fn div(self, other: Self) -> Self {
        Self::new(
            self.numerator * other.denominator,
            self.denominator * other.numerator,
        )
    }
}

/// `sum(coefficient * location) = constant`, one constant per axis.
#[derive(Clone)]
struct Equation {
    terms: BTreeMap<usize, Rational>,
    constant: [Rational; 2],
}

impl Equation {
    fn new() -> Self {
        Self {
            terms: BTreeMap::new(),
            constant: [Rational::ZERO; 2],
        }
    }

    /// Add `coefficient * location`, or move it to the constant side when its position is known.
    fn add_term(&mut self, location: usize, coefficient: i128, known: Option<Point>) {
        if let Some(point) = known {
            self.constant[0] =
                self.constant[0] - Rational::whole(coefficient * i128::from(point.x));
            self.constant[1] =
                self.constant[1] - Rational::whole(coefficient * i128::from(point.y));
        } else {
            let term = self.terms.entry(location).or_insert(Rational::ZERO);
            *term = *term + Rational::whole(coefficient);
            if term.is_zero() {
                self.terms.remove(&location);
            }
        }
    }

    /// Substitute `pivot` using `pivot_equation`, which reads `pivot = constant - sum(terms)`.
    fn substitute(&mut self, pivot: usize, pivot_equation: &Self) {
        let Some(factor) = self.terms.remove(&pivot) else {
            return;
        };
        for (&location, &coefficient) in &pivot_equation.terms {
            let term = self.terms.entry(location).or_insert(Rational::ZERO);
            *term = *term - factor * coefficient;
            if term.is_zero() {
                self.terms.remove(&location);
            }
        }
        for axis in 0..2 {
            self.constant[axis] = self.constant[axis] - factor * pivot_equation.constant[axis];
        }
    }
}

/// Equations of every relation reachable from `target` through unknown locations.
fn component_equations(locations: &Locations, target: usize) -> Vec<Equation> {
    let mut visited = vec![false; locations.positions.len()];
    let mut seen = vec![false; locations.relations.len()];
    let mut stack = vec![target];
    let mut equations = Vec::new();
    visited[target] = true;

    while let Some(location) = stack.pop() {
        for &index in &locations.relations_of[location] {
            if seen[index] {
                continue;
            }
            seen[index] = true;
            let terms: Vec<(usize, i128)> = match locations.relations[index] {
                Relation::Offset { target, from, .. } => vec![(target, 1), (from, -1)],
                Relation::Between {
                    target,
                    first,
                    second,
                } => vec![(target, 2), (first, -1), (second, -1)],
            };
            let mut equation = Equation::new();
            if let Relation::Offset { delta, .. } = locations.relations[index] {
                equation.constant = [
                    Rational::whole(i128::from(delta.x)),
                    Rational::whole(i128::from(delta.y)),
                ];
            }
            for (mentioned, coefficient) in terms {
                let known = locations.positions[mentioned];
                equation.add_term(mentioned, coefficient, known);
                if known.is_none() && !visited[mentioned] {
                    visited[mentioned] = true;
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
    let target = *locations.ids.get(name)?;
    if let Some(position) = locations.positions[target] {
        return Some(position);
    }

    let mut solved: BTreeMap<usize, Equation> = BTreeMap::new();
    for mut equation in component_equations(&locations, target) {
        for (&pivot, pivot_equation) in &solved {
            equation.substitute(pivot, pivot_equation);
        }
        let Some((&pivot, &coefficient)) = equation.terms.first_key_value() else {
            continue;
        };
        equation.terms.remove(&pivot);
        for term in equation.terms.values_mut() {
            *term = *term / coefficient;
        }
        for axis in 0..2 {
            equation.constant[axis] = equation.constant[axis] / coefficient;
        }
        for solved_equation in solved.values_mut() {
            solved_equation.substitute(pivot, &equation);
        }
        solved.insert(pivot, equation);
    }

    let target_equation = solved.get(&target)?;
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
