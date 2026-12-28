//! Sampled, thread-local comparison of already captured transient records.
//! Equality is descriptive only: it is not a synchronization guarantee.
use std::cell::RefCell;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

const SETS: usize = 256;
const WAYS: usize = 4;
const MAX_ENTRIES: usize = 128;
const SAMPLE_EVERY: u64 = 64;
const INDEX_MASK: u32 = crate::tablefill::INDEX;

#[derive(Default)]
struct Entry { address: u64, indices: Vec<u32>, records: Vec<[u64; 4]> }

#[derive(Default)]
struct Set { entries: [Entry; WAYS], next: usize }

struct Probe { calls: u64, sets: Box<[Set]> }

impl Default for Probe {
    fn default() -> Self {
        Self { calls: 0, sets: (0..SETS).map(|_| Set::default()).collect() }
    }
}

fn set_index(address: u64) -> usize {
    let mut x = address >> 5;
    x ^= x >> 30;
    x = x.wrapping_mul(0xbf58476d1ce4e5b9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94d049bb133111eb);
    ((x ^ (x >> 31)) as usize) % SETS
}

#[derive(Default, Debug, PartialEq, Eq)]
struct Observation { compared: bool, equal_records: u64, records: u64, all_equal: bool, evicted: bool }

impl Probe {
    fn compare(&mut self, address: u64, entries: &[u32], records: &[[u64; 4]]) -> Option<Observation> {
        if address == 0 || entries.is_empty() || entries.len() > MAX_ENTRIES || entries.len() != records.len() {
            return None;
        }
        let bucket = &mut self.sets[set_index(address)];
        let matching = bucket.entries.iter().position(|set| set.address == address && set.indices.len() == entries.len()
            && set.indices.iter().zip(entries).all(|(a, b)| *a == (*b & INDEX_MASK)));
        let slot = matching.or_else(|| bucket.entries.iter().position(|set| set.address == 0)).unwrap_or_else(|| {
            let slot = bucket.next;
            bucket.next = (bucket.next + 1) % WAYS;
            slot
        });
        let set = &mut bucket.entries[slot];
        let same_key = matching.is_some();
        let mut result = Observation { records: entries.len() as u64, evicted: set.address != 0 && !same_key, ..Default::default() };
        if same_key {
            result.compared = true;
            result.equal_records = set.records.iter().zip(records).filter(|(a, b)| a == b).count() as u64;
            result.all_equal = result.equal_records == result.records;
        }
        set.address = address;
        set.indices.clear();
        set.indices.extend(entries.iter().map(|e| e & INDEX_MASK));
        set.records.clear();
        set.records.extend_from_slice(records);
        Some(result)
    }
}

thread_local! { static LOCAL: RefCell<Probe> = RefCell::new(Probe::default()); }
// Counts only sampled captures; non-eligible includes empty and oversized tables.
static SAMPLED: AtomicU64 = AtomicU64::new(0);
static INELIGIBLE: AtomicU64 = AtomicU64::new(0);
static COMPARED: AtomicU64 = AtomicU64::new(0);
static EQUAL_TABLES: AtomicU64 = AtomicU64::new(0);
static COMPARED_RECORDS: AtomicU64 = AtomicU64::new(0);
static EQUAL_RECORDS: AtomicU64 = AtomicU64::new(0);
static EVICTED: AtomicU64 = AtomicU64::new(0);

pub(crate) fn enabled() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| {
        let active = std::env::var_os("LARP_LOG_DESCRIPTOR_REUSE_PROBE").is_some_and(|v| v == "1")
            && crate::queue::metrics::enabled();
        if active { tracing::info!(sample_every = SAMPLE_EVERY, sets = SETS, ways = WAYS, max_entries = MAX_ENTRIES,
            "descriptor reuse probe active (diagnostic only)"); }
        active
    })
}

pub(crate) fn observe(address: u64, entries: &[u32], records: &[[u64; 4]]) {
    LOCAL.with_borrow_mut(|probe| {
        probe.calls = probe.calls.wrapping_add(1);
        if !probe.calls.is_multiple_of(SAMPLE_EVERY) { return; }
        SAMPLED.fetch_add(1, Relaxed);
        let Some(o) = probe.compare(address, entries, records) else { INELIGIBLE.fetch_add(1, Relaxed); return };
        if o.evicted { EVICTED.fetch_add(1, Relaxed); }
        if o.compared {
            COMPARED.fetch_add(1, Relaxed);
            COMPARED_RECORDS.fetch_add(o.records, Relaxed);
            EQUAL_RECORDS.fetch_add(o.equal_records, Relaxed);
            if o.all_equal { EQUAL_TABLES.fetch_add(1, Relaxed); }
        }
    });
}

pub(crate) fn log_sample(qpc_ns: u64) {
    if !enabled() { return; }
    tracing::info!(qpc_ns, sampled = SAMPLED.load(Relaxed), ineligible = INELIGIBLE.load(Relaxed),
        compared = COMPARED.load(Relaxed), equal_tables = EQUAL_TABLES.load(Relaxed),
        compared_records = COMPARED_RECORDS.load(Relaxed), equal_records = EQUAL_RECORDS.load(Relaxed),
        evicted = EVICTED.load(Relaxed), "benchmark: descriptor reuse probe");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn compares_only_matching_addresses_and_indices_and_reports_partial_changes() {
        let mut p = Probe::default();
        let first = [[1; 4], [2; 4]];
        assert_eq!(p.compare(0x1000, &[0, 1], &first).unwrap().compared, false);
        let same = p.compare(0x1000, &[0, 1], &first).unwrap();
        assert!(same.all_equal);
        assert_eq!(same.equal_records, 2);
        let partial = p.compare(0x1000, &[0, 1], &[[1; 4], [3; 4]]).unwrap();
        assert_eq!(partial.equal_records, 1);
        assert!(!partial.all_equal);
        assert!(!p.compare(0x1000, &[1, 0], &first).unwrap().compared);
        assert!(p.compare(0, &[0], &first[..1]).is_none());
        assert!(p.compare(0x1000, &vec![0; MAX_ENTRIES + 1], &vec![[0; 4]; MAX_ENTRIES + 1]).is_none());
        assert!(p.compare(0x1000, &[0, 1], &first[..1]).is_none());
        let collisions: Vec<_> = (0x1020..0x100000u64).step_by(32).filter(|&a|
            set_index(a) == set_index(0x1000)
        ).take(WAYS + 1).collect();
        let mut p = Probe::default();
        p.compare(0x1000, &[0], &first[..1]);
        for &address in &collisions[..WAYS - 1] {
            assert!(!p.compare(address, &[0], &first[..1]).unwrap().evicted);
        }
        assert!(p.compare(0x1000, &[0], &first[..1]).unwrap().compared);
        assert!(p.compare(collisions[WAYS - 1], &[0], &first[..1]).unwrap().evicted);
    }
}
