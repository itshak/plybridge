//! A paced, cancellable synthetic UI workload, not a throughput benchmark.
use crate::{ROWS, simulate};
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};
#[derive(Clone, Debug, Default, PartialEq, Eq)]
enum State {
    #[default]
    Idle,
    Running(usize),
    Finished(crate::WorkResult),
    Failed(String),
}
#[derive(Default)]
pub struct Job {
    state: Arc<Mutex<State>>,
    stop: Arc<AtomicBool>,
}
impl Job {
    pub fn start(&mut self) {
        self.start_with_delay(Duration::from_millis(10));
    }
    fn start_with_delay(&mut self, delay: Duration) {
        let mut state = self.state.lock().unwrap();
        if matches!(*state, State::Running(_)) {
            return;
        }
        self.stop.store(false, Ordering::Relaxed);
        *state = State::Running(0);
        let progress = self.state.clone();
        let stop = self.stop.clone();
        let spawned = thread::Builder::new()
            .name("lab-worker".into())
            .spawn(move || {
                let result = simulate(ROWS, &stop, |n| {
                    if n % 8192 == 0 || n == ROWS {
                        *progress.lock().unwrap() = State::Running(n);
                        if n < ROWS {
                            thread::sleep(delay);
                        }
                    }
                });
                *progress.lock().unwrap() = State::Finished(result);
            });
        if let Err(err) = spawned {
            *state = State::Failed(err.to_string());
        }
    }
    pub fn cancel(&self) {
        self.stop.store(true, Ordering::Relaxed);
    }
    pub fn snapshot(&self) -> (String, bool) {
        let state = self.state.lock().unwrap();
        let text = match &*state {
            State::Idle => "Idle".into(),
            State::Running(n) => format!("Running: {n} / {ROWS}"),
            State::Finished(r) => format!(
                "{}: {} / {ROWS}; checksum {}",
                if r.cancelled {
                    "Cancelled"
                } else {
                    "Completed"
                },
                r.processed,
                r.checksum
            ),
            State::Failed(e) => format!("Worker error: {e}"),
        };
        (text, matches!(*state, State::Running(_)))
    }
    pub fn status(&self) -> String {
        self.snapshot().0
    }
    pub fn running(&self) -> bool {
        matches!(*self.state.lock().unwrap(), State::Running(_))
    }
}
impl Drop for Job {
    fn drop(&mut self) {
        self.cancel();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn finish(job: &Job) {
        let deadline = std::time::Instant::now() + Duration::from_secs(3);
        while job.running() {
            assert!(std::time::Instant::now() < deadline);
            thread::sleep(Duration::from_millis(1));
        }
    }
    #[test]
    fn completion_cancel_and_restart() {
        let mut job = Job::default();
        job.start_with_delay(Duration::ZERO);
        finish(&job);
        assert_eq!(
            job.status(),
            "Completed: 1000000 / 1000000; checksum 500000500000"
        );
        job.start();
        job.start(); // no concurrent job
        job.cancel();
        finish(&job);
        assert!(job.status().starts_with("Cancelled:"));
        job.start_with_delay(Duration::ZERO);
        finish(&job);
        assert!(job.status().starts_with("Completed:"));
    }
}
