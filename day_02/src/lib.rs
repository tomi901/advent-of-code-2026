
pub fn traveled_distance(program: &str) -> u32 {
    const MAX: u32 = 6;
    let mut cur = 0;

    for char in program.trim().chars() {
        // let previous = cur;

        let local_cur = cur % MAX;
        let local_next = match char {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => unreachable!()
        };

        let distance = if local_cur >= local_next {
            MAX - local_cur.abs_diff(local_next)
        } else {
          local_next - local_cur
        };
        cur += distance;

        // println!("{} traveled to: {} ({} distance)", char, cur, cur.abs_diff(previous));
    }

    cur
}

pub fn traveled_distance_rearranged(program: &str) -> u32 {
    let mut list = program.trim().chars().collect::<Vec<_>>();
    list.sort_by_key(|char| match char {
        'r' => -10000,
        'o' => -1,
        'y' => -2,
        'g' => -3,
        'b' => -4,
        'v' => -5,
        _ => unreachable!()
    });

    let rearranged: String = list.iter().collect();
    // println!("{}", rearranged);
    traveled_distance(&rearranged)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_1_test_case_1() {
        assert_eq!(traveled_distance("obbvb"), 16);
    }

    #[test]
    fn part_2_test_case_1() {
        assert_eq!(traveled_distance_rearranged("rybryb"), 32);
    }
}
