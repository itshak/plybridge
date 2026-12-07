//! Synthetic GUI fixture, not a production chess record model.
pub const ROWS: usize = 1_000_000;
pub fn row(index: usize) -> Option<String> {
    (index < ROWS).then(|| format!("Synthetic game {}", index + 1))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lazy_bounds() {
        assert_eq!(row(0).as_deref(), Some("Synthetic game 1"));
        assert_eq!(row(ROWS - 1).as_deref(), Some("Synthetic game 1000000"));
        assert_eq!(row(ROWS), None);
    }
}
