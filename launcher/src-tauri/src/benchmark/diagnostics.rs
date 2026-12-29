//! Read only this run's files after VIrage exits. Historical launcher DXGI
//! readings are not attributable to the game, even on single-GPU systems.
use super::*;
use std::io::{BufRead, BufReader, Read};

pub(super) fn configure(runner: &mut Command, request: &Request, snapshot: &mut Values) {
    let threads = request.translators.to_string();
    runner.env("LARP_THIN_THREADS", &threads);
    snapshot.insert("translators".into(), threads);
    for (key, env, enabled) in [
        ("long_first", "LARP_THIN_LONG_FIRST", request.long_first),
        ("table_mask", "LARP_THIN_TABLE_MASK", request.table_mask),
        ("queue_scheduler", "LARP_QUEUE_SCHEDULER", request.queue_scheduler),
        (
            "adaptive_steal",
            "LARP_THIN_ADAPTIVE_STEAL",
            request.adaptive_steal,
        ),
        (
            "adaptive_pool",
            "LARP_MIPS_ADAPTIVE_POOL",
            request.adaptive_pool,
        ),
        (
            "storage_reuse",
            "LARP_DSTORAGE_REUSE",
            request.storage_reuse,
        ),
    ] {
        let value = if enabled { "1" } else { "0" };
        runner.env(env, value);
        snapshot.insert(key.into(), value.into());
    }
    let batch = if request.small_batch { "1" } else { "0" };
    let limit = if request.low_memory { "64" } else { "128" };
    let trace = if request.trace_cpu { "1" } else { "0" };
    runner
        .env("LARP_THIN_SMALL_BATCH", batch)
        .env("LARP_MIPS_CRITICAL_POOL_MB", limit)
        .env("LARP_LOG_BENCHMARK", "1")
        .env("LARP_CARD_CLOCK", "1")
        .env("LARP_LOG_THREAD_CPU", trace)
        .env("LARP_LOG_HITCH_DETAIL", trace)
        .env(
            "LARP_THIN_TRACE_MS",
            if request.trace_cpu { "10" } else { "0" },
        );
    snapshot.insert("thin_small_batch".into(), batch.into());
    snapshot.insert("critical_pool_mb".into(), limit.into());
    snapshot.insert("trace_cpu".into(), trace.into());
}

#[derive(Deserialize, Serialize)]
pub(super) struct RuntimeSample {
    qpc_ns: u64,
    queue_busy_pct: Option<f64>,
    vram_bytes: Option<u64>,
    budget_bytes: Option<u64>,
    shared_bytes: Option<u64>,
    read_limit_mb: Option<u64>,
    rejected: Option<u64>,
    pool_hits: Option<u64>,
    pool_misses: Option<u64>,
    pool_hits_bytes: Option<u64>,
    pool_misses_bytes: Option<u64>,
    page_faults: Option<u64>,
    commit_bytes: Option<u64>,
    working_set_bytes: Option<u64>,
    adaptive_claims: Option<u64>,
    long_list_picks: Option<u64>,
    table_slots_skipped: Option<u64>,
    queue_wait_us: Option<u64>,
    frames: Option<u64>,
    queue_hold_us: Option<u64>,
    queue_scans: Option<u64>,
    queue_entries: Option<u64>,
    queue_passes: Option<u64>,
    queue_deferred: Option<u64>,
    queue_combined: Option<u64>,
    prep_us: Option<u64>,
    thin_wait_us: Option<u64>,
    thin_inline_us: Option<u64>,
    thin_sleep_us: Option<u64>,
    thin_dependency_us: Option<u64>,
    #[serde(default)]
    early_tail_opportunities: Option<u64>,
    #[serde(default)]
    early_tail_grants: Option<u64>,
    #[serde(default)]
    descriptor_table_slots: Option<u64>,
    #[serde(default)]
    descriptor_eligible_slots: Option<u64>,
    #[serde(default)]
    descriptor_group_sizes: Option<[u64; 8]>,
    #[serde(default)]
    descriptor_retried_groups: Option<u64>,
    #[serde(default)]
    descriptor_retried_slots: Option<u64>,
    #[serde(default)]
    descriptor_stripe_checks: Option<u64>,
    adaptive_samples: Option<u64>,
    adaptive_retired_bytes: Option<u64>,
    adaptive_retired_blocks: Option<u64>,
}

#[derive(Deserialize, Serialize)]
pub(super) struct StreamSample {
    qpc_ns: u64,
    read_bytes: Option<u64>,
    inflate_ns: Option<u64>,
    unpack_ns: Option<u64>,
    requests: Option<u64>,
    failed: Option<u64>,
    cache_hits: Option<u64>,
    store_hits: Option<u64>,
    reuse_requests: Option<u64>,
    reused_buffers: Option<u64>,
    reused_bytes: Option<u64>,
    exact_matches: Option<u64>,
}

#[derive(Deserialize, Serialize)]
pub(super) struct FrameContext {
    qpc_ns: u64,
    hitch: bool,
    dt_us: u64,
    thin_us: Option<u64>,
    gpu_wait_us: Option<u64>,
    present_us: Option<u64>,
    submissions: Option<u64>,
    max_submit_gap_us: Option<u64>,
    since_submit_us: Option<u64>,
    inline_us: Option<u64>,
    sleep_us: Option<u64>,
    adaptive_claims: Option<u64>,
    faults: Option<u64>,
    read_bytes: Option<u64>,
}

// Never mix loading with measured gameplay or treat a missing counter as zero.
fn delta<T>(samples: &[T], counter: impl Fn(&T) -> Option<u64>) -> Option<u64> {
    let [first, .., last] = samples else {
        return None;
    };
    counter(last)?.checked_sub(counter(first)?)
}

fn field<T: std::str::FromStr>(line: &str, name: &str) -> Option<T> {
    line.split_ascii_whitespace().find_map(|word| {
        let (key, value) = word.split_once('=')?;
        (key == name).then(|| value.parse().ok()).flatten()
    })
}

