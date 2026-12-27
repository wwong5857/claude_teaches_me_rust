//! Stage 1, Chapter 4: ownership and moves.
//! Run with: cargo test -p warmups s1_ownership
//!
//! Rule for this file: no `.clone()`, `.to_string()`, `.to_owned()`
//! or `String::from`.

/// Add "!" to the end of `s` and give it back.
pub fn shout(s: String) -> String {
    todo!()
}

/// Return the longest string in `words` (the first one, if tied).
/// The test checks that you moved it out instead of copying it.
pub fn take_longest(words: Vec<String>) -> Option<String> {
    todo!()
}

/// Put `new` into `slot` and return what was there before.
/// Try the obvious `let old = *slot;` first and read the error.
pub fn replace_value(slot: &mut String, new: String) -> String {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(ws: &[&str]) -> Vec<String> {
        ws.iter().map(|w| w.to_string()).collect()
    }

    #[test]
    fn shout_works() {
        assert_eq!(shout("hey".to_string()), "hey!");
    }

    #[test]
    fn take_longest_moves_the_string() {
        let ws = words(&["a", "ccc", "ddd", "bb"]);
        let address = ws[1].as_ptr();
        let longest = take_longest(ws).unwrap();
        assert_eq!(longest, "ccc");
        assert_eq!(longest.as_ptr(), address, "the text was copied, not moved");
        assert_eq!(take_longest(vec![]), None);
    }

    #[test]
    fn replace_value_returns_the_old_one() {
        let mut slot = "old".to_string();
        assert_eq!(replace_value(&mut slot, "new".to_string()), "old");
        assert_eq!(slot, "new");
    }
}
