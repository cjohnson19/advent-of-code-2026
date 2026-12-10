use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Coord<T = usize> {
    pub x: T,
    pub y: T,
}

impl<T> From<(T, T)> for Coord<T> {
    fn from(value: (T, T)) -> Self {
        Coord {
            x: value.0,
            y: value.1,
        }
    }
}

impl<T> Coord<T>
where
    T: TryFrom<i64> + TryInto<i64> + Copy,
    <T as TryInto<i64>>::Error: std::fmt::Debug,
    <T as TryFrom<i64>>::Error: std::fmt::Debug,
{
    pub fn manhattan_distance(&self, other: &Self) -> u64 {
        let Coord { x, y } = self;
        let Coord { x: ox, y: oy } = other;
        let xd =
            (TryInto::<i64>::try_into(*x).unwrap() - TryInto::<i64>::try_into(*ox).unwrap()).abs();
        let yd =
            (TryInto::<i64>::try_into(*y).unwrap() - TryInto::<i64>::try_into(*oy).unwrap()).abs();
        (xd + yd) as u64
    }

    pub fn translated(&self, x_offset: i64, y_offset: i64) -> Option<Self> {
        let x_new = TryInto::<i64>::try_into(self.x).ok()? + x_offset;
        let y_new = TryInto::<i64>::try_into(self.y).ok()? + y_offset;

        Some(Self {
            x: x_new.try_into().ok()?,
            y: y_new.try_into().ok()?,
        })
    }

    pub fn mid_point(&self, other: &Self) -> Option<Self> {
        let x_new =
            (TryInto::<i64>::try_into(self.x).ok()? + TryInto::<i64>::try_into(other.x).ok()?) / 2;
        let y_new =
            (TryInto::<i64>::try_into(self.y).ok()? + TryInto::<i64>::try_into(other.y).ok()?) / 2;
        Some(Self {
            x: x_new.try_into().ok()?,
            y: y_new.try_into().ok()?,
        })
    }

    pub fn move_dir(&self, dir: &Direction) -> Self {
        let offset = dir.offset();
        Coord {
            x: (TryInto::<i64>::try_into(self.x).unwrap() + offset.0)
                .try_into()
                .unwrap(),
            y: (TryInto::<i64>::try_into(self.y).unwrap() + offset.1)
                .try_into()
                .unwrap(),
        }
    }

    /// Translation needed to get from this point to `other`
    ///
    /// ```
    /// # use advent_of_code::Coord;
    ///
    /// let a = Coord::from((0, 0));
    /// let b = Coord::from((1, 1));
    /// assert_eq!(a.offset(&b), Some((1, 1)));
    /// assert_eq!(b.offset(&a), Some((-1, -1)));
    /// ```
    pub fn offset(&self, other: &Self) -> Option<(i64, i64)> {
        let x_diff =
            TryInto::<i64>::try_into(other.x).ok()? - TryInto::<i64>::try_into(self.x).ok()?;
        let y_diff =
            TryInto::<i64>::try_into(other.y).ok()? - TryInto::<i64>::try_into(self.y).ok()?;
        Some((x_diff, y_diff))
    }
}

impl<T> Coord<T>
where
    T: Copy,
{
    pub fn x(&self) -> T {
        self.x
    }

    pub fn y(&self) -> T {
        self.y
    }
}

impl<T> std::fmt::Display for Coord<T>
where
    T: std::fmt::Display,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.x, self.y,)
    }
}

pub fn positions_of<T>(input: &str, target: char) -> impl Iterator<Item = Coord<T>>
where
    T: TryFrom<usize>,
    T::Error: std::fmt::Debug,
{
    input.lines().enumerate().flat_map(move |(y, l)| {
        l.chars().enumerate().filter_map(move |(x, c)| {
            (c == target).then_some(Coord {
                x: T::try_from(x).expect("Error converting"),
                y: T::try_from(y).expect("Error converting"),
            })
        })
    })
}

/// A step on the grid, where `y` grows downward so `Up` is `(0, -1)`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
    UpLeft,
    UpRight,
    DownLeft,
    DownRight,
}

impl Direction {
    pub fn offset(&self) -> (i64, i64) {
        match self {
            Direction::Up => (0, -1),
            Direction::Down => (0, 1),
            Direction::Left => (-1, 0),
            Direction::Right => (1, 0),
            Direction::UpLeft => (-1, -1),
            Direction::UpRight => (1, -1),
            Direction::DownLeft => (-1, 1),
            Direction::DownRight => (1, 1),
        }
    }

    pub fn opposite(&self) -> Self {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
            Direction::UpLeft => Direction::DownRight,
            Direction::UpRight => Direction::DownLeft,
            Direction::DownLeft => Direction::UpRight,
            Direction::DownRight => Direction::UpLeft,
        }
    }
}