fn lines(path: &Path, mut visit: impl FnMut(&str)) {
    let Ok(file) = File::open(path) else { return };
    let mut reader = BufReader::new(file.take(64 << 20));
    let mut buf = Vec::new();
    loop {
        buf.clear();
        match reader.read_until(b'\n', &mut buf) {
            Ok(0) | Err(_) => break,
            Ok(_) => visit(&String::from_utf8_lossy(&buf)),
        }
    }
}

pub(super) fn collect(dir: &Path, out: &mut ResourceReport) {
    let Some(root) = directories(dir)
        .into_iter()
        .find(|d| d.join("run.json").is_file())
    else {
        return;
    };
    let Some(run) = read_json::<serde_json::Value>(&root.join("run.json")) else {
        return;
    };
    let window = run["capture_start_qpc_ns"]
        .as_u64()
        .zip(run["capture_end_qpc_ns"].as_u64());
    let in_flight = |qpc: u64| window.is_some_and(|(start, end)| (start..=end).contains(&qpc));
    let summary = &mut out.summary;
    let mut system = (0.0, 0u64);
    let mut game = (0.0, 0u64);
    for pair in out.samples.windows(2) {
        let (Some(a), Some(b)) = (pair[0].qpc_ns, pair[1].qpc_ns) else { continue };
        if !in_flight(a) || !in_flight(b) { continue; }
        let Some(dt) = b.checked_sub(a).filter(|dt| *dt > 0) else { continue };
        for (acc, previous, current) in [
            (&mut system, pair[0].system_cpu_pct, pair[1].system_cpu_pct),
            (&mut game, pair[0].game_cpu_pct, pair[1].game_cpu_pct),
        ] {
            if previous.is_some_and(f64::is_finite) && let Some(value) = current.filter(|v| v.is_finite()) {
                acc.0 += value * dt as f64;
                acc.1 = acc.1.saturating_add(dt);
            }
        }
    }
    summary.capture_system_cpu_pct = (system.1 > 0).then(|| system.0 / system.1 as f64);
    summary.capture_game_cpu_pct = (game.1 > 0).then(|| game.0 / game.1 as f64);
    summary.capture_ram_min_bytes = out.samples.iter().filter(|s| s.qpc_ns.is_some_and(in_flight))
        .filter_map(|s| s.system_ram_total_bytes?.checked_sub(s.system_ram_used_bytes?)).min();
    lines(&root.join("victory.log"), |line| {
        if line.contains("benchmark: recording threads effective") {
            summary.recording_effective = field(line, "recording_effective");
        } else if line.contains("descriptor group reads (LARP_DESCRIPTOR_GROUP_READ)") {
            summary.descriptor_group_read = field(line, "active");
        } else if line.contains("benchmark: transient table cache mode") {
            summary.transient_table_mode = field::<String>(line, "transient_table_mode")
                .map(|mode| mode.trim_matches('"').to_owned())
                .filter(|mode| matches!(mode.as_str(), "off" | "probe" | "reuse"));
        } else if line.contains("hitch reporting (LARP_HITCH_MS")
            && field(line, "submission_detail") == Some(true)
        {
            if window.is_some() {
                summary.traced_hitches.get_or_insert(0);
            }
        } else if line.contains("full overlay: thread CPU time") {
            *summary.thread_readings.get_or_insert(0) += 1;
        } else if line.contains("deferred lists: submission time on the calling thread") {
            *summary.slow_submissions.get_or_insert(0) += 1;
        } else if line.contains("hitch: frame context") {
            let (Some(qpc_ns), Some(hitch), Some(dt_us)) = (
                field(line, "qpc_ns").filter(|t| in_flight(*t)),
                field(line, "hitch"),
                field(line, "dt_us"),
            ) else {
                return;
            };
            out.frame_context.push(FrameContext {
                qpc_ns,
                hitch,
                dt_us,
                thin_us: field(line, "thin_us"),
                gpu_wait_us: field(line, "gpu_wait_us"),
                present_us: field(line, "present_us"),
                submissions: field(line, "submissions"),
                max_submit_gap_us: field(line, "max_submit_gap_us"),
                since_submit_us: field(line, "since_submit_us"),
                inline_us: field(line, "inline_us"),
                sleep_us: field(line, "sleep_us"),
                adaptive_claims: field(line, "adaptive_claims"),
                faults: field(line, "faults"),
                read_bytes: field(line, "read_bytes"),
            });
        } else if line.contains("benchmark: streaming sample") {
            let Some(qpc_ns) = field(line, "qpc_ns").filter(|t| in_flight(*t)) else {
                return;
            };
            out.streaming.push(StreamSample {
                qpc_ns,
                read_bytes: field(line, "read_bytes"),
                inflate_ns: field(line, "inflate_ns"),
                unpack_ns: field(line, "unpack_ns"),
                requests: field(line, "requests"),
                failed: field(line, "failed"),
                cache_hits: field(line, "cache_hits"),
                store_hits: field(line, "store_hits"),
                reuse_requests: field(line, "reuse_requests"),
                reused_buffers: field(line, "reused_buffers"),
                reused_bytes: field(line, "reused_bytes"),
                exact_matches: field(line, "exact_matches"),
            });
        } else if line.contains("benchmark: descriptor group sample") {
            if let Some(sample) = out.runtime.last_mut()
                && field(line, "qpc_ns") == Some(sample.qpc_ns)
            {
                sample.descriptor_table_slots = field(line, "table_slots");
                sample.descriptor_eligible_slots = field(line, "eligible_slots");
                sample.descriptor_group_sizes = (1..=8).map(|n| field(line, &format!("groups_{n}")))
                    .collect::<Option<Vec<u64>>>().and_then(|v| v.try_into().ok());
                sample.descriptor_retried_groups = field(line, "retried_groups");
                sample.descriptor_retried_slots = field(line, "retried_slots");
                sample.descriptor_stripe_checks = field(line, "stripe_checks");
            }
        } else if line.contains("benchmark: translation sample") {
            if let Some(sample) = out.runtime.last_mut()
                && field(line, "qpc_ns") == Some(sample.qpc_ns)
            {
                sample.thin_inline_us = field(line, "thin_inline_us");
                sample.thin_sleep_us = field(line, "thin_sleep_us");
                sample.thin_dependency_us = field(line, "thin_dependency_us");
                sample.early_tail_opportunities = field(line, "early_tail_opportunities");
                sample.early_tail_grants = field(line, "early_tail_grants");
            }
        } else if line.contains("benchmark: runtime sample") {
            let Some(qpc_ns) = field(line, "qpc_ns").filter(|t| in_flight(*t)) else {
                return;
            };
            summary.queue_scheduler = field(line, "queue_scheduler");
            summary.thin_short_wait = field(line, "thin_short_wait");
            out.runtime.push(RuntimeSample {
                queue_wait_us: field(line, "queue_wait_us"),
                frames: field(line, "frames"),
                queue_hold_us: field(line, "queue_hold_us"),
                queue_scans: field(line, "queue_scans"),
                queue_entries: field(line, "queue_entries"),
                queue_passes: field(line, "queue_passes"),
                queue_deferred: field(line, "queue_deferred"),
                queue_combined: field(line, "queue_combined"),
                prep_us: field(line, "prep_us"),
                thin_wait_us: field(line, "thin_wait_us"),
                thin_inline_us: None,
                thin_sleep_us: None,
                thin_dependency_us: None,
                early_tail_opportunities: None,
                early_tail_grants: None,
                descriptor_table_slots: None,
                descriptor_eligible_slots: None,
                descriptor_group_sizes: None,
                descriptor_retried_groups: None,
                descriptor_retried_slots: None,
                descriptor_stripe_checks: None,
                qpc_ns,
                queue_busy_pct: field::<f64>(line, "queue_busy_pct")
                    .filter(|p| (0.0..=100.0).contains(p)),
                vram_bytes: field(line, "vram_bytes"),
                budget_bytes: field(line, "budget_bytes"),
                shared_bytes: field(line, "shared_bytes"),
                read_limit_mb: field(line, "read_limit_mb"),
                rejected: field(line, "rejected"),
                pool_hits: field(line, "pool_hits"),
                pool_misses: field(line, "pool_misses"),
                pool_hits_bytes: field(line, "pool_hits_bytes"),
                pool_misses_bytes: field(line, "pool_misses_bytes"),
                page_faults: field(line, "page_faults"),
                commit_bytes: field(line, "commit_bytes"),
                working_set_bytes: field(line, "working_set_bytes"),
                adaptive_claims: field(line, "adaptive_claims"),
                long_list_picks: field(line, "long_list_picks"),
                table_slots_skipped: field(line, "table_slots_skipped"),
                adaptive_samples: field(line, "adaptive_samples"),
                adaptive_retired_bytes: field(line, "adaptive_retired_bytes"),
                adaptive_retired_blocks: field(line, "adaptive_retired_blocks"),
            });
        } else if line.contains("deferred lists: list calls") {
            summary.small_batch_enabled = field(line, "small_batch");
            summary.translator_target = field(line, "threads");
            summary.translators_started = field(line, "threads_started");
            summary.early_tail = field(line, "early_tail");
            summary.adaptive_steal = field(line, "adaptive_steal");
            summary.long_first = field(line, "long_first");
            summary.table_mask = field(line, "table_mask");
            if field::<u64>(line, "trace_us") == Some(10_000) {
                summary.slow_submissions.get_or_insert(0);
            }
        } else if line.contains("mips: read pool configuration")
            && field(line, "read_pool_enabled") == Some(true)
        {
            summary.critical_limit_mb = field(line, "read_critical_limit_mb");
            summary.adaptive_pool = field(line, "read_pool_adaptive");
        } else if line.contains("dstorage: workers") {
            summary.storage_reuse = field(line, "dstorage_reuse");
        }
    });
    if !out.frame_context.is_empty() {
        summary.traced_hitches = Some(out.frame_context.iter().filter(|f| f.hitch).count() as u64);
    }
    summary.working_set_peak_bytes = out.runtime.iter().filter_map(|r| r.working_set_bytes).max();
    // VIrage timestamps the game's resident set separately from Job commit.
    lines(&root.join("metrics/virage.jsonl"), |line| {
        if !line.contains("process.working_set_bytes") {
            return;
        }
        let Ok(m) = serde_json::from_str::<serde_json::Value>(line) else {
            return;
        };
        if m["metric"] == "process.working_set_bytes"
            && m["qpc_ns"].as_u64().is_some_and(in_flight)
            && let Some(bytes) = m["value"].as_u64()
        {
            summary.working_set_peak_bytes = summary.working_set_peak_bytes.max(Some(bytes));
        }
    });
    summary.runtime_samples = Some(out.runtime.len());
    // Loading may have hit critical pressure long before the measured route.
    // Use only samples and counter deltas inside the capture window.
    if out.runtime.iter().any(|r| r.read_limit_mb.is_some()) {
        summary.limited_samples = Some(
            out.runtime
                .iter()
                .filter(|r| r.read_limit_mb == Some(64))
                .count() as u64,
        );
    }
    summary.limit_rejections = delta(&out.runtime, |r| r.rejected);
    summary.page_faults = delta(&out.runtime, |r| r.page_faults);
    summary.pool_hits_bytes = delta(&out.runtime, |r| r.pool_hits_bytes);
    summary.pool_misses_bytes = delta(&out.runtime, |r| r.pool_misses_bytes);
    summary.adaptive_claims = delta(&out.runtime, |r| r.adaptive_claims);
    summary.early_tail_opportunities = delta(&out.runtime, |r| r.early_tail_opportunities);
    summary.early_tail_grants = delta(&out.runtime, |r| r.early_tail_grants);
    summary.descriptor_table_slots = delta(&out.runtime, |r| r.descriptor_table_slots);
    summary.descriptor_eligible_slots = delta(&out.runtime, |r| r.descriptor_eligible_slots);
    summary.descriptor_retried_groups = delta(&out.runtime, |r| r.descriptor_retried_groups);
    summary.descriptor_retried_slots = delta(&out.runtime, |r| r.descriptor_retried_slots);
    summary.descriptor_stripe_checks = delta(&out.runtime, |r| r.descriptor_stripe_checks);
    summary.descriptor_group_sizes = out.runtime.first().and_then(|r| r.descriptor_group_sizes)
        .zip(out.runtime.last().and_then(|r| r.descriptor_group_sizes))
        .and_then(|(a, b)| {
            let mut counts = [0; 8];
            for i in 0..8 { counts[i] = b[i].checked_sub(a[i])?; }
            Some(counts)
        });
    summary.long_list_picks = delta(&out.runtime, |r| r.long_list_picks);
    summary.table_slots_skipped = delta(&out.runtime, |r| r.table_slots_skipped);
    summary.queue_wait_us = delta(&out.runtime, |r| r.queue_wait_us);
    // Each sample reports frames since the previous sample. The first
    // establishes the counter baseline and its frames precede the deltas.
    summary.queue_frames = out.runtime.iter().skip(1)
        .try_fold(0u64, |sum, r| sum.checked_add(r.frames?))
        .filter(|&count| count > 0);
    summary.queue_hold_us = delta(&out.runtime, |r| r.queue_hold_us);
    summary.queue_scans = delta(&out.runtime, |r| r.queue_scans);
    summary.queue_entries = delta(&out.runtime, |r| r.queue_entries);
    summary.queue_passes = delta(&out.runtime, |r| r.queue_passes);
    summary.queue_deferred = delta(&out.runtime, |r| r.queue_deferred);
    summary.queue_combined = delta(&out.runtime, |r| r.queue_combined);
    summary.prep_us = delta(&out.runtime, |r| r.prep_us);
    summary.thin_wait_us = delta(&out.runtime, |r| r.thin_wait_us);
    summary.thin_inline_us = delta(&out.runtime, |r| r.thin_inline_us);
    summary.thin_sleep_us = delta(&out.runtime, |r| r.thin_sleep_us);
    summary.thin_dependency_us = delta(&out.runtime, |r| r.thin_dependency_us);
    summary.adaptive_samples = delta(&out.runtime, |r| r.adaptive_samples);
    summary.adaptive_retired_bytes = delta(&out.runtime, |r| r.adaptive_retired_bytes);
    summary.storage_read_bytes = delta(&out.streaming, |r| r.read_bytes);
    summary.storage_reused_buffers = delta(&out.streaming, |r| r.reused_buffers);
    summary.storage_failed = delta(&out.streaming, |r| r.failed);
    summary.inflate_ns = delta(&out.streaming, |r| r.inflate_ns);
    summary.unpack_ns = delta(&out.streaming, |r| r.unpack_ns);
    let (sum, count) = out
        .runtime
        .iter()
        .filter_map(|r| r.queue_busy_pct)
        .fold((0., 0usize), |(s, n), p| (s + p, n + 1));
    if count > 0 {
        summary.queue_busy_avg_pct = Some(sum / count as f64);
    }
    summary.vram_peak_bytes = out.runtime.iter().filter_map(|r| r.vram_bytes).max();
    summary.vram_budget_bytes = out.runtime.iter().find_map(|r| r.budget_bytes);
    summary.shared_gpu_peak_bytes = out.runtime.iter().filter_map(|r| r.shared_bytes).max();
    if summary.vram_peak_bytes.is_none()
        && let Some(obs) = settings::load_vram_observed(&root.join("data"))
    {
        summary.vram_peak_bytes = Some(u64::from(obs.peak_used_mb) << 20);
        summary.vram_budget_bytes = Some(u64::from(obs.median_budget_mb) << 20);
    }
}

