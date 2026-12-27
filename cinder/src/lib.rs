//! Cinder: a small key-value database that grows with the course.
//!
//! Stage 1 uses functions and borrowed data only. Structs, enums and
//! modules come later. Run with: cargo test -p cinder

// Remove this line once every function is written.
#![allow(unused_variables)]

/// Split a command line into its first word and the rest, both trimmed.
/// Returns `None` for a blank line. Both results must borrow from `line`:
/// don't allocate any new strings.
///
/// `"  set  name Ada Lovelace "` gives `("set", "name Ada Lovelace")`.
pub fn split_command(line: &str) -> Option<(&str, &str)> {
    todo!()
}

/// Look up `key`. The result borrows from `entries`, not from `key`.
/// How does the signature say so, and why does that help the caller?
pub fn get<'a>(entries: &'a [(String, String)], key: &str) -> Option<&'a str> {
    todo!()
}

/// Insert or overwrite `key`. Returns the previous value, if any.
/// Don't clone anything.
pub fn set(entries: &mut Vec<(String, String)>, key: String, value: String) -> Option<String> {
    todo!()
}

/// Remove `key` and return its value, if it was there. Don't clone anything.
pub fn remove(entries: &mut Vec<(String, String)>, key: &str) -> Option<String> {
    todo!()
}
