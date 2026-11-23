//! One repository's lane: its graph, its token session, and the watchdog around both.
//!
//! A call holds the lane's mutex for its whole run. A call that never returns — an operation
//! stuck in a loop — used to keep that mutex forever, so every later call on the repository
//! waited until mcport cut it off too. Two guards stop that: a waiting call gives up after a
//! bounded wait and answers `REPO_BUSY` naming the call ahead, and a lane whose call has
//! outlived the handler deadline is replaced by a fresh one.

use super::parallel::HANDLER_DEADLINE_SECS;
use blazingly_json::Value;
use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError, TryLockError};
use std::time::{Duration, Instant};
use weavatrix_rust::Weavatrix;
use weavatrix_rust_refactor::operations as refactor;

const LANE_IDLE: Duration = Duration::from_secs(20 * 60);
/// How long a call waits for the call ahead of it on the same repository before it answers
/// `REPO_BUSY`. Shorter than the handler deadline, so the waiting call answers for itself
/// instead of being cut off by mcport.
pub(super) const LANE_WAIT: Duration = Duration::from_secs(HANDLER_DEADLINE_SECS - 15);
/// A call running longer than this has outlived its handler deadline: mcport has already
/// answered it, and nothing will ever release the lane it holds.
const WEDGED_AFTER: Duration = Duration::from_secs(HANDLER_DEADLINE_SECS);
const LANE_POLL: Duration = Duration::from_millis(20);

pub(super) struct Lane {
    pub(super) inner: Mutex<LaneInner>,
    /// The call holding `inner`, if any. Kept outside `inner` so a waiting call can name it.
    running: Mutex<Option<Running>>,
}

pub(super) struct LaneInner {
    pub(super) engine: Option<Weavatrix>,
    pub(super) session: refactor::RefactorSession,
    pub(super) used: Instant,
}

#[derive(Clone)]
pub(super) struct Running {
    pub(super) tool: String,
    pub(super) since: Instant,
}

/// Marks a lane as running one call, and clears the mark however the call ends.
pub(super) struct RunningMark<'lane>(&'lane Lane);

impl<'lane> RunningMark<'lane> {
    pub(super) fn start(lane: &'lane Lane, tool: &str) -> Self {
        lane.mark(Some(Running {
            tool: tool.to_owned(),
            since: Instant::now(),
        }));
        Self(lane)
    }
}

impl Drop for RunningMark<'_> {
    fn drop(&mut self) {
        self.0.mark(None);
    }
}

impl Lane {
    pub(super) fn new(write_allowed: bool) -> Self {
        Self {
            inner: Mutex::new(LaneInner {
                engine: None,
                session: refactor::RefactorSession::new(write_allowed),
                used: Instant::now(),
            }),
            running: Mutex::new(None),
        }
    }

    pub(super) fn mark(&self, running: Option<Running>) {
        *lock(&self.running) = running;
    }

    fn running(&self) -> Option<Running> {
        lock(&self.running).clone()
    }

    /// The call stuck on this lane past its handler deadline, if any.
    pub(super) fn wedged(&self, now: Instant) -> Option<Running> {
        self.running()
            .filter(|running| now.saturating_duration_since(running.since) >= WEDGED_AFTER)
    }

    /// Unused for [`LANE_IDLE`]. A lane another call is using is not idle; `try_lock` avoids
    /// waiting on that call while the map lock is held, which would stall every repository.
    pub(super) fn idle(&self, now: Instant) -> bool {
        let Ok(inner) = self.inner.try_lock() else {
            return false;
        };
        now.saturating_duration_since(inner.used) >= LANE_IDLE
    }

    /// `REPO_BUSY` for a call that waited its whole budget behind another call on this lane.
    pub(super) fn busy(&self, tool: &str) -> Value {
        let running = self.running();
        let (ahead, seconds) = running.as_ref().map_or(("another call", 0), |running| {
            (
                running.tool.as_str(),
                Instant::now()
                    .saturating_duration_since(running.since)
                    .as_secs(),
            )
        });
        blazingly_json::json!({
            "status": "REPO_BUSY",
            "tool": tool,
            "reason": format!(
                "`{ahead}` has been running on this repository for {seconds}s; nothing was \
                 planned or written. Retry later. A call still running after \
                 {HANDLER_DEADLINE_SECS}s is treated as stuck and the repository gets a fresh \
                 lane."
            ),
            "runningTool": running.as_ref().map(|running| running.tool.clone()),
            "runningForSecs": seconds,
        })
    }
}

/// Builds the lane's graph on first use, and refreshes it when the tree changed since.
pub(super) fn ensure_engine(inner: &mut LaneInner, target: &Path) -> Result<(), String> {
    if inner.engine.is_none() {
        let engine = Weavatrix::open(target).map_err(|error| error.to_string())?;
        engine.state().warm_communities();
        inner.engine = Some(engine);
        return Ok(());
    }
    let engine = inner
        .engine
        .as_mut()
        .ok_or_else(|| format!("repository graph is not initialized: {}", target.display()))?;
    let refreshed = engine
        .refresh_if_stale()
        .map_err(|error| format!("repository refresh failed: {error}"))?;
    if refreshed {
        engine.state().warm_communities();
    }
    Ok(())
}

pub(super) fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Locks `mutex`, giving up after `budget`. A poisoned lock is still a lock: the call that
/// panicked is over.
pub(super) fn wait_for<T>(mutex: &Mutex<T>, budget: Duration) -> Option<MutexGuard<'_, T>> {
    let started = Instant::now();
    loop {
        match mutex.try_lock() {
            Ok(guard) => return Some(guard),
            Err(TryLockError::Poisoned(poisoned)) => return Some(poisoned.into_inner()),
            Err(TryLockError::WouldBlock) => {
                if started.elapsed() >= budget {
                    return None;
                }
                std::thread::sleep(LANE_POLL);
            }
        }
    }
}
