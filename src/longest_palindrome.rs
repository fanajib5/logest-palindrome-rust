use crate::palindrome_utils::is_palindrome;
use crate::center_expansion::expand_around_center;

/// Finds the longest palindromic substring in a given string
pub fn longest_palindrome(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let chars_len = chars.len();

    if chars_len == 0 {
        return String::new();
    }

    if is_palindrome(s) {
        return s.to_string();
    }

    let mut best_left = 0;
    let mut best_right = 0;

    for i in 0..chars_len {
        // palindrome ganjil (center = i)
        let (l_odd, r_odd) = expand_around_center(&chars, i as isize, i as isize);

        // palindrome genap (center= i, i+1)
        let (l_even, r_even) = expand_around_center(&chars, i as isize, (i + 1) as isize);

        // memilih mana yang lebih panjang
        let (new_left, new_right) = if (r_odd - l_odd + 1) > (r_even - l_even + 1) {
            (l_odd, r_odd)
        } else {
            (l_even, r_even)
        };

        // update best_left, best_right
        let new_len = new_right - new_left + 1;
        let best_len = best_right - best_left + 1;

        if new_len > best_len {
            best_left = new_left;
            best_right = new_right;
        }
    }

    chars[best_left as usize..=best_right as usize].iter().collect()
}