use xmas::map2d::ByteMap;
use xmas::point2d::Point2D;

const TREE: &u8 = &b'#';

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
}
