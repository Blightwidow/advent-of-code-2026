use advent_of_code::util::grid::*;
use advent_of_code::util::heap::*;
use advent_of_code::util::point::*;

advent_of_code::solution!(12, 1);

const ROOT_ROOM: u8 = b'T';
const EXPANSIONS: u32 = 8;

// Door sides, in `ORTHOGONAL` order (up, down, left, right); `side ^ 1` is the opposite side.
const LEFT_SIDE: usize = 2;
const RIGHT_SIDE: usize = 3;

const UNREACHABLE: u32 = u32::MAX;
const FAR: u64 = u64::MAX;

// A door cell on the border of a block: its side and its offset along that side, in cells.
type Door = (usize, i64);

// Shortest steps between the door cells of a block, ignoring everything outside the block. Only
// doors connected to at least one other door are kept, the others are dead ends.
struct Table {
    doors: Vec<Door>,
    distance: Vec<Vec<u64>>,
}

struct Room {
    // Names of the sub-rooms, used for recursive expansion.
    recursive: Grid<u8>,
    // Table of the room itself, with one door per side.
    table: Table,
}

impl Room {
    fn new(recursive: Grid<u8>, mundane: &Grid<u8>) -> Self {
        let cells = [
            mundane.find_in_row(0),
            mundane.find_in_row(mundane.height - 1),
            mundane.find_in_column(0),
            mundane.find_in_column(mundane.width - 1),
        ];
        let doors = cells
            .iter()
            .enumerate()
            .map(|(side, cell)| (side, i64::from(if side < 2 { cell.x } else { cell.y })))
            .collect();

        let distance = cells
            .iter()
            .map(|from_cell| {
                let distances = flood(mundane, *from_cell);
                cells
                    .iter()
                    .map(|to_cell| match distances[*to_cell] {
                        UNREACHABLE => FAR,
                        steps => u64::from(steps),
                    })
                    .collect()
            })
            .collect();

        Self {
            recursive,
            table: Table { doors, distance },
        }
    }
}

// Breadth first distances from `start` to every open cell of the room.
fn flood(mundane: &Grid<u8>, start: Point) -> Grid<u32> {
    let mut distances = mundane.same_size_with(UNREACHABLE);
    let mut queue = std::collections::VecDeque::new();
    distances[start] = 0;
    queue.push_back(start);

    while let Some(point) = queue.pop_front() {
        for direction in ORTHOGONAL {
            let next = point + direction;
            if mundane.contains(next) && mundane[next] == b'.' && distances[next] == UNREACHABLE {
                distances[next] = distances[point] + 1;
                queue.push_back(next);
            }
        }
    }
    distances
}

trait DoorSearch {
    fn find_in_row(&self, row: i32) -> Point;
    fn find_in_column(&self, column: i32) -> Point;
}

impl DoorSearch for Grid<u8> {
    fn find_in_row(&self, row: i32) -> Point {
        (0..self.width)
            .map(|x| Point::new(x, row))
            .find(|&point| self[point] == b'.')
            .unwrap()
    }

    fn find_in_column(&self, column: i32) -> Point {
        (0..self.height)
            .map(|y| Point::new(column, y))
            .find(|&point| self[point] == b'.')
            .unwrap()
    }
}

struct Workshop {
    rooms: [Option<Room>; 256],
    expansions: u32,
}

fn parse(input: &str, expansions: u32) -> Workshop {
    let mut rooms: [Option<Room>; 256] = std::array::from_fn(|_| None);
    let mut blocks = input.split("\n\n").filter(|block| !block.trim().is_empty());

    while let (Some(header), Some(recursive_block), Some(mundane_block)) =
        (blocks.next(), blocks.next(), blocks.next())
    {
        let name = header.trim().as_bytes()[6];
        let mundane = Grid::parse(mundane_block.trim());
        rooms[name as usize] = Some(Room::new(Grid::parse(recursive_block.trim()), &mundane));
    }

    Workshop { rooms, expansions }
}

impl Workshop {
    fn room(&self, name: u8) -> &Room {
        self.rooms[name as usize].as_ref().unwrap()
    }

