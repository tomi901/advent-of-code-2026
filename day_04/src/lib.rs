pub const WILDCARD: u8 = b'?';

pub fn find_instruction_len(code: &str, len_limit: usize) -> Option<usize> {
    find_instruction(code, len_limit).map(|s| s.len())
}

pub fn find_instruction(code: &str, len_limit: usize) -> Option<String> {
    let code = code.as_bytes();
    // A pattern as long as the code itself always fits, so there is no point searching beyond
    (1..=len_limit.min(code.len()))
        .find_map(|len| pattern_for_len(code, len))
        .map(|pattern| String::from_utf8(pattern).expect("input is ASCII"))
}

fn pattern_for_len(code: &[u8], len: usize) -> Option<Vec<u8>> {
    // Simpler than I thought, I overengineered on the previous commit, here we simplify.
    // We simply select a pattern len, and then check how that pattern would look like if
    // we check the next chars. If we find a conflict, "r" and "g" in the same wrapped index,
    // we know that this pattern length is not valid.
    let mut pattern = vec![WILDCARD; len];

    for (i, &ch) in code.iter().enumerate() {
        if ch == WILDCARD {
            continue;
        }

        let slot = &mut pattern[i % len];
        if *slot == WILDCARD {
            *slot = ch;
        } else if *slot != ch {
            return None;
        }
    }

    Some(pattern)
}

#[cfg(test)]
mod tests {
    use test_case::test_case;
    use super::*;

    #[test_case("rgbrgbrgbr", "rgb")]
    #[test_case("?rv", "vr")]
    #[test_case("o??v???y", "o?yv?")]
    #[test_case("?r?r", "r")]
    fn finds_pattern(code: &str, expected: &str) {
        assert_eq!(find_instruction(code, 32).unwrap(), expected);
    }

    #[test_case("rgbrgbrgbr", 3)]
    #[test_case("?rv", 2)]
    #[test_case("o??v???y", 5)]
    #[test_case("??bg?v??", 4)]
    #[test_case("??b?????", 1)]
    #[test_case("???", 1)]
    #[test_case("?r?r", 1)]
    #[test_case("??r?r", 1)]
    #[test_case("rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r", 16)]
    fn examples(code: &str, len: usize) {
        assert_eq!(find_instruction_len(code, 32).unwrap(), len);
    }
}
