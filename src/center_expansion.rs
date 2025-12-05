/// Expands from given center to find longest palindrome
pub fn expand_around_center(chars: &[char], mut left: isize, mut right: isize) -> (isize, isize) {
    let n = chars.len() as isize;

    while left >= 0 && right < n && chars[left as usize] == chars[right as usize] {
        left -= 1;
        right += 1;
    }

    // hasil palindrome adalah (left+1, right-1)
    (left + 1, right - 1)
}