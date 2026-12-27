//! Stage 1, Chapter 3: fundamental types.
//! Run with: cargo test -p warmups s1_types

/// The average of `xs`, or `None` if it is empty.
pub fn mean(xs: &[f64]) -> Option<f64> {
    todo!()
}

/// The sum of `xs`, or `None` if it does not fit in a `u8`.
/// It must never panic and never wrap.
pub fn checked_sum(xs: &[u8]) -> Option<u8> {
    todo!()
}

/// Combine four bytes, least significant first, into a `u32`.
/// Use shifts and casts, not `u32::from_le_bytes`.
/// (Cinder's file format needs this in Stage 7.)
pub fn u32_from_le(bytes: [u8; 4]) -> u32 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mean_works() {
        assert_eq!(mean(&[1.0, 2.0, 6.0]), Some(3.0));
        assert_eq!(mean(&[]), None);
    }

    #[test]
    fn checked_sum_detects_overflow() {
        assert_eq!(checked_sum(&[]), Some(0));
        assert_eq!(checked_sum(&[250, 5]), Some(255));
        assert_eq!(checked_sum(&[250, 6]), None);
    }

    #[test]
    fn u32_from_le_works() {
        assert_eq!(u32_from_le([1, 0, 0, 0]), 1);
        assert_eq!(u32_from_le([0x78, 0x56, 0x34, 0x12]), 0x1234_5678);
        assert_eq!(u32_from_le([255; 4]), u32::MAX);
    }
}
