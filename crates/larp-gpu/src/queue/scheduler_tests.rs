use super::*;
use std::sync::{Mutex, mpsc};
use std::time::Duration;

const TIMEOUT: Duration = Duration::from_secs(5);

#[test]
fn overlapping_requests_share_one_scan_and_wait_for_its_completion() {
    let pending = AtomicBool::new(false);
    let serial = Mutex::new(());
    let (published, ready) = mpsc::channel();
    let completed = AtomicBool::new(false);
    std::thread::scope(|scope| {
        let gate = lock(&serial);
        let callers: Vec<_> = (0..4)
            .map(|_| {
                scope.spawn(|| {
                    let ran = scheduled_drain(
                        &pending,
                        false,
                        || {
                            published.send(()).unwrap();
                            lock(&serial)
                        },
                        |forced| {
                            assert!(!forced);
                            assert!(serial.try_lock().is_err());
                            assert!(!completed.swap(true, Ordering::Relaxed));
                        },
                    );
                    assert!(completed.load(Ordering::Relaxed));
                    ran
                })
            })
            .collect();
        for _ in &callers {
            ready.recv_timeout(TIMEOUT).unwrap();
        }
        drop(gate);
        assert_eq!(
            callers
                .into_iter()
                .map(|h| h.join().unwrap())
                .filter(|&ran| ran)
                .count(),
            1
        );
    });
    assert!(!pending.load(Ordering::Acquire));
}

#[test]
fn request_after_snapshot_requires_another_scan() {
    let pending = AtomicBool::new(false);
    let serial = Mutex::new(());
    let (snapshot, start) = mpsc::channel();
    let (republished, ready) = mpsc::channel();
    std::thread::scope(|scope| {
        let next = scope.spawn({
            let (pending, serial) = (&pending, &serial);
            move || {
                start.recv_timeout(TIMEOUT).unwrap();
                scheduled_drain(
                    pending,
                    false,
                    || {
                        republished.send(()).unwrap();
                        lock(serial)
                    },
                    |forced| assert!(!forced),
                )
            }
        });
        assert!(scheduled_drain(
            &pending,
            false,
            || lock(&serial),
            |_| {
                snapshot.send(()).unwrap();
                ready.recv_timeout(TIMEOUT).unwrap();
            },
        ));
        assert!(next.join().unwrap());
    });
    assert!(!pending.load(Ordering::Acquire));
}

#[test]
fn forced_present_always_runs_and_preserves_an_ordinary_request() {
    let pending = AtomicBool::new(false);
    let serial = Mutex::new(());
    for queued in [false, true] {
        pending.store(queued, Ordering::Release);
        let mut forced = false;
        assert!(scheduled_drain(
            &pending,
            true,
            || lock(&serial),
            |all| forced = all
        ));
        assert!(forced);
        assert_eq!(pending.load(Ordering::Acquire), queued);
    }
}
