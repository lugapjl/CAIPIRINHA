//! Release benchmark counters. The GPU sample supplies a common QPC stamp.
//! Each worker updates its own cache lines. Sampling never takes a queue,
//! cache or worker lock. Totals are cumulative, not an atomic snapshot.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::time::Instant;

use super::{Phase, READER_SLOT, Served, stats};

static ENABLED: AtomicBool = AtomicBool::new(false);

#[repr(align(128))]
struct Worker {
    read_bytes: AtomicU64,
    inflate_ns: AtomicU64,
    unpack_ns: AtomicU64,
    requests: AtomicU64,
    failed: AtomicU64,
    cache_hits: AtomicU64,
    store_hits: AtomicU64,
    reuse_requests: AtomicU64,
    reused_buffers: AtomicU64,
    reused_bytes: AtomicU64,
    exact_matches: AtomicU64,
}

impl Worker {
    const fn new() -> Self {
        Self {
            read_bytes: AtomicU64::new(0),
            inflate_ns: AtomicU64::new(0),
            unpack_ns: AtomicU64::new(0),
            requests: AtomicU64::new(0),
            failed: AtomicU64::new(0),
            cache_hits: AtomicU64::new(0),
            store_hits: AtomicU64::new(0),
            reuse_requests: AtomicU64::new(0),
            reused_buffers: AtomicU64::new(0),
            reused_bytes: AtomicU64::new(0),
            exact_matches: AtomicU64::new(0),
        }
    }
}

// The explicit pool is capped at 64. Sharing a slot on a larger future
// pool would still be correct since increments are atomic.
static WORKERS: [Worker; 64] = [const { Worker::new() }; 64];

pub(super) fn install() {
    if larp_core::switch::on("LARP_LOG_BENCHMARK") {
        larp_gpu::on_stream_sample(report);
        ENABLED.store(true, Relaxed);
    }
}

#[inline]
fn worker() -> Option<&'static Worker> {
    ENABLED
        .load(Relaxed)
        .then(|| &WORKERS[READER_SLOT.get().0 % WORKERS.len()])
}

/// Bytes returned by normal archive reads, including partial reads.
/// Excludes memory copies, disk cache lookups and recovery rereads.
pub(super) fn read(bytes: usize) {
    if let Some(w) = worker() {
        w.read_bytes.fetch_add(bytes as u64, Relaxed);
    }
}

/// Worker elapsed time, not CPU cycles. Concurrent decodes can overlap.
#[inline]
pub(super) fn timed<T>(phase: Phase, f: impl FnOnce() -> T) -> T {
    let Some(w) = worker() else {
        return stats::timed(phase, f);
    };
    let start = Instant::now();
    let result = stats::timed(phase, f);
    let counter = match phase {
        Phase::Inflate => &w.inflate_ns,
        Phase::Unpack => &w.unpack_ns,
        _ => return result,
    };
    counter.fetch_add(start.elapsed().as_nanos() as u64, Relaxed);
    result
}

pub(super) fn finished(served: Served) {
    if let Some(w) = worker() {
        w.requests.fetch_add(1, Relaxed);
        match served {
            Served::Failed => {
                w.failed.fetch_add(1, Relaxed);
            }
            Served::Stored => {
                w.store_hits.fetch_add(1, Relaxed);
            }
            _ => {}
        }
    }
}

pub(super) fn cache_hit() {
    if let Some(w) = worker() {
        w.cache_hits.fetch_add(1, Relaxed);
    }
}

pub(super) fn spare_requested(exact: bool) {
    if let Some(w) = worker() {
        w.reuse_requests.fetch_add(1, Relaxed);
        if exact {
            w.exact_matches.fetch_add(1, Relaxed);
        }
    }
}

/// A successfully decoded or promoted block published using an existing
/// Arc allocation. The bytes are payload handled, not memory saved.
pub(super) fn reused(bytes: usize) {
    if let Some(w) = worker() {
        w.reused_buffers.fetch_add(1, Relaxed);
        w.reused_bytes.fetch_add(bytes as u64, Relaxed);
    }
}

fn report(qpc_ns: u64) {
    let total = |field: fn(&Worker) -> &AtomicU64| {
        WORKERS.iter().map(|w| field(w).load(Relaxed)).sum::<u64>()
    };
    tracing::info!(
        qpc_ns,
        read_bytes = total(|w| &w.read_bytes),
        inflate_ns = total(|w| &w.inflate_ns),
        unpack_ns = total(|w| &w.unpack_ns),
        requests = total(|w| &w.requests),
        failed = total(|w| &w.failed),
        cache_hits = total(|w| &w.cache_hits),
        store_hits = total(|w| &w.store_hits),
        reuse_requests = total(|w| &w.reuse_requests),
        reused_buffers = total(|w| &w.reused_buffers),
        reused_bytes = total(|w| &w.reused_bytes),
        exact_matches = total(|w| &w.exact_matches),
        "benchmark: streaming sample"
    );
}