pub(super) fn confirmed(meta: &Metadata) -> bool {
    exclusion(meta).is_none()
}

fn check_mode(meta: &Metadata) -> &'static str {
    exclusion(meta).unwrap_or("Passagem concluída com configuração confirmada")
}

fn exclusion(meta: &Metadata) -> Option<&'static str> {
    if meta.warmup {
        return Some("Aquecimento");
    }
    if meta.status != "complete" {
        return Some("Captura fora da comparação");
    }
    if meta.settings.get("trace_cpu").is_some_and(|v| v == "1") {
        return Some("Diagnóstico com rastreamento");
    }
    if meta.settings.get("descriptor_reuse_probe").is_some_and(|v| v == "1") {
        return Some("Diagnóstico de descritores");
    }
    let Some(s) = meta.resources.as_ref() else {
        return Some("Sem telemetria");
    };
    let expected_cpu = meta
        .settings
        .get("thin_small_batch")
        .is_some_and(|v| v == "1");
    let expected_ram = meta
        .settings
        .get("critical_pool_mb")
        .and_then(|v| v.parse::<u64>().ok());
    let requested_threads = meta
        .settings
        .get("translators")
        .and_then(|v| v.parse::<u64>().ok());
    let requested = |key: &str| meta.settings.get(key).map(|v| v == "1");
    if let Some(group) = meta.settings.get("descriptor_group_read") {
        if s.descriptor_group_read != Some(group == "1") {
            return Some("Leitura agrupada de descritores sem confirmação");
        }
    }
    if let Some(early) = meta.settings.get("early_tail") {
        if s.early_tail != Some(early.trim() == "1") {
            return Some("Prioridade antecipada sem confirmação");
        }
    }
    if let Some(render) = meta.settings.get("render_workers") {
        let requested = render.parse::<u64>().ok();
        if s.recording_effective.is_none() || requested.is_none()
            || (requested != Some(0) && requested != s.recording_effective)
        {
            return Some("Threads de renderização sem confirmação");
        }
    }
    if s.small_batch_enabled != Some(expected_cpu)
        || s.critical_limit_mb != expected_ram
        || expected_ram.is_none()
        || !matches!(s.translators_started, Some(1..))
        || s.translators_started != s.translator_target
        || (requested_threads != Some(0) && requested_threads != s.translators_started)
        || s.adaptive_steal != requested("adaptive_steal")
        || s.long_first != requested("long_first")
        || s.table_mask != requested("table_mask")
        || s.queue_scheduler != requested("queue_scheduler")
        || s.adaptive_pool != requested("adaptive_pool")
        || s.storage_reuse != requested("storage_reuse")
    {
        return Some("Configuração experimental sem confirmação");
    }
    if expected_ram == Some(64) && s.limited_samples.unwrap_or_default() == 0 {
        return Some("O limite de 64 MiB não teve ativação confirmada");
    }
    None
}

