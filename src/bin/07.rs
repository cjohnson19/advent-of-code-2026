use std::collections::{HashMap, HashSet};

use advent_of_code::Coord;
use chumsky::{
    IterParser, Parser,
    primitive::{choice, just},
    text,
};
use itertools::Itertools;
use nalgebra::DMatrix;

advent_of_code::solution!(7);

#[derive(Debug, Clone, PartialEq, Eq)]
enum LocationDesc<'src> {
    At {
        ident: &'src str,
        pos: Coord<i64>,
    },
    Offset {
        ident: &'src str,
        from: &'src str,
        x: i64,
        y: i64,
    },
    Between {
        ident: &'src str,
        point_a: &'src str,
        point_b: &'src str,
    },
}

impl<'src> LocationDesc<'src> {
    fn ident(&self) -> &'src str {
        match self {
            LocationDesc::At { ident, .. } => ident,
            LocationDesc::Offset { ident, .. } => ident,
            LocationDesc::Between { ident, .. } => ident,
        }
    }

    fn direct_connections(&self) -> impl Iterator<Item = &'src str> {
        match self {
            LocationDesc::At { ident, .. } => vec![*ident].into_iter(),
            LocationDesc::Offset { ident, from, .. } => vec![*ident, *from].into_iter(),
            LocationDesc::Between {
                ident,
                point_a,
                point_b,
            } => vec![*ident, *point_a, *point_b].into_iter(),
        }
    }
}

fn deduce_location<'src>(
    id: &'src str,
    points: &Vec<LocationDesc<'src>>,
    known_locations: &mut HashMap<&'src str, Coord<i64>>,
    attempted: &mut HashSet<&'src str>,
) -> Option<Coord<i64>> {
    if let Some(p) = known_locations.get(id) {
        return Some(*p);
    }

    if attempted.contains(id) {
        return None;
    }
    attempted.insert(id);

    for point in points
        .iter()
        .filter(|&location| location.direct_connections().contains(id))
    {
        match point {
            LocationDesc::At { ident, pos } => {
                known_locations.insert(ident, *pos);
                return Some(*pos);
            }
            LocationDesc::Offset { ident, from, x, y } if *from == id => {
                let Some(offset_position) =
                    deduce_location(ident, points, known_locations, attempted)
                else {
                    continue;
                };
                let this_position = offset_position.translated(-*x, -*y)?;
                known_locations.insert(id, this_position);
                return Some(this_position);
            }
            LocationDesc::Offset { from, x, y, .. } => {
                let Some(from_position) = deduce_location(from, points, known_locations, attempted)
                else {
                    continue;
                };
                let this_position = from_position.translated(*x, *y)?;
                known_locations.insert(id, this_position);
                return Some(this_position);
            }
            LocationDesc::Between {
                ident,
                point_a,
                point_b,
            } if *ident == id => {
                let Some(a_pos) = deduce_location(point_b, points, known_locations, attempted)
                else {
                    continue;
                };
                let Some(b_pos) = deduce_location(point_a, points, known_locations, attempted)
                else {
                    continue;
                };
                let ident_position = a_pos.mid_point(&b_pos)?;
                known_locations.insert(id, ident_position);
                return Some(ident_position);
            }
            LocationDesc::Between {
                ident,
                point_a,
                point_b,
            } if *point_a == id => {
                let Some(b_pos) = deduce_location(point_b, points, known_locations, attempted)
                else {
                    continue;
                };
                let Some(identifier_position) =
                    deduce_location(ident, points, known_locations, attempted)
                else {
                    continue;
                };
                let (x_diff, y_diff) = b_pos.offset(&identifier_position)?;
                let point_a_position = identifier_position.translated(x_diff, y_diff)?;
                known_locations.insert(id, point_a_position);
                return Some(point_a_position);
            }
            LocationDesc::Between { ident, point_a, .. } => {
                let Some(a_pos) = deduce_location(point_a, points, known_locations, attempted)
                else {
                    continue;
                };
                let Some(identifier_position) =
                    deduce_location(ident, points, known_locations, attempted)
                else {
                    continue;
                };
                let (x_diff, y_diff) = a_pos.offset(&identifier_position)?;
                let point_b_position = identifier_position.translated(x_diff, y_diff)?;
                known_locations.insert(id, point_b_position);
                return Some(point_b_position);
            }
        }
    }

    None
}

