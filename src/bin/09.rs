use advent_of_code::{Coord, Direction, Grid, grid_map, ortho_neighbors};
use itertools::Itertools;

advent_of_code::solution!(9);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Path {
    Vertical,
    Horizontal,
    BelowRight,
    BelowLeft,
    AboveRight,
    AboveLeft,
}

trait Pathing {
    fn can_path_dir(&self, dir: &Direction) -> bool;
    fn must_path_dir(&self, dir: &Direction) -> bool;
}

impl Path {
    /// Directions for what paths are reachable
    fn pathways(&self) -> &'static [Direction; 2] {
        use Direction::{Down, Left, Right, Up};
        match self {
            Path::Vertical => &[Down, Up],
            Path::Horizontal => &[Left, Right],
            Path::BelowRight => &[Down, Right],
            Path::BelowLeft => &[Down, Left],
            Path::AboveRight => &[Up, Right],
            Path::AboveLeft => &[Up, Left],
        }
    }

    /// Inverse of `pathways`: the path which reaches exactly `directions`,
    /// given in either order
    fn from_pathways(directions: &[Direction]) -> Option<Self> {
        use Direction::{Down, Left, Right, Up};
        match directions {
            [Down, Up] | [Up, Down] => Some(Path::Vertical),
            [Left, Right] | [Right, Left] => Some(Path::Horizontal),
            [Down, Right] | [Right, Down] => Some(Path::BelowRight),
            [Down, Left] | [Left, Down] => Some(Path::BelowLeft),
            [Up, Right] | [Right, Up] => Some(Path::AboveRight),
            [Up, Left] | [Left, Up] => Some(Path::AboveLeft),
            _ => None,
        }
    }

    fn print_time(&self) -> u64 {
        match self {
            Path::Vertical => 2,
            Path::Horizontal => 3,
            Path::BelowRight => 5,
            Path::BelowLeft => 7,
            Path::AboveRight => 11,
            Path::AboveLeft => 13,
        }
    }
}

impl Pathing for Path {
    fn can_path_dir(&self, dir: &Direction) -> bool {
        self.pathways().contains(dir)
    }

    fn must_path_dir(&self, dir: &Direction) -> bool {
        self.pathways().contains(dir)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Obstruction,
    /// Directions this damaged tile can still possibly path to in order
    /// [Up, Down, Left, Right]
    Damaged([bool; 4]),
    Path(Path),
}

fn direction_to_tile_idx(dir: &Direction) -> usize {
    match dir {
        Direction::Up => 0,
        Direction::Down => 1,
        Direction::Left => 2,
        Direction::Right => 3,
        _ => unreachable!("Invalid direction on day 9 input"),
    }
}

impl TryFrom<char> for Path {
    type Error = String;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '|' => Ok(Self::Vertical),
            '-' => Ok(Self::Horizontal),
            'F' => Ok(Self::BelowRight),
            '7' => Ok(Self::BelowLeft),
            'L' => Ok(Self::AboveRight),
            'J' => Ok(Self::AboveLeft),
            _ => Err(format!("Unrecognized char {value}")),
        }
    }
}

impl std::fmt::Display for Path {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let symbol = match self {
            Path::Vertical => '|',
            Path::Horizontal => '-',
            Path::BelowRight => 'F',
            Path::BelowLeft => '7',
            Path::AboveRight => 'L',
            Path::AboveLeft => 'J',
        };
        write!(f, "{symbol}")
    }
}

impl Pathing for Tile {
    fn can_path_dir(&self, dir: &Direction) -> bool {
        use Direction::{Down, Left, Right, Up};
        match self {
            Tile::Obstruction => false,
            Tile::Damaged(allowed) => [Up, Down, Left, Right]
                .iter()
                .zip(allowed.iter())
                .filter_map(|(d, a)| a.then_some(d))
                .contains(dir),
            Tile::Path(path) => path.can_path_dir(dir),
        }
    }

    fn must_path_dir(&self, dir: &Direction) -> bool {
        match self {
            Tile::Obstruction => false,
            Tile::Damaged(dirs) => {
                dirs[direction_to_tile_idx(dir)] && dirs.iter().filter(|x| **x).count() == 2
            }
            Tile::Path(path) => path.must_path_dir(dir),
        }
    }
}

impl TryFrom<char> for Tile {
    type Error = String;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '#' => Ok(Self::Obstruction),
            '.' => Ok(Self::Damaged([true, true, true, true])),
            _ => Ok(Self::Path(Path::try_from(value)?)),
        }
    }
}

impl std::fmt::Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Tile::Obstruction => write!(f, "#"),
            Tile::Damaged(_) => write!(f, "."),
            Tile::Path(path) => write!(f, "{path}"),
        }
    }
}