// Checkpoints rename the phase during flight. Use the measured swap chain
// across all checkpoints and require VIrage's exact interval count.
pub(super) fn frame_metrics(
    dir: &Path,
    summary: &serde_json::Value,
) -> Option<(f64, usize, usize, f64)> {
    let expected = summary["samples"].as_u64()?;
    let chain = summary["swap_chain"].as_str()?;
    if !(1..=2_000_000).contains(&expected) {
        return None;
    }
    let root = directories(dir)
        .into_iter()
        .find(|d| d.join("run.json").is_file())?;
    let mut times = Vec::new();
    let mut columns: Option<(usize, usize)> = None;
    lines(&root.join("frames.csv"), |line| {
        let cells: Vec<_> = line.trim().split(',').collect();
        if let Some((swap, time)) = columns {
            if cells.get(swap).copied() == Some(chain)
                && times.len() <= expected as usize
                && let Some(ms) = cells.get(time).and_then(|v| v.parse::<f64>().ok())
                && ms.is_finite()
                && ms > 0.0
            {
                times.push(ms);
            }
        } else {
            let index = |name: &str| cells.iter().position(|v| *v == name);
            columns = index("swap_chain").zip(index("frametime_ms"));
        }
    });
    if times.len() != expected as usize {
        return None;
    }
    let tail = times.len().div_ceil(100);
    times.sort_unstable_by(|a, b| b.total_cmp(a));
    let low = 1000.0 * tail as f64 / times[..tail].iter().sum::<f64>();
    let over = |limit| times.iter().take_while(|&&v| v > limit).count();
    Some((low, over(50.0), over(100.0), times[0]))
}

