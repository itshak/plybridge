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
}
impl LabState {
    pub fn action(&mut self, action: &str) {
        match action {
            "start" => self.job.start(),
            "cancel" => self.job.cancel(),
            "refresh" => {}
            _ => self.page.action(action),
        }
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
