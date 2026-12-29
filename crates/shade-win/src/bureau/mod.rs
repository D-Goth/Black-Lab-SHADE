pub mod app;
pub mod forms;
mod menu;
pub mod sensors;
pub mod services;

use std::sync::atomic::{AtomicU64, Ordering};

static TURN: AtomicU64 = AtomicU64::new(0);

// [APP-32]
#[derive(Clone, Copy)]
pub struct Life(u64);

impl Life {
    pub fn next() -> Self {
        Self(TURN.fetch_add(1, Ordering::Relaxed) + 1)
    }

    pub fn on(self) -> bool {
        TURN.load(Ordering::Relaxed) == self.0
    }

    pub fn end() {
        TURN.fetch_add(1, Ordering::Relaxed);
    }
}
