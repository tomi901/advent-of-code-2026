
const COLORS_LEN: usize = 6;
const COLORS: [char; COLORS_LEN] = ['r', 'o', 'y', 'g', 'b', 'v'];

pub fn find_instruction_len(code: &str) -> usize {
    // Brute force, there are better ways surely, but let's try it
    let mut guess = vec![];

    loop {
        next_guess(&mut guess);
        // println!("{}", guess.iter().collect::<String>());

        if verify(code, &guess) {
            return guess.len();
        }

        if guess.len() > 32 {
            panic!("Too many attempts!");
        }
    }
}

fn next_guess(guess: &mut Vec<char>) {
    let mut i = 0;

    loop {
        if i >= guess.len() {
            guess.push(COLORS[0]);
            return;
        }

        let current = match guess[i] {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => unreachable!(),
        };
        let next = current + 1;
        if next < COLORS_LEN {
            guess[i] = COLORS[next];
            return;
        }

        guess[i] = COLORS[0];
        i += 1;
    }
}

fn verify(code: &str, pattern: &[char]) -> bool {
    code.chars()
        .enumerate()
        .all(|(i, ch)| ch == '?' || ch == pattern[i % pattern.len()])
}

#[cfg(test)]
mod tests {
    use test_case::test_case;
    use super::*;

    #[test_case("r", "o")]
    #[test_case("v", "rr")]
    fn next_guess_works(current: &str, next_expected: &str) {
        let mut guess = current.chars().collect::<Vec<_>>();
        next_guess(&mut guess);
        let result = guess.iter().collect::<String>();
        assert_eq!(result, next_expected);
    }

    #[test_case("rgbrgbrgbr", "rgb")]
    #[test_case("?rv", "vr")]
    fn verify_works(code: &str, instructions: &str) {
        assert!(verify(code, &instructions.chars().collect::<Vec<_>>()));
    }

    #[test_case("rgbrgbrgbr", 3)]
    #[test_case("?rv", 2)]
    #[test_case("o??v???y", 5)]
    #[test_case("??bg?v??", 4)]
    #[test_case("??b?????", 1)]
    #[test_case("???", 1)]
    fn part_1_examples(code: &str, len: usize) {
        assert_eq!(find_instruction_len(code), len);
    }
}
