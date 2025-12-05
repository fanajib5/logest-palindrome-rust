use longest_palindrome::longest_palindrome;

fn main() {
    println!("{}", longest_palindrome("abccccdd")); // Output: "dcccd"
    println!("{}", longest_palindrome("a"));        // Output: "a"
    println!("{}", longest_palindrome("aAbBABba")); // Output: "bBABb"
    println!("{}", longest_palindrome("bananas"));  // Output: "anana"
    println!("{}", longest_palindrome("kasurinirusak")); // Output: "kasurinirusak"
    println!("{}", longest_palindrome("ababbbab")); // Output: "babbbab"
    println!("{}", longest_palindrome("zzbananaxxbaananaayyaaananaaads")); // Output: "aaananaaa"
    println!("{}", longest_palindrome("xvabaxvxxbananayybbananabbvvzkkzaaananaaazkkz")); // Output: "zkkzaaananaaazkkz"
}