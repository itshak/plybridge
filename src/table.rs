//! Common lazy row projection for GUI qualification, not production chess records.
use crate::ROWS;
pub const HEADERS: [&str; 4] = ["Game", "White", "Black", "Result"];
pub const WIDTHS: [f32; 4] = [200., 140., 140., 90.];
pub const RESULTS: [&str; 3] = ["1-0", "0-1", "1/2-1/2"];
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TableOrder {
    pub reverse: bool,
    pub even_only: bool,
}
impl TableOrder {
    pub fn count(self) -> usize {
        if self.even_only { ROWS / 2 } else { ROWS }
    }
    pub fn id(self, position: usize) -> Option<usize> {
        if position >= self.count() {
            return None;
        }
        let p = if self.reverse {
            self.count() - 1 - position
        } else {
            position
        };
        Some(if self.even_only { (p + 1) * 2 } else { p + 1 })
    }
    pub fn position(self, id: usize) -> Option<usize> {
        if id == 0 || id > ROWS || (self.even_only && !id.is_multiple_of(2)) {
            return None;
        }
        let p = if self.even_only { id / 2 - 1 } else { id - 1 };
        Some(if self.reverse {
            self.count() - 1 - p
        } else {
            p
        })
    }
    pub fn cell(self, position: usize, column: usize) -> Option<String> {
        let id = self.id(position)?;
        cell(id, column)
    }
}
pub fn cell(id: usize, column: usize) -> Option<String> {
    if id == 0 || id > ROWS {
        return None;
    }
    Some(match column {
        0 => format!("Synthetic game {id}"),
        1 => format!("White {}", (id - 1) % 1000 + 1),
        2 => format!("Black {}", (id + 499) % 1000 + 1),
        3 => RESULTS[(id - 1) % 3].into(),
        _ => return None,
    })
}
pub fn row_label(id: usize) -> String {
    (0..HEADERS.len())
        .filter_map(|column| cell(id, column))
        .collect::<Vec<_>>()
        .join(", ")
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_inverse_and_bounds() {
        for reverse in [false, true] {
            for even_only in [false, true] {
                let order = TableOrder { reverse, even_only };
                for p in [0, 1, 19, 20, order.count() - 1] {
                    assert_eq!(order.position(order.id(p).unwrap()), Some(p));
                }
                assert_eq!(order.id(order.count()), None);
                assert_eq!(order.position(0), None);
                assert_eq!(order.position(ROWS + 1), None);
            }
        }
        assert_eq!(cell(1, 0).unwrap(), "Synthetic game 1");
        assert_eq!(cell(1, 3).unwrap(), "1-0");
        assert_eq!(cell(1, 4), None);
    }
}
