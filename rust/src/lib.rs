/// Removes later duplicates while preserving the order of first occurrences.
pub fn unique<T: PartialEq>(values: &mut Vec<T>) -> &mut Vec<T> {
    let mut index = 0;
    while index < values.len() {
        if values[..index].contains(&values[index]) {
            values.remove(index);
        } else {
            index += 1;
        }
    }
    values
}

/// Returns a deduplicated copy and leaves the input untouched.
pub fn unique_immutable<T: PartialEq + Clone>(values: &[T]) -> Vec<T> {
    let mut result = values.to_vec();
    unique(&mut result);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_integer_fixtures() {
        let parse = |s: &str| -> Vec<i32> {
            s.split_whitespace()
                .map(|item| item.parse().unwrap())
                .collect()
        };
        for row in include_str!("fixtures.txt").lines() {
            let (input, expected) = row.split_once('|').unwrap();
            let input = parse(input);
            let expected = parse(expected);
            assert_eq!(unique_immutable(&input), expected);
            let mut mutable = input;
            assert_eq!(unique(&mut mutable), &expected);
        }
    }

    #[test]
    fn keeps_nan_and_collapses_signed_zero() {
        let values = unique_immutable(&[f64::NAN, -0.0, 0.0, f64::NAN]);
        assert_eq!(values.len(), 3);
        assert!(values[0].is_nan() && values[2].is_nan());
        assert!(values[1].is_sign_negative() && values[1] == 0.0);
    }
}
