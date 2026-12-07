//! Shared GUI action contract and independent background worker.
use crate::{job::Job, paging::PageState};
pub const JOB_ACTIONS: [(&str, &str); 3] = [
    ("start", "Start work"),
    ("cancel", "Cancel work"),
    ("refresh", "Refresh progress"),
];
#[derive(Default)]
pub struct LabState {
    page: PageState,
    job: Job,
    selected: Option<usize>,
    preview: crate::preview::Preview,
}
impl LabState {
    pub fn action(&mut self, action: &str) {
        if self.preview.action(action) {
            return;
        }
        match action {
            "start" => self.job.start(),
            "cancel" => self.job.cancel(),
            "refresh" => {}
            _ if action.starts_with("select:") => {
                if let Ok(id) = action[7..].parse::<usize>()
                    && self.page.order().position(id).is_some()
                {
                    self.selected = Some(id);
                }
            }
            _ => {
                self.page.action(action);
                if matches!(action, "sort" | "filter") {
                    if self
                        .selected
                        .is_some_and(|id| self.page.order().position(id).is_none())
                    {
                        self.selected = None;
                    }
                } else {
                    self.selected = self.page.order().id(if action == "last" {
                        self.page.order().count() - 1
                    } else {
                        self.page.offset()
                    });
                }
            }
        }
    }
    pub fn preview(&self) -> &crate::preview::Preview {
        &self.preview
    }
    pub fn order(&self) -> crate::table::TableOrder {
        self.page.order()
    }
    pub fn offset(&self) -> usize {
        self.page.offset()
    }
    pub fn selected(&self) -> Option<usize> {
        self.selected
    }
    pub fn selection_position(&self) -> Option<usize> {
        self.selected.and_then(|id| self.order().position(id))
    }
    pub fn selection_label(&self) -> String {
        self.selected
            .map(crate::table::row_label)
            .unwrap_or_else(|| "No game selected".into())
    }
    pub fn rows(&self) -> Vec<String> {
        self.page.rows()
    }
    pub fn heading(&self) -> String {
        self.page.heading()
    }
    pub fn status(&self) -> String {
        self.job.status()
    }
    pub fn snapshot(&self) -> (String, bool) {
        self.job.snapshot()
    }
    pub fn running(&self) -> bool {
        self.job.running()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn selection_identity() {
        let mut lab = LabState::default();
        lab.action("select:42");
        lab.action("sort");
        assert_eq!(lab.selected(), Some(42));
        assert_eq!(lab.selection_position(), Some(999958));
        lab.action("filter");
        assert_eq!(lab.selected(), Some(42));
        lab.action("select:13");
        assert_eq!(lab.selected(), Some(42));
        lab.action("filter");
        lab.action("select:13");
        lab.action("filter");
        assert_eq!(lab.selected(), None);
        lab.action("last");
        assert_eq!(lab.selected(), Some(2));
    }
}
