//! Stage 1, Chapter 5: references and lifetimes.
//! Run with: cargo test -p warmups s1_borrowing

/// The longer of the two strings (`a`, if tied).
/// When it works, delete every `'a` and read the error. Why can't the
/// compiler work it out here, when it can for `first_word`?
pub fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    todo!()
}

/// The first whitespace-separated word, or "" if there is none.
pub fn first_word(s: &str) -> &str {
    todo!()
}

/// A mutable reference to the largest element (any of them, if tied).
pub fn largest_mut(xs: &mut [i32]) -> Option<&mut i32> {
    todo!()
}

/// Remove consecutive duplicates in place, without using `Vec::dedup`.
pub fn dedup_adjacent(xs: &mut Vec<i32>) {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn longer_works() {
        assert_eq!(longer("abc", "de"), "abc");
        assert_eq!(longer("a", "de"), "de");
        assert_eq!(longer("ab", "cd"), "ab");
    }

    #[test]
    fn first_word_works() {
        assert_eq!(first_word("  hello world"), "hello");
        assert_eq!(first_word("one"), "one");
        assert_eq!(first_word("   "), "");
    }

    #[test]
    fn largest_mut_can_be_written_through() {
        let mut xs = [3, 9, 4];
        *largest_mut(&mut xs).unwrap() = 0;
        assert_eq!(xs, [3, 0, 4]);
        assert!(largest_mut(&mut []).is_none());
    }

    #[test]
    fn dedup_adjacent_works() {
        let mut xs = vec![1, 1, 2, 2, 2, 1];
        dedup_adjacent(&mut xs);
        assert_eq!(xs, [1, 2, 1]);
        let mut empty = vec![];
        dedup_adjacent(&mut empty);
        assert!(empty.is_empty());
    }
}