const ORTHOGONAL_DIRECTIONS: [Direction; 4] = [
    Direction::Up,
    Direction::Down,
    Direction::Left,
    Direction::Right,
];
const ALL_DIRECTIONS: [Direction; 8] = [
    Direction::DownLeft,
    Direction::Up,
    Direction::UpRight,
    Direction::Left,
    Direction::Right,
    Direction::UpLeft,
    Direction::Down,
    Direction::DownRight,
];

fn neighbor<T>(position: Coord<T>, width: T, height: T, (dx, dy): (i64, i64)) -> Option<Coord<T>>
where
    T: Copy + TryFrom<i64> + TryInto<i64>,
{
    let nx = position.x.try_into().ok()? + dx;
    let ny = position.y.try_into().ok()? + dy;
    let in_bounds =
        (0..width.try_into().ok()?).contains(&nx) && (0..height.try_into().ok()?).contains(&ny);
    in_bounds.then_some(Coord {
        x: T::try_from(nx).ok()?,
        y: T::try_from(ny).ok()?,
    })
}

pub fn neighbors<T>(
    position: Coord<T>,
    width: T,
    height: T,
    dirs: &'static [(i64, i64)],
) -> impl Iterator<Item = Coord<T>>
where
    T: Copy + TryFrom<i64> + TryInto<i64>,
{
    dirs.iter()
        .filter_map(move |&offset| neighbor(position, width, height, offset))
}

pub fn directed_neighbors<T>(
    position: Coord<T>,
    width: T,
    height: T,
    directions: &'static [Direction],
) -> impl Iterator<Item = (Coord<T>, Direction)>
where
    T: Copy + TryFrom<i64> + TryInto<i64>,
{
    directions.iter().filter_map(move |&direction| {
        neighbor(position, width, height, direction.offset()).map(|coord| (coord, direction))
    })
}

pub fn all_neighbors<T>(
    position: Coord<T>,
    width: T,
    height: T,
) -> impl Iterator<Item = (Coord<T>, Direction)>
where
    T: Copy + TryFrom<i64> + TryInto<i64>,
{
    directed_neighbors(position, width, height, &ALL_DIRECTIONS)
}

/// In-bounds orthogonal neighbors paired with the direction traveled
/// from `position` to reach it
///
/// ```
/// # use advent_of_code::{Coord, Direction, ortho_neighbors};
///
/// let neighbors: Vec<_> = ortho_neighbors(Coord::from((0, 0)), 2, 2).collect();
/// assert_eq!(
///     neighbors,
///     vec![
///         (Coord::from((0, 1)), Direction::Down),
///         (Coord::from((1, 0)), Direction::Right),
///     ]
/// );
/// ```
pub fn ortho_neighbors<T>(
    position: Coord<T>,
    width: T,
    height: T,
) -> impl Iterator<Item = (Coord<T>, Direction)>
where
    T: Copy + TryFrom<i64> + TryInto<i64>,
{
    directed_neighbors(position, width, height, &ORTHOGONAL_DIRECTIONS)
}

pub struct Rows<I>(pub I);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grid<T> {
    pub contents: HashMap<Coord<i64>, T>,
    pub width: i64,
    pub height: i64,
}

/// Renders one line per row, with a space for any position missing from
/// `contents`
///
/// ```
/// # use advent_of_code::grid_map;
///
/// let grid = grid_map::<char>(vec![vec!['a', 'b'], vec!['c', 'd']]).unwrap();
/// assert_eq!(grid.to_string(), "ab\ncd");
/// ```
impl<T> std::fmt::Display for Grid<T>
where
    T: std::fmt::Display,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let rows = (0..self.height).map(|y| {
            (0..self.width)
                .map(|x| {
                    self.contents
                        .get(&Coord { x, y })
                        .map_or_else(|| " ".to_string(), T::to_string)
                })
                .collect::<String>()
        });
        write!(f, "{}", rows.collect::<Vec<_>>().join("\n"))
    }
}

pub fn grid_map<T>(input: Vec<Vec<char>>) -> Result<Grid<T>, T::Error>
where
    T: TryFrom<char>,
{
    let height = input.len();
    let width = input.first().map_or_default(|v| v.len());
    let m: HashMap<Coord<i64>, T> = input
        .iter()
        .enumerate()
        .flat_map(move |(y, row)| {
            row.iter().enumerate().map(move |(x, c)| {
                T::try_from(*c).map(|r| {
                    (
                        Coord {
                            x: x as i64,
                            y: y as i64,
                        },
                        r,
                    )
                })
            })
        })
        .collect::<Result<_, _>>()?;

    Ok(Grid {
        contents: m,
        height: height as i64,
        width: width as i64,
    })
}
