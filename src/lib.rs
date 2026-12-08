use core::fmt;
use std::{collections::HashMap, hash::Hash, ops::AddAssign};

pub mod template;

// Use this file to add helper functions and additional modules.

/// Returns a hashmap of the items along with the number of times it occurs in
/// the iterator
///
/// ```
/// # use advent_of_code::Counter;
///
/// let c = vec![1, 2, 2].into_iter().counter();
/// assert_eq!(c.get(&1), Some(&1));
/// assert_eq!(c.get(&2), Some(&2));
/// assert_eq!(c.get(&300), None);
/// ```
pub trait Counter: IntoIterator {
    fn counter<N>(self) -> HashMap<Self::Item, N>
    where
        N: Default + AddAssign + From<u8>;
}

impl<I> Counter for I
where
    I: IntoIterator,
    I::Item: Eq + Hash,
{
    fn counter<N>(self) -> HashMap<Self::Item, N>
    where
        N: Default + AddAssign + From<u8>,
    {
        self.into_iter().fold(HashMap::new(), |mut counts, item| {
            *counts.entry(item).or_default() += N::from(1);
            counts
        })
    }
}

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

impl<T> fmt::Display for Coord<T>
where
    T: fmt::Display,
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

const ORTHOGONAL_NEIGHBORS: [(i64, i64); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
const ALL_NEIGHBORS: [(i64, i64); 8] = [
    (-1, 1),
    (0, -1),
    (1, -1),
    (-1, 0),
    (1, 0),
    (-1, -1),
    (0, 1),
    (1, 1),
];

fn neighbors<T>(
    position: Coord<T>,
    width: T,
    height: T,
    dirs: &'static [(i64, i64)],
) -> impl Iterator<Item = Coord<T>>
where
    T: Copy + TryFrom<i64> + TryInto<i64>,
{
    dirs.iter().filter_map(move |&(dx, dy)| {
        let nx = position.x.try_into().ok()? + dx;
        let ny = position.y.try_into().ok()? + dy;
        let in_bounds =
            (0..width.try_into().ok()?).contains(&nx) && (0..height.try_into().ok()?).contains(&ny);
        in_bounds.then_some(Coord {
            x: T::try_from(nx).ok()?,
            y: T::try_from(ny).ok()?,
        })
    })
}

pub fn all_neighbors<T>(position: Coord<T>, width: T, height: T) -> impl Iterator<Item = Coord<T>>
where
    T: Copy + TryFrom<i64> + TryInto<i64>,
{
    neighbors(position, width, height, &ALL_NEIGHBORS)
}

pub fn ortho_neighbors<T>(position: Coord<T>, width: T, height: T) -> impl Iterator<Item = Coord<T>>
where
    T: Copy + TryFrom<i64> + TryInto<i64>,
{
    neighbors(position, width, height, &ORTHOGONAL_NEIGHBORS)
}
