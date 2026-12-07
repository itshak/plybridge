//! Bounded synthetic navigation, shared across all GUI candidates.
use crate::{ROWS, row, table::TableOrder};
pub const PAGE_SIZE: usize = 20;
pub const ACTIONS: [(&str, &str); 6] = [
    ("first", "First"),
    ("previous", "Previous"),
    ("next", "Next"),
    ("last", "Last"),
    ("sort", "Reverse order"),
    ("filter", "Toggle even IDs"),
];
#[derive(Default, Debug, Clone, Copy)]
pub struct PageState {
    offset: usize,
    reverse: bool,
    even_only: bool,
}
impl PageState {
    pub fn offset(&self) -> usize {
        self.offset
    }
    pub fn order(&self) -> TableOrder {
        TableOrder {
            reverse: self.reverse,
            even_only: self.even_only,
        }
    }
    pub fn count(&self) -> usize {
        if self.even_only { ROWS / 2 } else { ROWS }
    }
    pub fn rows(&self) -> Vec<String> {
        (self.offset..(self.offset + PAGE_SIZE).min(self.count()))
            .filter_map(|p| {
                let p = if self.reverse {
                    self.count() - 1 - p
                } else {
                    p
                };
                row(if self.even_only { p * 2 + 1 } else { p })
            })
            .collect()
    }
    pub fn heading(&self) -> String {
        format!(
            "Rows {}–{} of {} | {} | {}",
            self.offset + 1,
            (self.offset + PAGE_SIZE).min(self.count()),
            self.count(),
            if self.reverse {
                "descending"
            } else {
                "ascending"
            },
            if self.even_only {
                "even IDs"
            } else {
                "all IDs"
            }
        )
    }
    fn last_offset(&self) -> usize {
        (self.count() - 1) / PAGE_SIZE * PAGE_SIZE
    }
    pub fn action(&mut self, action: &str) {
        match action {
            "first" => self.offset = 0,
            "previous" => self.offset = self.offset.saturating_sub(PAGE_SIZE),
            "next" => self.offset = (self.offset + PAGE_SIZE).min(self.last_offset()),
            "last" => self.offset = self.last_offset(),
            "sort" => {
                self.reverse = !self.reverse;
                self.offset = 0;
            }
            "filter" => {
                self.even_only = !self.even_only;
                self.offset = 0;
            }
            _ => {}
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn navigation_and_filter() {
        let mut p = PageState::default();
        assert_eq!(p.rows().len(), PAGE_SIZE);
        assert_eq!(p.rows()[0], "Synthetic game 1");
        p.action("next");
        assert_eq!(p.rows()[0], "Synthetic game 21");
        p.action("previous");
        p.action("previous");
        assert_eq!(p.rows()[0], "Synthetic game 1");
        p.action("last");
        p.action("next");
        assert_eq!(p.rows().last().unwrap(), "Synthetic game 1000000");
        p.action("sort");
        p.action("filter");
        assert_eq!(p.count(), 500_000);
        assert_eq!(p.rows()[1], "Synthetic game 999998");
        p.action("last");
        assert_eq!(p.rows().last().unwrap(), "Synthetic game 2");
        p.action("sort");
        assert_eq!(p.rows()[0], "Synthetic game 2");
    }
}
