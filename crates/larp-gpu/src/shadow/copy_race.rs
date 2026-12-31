//! Concurrent first users of a title buffer can race to create its host
//! copy. Inspired by Suspect 3.2.2 copyslab::turn. A slot is only a hint
//! to repeat the normal lookup once, never a source of a copy or a lock.
//! Readers, including reentrant callers, can always make their own copy.
use super::Seen;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

const SLOTS: usize = 256;
static MAKING: [AtomicU64; SLOTS] = [const { AtomicU64::new(0) }; SLOTS];
static RACES: AtomicU64 = AtomicU64::new(0);
static HITS: AtomicU64 = AtomicU64::new(0);
static LOSSES: AtomicU64 = AtomicU64::new(0);

pub(super) fn counts() -> [u64; 3] {
    [
        RACES.load(Relaxed),
        HITS.load(Relaxed),
        LOSSES.load(Relaxed),
    ]
}

pub(super) fn hit() {
    if crate::host::benchmark_enabled() {
        HITS.fetch_add(1, Relaxed);
    }
}

pub(super) fn lost() {
    if crate::host::benchmark_enabled() {
        LOSSES.fetch_add(1, Relaxed);
    }
}

pub(super) struct Ticket<'a>(&'a AtomicU64);

impl Drop for Ticket<'_> {
    fn drop(&mut self) {
        // Only the successful claimant can clear a slot. The buffers
        // RwLock, not this counter, publishes the actual resource.
        self.0.store(0, Relaxed);
    }
}

pub(super) struct Contended<'a> {
    slot: &'a AtomicU64,
    tag: u64,
}

impl Contended<'_> {
    pub(super) fn backoff(self) {
        if crate::host::benchmark_enabled() {
            RACES.fetch_add(1, Relaxed);
        }
        // Only after dropping the read guard. Let a writer already about
        // to publish run, without parking or waiting for a D3D allocation.
        for _ in 0..32 {
            if self.slot.load(Relaxed) != self.tag {
                break;
            }
            std::hint::spin_loop();
        }
    }
}

pub(super) fn claim(
    key: (u64, usize),
    seen: &Seen,
) -> Result<Option<Ticket<'static>>, Contended<'static>> {
    let object = seen
        .object
        .as_ref()
        .map_or(0, |o| Arc::as_ptr(o) as usize as u64);
    let identity = key.0
        ^ (key.1 as u64).rotate_left(23)
        ^ seen.end.rotate_left(41)
        ^ object.rotate_left(13)
        ^ u64::from(seen.taken)
        ^ (u64::from(seen.in_class) << 1);
    let tag = identity.wrapping_mul(0x9e3779b97f4a7c15).max(1);
    reserve(&MAKING[(tag >> 56) as usize], tag)
}

fn reserve(slot: &AtomicU64, tag: u64) -> Result<Option<Ticket<'_>>, Contended<'_>> {
    match slot.compare_exchange(0, tag, Relaxed, Relaxed) {
        Ok(_) => Ok(Some(Ticket(slot))),
        Err(current) if current == tag => Err(Contended { slot, tag }),
        Err(_) => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn concurrent_lookup_rechecks_after_publication_and_failed_maker_releases() {
        use std::sync::{Barrier, RwLock};

        for success in [false, true] {
            let slot = AtomicU64::new(0);
            let table = RwLock::new(None);
            let ready = Barrier::new(2);
            let done = Barrier::new(2);
            let ticket = reserve(&slot, 7).ok().flatten().unwrap();
            std::thread::scope(|scope| {
                let reader = scope.spawn(|| {
                    let guard = table.read().unwrap();
                    assert!(guard.is_none());
                    let other = reserve(&slot, 7).err().unwrap();
                    drop(guard);
                    ready.wait();
                    done.wait();
                    other.backoff();
                    *table.read().unwrap()
                });
                ready.wait();
                if success {
                    *table.try_write().unwrap() = Some(42);
                }
                drop(ticket);
                done.wait();
                assert_eq!(reader.join().unwrap(), success.then_some(42));
            });
            assert!(reserve(&slot, 7).ok().flatten().is_some());
        }
    }

    #[test]
    fn reentrant_and_unrelated_allocations_never_steal_the_ticket() {
        let slot = AtomicU64::new(0);
        let ticket = reserve(&slot, 3).ok().flatten().unwrap();
        reserve(&slot, 3).err().unwrap().backoff();
        assert!(matches!(reserve(&slot, 9), Ok(None)));
        assert_eq!(slot.load(Relaxed), 3);
        drop(ticket);
        assert_eq!(slot.load(Relaxed), 0);
    }
}
