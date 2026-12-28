//! Isolated model, not a runtime implementation or a game benchmark.
//! Compile with `rustc --test` for tests or `rustc -O` for timing.
use std::hint::black_box;
use std::sync::RwLock;
use std::time::Instant;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Snapshot { generation: u64, records: [[u64; 4]; 8] }

struct Model(RwLock<Snapshot>);

impl Model {
    fn new() -> Self { Self(RwLock::new(Snapshot { generation: 0, records: [[0; 4]; 8] })) }
    fn write(&self, first: usize, count: usize, value: u64) {
        let mut s = self.0.write().unwrap();
        for r in &mut s.records[first..first + count] { *r = [value; 4]; }
        s.generation += 1;
    }
    // Consume while the read lock remains held; a version check followed by
    // an unlocked use would allow a writer to invalidate the cached data.
    fn use_cached(&self, cached: &mut Snapshot) -> u64 {
        let s = self.0.read().unwrap();
        if cached.generation != s.generation { *cached = *s; }
        black_box(cached.records[0][0])
    }
    fn use_fresh(&self) -> u64 {
        let s = self.0.read().unwrap();
        let copy = black_box(s.records);
        black_box(copy[0][0])
    }
}

#[test]
fn partial_overwrite_invalidates_cached_snapshot() {
    let m = Model::new();
    let mut cached = *m.0.read().unwrap();
    m.write(3, 2, 7);
    m.use_cached(&mut cached);
    assert_eq!(cached.records[3], [7; 4]);
    assert_eq!(cached.records[2], [0; 4]);
    assert_eq!(cached.records[5], [0; 4]);
}

#[test]
fn reader_cannot_observe_partial_write_or_reuse_old_generation() {
    use std::sync::{Arc, Barrier, mpsc};
    let m = Arc::new(Model::new());
    let held = Arc::new(Barrier::new(2));
    let (release_tx, release_rx) = mpsc::channel();
    let (attempt_tx, attempt_rx) = mpsc::channel();
    let (done_tx, done_rx) = mpsc::channel();
    let writer_m = m.clone();
    let writer_held = held.clone();
    let writer = std::thread::spawn(move || {
        let mut s = writer_m.0.write().unwrap();
        s.records[0] = [9; 4];
        writer_held.wait();
        release_rx.recv().unwrap();
        s.records[1] = [9; 4];
        s.generation += 1;
    });
    held.wait();
    let reader_m = m.clone();
    let reader = std::thread::spawn(move || {
        attempt_tx.send(()).unwrap();
        let mut cached = Snapshot { generation: 0, records: [[0; 4]; 8] };
        reader_m.use_cached(&mut cached);
        done_tx.send(cached).unwrap();
    });
    attempt_rx.recv().unwrap();
    assert!(done_rx.try_recv().is_err());
    release_tx.send(()).unwrap();
    let read = done_rx.recv().unwrap();
    assert_eq!(read.records[0], [9; 4]);
    assert_eq!(read.records[1], [9; 4]);
    assert_eq!(read.generation, 1);
    writer.join().unwrap();
    reader.join().unwrap();
}

#[test]
fn concurrent_writers_and_readers_keep_each_full_snapshot_coherent() {
    let model = Model::new();
    std::thread::scope(|scope| {
        for writer in 1..=2u64 {
            let model = &model;
            scope.spawn(move || {
                for n in 1..=10_000 { model.write(0, 8, (writer << 32) | n); }
            });
        }
        for _ in 0..2 {
            let model = &model;
            scope.spawn(move || {
                let mut cached = *model.0.read().unwrap();
                for _ in 0..10_000 {
                    model.use_cached(&mut cached);
                    let value = cached.records[0][0];
                    assert!(cached.records.iter().all(|r| *r == [value; 4]));
                }
            });
        }
    });
}

fn main() {
    const N: usize = 2_000_000;
    const ROUNDS: usize = 8;
    let model = Model::new();
    model.write(0, 8, 1);
    let mut cache = *model.0.read().unwrap();
    let immutable = cache.records;
    for round in 0..ROUNDS {
        for cached in if round % 2 == 0 { [false, true] } else { [true, false] } {
            let start = Instant::now();
            let mut sum = 0u64;
            for _ in 0..N {
                sum = sum.wrapping_add(if cached { model.use_cached(&mut cache) } else { model.use_fresh() });
            }
            println!("round={} mode={} ns_per_call={:.2} checksum={}", round + 1,
                if cached { "cached" } else { "fresh" }, start.elapsed().as_nanos() as f64 / N as f64, black_box(sum));
        }
    }
    let start = Instant::now();
    let mut sum = 0u64;
    for _ in 0..N { sum = sum.wrapping_add(black_box(immutable)[0][0]); }
    println!("mode=immutable_unprotected_copy ns_per_call={:.2} checksum={}",
        start.elapsed().as_nanos() as f64 / N as f64, black_box(sum));
    let start = Instant::now();
    for i in 0..N { model.write(0, 8, black_box(i as u64)); }
    println!("mode=protected_full_write ns_per_call={:.2} checksum={}",
        start.elapsed().as_nanos() as f64 / N as f64, black_box(model.0.read().unwrap().generation));
}
