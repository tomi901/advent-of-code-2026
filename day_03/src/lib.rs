use std::cmp::Ordering;
use std::collections::HashSet;
use xmas::map2d::ByteMap;
use xmas::point2d::Point2D;

const TREE: &u8 = &b'#';
type Corners = [Point2D; 4];

#[derive(Eq, PartialEq)]
struct SortedPoint(pub Point2D);

impl PartialOrd<Self> for SortedPoint {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for SortedPoint {
    fn cmp(&self, other: &Self) -> Ordering {
        let a = self.0;
        let b = other.0;
        match a.0.cmp(&b.0) {
            Ordering::Less => Ordering::Less,
            Ordering::Greater => Ordering::Greater,
            Ordering::Equal => a.1.cmp(&b.1),
        }
    }
}

pub fn count_squares(forest: &ByteMap) -> u32 {
    let mut count = 0;
    for (from, tile_top_left) in forest.iter_with_points() {
        if tile_top_left != TREE {
            continue;
        }

        for next_x in (from.0 + 1)..forest.width() as isize {
            let tile_top_right = forest
                .get_tile(Point2D(next_x, from.1))
                .unwrap();
            if tile_top_right != TREE {
                continue;
            }

            let length = next_x - from.0;
            let next_y = from.1 + length;
            let tile_bottom_left = forest.get_tile(Point2D(from.0, next_y));
            if tile_bottom_left != Some(TREE) {
                continue;
            }

            let to = Point2D(next_x, next_y);
            let tile_bottom_right = forest
                .get_tile(to)
                .unwrap();
            if tile_bottom_right == TREE {
                // Four corners found!
                // println!("Found square: {} -> {}", from, to);
                count += 1;
            }
        }
    }

    count
}

pub fn count_squares_rotated(forest: &ByteMap) -> u32 {
    let mut paths: HashSet<Corners> = HashSet::new();
    
    for (from, tile_top_left) in forest.iter_with_points() {
        if tile_top_left != TREE {
            continue;
        }

        let next_iter = ((from.0 + 1)..forest.width() as isize)
            .flat_map(move |x| (0..forest.height() as isize).map(move |y| Point2D(x, y)));
        'outer: for check_point in next_iter {
            let check_tile = forest.get_tile(check_point).unwrap();
            if check_tile != TREE {
                continue;
            }

            // println!("Checking: {} -> {}", from, check_point);

            let mut corners = Vec::with_capacity(4);
            corners.push(from);
            corners.push(check_point);

            let offset = check_point - from;
            let mut next_offset = offset;
            let mut next_check_point = check_point;
            for _ in 0..2 {
                // 90-degree clockwise rotation
                next_offset = Point2D(-next_offset.1, next_offset.0);
                next_check_point += next_offset;
                let check_tile = forest.get_tile(next_check_point);
                if check_tile != Some(TREE) {
                    continue 'outer;
                }

                // println!("And: {}", next_check_point);
                corners.push(next_check_point);
            }

            corners.sort_by_key(|a| SortedPoint(*a));
            let corners_fixed: Corners = [corners[0], corners[1], corners[2], corners[3]];
            // Check passed, all 4 rotated corners are TREE
            paths.insert(corners_fixed);
            // println!("!!!! Found square {}: {:?}", count, corners);
            
            // let mut debug_map = ByteMap::new_filled(forest.size(), b'.');
            // for corner in corners {
            //     debug_map.set_tile(corner, *TREE);
            // }
            // println!("{}", debug_map);
        }
    }

    paths.len() as u32
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;
    use super::*;

    fn map(s: &str) -> ByteMap {
        ByteMap::from_str(s).unwrap()
    }

    #[test]
    fn example_5_squares() {
        let forest = map(r"#.#.#
.....
#.#.#
.....
#.#.#
");
        assert_eq!(count_squares(&forest), 5);
    }

    #[test]
    fn example_30_squares() {
        let forest = map(r"#####
#####
#####
#####
#####
");
        assert_eq!(count_squares(&forest), 30);
    }

    #[test]
    fn example_rotated_6_squares() {
        let forest = map(r"#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
");
        assert_eq!(count_squares_rotated(&forest), 6);
    }

    #[test]
    fn example_rotated_196_squares() {
        let forest = map(r"#####
#####
#####
#####
#####
");
        assert_eq!(count_squares_rotated(&forest), 196);
    }
}