// Returns a vector of coordinates which can reach this position, regardless of
// that positions tile
fn can_path_to(
    pos: Coord<i64>,
    Grid {
        contents,
        width,
        height,
    }: &Grid<Tile>,
) -> Vec<(Coord<i64>, Direction)> {
    let src_tile = contents[&pos];
    ortho_neighbors(pos, *width, *height)
        .filter(|(offset_coord, dir)| {
            let tile = contents.get(offset_coord).unwrap();
            tile.can_path_dir(&dir.opposite()) && src_tile.can_path_dir(dir)
        })
        .collect_vec()
}

fn must_path_to(
    pos: Coord<i64>,
    Grid {
        contents,
        width,
        height,
    }: &Grid<Tile>,
) -> Vec<(Coord<i64>, Direction)> {
    ortho_neighbors(pos, *width, *height)
        .filter(|(offset_coord, dir)| {
            contents
                .get(offset_coord)
                .unwrap()
                .must_path_dir(&dir.opposite())
        })
        .collect_vec()
}

fn parse(input: &str) -> Result<Grid<Tile>, String> {
    let mut grid: Grid<Tile> = grid_map(
        input
            .lines()
            .map(|line| line.chars().collect_vec())
            .collect_vec(),
    )?;

    let mut found = true;
    while found {
        found = false;
        for y in 0..grid.height {
            for x in 0..grid.width {
                let this_coord = Coord::from((x, y));
                if let Some(Tile::Damaged(prev)) = grid.contents.get(&this_coord) {
                    let new_mask: [bool; 4] = [
                        prev[0]
                            && grid
                                .contents
                                .get(&this_coord.move_dir(&Direction::Up))
                                .is_some_and(|d| d.can_path_dir(&Direction::Down)),
                        prev[1]
                            && grid
                                .contents
                                .get(&this_coord.move_dir(&Direction::Down))
                                .is_some_and(|d| d.can_path_dir(&Direction::Up)),
                        prev[2]
                            && grid
                                .contents
                                .get(&this_coord.move_dir(&Direction::Left))
                                .is_some_and(|d| d.can_path_dir(&Direction::Right)),
                        prev[3]
                            && grid
                                .contents
                                .get(&this_coord.move_dir(&Direction::Right))
                                .is_some_and(|d| d.can_path_dir(&Direction::Left)),
                    ];
                    if new_mask != *prev {
                        found = true;
                    }
                    grid.contents.insert(this_coord, Tile::Damaged(new_mask));
                }
            }
        }
    }

    Ok(grid)
}

fn print_time(grid: Grid<Tile>) -> u64 {
    grid.contents
        .iter()
        .map(|(Coord { x, y }, r)| {
            if let Tile::Path(p) = r {
                p.print_time() * (1 + *y as u64 + *x as u64 * 1000)
            } else {
                0
            }
        })
        .sum::<u64>()
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut grid: Grid<Tile> = parse(input).ok()?;

    loop {
        let repairs = grid
            .contents
            .iter()
            .filter(|(_, tile)| matches!(**tile, Tile::Damaged(_)))
            .filter_map(|(coord, _)| {
                match can_path_to(*coord, &grid).as_slice() {
                    [(_, d1), (_, d2)] => {
                        Some((*coord, Tile::Path(Path::from_pathways(&[*d1, *d2])?)))
                    }
                    _ => None,
                }
                .or_else(|| match must_path_to(*coord, &grid).as_slice() {
                    [(_, d1), (_, d2)] => {
                        Some((*coord, Tile::Path(Path::from_pathways(&[*d1, *d2])?)))
                    }
                    _ => None,
                })
            })
            .collect_vec();
        if repairs.is_empty() {
            break;
        }
        grid.contents.extend(repairs);
    }

    Some(print_time(grid))
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut grid: Grid<Tile> = parse(input).ok()?;

    loop {
        let repairs = grid
            .contents
            .iter()
            .filter(|(_, tile)| matches!(**tile, Tile::Damaged(_)))
            .filter_map(|(coord, _)| {
                match can_path_to(*coord, &grid).as_slice() {
                    [(_, d1), (_, d2)] => {
                        Some((*coord, Tile::Path(Path::from_pathways(&[*d1, *d2])?)))
                    }
                    _ => None,
                }
                .or_else(|| match must_path_to(*coord, &grid).as_slice() {
                    [(_, d1), (_, d2)] => {
                        Some((*coord, Tile::Path(Path::from_pathways(&[*d1, *d2])?)))
                    }
                    _ => None,
                })
            })
            .collect_vec();
        if repairs.is_empty() {
            break;
        }
        grid.contents.extend(repairs);
    }
    // At this point, all forced decision have been made. Now we want to try
    // things out until we can find one which creates a hamiltonian path. Since
    // it's a hamiltonian path we're finding, thats NP, so there must be some trick

    Some(print_time(grid))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(1853455));
    }

    #[test]
    #[ignore = "Not done"]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(2663193));
    }

    #[test]
    fn test_print_cost() {
        let cost = print_time(
            parse(
                "F-7
|#|
L-J",
            )
            .unwrap(),
        );
        assert_eq!(cost, 50104);
    }
}