fn write_spikes(doc: &mut String, frames: &[FrameContext]) {
    use std::fmt::Write as _;
    let mut spikes: Vec<_> = frames.iter().filter(|f| f.hitch).collect();
    if spikes.is_empty() {
        return;
    }
    spikes.sort_unstable_by_key(|f| (std::cmp::Reverse(f.dt_us), f.qpc_ns));
    doc.push_str("### Maiores picos na captura\n\n| Quadro (ms) | Tradução (ms) | Espera por tradutores (ms) | Espera por GPU (ms) | Envios | Desde o último envio (ms) | Faltas de página | Leitura do processo (KiB) |\n| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |\n");
    let ms = |v: Option<u64>| v.map_or("—".into(), |v| format!("{:.1}", v as f64 / 1e3));
    let count = |v: Option<u64>| v.map_or("—".into(), |v| v.to_string());
    for f in spikes.into_iter().take(3) {
        let _ = writeln!(
            doc,
            "| {} | {} | {} | {} | {} | {} | {} | {} |",
            ms(Some(f.dt_us)),
            ms(f.thin_us),
            ms(f.sleep_us),
            ms(f.gpu_wait_us),
            count(f.submissions),
            ms(f.since_submit_us),
            count(f.faults),
            count(f.read_bytes.map(|b| b >> 10))
        );
    }
    doc.push_str("\nA tradução inclui esperas. O último envio pode pertencer a um quadro anterior. Leituras e faltas de página abrangem o processo inteiro.\n\n");
}

