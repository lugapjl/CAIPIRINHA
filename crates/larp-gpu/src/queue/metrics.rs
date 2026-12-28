//! Cumulative benchmark counters. Sampling never locks the queue or resets
//! counters used by the normal frame-rate log. Sum nanoseconds before rounding.

use super::Releaser;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::{Duration, Instant};

type Counters = [AtomicU64; 5];
static WAIT_NS: Counters = [const { AtomicU64::new(0) }; 5];
static HOLD_NS: Counters = [const { AtomicU64::new(0) }; 5];
static SCANS: Counters = [const { AtomicU64::new(0) }; 5];
static ENTRIES: Counters = [const { AtomicU64::new(0) }; 5];
static PASSES: Counters = [const { AtomicU64::new(0) }; 5];
static DEFERRED: Counters = [const { AtomicU64::new(0) }; 5];
static PREP_US: AtomicU64 = AtomicU64::new(0);
static THIN_WAIT_US: AtomicU64 = AtomicU64::new(0);
static INLINE_US: AtomicU64 = AtomicU64::new(0);
static SLEEP_US: AtomicU64 = AtomicU64::new(0);
static DEPENDENCY_US: AtomicU64 = AtomicU64::new(0);
static EARLY_TAIL_OPPORTUNITIES: AtomicU64 = AtomicU64::new(0);
static EARLY_TAIL_GRANTS: AtomicU64 = AtomicU64::new(0);

pub(crate) fn translation(inline: u64, sleep: u64, dependency: u64, opportunities: u64, grants: u64) {
    INLINE_US.fetch_add(inline, Relaxed);
    SLEEP_US.fetch_add(sleep, Relaxed);
    DEPENDENCY_US.fetch_add(dependency, Relaxed);
    EARLY_TAIL_OPPORTUNITIES.fetch_add(opportunities, Relaxed);
    EARLY_TAIL_GRANTS.fetch_add(grants, Relaxed);
}

pub(crate) fn log_translation(qpc_ns: u64) {
    tracing::info!(
        qpc_ns, thin_inline_us = INLINE_US.load(Relaxed),
        thin_sleep_us = SLEEP_US.load(Relaxed),
        thin_dependency_us = DEPENDENCY_US.load(Relaxed),
        early_tail_opportunities = EARLY_TAIL_OPPORTUNITIES.load(Relaxed),
        early_tail_grants = EARLY_TAIL_GRANTS.load(Relaxed),
        "benchmark: translation sample"
    );
}

pub(crate) fn enabled() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| larp_core::switch::on("LARP_LOG_BENCHMARK"))
}

pub(super) fn waited(by: Releaser, elapsed: Duration) {
    if enabled() {
        WAIT_NS[by as usize].fetch_add(elapsed.as_nanos() as u64, Relaxed);
    }
}

pub(super) fn deferred(by: Releaser) {
    if enabled() {
        DEFERRED[by as usize].fetch_add(1, Relaxed);
    }
}

pub(crate) fn frame(prep_us: u64, thin_wait_us: u64) {
    if enabled() {
        PREP_US.fetch_add(prep_us, Relaxed);
        THIN_WAIT_US.fetch_add(thin_wait_us, Relaxed);
    }
}

/// Time inside the protected drain only. This excludes queue destruction
/// and callers whose request was covered by another thread's pass.
pub(super) struct Pass {
    started: Instant,
    caller: usize,
    scans: u64,
    entries: u64,
}

impl Pass {
    pub(super) fn begin(by: Releaser) -> Option<Self> {
        enabled().then(|| Self {
            started: Instant::now(),
            caller: by as usize,
            scans: 0,
            entries: 0,
        })
    }

    // Count visits including revisits, and all consumed entries including
    // waits, signals and any additional runs coalesced under the held lock.
    pub(super) fn visit(&mut self, consumed: usize) {
        self.scans += 1;
        self.entries += consumed as u64;
    }
}

impl Drop for Pass {
    fn drop(&mut self) {
        HOLD_NS[self.caller].fetch_add(self.started.elapsed().as_nanos() as u64, Relaxed);
        SCANS[self.caller].fetch_add(self.scans, Relaxed);
        ENTRIES[self.caller].fetch_add(self.entries, Relaxed);
        PASSES[self.caller].fetch_add(1, Relaxed);
    }
}

#[cfg(windows)]
pub(crate) struct Totals {
    pub wait_us: u64,
    pub hold_us: u64,
    pub scans: u64,
    pub entries: u64,
    pub passes: u64,
    pub deferred: u64,
    pub prep_us: u64,
    pub thin_wait_us: u64,
}

#[cfg(windows)]
pub(crate) fn sample(qpc_ns: u64) -> Totals {
    let [wait_ns, hold_ns, scans, entries, passes, deferred] =
        [&WAIT_NS, &HOLD_NS, &SCANS, &ENTRIES, &PASSES, &DEFERRED]
            .map(|counters| counters.each_ref().map(|value| value.load(Relaxed)));
    tracing::info!(
        qpc_ns,
        callers = "queue,present,fence,helper,watcher",
        ?wait_ns,
        ?hold_ns,
        ?scans,
        ?entries,
        ?passes,
        ?deferred,
        "benchmark: queue callers"
    );
    Totals {
        wait_us: wait_ns.iter().sum::<u64>() / 1000,
        hold_us: hold_ns.iter().sum::<u64>() / 1000,
        scans: scans.iter().sum(),
        entries: entries.iter().sum(),
        passes: passes.iter().sum(),
        deferred: deferred.iter().sum(),
        prep_us: PREP_US.load(Relaxed),
        thin_wait_us: THIN_WAIT_US.load(Relaxed),
    }
}