    fn names(&self) -> impl Iterator<Item = u8> + '_ {
        (0..=u8::MAX).filter(|&name| self.rooms[name as usize].is_some())
    }

    // Table of the block `name` made of the blocks of the previous level, whose tables are
    // `children` and whose side is `child_size` cells. Dijkstra runs over the doors of the
    // children, from every door on the border of the block.
    fn build_table(&self, name: u8, children: &[Option<Table>; 256], child_size: i64) -> Table {
        let recursive = &self.room(name).recursive;
        let grid_size = recursive.width;
        let child_table = |cell: Point| children[recursive[cell] as usize].as_ref().unwrap();

        // A node is a door of a child: `first_node[cell] + door index`.
        let mut first_node = recursive.same_size_with(0_usize);
        let mut node_count = 0;
        for y in 0..grid_size {
            for x in 0..grid_size {
                let cell = Point::new(x, y);
                first_node[cell] = node_count;
                node_count += child_table(cell).doors.len();
            }
        }

        let mut edges: Vec<Vec<(usize, u64)>> = vec![Vec::new(); node_count];
        let mut borders: Vec<(usize, Door)> = Vec::new();
        for y in 0..grid_size {
            for x in 0..grid_size {
                let cell = Point::new(x, y);
                let table = child_table(cell);
                for (index, &(side, offset)) in table.doors.iter().enumerate() {
                    let node = first_node[cell] + index;

                    for (other, &steps) in table.distance[index].iter().enumerate() {
                        if other != index && steps != FAR {
                            edges[node].push((first_node[cell] + other, steps));
                        }
                    }

                    let next_cell = cell + ORTHOGONAL[side];
                    if recursive.contains(next_cell) {
                        let neighbour = child_table(next_cell);
                        if let Some(position) = neighbour
                            .doors
                            .iter()
                            .position(|&door| door == (side ^ 1, offset))
                        {
                            edges[node].push((first_node[next_cell] + position, 1));
                        }
                    } else {
                        let along = i64::from(if side < 2 { x } else { y });
                        borders.push((node, (side, along * child_size + offset)));
                    }
                }
            }
        }

        let mut rows: Vec<(Door, Vec<u64>)> = Vec::new();
        let mut distances = vec![FAR; node_count];
        for &(source, door) in &borders {
            distances.fill(FAR);
            let mut heap = MinHeap::new();
            distances[source] = 0;
            heap.push(0, source);
            while let Some((cost, node)) = heap.pop() {
                if distances[node] < cost {
                    continue;
                }
                for &(next, steps) in &edges[node] {
                    if cost + steps < distances[next] {
                        distances[next] = cost + steps;
                        heap.push(cost + steps, next);
                    }
                }
            }
            let reached = borders
                .iter()
                .map(|&(target, _)| {
                    if target == source {
                        FAR
                    } else {
                        distances[target]
                    }
                })
                .collect();
            rows.push((door, reached));
        }

        let alive: Vec<usize> = (0..rows.len())
            .filter(|&index| rows[index].1.iter().any(|&steps| steps != FAR))
            .collect();
        Table {
            doors: alive.iter().map(|&index| rows[index].0).collect(),
            distance: alive
                .iter()
                .map(|&from| alive.iter().map(|&to| rows[from].1[to]).collect())
                .collect(),
        }
    }

    fn fewest_steps(&self) -> Option<u64> {
        let mut tables: [Option<Table>; 256] = std::array::from_fn(|_| None);
        let mut child_size = 0;
        for name in self.names() {
            let table = &self.room(name).table;
            tables[name as usize] = Some(Table {
                doors: table.doors.clone(),
                distance: table.distance.clone(),
            });
            child_size = self.room(name).recursive.width as i64;
        }
        // Level 0 tables are rooms, whose side equals the width of any recursive grid here.
        let mut size = child_size;
        let grid_size = child_size;

        for _ in 0..=self.expansions {
            let mut next: [Option<Table>; 256] = std::array::from_fn(|_| None);
            for name in self.names() {
                next[name as usize] = Some(self.build_table(name, &tables, size));
            }
            tables = next;
            size *= grid_size;
        }

        let table = tables[ROOT_ROOM as usize].as_ref().unwrap();
        let mut best = FAR;
        for (from, &(from_side, _)) in table.doors.iter().enumerate() {
            for (to, &(to_side, _)) in table.doors.iter().enumerate() {
                if from_side == LEFT_SIDE && to_side == RIGHT_SIDE {
                    best = best.min(table.distance[from][to]);
                }
            }
        }
        Some(best).filter(|&steps| steps != FAR)
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    parse(input, EXPANSIONS).fewest_steps()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one_no_expansion() {
        let workshop = parse(&advent_of_code::template::read_file("examples", DAY), 0);
        assert_eq!(workshop.fewest_steps(), Some(40));
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(19_472_200));
    }
}
