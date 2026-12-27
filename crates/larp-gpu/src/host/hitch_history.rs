//! Bounded context for long presents. Collect only with detailed tracing on.
//! Durations are from independent threads and can overlap. IO is all process
//! reads and PageFaultCount includes soft faults.
use super::{HITCH_GPU_WAIT, HITCH_PRESENT, HITCH_SLOTS, HITCH_THIN_WAIT, hitch_detail::Sample};
use std::sync::OnceLock;
use std::time::Instant;
use windows_sys::Win32::System::{
    Performance::{QueryPerformanceCounter, QueryPerformanceFrequency},
    ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS},
    Threading::{GetCurrentProcess, GetProcessIoCounters, IO_COUNTERS},
};

pub(super) fn qpc_ns() -> Option<u64> {
    static HZ: OnceLock<i64> = OnceLock::new();
    let hz = *HZ.get_or_init(|| {
        let mut hz = 0;
        // SAFETY: the counter API writes one signed 64-bit value.
        unsafe { QueryPerformanceFrequency(&mut hz) };
        hz
    });
    let mut ticks = 0;
    // SAFETY: as above.
    if hz <= 0 || unsafe { QueryPerformanceCounter(&mut ticks) } == 0 || ticks < 0 {
        return None;
    }
    Some((ticks as u128 * 1_000_000_000 / hz as u128) as u64)
}

pub(super) fn memory() -> Option<PROCESS_MEMORY_COUNTERS> {
    let mut c = PROCESS_MEMORY_COUNTERS {
        cb: size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
        ..Default::default()
    };
    // SAFETY: full-sized output for the current process.
    (unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut c, c.cb) } != 0).then_some(c)
}

fn read_bytes() -> Option<u64> {
    let mut c = IO_COUNTERS::default();
    // SAFETY: full-sized output for the current process.
    (unsafe { GetProcessIoCounters(GetCurrentProcess(), &mut c) } != 0)
        .then_some(c.ReadTransferCount)
}

struct Frame {
    qpc_ns: Option<u64>,
    dt_us: u32,
    thin_us: u64,
    gpu_us: u64,
    present_us: u64,
    submissions: u64,
    max_gap_us: u64,
    last_age_us: Option<u64>,
    inline_us: u64,
    sleep_us: u64,
    claims: u64,
    faults: Option<u32>,
    read_bytes: Option<u64>,
}

impl Frame {
    fn log(&self, hitch: bool) {
        tracing::info!(
            qpc_ns = self.qpc_ns,
            hitch,
            dt_us = self.dt_us,
            thin_us = self.thin_us,
            gpu_wait_us = self.gpu_us,
            present_us = self.present_us,
            submissions = self.submissions,
            max_submit_gap_us = self.max_gap_us,
            since_submit_us = self.last_age_us,
            inline_us = self.inline_us,
            sleep_us = self.sleep_us,
            adaptive_claims = self.claims,
            faults = self.faults,
            read_bytes = self.read_bytes,
            "hitch: frame context"
        );
    }
}

#[derive(Default)]
pub(super) struct History {
    before: [Option<Frame>; 4],
    after: usize,
    faults: Option<u32>,
    read: Option<u64>,
}

impl History {
    pub(super) fn record(
        &mut self,
        at: Instant,
        dt_us: u32,
        waits: &[u64; HITCH_SLOTS],
        sample: &Sample,
        hit: bool,
    ) {
        // Present may have been timestamped before entering the driver.
        let qpc_ns = qpc_ns().and_then(|t| t.checked_sub(at.elapsed().as_nanos() as u64));
        let faults = memory().map(|c| c.PageFaultCount);
        let read = read_bytes();
        let frame = Frame {
            qpc_ns,
            dt_us,
            thin_us: waits[HITCH_THIN_WAIT],
            gpu_us: waits[HITCH_GPU_WAIT],
            present_us: waits[HITCH_PRESENT],
            submissions: sample.admissions,
            max_gap_us: sample.max_gap_us,
            last_age_us: sample.last_age_us,
            inline_us: sample.inline_us,
            sleep_us: sample.sleep_us,
            claims: sample.claims,
            faults: faults.zip(self.faults).map(|(n, p)| n.wrapping_sub(p)),
            read_bytes: read.zip(self.read).and_then(|(n, p)| n.checked_sub(p)),
        };
        self.faults = faults;
        self.read = read;
        if hit {
            // Drain once so overlapping windows never duplicate an interval.
            for prior in self.before.iter_mut().filter_map(Option::take) {
                prior.log(false);
            }
            frame.log(true);
            self.after = 2;
        } else if self.after > 0 {
            self.after -= 1;
            frame.log(false);
        } else {
            self.before.rotate_left(1);
            *self.before.last_mut().unwrap() = Some(frame);
        }
    }
}
