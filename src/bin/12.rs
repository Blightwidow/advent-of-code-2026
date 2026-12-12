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
const MAX_DOORS: usize = 4;

#[derive(Clone)]
struct Table {
    count: usize,
    doors: [Door; MAX_DOORS],
    distance: [[u64; MAX_DOORS]; MAX_DOORS],
}

impl Table {
    fn doors(&self) -> &[Door] {
        &self.doors[..self.count]
    }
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
        let mut table = Table {
            count: 4,
            doors: [(0, 0); MAX_DOORS],
            distance: [[FAR; MAX_DOORS]; MAX_DOORS],
        };
        for (side, from_cell) in cells.iter().enumerate() {
            let offset = if side < 2 { from_cell.x } else { from_cell.y };
            table.doors[side] = (side, i64::from(offset));
            let distances = flood(mundane, *from_cell);
            for (other, to_cell) in cells.iter().enumerate() {
                if distances[*to_cell] != UNREACHABLE {
                    table.distance[side][other] = u64::from(distances[*to_cell]);
                }
            }
        }

        Self { recursive, table }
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
                node_count += child_table(cell).count;
            }
        }

        let mut edges = vec![[(0_usize, 0_u64); 4]; node_count];
        let mut edge_count = vec![0_usize; node_count];
        let mut borders: Vec<(usize, Door)> = Vec::new();
        for y in 0..grid_size {
            for x in 0..grid_size {
                let cell = Point::new(x, y);
                let table = child_table(cell);
                for (index, &(side, offset)) in table.doors().iter().enumerate() {
                    let node = first_node[cell] + index;

                    for (other, &steps) in table.distance[index][..table.count].iter().enumerate() {
                        if other != index && steps != FAR {
                            edges[node][edge_count[node]] = (first_node[cell] + other, steps);
                            edge_count[node] += 1;
                        }
                    }

                    let next_cell = cell + ORTHOGONAL[side];
                    if recursive.contains(next_cell) {
                        let neighbour = child_table(next_cell);
                        if let Some(position) = neighbour
                            .doors()
                            .iter()
                            .position(|&door| door == (side ^ 1, offset))
                        {
                            edges[node][edge_count[node]] = (first_node[next_cell] + position, 1);
                            edge_count[node] += 1;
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
        let mut heap = MinHeap::new();
        for &(source, door) in &borders {
            distances.fill(FAR);
            distances[source] = 0;
            heap.push(0, source);
            while let Some((cost, node)) = heap.pop() {
                if distances[node] < cost {
                    continue;
                }
                for &(next, steps) in &edges[node][..edge_count[node]] {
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
        assert!(alive.len() <= MAX_DOORS);
        let mut table = Table {
            count: alive.len(),
            doors: [(0, 0); MAX_DOORS],
            distance: [[FAR; MAX_DOORS]; MAX_DOORS],
        };
        for (from_index, &from) in alive.iter().enumerate() {
            table.doors[from_index] = rows[from].0;
            for (to_index, &to) in alive.iter().enumerate() {
                table.distance[from_index][to_index] = rows[from].1[to];
            }
        }
        table
    }

    fn fewest_steps(&self) -> Option<u64> {
        let mut tables: [Option<Table>; 256] = std::array::from_fn(|_| None);
        let mut child_size = 0;
        for name in self.names() {
            let table = &self.room(name).table;
            tables[name as usize] = Some(table.clone());
            child_size = self.room(name).recursive.width as i64;
        }
        // Level 0 tables are rooms, whose side equals the width of any recursive grid here.
        let mut size = child_size;
        let grid_size = child_size;

        // `needed[level]`: names whose table is required at that level.
        let levels = self.expansions as usize + 1;
        let mut needed = vec![[false; 256]; levels + 1];
        needed[levels][ROOT_ROOM as usize] = true;
        for level in (1..=levels).rev() {
            let current = needed[level];
            for name in self.names().filter(|&name| current[name as usize]) {
                for &child in &self.room(name).recursive.bytes {
                    needed[level - 1][child as usize] = true;
                }
            }
        }

        for level_needed in &needed[1..] {
            let mut next: [Option<Table>; 256] = std::array::from_fn(|_| None);
            for name in self.names().filter(|&name| level_needed[name as usize]) {
                next[name as usize] = Some(self.build_table(name, &tables, size));
            }
            tables = next;
            size *= grid_size;
        }

        let table = tables[ROOT_ROOM as usize].as_ref().unwrap();
        let mut best = FAR;
        for (from, &(from_side, _)) in table.doors().iter().enumerate() {
            for (to, &(to_side, _)) in table.doors().iter().enumerate() {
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
