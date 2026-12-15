use std::io;

use crate::MxfError;

/// Check a Batch or Array header (ST 377-1:2011 §4.3) before anything is
/// sized from it: the item length must be the one the field defines, and
/// `count` items must fit in the `remaining` bytes of the value. Returns the
/// count as a `usize`.
///
/// An empty batch is accepted whatever its item length says.
pub(crate) fn batch_count(
    count: u32,
    item_len: u32,
    expected_item_len: u32,
    remaining: u64,
    field: &'static str,
) -> Result<usize, MxfError> {
    if count == 0 {
        return Ok(0);
    }
    if item_len != expected_item_len {
        return Err(MxfError::Io(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("{field}: item length {item_len}, expected {expected_item_len}"),
        )));
    }
    // u32 × u32 fits in u64.
    if u64::from(count) * u64::from(item_len) > remaining {
        return Err(MxfError::Truncated(field));
    }
    usize::try_from(count).map_err(|_| MxfError::Truncated(field))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_a_batch_that_fits() {
        assert_eq!(batch_count(2, 16, 16, 32, "x").unwrap(), 2);
        assert_eq!(batch_count(2, 16, 16, 40, "x").unwrap(), 2);
    }

    #[test]
    fn accepts_an_empty_batch_with_any_item_length() {
        assert_eq!(batch_count(0, 0, 16, 0, "x").unwrap(), 0);
        assert_eq!(batch_count(0, 16, 16, 0, "x").unwrap(), 0);
    }

    #[test]
    fn rejects_a_count_beyond_the_value() {
        assert!(matches!(
            batch_count(u32::MAX, 16, 16, 64, "x"),
            Err(MxfError::Truncated("x"))
        ));
        assert!(matches!(
            batch_count(3, 16, 16, 47, "x"),
            Err(MxfError::Truncated("x"))
        ));
    }

    #[test]
    fn rejects_a_wrong_item_length() {
        assert!(matches!(
            batch_count(1, 17, 16, 64, "x"),
            Err(MxfError::Io(e)) if e.kind() == io::ErrorKind::InvalidData
        ));
    }
}