pub(super) fn write_report(dir: &Path, meta: &Metadata, frames: &[FrameContext]) {
    use std::fmt::Write as _;
    let setting = |key: &str| meta.settings.get(key).map_or("—", String::as_str);
    let mut doc = format!(
        "# CAIPIRINHA | {}\n\n**{}** · {} · repetição {} · {}\n\n",
        meta.track,
        check_mode(meta),
        meta.status,
        meta.repeat,
        if meta.warmed {
            "com aquecimento prévio"
        } else {
            "sem aquecimento prévio"
        }
    );
    if setting("auto_compare") == "1" {
        let _ = writeln!(
            doc,
            "Comparação automática · tentativa {}. Consulte `Comparacao.md` na pasta da passagem mais recente da série.\n",
            setting("attempt")
        );
    }
    if let Some(run) = report::<serde_json::Value>(dir) {
        if run["reason"] == "Windows load counters stopped responding" {
            doc.push_str(
                "Os contadores do Windows pararam de responder. Os dados são parciais.\n\n",
            );
        }
        if let Some(ns) = run["capture_start_qpc_ns"]
            .as_u64()
            .zip(run["capture_end_qpc_ns"].as_u64())
            .and_then(|(start, end)| end.checked_sub(start))
        {
            let _ = writeln!(doc, "Captura de {:.1} s\n", ns as f64 / 1e9);
        }
        if let Ok(s) = serde_json::from_value::<Summary>(run["summary"].clone()) {
            let _ = writeln!(
                doc,
                "| FPS médio | p95 | p99 |\n| ---: | ---: | ---: |\n| {:.2} | {:.2} ms | {:.2} ms |\n",
                s.fps_mean, s.frametime_p95_ms, s.frametime_p99_ms
            );
            if let Some((low, over50, over100, max)) = frame_metrics(dir, &run["summary"]) {
                let _ = writeln!(
                    doc,
                    "1% low de {low:.2} FPS. Dos {} intervalos, {over50} passaram de 50 ms e {over100} passaram de 100 ms. O maior durou {max:.2} ms.\n",
                    run["summary"]["samples"]
                );
            }
        }
    }
    let _ = writeln!(
        doc,
        "## Ajustes pedidos (1 = ligado)\n\n- Threads de tradução (0 = automático) — {}\n- Lotes pequenos de CPU — {}\n- Tradução adaptativa — {}\n- Cache sob pressão crítica — {} MiB\n- Liberação adaptativa de RAM — {}\n- Reutilização de alocações de streaming — {}\n- Rastreamento de CPU — {}\n",
        setting("translators"),
        setting("thin_small_batch"),
        setting("adaptive_steal"),
        setting("critical_pool_mb"),
        setting("adaptive_pool"),
        setting("storage_reuse"),
        setting("trace_cpu")
    );
    if let Some(s) = &meta.resources {
        let show = |v: Option<u64>| v.map_or("—".into(), |n| n.to_string());
        let mib = |v: Option<u64>| show(v.map(|b| b >> 20));
        let pct = |v: Option<f64>| v.map_or("—".into(), |p| format!("{p:.1}%"));
        let seconds = |v: Option<u64>| v.map_or("—".into(), |n| format!("{:.2}", n as f64 / 1e9));
        let switch = |v: Option<bool>| v.map_or("—", |b| if b { "ligado" } else { "desligado" });
        if setting("trace_cpu") == "1" {
            let _ = writeln!(
                doc,
                "## Rastreamento da sessão\n\n- Leituras de CPU por thread — {}\n- Envios de comandos com pelo menos 10 ms — {}\n- Picos com contexto dentro da captura — {}\n\nConsulte `frame_context` em `resources.json` e `victory.log`. Cada pico inclui até quatro quadros anteriores e dois seguintes. Os tempos podem se sobrepor.\n",
                show(s.thread_readings),
                show(s.slow_submissions),
                show(s.traced_hitches)
            );
            write_spikes(&mut doc, frames);
        }
        let _ = writeln!(
            doc,
            "## Leituras do runtime\n\n- Threads de tradução iniciadas / previstas — {} / {}\n- Lotes pequenos de CPU — {}\n- Tradução adaptativa — {}\n- Tarefas curtas assumidas antecipadamente — {}\n- Limite crítico recebido (MiB) — {}\n- Amostras com limite reduzido — {}\n- Devoluções ao cache recusadas pelo limite reduzido — {}\n",
            show(s.translators_started),
            show(s.translator_target),
            switch(s.small_batch_enabled),
            switch(s.adaptive_steal),
            show(s.adaptive_claims),
            show(s.critical_limit_mb),
            show(s.limited_samples),
            show(s.limit_rejections)
        );
        let _ = writeln!(doc, "- Threads de renderização pedidas / efetivas — {} / {}\n- Prioridade antecipada pedida / efetiva — {} / {}\n- Oportunidades / concessões — {} / {}\n- CPU do sistema no percurso — {}\n- CPU do benchmark no percurso (100% = um núcleo) — {}\n- RAM mínima disponível no percurso (bytes) — {}\n", setting("render_workers"), show(s.recording_effective), setting("early_tail"), switch(s.early_tail), show(s.early_tail_opportunities), show(s.early_tail_grants), s.capture_system_cpu_pct.map_or_else(|| "—".into(), |v| format!("{v:.1}%")), s.capture_game_cpu_pct.map_or_else(|| "—".into(), |v| format!("{v:.1}%")), show(s.capture_ram_min_bytes));
        let _ = writeln!(doc, "- Cache de tabelas transitórias efetivo — {}\n", s.transient_table_mode.as_deref().unwrap_or("—"));
        let _ = writeln!(doc, "- Leitura agrupada pedida / efetiva — {} / {}\n", setting("descriptor_group_read"), switch(s.descriptor_group_read));
        let sizes = s.descriptor_group_sizes.map_or_else(|| "—".to_owned(), |v|
            v.iter().enumerate().map(|(i, n)| format!("{}:{}", i + 1, n)).collect::<Vec<_>>().join(", "));
        let _ = writeln!(doc, "- Descritores / elegíveis em grupos — {} / {}\n- Grupos por tamanho — {}\n- Grupos / descritores relidos — {} / {}\n- Verificações dos grupos antes da releitura — {}\n",
            show(s.descriptor_table_slots), show(s.descriptor_eligible_slots), sizes,
            show(s.descriptor_retried_groups), show(s.descriptor_retried_slots), show(s.descriptor_stripe_checks));
        doc.push_str("A elegibilidade descreve sequências contíguas hipotéticas de até 8 entradas, inclusive quando o experimento está desligado. As verificações contam somente a primeira leitura dos grupos, sem as releituras protegidas. Os totais usam deltas entre amostras e podem variar ligeiramente entre contadores concorrentes.\n\n");
        let _ = writeln!(
            doc,
            "- Antecipação de listas longas (pedido 0/1) — {}\n- Estado no runtime — {}\n- Listas longas antecipadas durante a captura — {}\n",
            setting("long_first"),
            switch(s.long_first),
            show(s.long_list_picks)
        );
        let _ = writeln!(
            doc,
            "- Máscara de descritores (pedido 0/1) — {}\n- Estado no runtime — {}\n- Posições que dispensaram verificação — {}\n",
            setting("table_mask"),
            switch(s.table_mask),
            show(s.table_slots_skipped)
        );
        let _ = writeln!(
            doc,
            "## Filas durante o percurso\n\n- Agrupamento solicitado / efetivo — {} / {}\n- Espera curta de tradução efetiva — {}\n- Pedidos agrupados — {}\n- Passagens / filas visitadas / entradas processadas — {} / {} / {}\n- Espera por RELEASING / processamento sob o bloqueio (µs) — {} / {}\n- Preparação / tradução e espera (µs) — {} / {}\n\nTempos acumulados entre as amostras inicial e final. As esperas podem se sobrepor entre threads.\n",
            setting("queue_scheduler"), switch(s.queue_scheduler), switch(s.thin_short_wait), show(s.queue_combined),
            show(s.queue_passes), show(s.queue_scans), show(s.queue_entries),
            show(s.queue_wait_us), show(s.queue_hold_us), show(s.prep_us), show(s.thin_wait_us)
        );
        if let Some(n) = s.queue_frames.filter(|&n| n > 0) {
            let per_frame = |us: Option<u64>| {
                us.map_or("—".into(), |v| format!("{:.3}", v as f64 / 1000.0 / n as f64))
            };
            let _ = writeln!(
                doc,
                "Médias em ms por quadro ({n} quadros)\n\n| Espera pelo bloqueio | Processamento das filas | Preparação | Tradução e espera |\n| ---: | ---: | ---: | ---: |\n| {} | {} | {} | {} |\n",
                per_frame(s.queue_wait_us), per_frame(s.queue_hold_us),
                per_frame(s.prep_us), per_frame(s.thin_wait_us)
            );
            let _ = writeln!(doc,
                "Tradução na thread de envio — {} ms/quadro. Espera bloqueada — {} ms/quadro, dos quais {} ms/quadro por dependências entre envios. Esses tempos podem se sobrepor entre threads.\n",
                per_frame(s.thin_inline_us), per_frame(s.thin_sleep_us), per_frame(s.thin_dependency_us));
        }
        let _ = writeln!(
            doc,
            "## Memória e streaming durante o percurso\n\n- Liberação adaptativa — {}\n- Amostras críticas da política adaptativa — {}\n- Total liberado antecipadamente (MiB) — {}\n- Capacidade dos buffers reutilizados / sem acerto (MiB) — {} / {}\n- Faltas de página do jogo — {}\n- Reutilização de alocações de streaming — {}\n- Alocações Arc reutilizadas — {}\n- Leituras dos arquivos de origem (MiB) — {}\n- Tempo acumulado de zlib / BCPack (s) — {} / {}\n- Requisições de streaming com falha — {}\n\nOs totais cobrem o intervalo entre a primeira e a última amostra do percurso. Faltas de página incluem as resolvidas em RAM. Leituras podem vir do cache do sistema. A descompressão soma o tempo de threads que podem trabalhar em paralelo.\n",
            switch(s.adaptive_pool),
            show(s.adaptive_samples),
            mib(s.adaptive_retired_bytes),
            mib(s.pool_hits_bytes),
            mib(s.pool_misses_bytes),
            show(s.page_faults),
            switch(s.storage_reuse),
            show(s.storage_reused_buffers),
            mib(s.storage_read_bytes),
            seconds(s.inflate_ns),
            seconds(s.unpack_ns),
            show(s.storage_failed)
        );
        let _ = writeln!(
            doc,
            "- CPU média do sistema na sessão — {}\n- RAM mínima disponível na sessão (MiB) — {}\n- Pico de RAM residente do jogo na captura (MiB) — {}\n- Pico de VRAM observado (MiB) — {}\n- Ocupação média estimada das filas da GPU na captura — {}\n",
            pct(s.system_cpu_avg_pct),
            mib(s
                .system_ram_total_bytes
                .zip(s.system_ram_peak_bytes)
                .map(|(t, p)| t.saturating_sub(p))),
            mib(s.working_set_peak_bytes),
            mib(s.vram_peak_bytes),
            pct(s.queue_busy_avg_pct)
        );
        doc.push_str("A sessão inclui o carregamento. A ocupação das filas estima o tempo com trabalho enfileirado. A VRAM usa as amostras da captura ou, na ausência delas, o registro da sessão. O traço indica dado indisponível.\n");
    }
    if let Err(e) = settings::atomic_write(&dir.join("VIdra.md"), doc.as_bytes()) {
        eprintln!("Could not save VIdra.md: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capture_filters_loading_and_matches_only_confirmed_options() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("capture");
        fs::create_dir(&root).unwrap();
        fs::write(
            root.join("run.json"),
            r#"{"capture_start_qpc_ns":100,"capture_end_qpc_ns":200}"#,
        )
        .unwrap();
        fs::write(root.join("victory.log"), concat!(
            "benchmark: recording threads effective recording_effective=6\n",
            "benchmark: transient table cache mode transient_table_mode=\"reuse\"\n",
            "descriptor group reads (LARP_DESCRIPTOR_GROUP_READ) active=true\n",
            "deferred lists: list calls threads=6 threads_started=6 small_batch=false adaptive_steal=true long_first=true table_mask=false\n",
            "mips: read pool configuration read_pool_enabled=true read_critical_limit_mb=128 read_pool_adaptive=false\n",
            "dstorage: workers dstorage_reuse=false\n",
            "benchmark: runtime sample qpc_ns=99 adaptive_claims=1 page_faults=1\n",
            "benchmark: runtime sample qpc_ns=100 adaptive_claims=10 long_list_picks=7 page_faults=90 pool_hits=40 queue_scheduler=false queue_combined=8 queue_wait_us=100\n",
            "benchmark: translation sample qpc_ns=100 thin_inline_us=10 thin_sleep_us=30 thin_dependency_us=5\n",
            "benchmark: descriptor group sample qpc_ns=100 table_slots=100 eligible_slots=50 groups_1=10 groups_2=5 groups_3=1 groups_4=2 groups_5=3 groups_6=4 groups_7=5 groups_8=6 retried_groups=2 retried_slots=4 stripe_checks=80\n",
            "benchmark: streaming sample qpc_ns=100 read_bytes=850 failed=0\n",
            "hitch: frame context qpc_ns=150 hitch=true dt_us=92000 faults=17\n",
            "benchmark: runtime sample qpc_ns=200 frames=25 adaptive_claims=16 long_list_picks=29 page_faults=110 pool_hits=60 queue_scheduler=false thin_short_wait=true queue_combined=8 queue_wait_us=125\n",
            "benchmark: translation sample qpc_ns=200 thin_inline_us=50 thin_sleep_us=60 thin_dependency_us=15\n",
            "benchmark: descriptor group sample qpc_ns=200 table_slots=130 eligible_slots=70 groups_1=12 groups_2=7 groups_3=2 groups_4=2 groups_5=3 groups_6=4 groups_7=5 groups_8=8 retried_groups=5 retried_slots=10 stripe_checks=98\n",
            "benchmark: streaming sample qpc_ns=200 read_bytes=1024 failed=0\n",
            "benchmark: streaming sample qpc_ns=201 read_bytes=2048 failed=2\n",
            "hitch: frame context qpc_ns=201 hitch=true dt_us=220000\n",
        )).unwrap();
        let mut report = ResourceReport {
            schema: 3,
            summary: ResourceSummary::default(),
            runtime: vec![],
            samples: vec![],
            streaming: vec![],
            frame_context: vec![],
        };
        let sample = |qpc, cpu, game, used| ResourceSample {
            elapsed_ms: 0, qpc_ns: Some(qpc), system_cpu_pct: cpu, game_cpu_pct: game,
            system_ram_used_bytes: Some(used), system_ram_total_bytes: Some(1000),
            process_tree_peak_ram_bytes: None, vram_used_bytes: None, vram_budget_bytes: None,
            shared_gpu_used_bytes: None, shared_gpu_budget_bytes: None,
            process_read_bytes: None, process_write_bytes: None,
        };
        report.samples = vec![sample(99, Some(10.0), Some(100.0), 10), sample(100, Some(50.0), Some(500.0), 200), sample(125, Some(80.0), Some(800.0), 400), sample(200, Some(100.0), Some(1200.0), 700), sample(201, Some(10.0), Some(100.0), 999)];
        collect(dir.path(), &mut report);
        let summary = report.summary;
        assert_eq!(summary.descriptor_table_slots, Some(30));
        assert_eq!(summary.descriptor_eligible_slots, Some(20));
        assert_eq!(summary.descriptor_group_sizes, Some([2, 2, 1, 0, 0, 0, 0, 2]));
        assert_eq!(summary.descriptor_retried_groups, Some(3));
        assert_eq!(summary.descriptor_retried_slots, Some(6));
        assert_eq!(summary.descriptor_stripe_checks, Some(18));
        assert_eq!(summary.recording_effective, Some(6));
        assert_eq!(summary.transient_table_mode.as_deref(), Some("reuse"));
        assert_eq!(summary.descriptor_group_read, Some(true));
        assert_eq!(summary.capture_system_cpu_pct, Some(95.0));
        assert_eq!(summary.capture_game_cpu_pct, Some(1100.0));
        assert_eq!(summary.capture_ram_min_bytes, Some(300));
        assert_eq!(summary.thin_short_wait, Some(true));
        assert_eq!(summary.thin_inline_us, Some(40));
        assert_eq!(summary.thin_sleep_us, Some(30));
        assert_eq!(summary.thin_dependency_us, Some(10));
        assert_eq!(summary.adaptive_claims, Some(6));
        assert_eq!(summary.long_list_picks, Some(22));
        assert_eq!(summary.page_faults, Some(20));
        assert_eq!(summary.storage_read_bytes, Some(174));
        assert_eq!(summary.storage_failed, Some(0));
        assert_eq!(summary.unpack_ns, None);
        assert_eq!(summary.traced_hitches, Some(1));
        assert_eq!(report.frame_context[0].faults, Some(17));
        let mut spikes = String::new();
        write_spikes(&mut spikes, &report.frame_context);
        assert!(spikes.contains("| 92.0 |"));
        assert!(!spikes.contains("| 220.0 |"));
        let request = serde_json::from_str::<Request>(
            r#"{"track":"atlantic","warmup":true,"uncapped":true,"repeats":3,"variants":[],"adaptiveSteal":true,"longFirst":true}"#
        ).unwrap();
        let mut runner = Command::new("virage.exe");
        runner
            .env("LARP_THIN_THREADS", "5")
            .env("LARP_DSTORAGE_REUSE", "1");
        let mut meta: Metadata = serde_json::from_str(
            r#"{"batch":"test","variant":0,"repeat":1,"warmup":false,"warmed":true,"started":0,"track":"atlantic","status":"complete","settings":{},"vodka":"","virage":""}"#
        ).unwrap();
        configure(&mut runner, &request, &mut meta.settings);
        assert_eq!(env_value(&runner, "LARP_THIN_THREADS"), Some("0"));
        assert_eq!(env_value(&runner, "LARP_THIN_LONG_FIRST"), Some("1"));
        assert_eq!(env_value(&runner, "LARP_THIN_TABLE_MASK"), Some("0"));
        assert_eq!(env_value(&runner, "LARP_QUEUE_SCHEDULER"), Some("0"));
        assert_eq!(summary.queue_wait_us, Some(25));
        assert_eq!(summary.queue_frames, Some(25));
        assert_eq!(summary.queue_combined, Some(0));
        assert_eq!(env_value(&runner, "LARP_DSTORAGE_REUSE"), Some("0"));
        assert_eq!(env_value(&runner, "LARP_THIN_ADAPTIVE_STEAL"), Some("1"));
        meta.resources = Some(summary);
        meta.settings.insert("descriptor_reuse_probe".into(), "1".into());
        assert_eq!(exclusion(&meta), Some("Diagnóstico de descritores"));
        meta.settings.remove("descriptor_reuse_probe");
        assert_eq!(
            check_mode(&meta),
            "Passagem concluída com configuração confirmada"
        );
        meta.settings.insert("translators".into(), "5".into());
        assert_eq!(
            check_mode(&meta),
            "Configuração experimental sem confirmação"
        );
    }
}
