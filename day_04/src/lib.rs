
const COLORS_LEN: usize = 6;
const COLORS: [char; COLORS_LEN] = ['r', 'o', 'y', 'g', 'b', 'v'];

pub fn find_instruction_len(code: &str, len_limit: usize) -> Option<usize> {
    find_instruction(code, len_limit).map(|s| s.len())
}

pub fn find_instruction(code: &str, len_limit: usize) -> Option<String> {
    let mut len = 1;

    loop {
        if len > len_limit {
            return None;
        }

        // println!("Testing: {}", len);

        if let Some(found) = find_instruction_for_len(code, len) {
            return Some(found);
        }

        len += 1;
    }
}

fn find_instruction_for_len(code: &str, len: usize) -> Option<String> {
    let gap_count = code
        .chars()
        .take(len)
        .filter(|&ch| ch == '?')
        .count();

    if gap_count == 0 {
        let instruction: Vec<char> = code[..len].chars().collect();
        return verify(code, &instruction).then_some(instruction.iter().collect());
    }

    if !precheck(code, len) {
        return None;
    }

    let mut guess = vec![COLORS[0]; gap_count];
    while guess.len() == gap_count {
        let mut instruction: Vec<char> = code[..len].chars().collect();

        for &ch in &guess {
            let to_replace = instruction.iter().position(|&c| c == '?').unwrap();
            instruction[to_replace] = ch;
        }

        if verify(code, &instruction) {
            return Some(instruction.iter().collect());
        }

        next_guess(&mut guess);
    }

    None
}

fn precheck(code: &str, len: usize) -> bool {
    // First, before trying, make sure this length can work with the remaining gaps
    let pattern: Vec<char> = code[..len].chars().collect();
    if !verify(code, &pattern) {
        return false;
    }

    let code_chars: Vec<char> = code.chars().collect();
    pattern.iter()
        .enumerate()
        .filter(|&(_, &ch)| ch == '?')
        .all(|(i, _)| {
            let mut next_i = i + len;
            let Some(&test_ch) = code_chars.get(next_i) else {
                return true; // We don't test against chars outside the str
            };
            let mut test_ch = test_ch;

            next_i += len;
            while next_i < code_chars.len() {
                // We verified that even if we are testing with a pattern char's "?",
                // there are some combinations in the same looped index that would fail.
                // e.g.: "r" and "g" found in the same corresponding positions as "?"
                let next_ch = code_chars[next_i];
                if test_ch == '?' {
                    test_ch = next_ch;
                } else if next_ch != '?' && next_ch != test_ch {
                    return false;
                }

                next_i += len;
            }

            true
        })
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
        .all(|(i, ch)| {
            if ch == '?' {
                return true;
            }

            let current_pattern_char = pattern[i % pattern.len()];
            current_pattern_char == '?' || ch == current_pattern_char
        })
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
    #[test_case("?r?r", 1)]
    #[test_case("rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r", 16)]
    fn examples(code: &str, len: usize) {
        assert_eq!(find_instruction_len(code, 32).unwrap(), len);
    }
}