fn parser<'src>() -> impl Parser<'src, &'src str, Vec<LocationDesc<'src>>> {
    let ident = text::ascii::ident().padded_by(text::inline_whitespace());
    let digits = text::int(10);
    let number = digits.from_str::<i64>().unwrapped();
    let signed_number = choice((
        just('+').ignore_then(number),
        just('-').ignore_then(number).map(|n| -n),
    ));
    choice((
        ident
            .then_ignore(just("is at").padded())
            .then(number)
            .then_ignore(just(','))
            .then(number)
            .map(|((id, x), y)| LocationDesc::At {
                ident: id,
                pos: Coord { x, y },
            }),
        ident
            .then_ignore(just("is between").padded())
            .then(ident)
            .then_ignore(just("and").padded())
            .then(ident)
            .map(|((ident, a), b)| LocationDesc::Between {
                ident,
                point_a: a,
                point_b: b,
            }),
        ident
            .then_ignore(just("is").padded())
            .then(signed_number)
            .then_ignore(just(','))
            .then(signed_number)
            .then_ignore(just("from").padded())
            .then(ident)
            .map(|(((ident, x), y), from)| LocationDesc::Offset { ident, from, x, y }),
    ))
    .separated_by(text::newline())
    .allow_trailing()
    .collect()
}

pub fn part_one(input: &str) -> Option<Coord<i64>> {
    let point_descriptions = parser().parse(input).unwrap();

    deduce_location(
        "SHOVEL",
        &point_descriptions,
        &mut HashMap::new(),
        &mut HashSet::new(),
    )
}

pub fn part_two(input: &str) -> Option<Coord<i64>> {
    let points = parser().parse(input).unwrap();

    let index_map: HashMap<&str, usize> = points
        .iter()
        .flat_map(|loc| loc.direct_connections())
        .unique()
        .enumerate()
        .map(|(i, name)| (name, i))
        .collect();

    let mut coeff_matrix = DMatrix::<f64>::zeros(points.len(), index_map.len());
    let mut point_matrix = DMatrix::<f64>::zeros(points.len(), 2);

    for (row, point) in points.iter().enumerate() {
        let point_col = index_map[point.ident()];
        match point {
            LocationDesc::At { pos, .. } => {
                coeff_matrix[(row, point_col)] = 1.0;
                point_matrix[(row, 0)] = pos.x() as f64;
                point_matrix[(row, 1)] = pos.y() as f64;
            }
            LocationDesc::Offset { from, x, y, .. } => {
                coeff_matrix[(row, point_col)] = 1.0;
                coeff_matrix[(row, index_map[from])] = -1.0;
                point_matrix[(row, 0)] = *x as f64;
                point_matrix[(row, 1)] = *y as f64;
            }
            LocationDesc::Between {
                point_a, point_b, ..
            } => {
                coeff_matrix[(row, point_col)] = 2.0;
                coeff_matrix[(row, index_map[point_a])] = -1.0;
                coeff_matrix[(row, index_map[point_b])] = -1.0;
            }
        }
    }

    let res = coeff_matrix
        .svd(true, true)
        .solve(&point_matrix, 1e-9)
        .ok()?;
    let x = res[(index_map["X"], 0)].round() as i64;
    let y = res[(index_map["X"], 1)].round() as i64;

    Some(Coord { x, y })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(Coord { x: 10185, y: 13797 }));
    }

    #[test]
    #[ignore = "Test input gives no case"]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
