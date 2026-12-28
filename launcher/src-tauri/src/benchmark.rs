//! Run the published VIrage package and keep its results in the launcher folder.

use std::{
    ffi::OsStr,
    fs::{self, File},
    io::{Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tokio_util::sync::CancellationToken;

use crate::{
    config::{self, Config, GAME_EXE},
    settings::{self, DEFAULT, SETTINGS, Values},
};

#[cfg(windows)]
mod diagnostics;
#[cfg(windows)]
mod series;
#[cfg(windows)]
mod plan;

const VERSION: &str = "0.7.3";
const PACKAGE: &str = "virage-v0.7.3-win-x64";
// VIrage's own release. The hash is the one in its SHA256SUMS.
const SHA256: &str = "157326c0b9a89ea5d6f0e2a7c1322a75779559e3c521ba218e2f1e714ef6be3d";

const PACKAGE_URL: &str =
    "https://github.com/VIrage-bench/VIrage/releases/download/v0.7.3/virage-v0.7.3-win-x64.zip";

/// GitHub serves release files from here, under the number of VIrage's repository.
fn package_redirect(url: &str) -> bool {
    url.starts_with(
        "https://release-assets.githubusercontent.com/github-production-release-asset/1479997384/",
    )
}

#[test]
fn benchmark_package_only_accepts_virages_own_release_files() {
    let target = "https://release-assets.githubusercontent.com/github-production-release-asset/1479997384/3ee18721?sig=x";
    assert!(package_redirect(target));
    for other in [
        target.replace("https:", "http:"),
        target.replace(".com/", ".com.example.org/"),
        target.replace("1479997384", "1479997385"),
        target.replace("release-assets.", "user@release-assets."),
    ] {
        assert!(!package_redirect(&other), "{other}");
    }
    assert!(PACKAGE_URL.ends_with(&format!("/v{VERSION}/{PACKAGE}.zip")));
}
const DISTURBED: &str = "Benchmark was disturbed by background load or window focus loss.";
const DOWNLOAD_LIMIT: u64 = 256 * 1024 * 1024;
pub const TRACKS: &[&str] = &[
    "virage-reference",
    "atlantic",
    "atlantic-day-night",
    "abismo-key-road",
    "vice-city-downtown-1",
    "atlantic-coast",
    "port-gellhorn-road",
    "jason-house",
    "fast-drive",
    "emerald-spring",
];
/// Settings shown with each run, read from the run's settings and environment.
const SNAPSHOT: &[&str] = &[
    "resolution",
    "upscaler",
    "upscaler_mode",
    "texture_detail",
    "frame_generation",
    "frame_rate",
    "frame_pacing",
    "reflex",
    "frame_generator",
    "ray_reconstruction",
    "neural_rendering",
    "frame_warp",
    "hdr",
];

#[derive(Default)]
pub struct Control {
    pub active: AtomicBool,
    cancel: Mutex<CancellationToken>,
}

impl Control {
    pub fn reset(&self) -> CancellationToken {
        let token = CancellationToken::new();
        *self.cancel.lock().unwrap_or_else(|e| e.into_inner()) = token.clone();
        token
    }

    pub fn stop(&self) {
        self.cancel
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .cancel();
    }
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Request {
    #[serde(default)]
    compare_experiments: bool,
    track: String,
    repeats: u8,
    warmup: bool,
    uncapped: bool,
    #[serde(default)]
    small_batch: bool,
    #[serde(default)]
    low_memory: bool,
    #[serde(default)]
    trace_cpu: bool,
    #[serde(default)]
    translators: u8,
    #[serde(default)]
    adaptive_steal: bool,
    #[serde(default)]
    long_first: bool,
    #[serde(default)]
    table_mask: bool,
    #[serde(default)]
    queue_scheduler: bool,
    #[serde(default)]
    adaptive_pool: bool,
    #[serde(default)]
    storage_reuse: bool,
    variants: Vec<Variant>,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Variant {
    resolution: String,
    profile: String,
    upscaler: String,
    upscaler_mode: String,
    texture_detail: String,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct Metadata {
    batch: String,
    variant: usize,
    repeat: u8,
    warmup: bool,
    warmed: bool,
    started: u64,
    duration: Option<u64>,
    track: String,
    status: String,
    message: Option<String>,
    settings: Values,
    vodka: String,
    virage: String,
    adapter: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    host: Option<HostSnapshot>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    resources: Option<ResourceSummary>,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct HostSnapshot {
    os: String,
    processor: Option<String>,
    logical_processors: usize,
    gpu: Option<String>,
    gpu_driver: Option<String>,
    gpu_vram_bytes: Option<usize>,
}

/// Coarse system and benchmark-process telemetry, sampled once per second.
/// GPU data comes from the game process, never the launcher's DXGI device.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct ResourceSummary {
    samples: usize,
    system_cpu_avg_pct: Option<f64>,
    system_cpu_peak_pct: Option<f64>,
    game_cpu_avg_pct: Option<f64>,
    game_cpu_peak_pct: Option<f64>,
    #[serde(default)]
    capture_system_cpu_pct: Option<f64>,
    #[serde(default)]
    capture_game_cpu_pct: Option<f64>,
    #[serde(default)]
    capture_ram_min_bytes: Option<u64>,
    #[serde(default)]
    recording_effective: Option<u64>,
    #[serde(default)]
    transient_table_mode: Option<String>,
    #[serde(default)]
    descriptor_group_read: Option<bool>,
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
    #[serde(default)]
    early_tail: Option<bool>,
    #[serde(default)]
    early_tail_opportunities: Option<u64>,
    #[serde(default)]
    early_tail_grants: Option<u64>,
    system_ram_peak_bytes: Option<u64>,
    system_ram_total_bytes: Option<u64>,
    process_tree_ram_peak_bytes: Option<u64>,
    vram_peak_bytes: Option<u64>,
    vram_budget_bytes: Option<u64>,
    shared_gpu_peak_bytes: Option<u64>,
    shared_gpu_budget_bytes: Option<u64>,
    process_read_bytes: Option<u64>,
    process_write_bytes: Option<u64>,
    runtime_samples: Option<usize>,
    queue_busy_avg_pct: Option<f64>,
    small_batch_enabled: Option<bool>,
    translator_target: Option<u64>,
    translators_started: Option<u64>,
    adaptive_steal: Option<bool>,
    adaptive_claims: Option<u64>,
    long_first: Option<bool>,
    long_list_picks: Option<u64>,
    table_mask: Option<bool>,
    table_slots_skipped: Option<u64>,
    queue_scheduler: Option<bool>,
    thin_short_wait: Option<bool>,
    queue_frames: Option<u64>,
    queue_wait_us: Option<u64>,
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
    adaptive_pool: Option<bool>,
    adaptive_samples: Option<u64>,
    adaptive_retired_bytes: Option<u64>,
    storage_reuse: Option<bool>,
    storage_read_bytes: Option<u64>,
    storage_reused_buffers: Option<u64>,
    storage_failed: Option<u64>,
    inflate_ns: Option<u64>,
    unpack_ns: Option<u64>,
    page_faults: Option<u64>,
    pool_hits_bytes: Option<u64>,
    pool_misses_bytes: Option<u64>,
    traced_hitches: Option<u64>,
    critical_limit_mb: Option<u64>,
    limited_samples: Option<u64>,
    limit_rejections: Option<u64>,
    working_set_peak_bytes: Option<u64>,
    thread_readings: Option<u64>,
    slow_submissions: Option<u64>,
}

#[derive(Deserialize, Serialize)]
struct ResourceSample {
    elapsed_ms: u64,
    qpc_ns: Option<u64>,
    system_cpu_pct: Option<f64>,
    game_cpu_pct: Option<f64>,
    system_ram_used_bytes: Option<u64>,
    system_ram_total_bytes: Option<u64>,
    process_tree_peak_ram_bytes: Option<u64>,
    vram_used_bytes: Option<u64>,
    vram_budget_bytes: Option<u64>,
    shared_gpu_used_bytes: Option<u64>,
    shared_gpu_budget_bytes: Option<u64>,
    process_read_bytes: Option<u64>,
    process_write_bytes: Option<u64>,
}

#[derive(Deserialize, Serialize)]
struct Summary {
    fps_mean: f64,
    frametime_p95_ms: f64,
    frametime_p99_ms: f64,
}

#[derive(Deserialize, Serialize)]
struct Pass {
    name: String,
    summary: Option<Summary>,
}

#[derive(Deserialize)]
struct Track {
    sha256: String,
}

#[derive(Deserialize)]
struct Outcome {
    status: String,
    reason: Option<String>,
}

#[cfg(windows)]
enum RunDisposition {
    Finished,
    PartialCounters,
}

// VIrage stops the game when its own Windows load sampler times out. Only
// continue the series if it actually recorded a measured pass. Keep these
// extra fields out of Outcome: preflight errors can have incomplete reports.
#[cfg(windows)]
fn partial_counters(dir: &Path, outcome: &Outcome) -> Option<String> {
    if outcome.status != "failed"
        || outcome.reason.as_deref()?.trim() != "Windows load counters stopped responding"
    {
        return None;
    }
    let run = report::<serde_json::Value>(dir)?;
    let samples = run["summary"]["samples"].as_u64()?;
    let elapsed = run["capture_end_qpc_ns"]
        .as_u64()?
        .checked_sub(run["capture_start_qpc_ns"].as_u64()?)?;
    if run["failure"]["code"] != "tooling" || samples == 0 || elapsed == 0 {
        return None;
    }
    let seconds = Duration::from_nanos(elapsed).as_secs_f64();
    Some(format!(
        "Partial capture saved ({samples} samples in {seconds:.1} s). Excluded from comparisons."
    ))
}

#[cfg(windows)]
fn result_write_blocked(dir: &Path, message: Option<&str>) -> bool {
    message.is_some_and(write_conflict)
        || fs::read_to_string(dir.join("runner-errors.log"))
            .is_ok_and(|log| write_conflict(&log))
}

#[cfg(windows)]
fn write_conflict(log: &str) -> bool {
    let lower = log.to_ascii_lowercase();
    lower.contains("run.tmp")
        && lower.contains("run.json")
        && (lower.contains("access denied")
            || lower.contains("acesso negado")
            || lower.contains("winerror 5"))
}

#[derive(Deserialize)]
struct Report {
    track: Option<Track>,
    summary: Option<Summary>,
    #[serde(default)]
    passes: Vec<Pass>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    id: String,
    #[serde(flatten)]
    meta: Metadata,
    track_hash: Option<String>,
    summary: Option<Summary>,
    passes: Vec<Pass>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Overview {
    active: bool,
    cache_ready: bool,
    virage_installed: bool,
    downloading: bool,
    virage_version: &'static str,
    runs: Vec<Entry>,
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn directories(path: &Path) -> Vec<PathBuf> {
    fs::read_dir(path)
        .into_iter()
        .flatten()
        .filter_map(std::result::Result::ok)
        .filter(|entry| entry.file_type().is_ok_and(|ty| ty.is_dir()))
        .map(|entry| entry.path())
        .collect()
}

fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Option<T> {
    serde_json::from_slice(&fs::read(path).ok()?).ok()
}

fn write_metadata(dir: &Path, meta: &Metadata) -> Result<()> {
    let mut json = serde_json::to_vec_pretty(meta)?;
    json.push(b'\n');
    settings::atomic_write(&dir.join("vodka.json"), &json)
}

fn report<T: serde::de::DeserializeOwned>(dir: &Path) -> Option<T> {
    directories(dir)
        .into_iter()
        .find_map(|path| read_json(&path.join("run.json")))
}

// Translation keys and driver blob names use a two-digit hex shard.
// This only detects existing work, not coverage for any particular settings.
fn cache_ready(root: &Path) -> bool {
    fn hex(name: &OsStr, len: usize) -> bool {
        name.to_str()
            .is_some_and(|s| s.len() == len && s.bytes().all(|b| b.is_ascii_hexdigit()))
    }

    if !root.is_absolute() {
        return false;
    }
    for (folder, len) in [("shaders", 64), ("pipelines/blobs", 32)] {
        for shard in directories(&root.join(folder)) {
            if !shard.file_name().is_some_and(|name| hex(name, 2)) {
                continue;
            }
            let Ok(files) = fs::read_dir(shard) else {
                continue;
            };
            if files.flatten().any(|entry| {
                hex(&entry.file_name(), len - 2)
                    && entry.metadata().is_ok_and(|m| m.is_file() && m.len() > 0)
            }) {
                return true;
            }
        }
    }
    false
}

pub fn overview(base: &Path, control: &Control, cache_dir: &Path) -> Overview {
    let active = control.active.load(Ordering::Acquire);
    let mut runs: Vec<_> = directories(&base.join("benchmarks"))
        .into_iter()
        .filter_map(|path| {
            let mut meta: Metadata = read_json(&path.join("vodka.json"))?;
            // Avoid opening VIrage's destination while it is replacing it.
            let saved = if active && meta.status == "running" {
                None
            } else {
                report::<Report>(&path)
            };
            if !active && meta.status == "running" {
                meta.status = "interrupted".to_owned();
            }
            let id = path.file_name()?.to_str()?.to_owned();
            let (track_hash, summary, passes) = saved.map_or((None, None, Vec::new()), |report| {
                (
                    report.track.map(|track| track.sha256),
                    report.summary,
                    report.passes,
                )
            });
            Some(Entry {
                id,
                meta,
                track_hash,
                summary,
                passes,
            })
        })
        .collect();
    runs.sort_by(|a, b| (&b.meta.started, &b.id).cmp(&(&a.meta.started, &a.id)));
    let virage_installed = complete(&base.join("benchmark-tools").join(PACKAGE));
    Overview {
        active,
        // Active runs poll history. Avoid scanning the cache during measurements.
        cache_ready: !active && cache_ready(cache_dir),
        virage_installed,
        downloading: active && !virage_installed,
        virage_version: VERSION,
        runs,
    }
}

pub fn run_directory(base: &Path, id: &str) -> Result<PathBuf> {
    let mut parts = Path::new(id).components();
    ensure!(
        matches!(parts.next(), Some(std::path::Component::Normal(name)) if name == id)
            && parts.next().is_none()
            && !id.contains(['/', '\\', ':'])
            && !id.ends_with([' ', '.']),
        "Invalid benchmark run ID"
    );
    let history = base.join("benchmarks");
    let dir = history.join(id);
    for path in [&history, &dir] {
        ensure!(
            crate::mods::metadata(path)?.is_some_and(|m| m.is_dir()),
            "Missing benchmark run"
        );
    }
    ensure!(
        crate::mods::metadata(&dir.join("vodka.json"))?.is_some_and(|m| m.is_file()),
        "Missing benchmark metadata"
    );
    Ok(dir)
}

pub fn delete_run(base: &Path, id: &str, control: &Control) -> Result<()> {
    ensure!(
        !control.active.load(Ordering::Acquire),
        "A benchmark is already running"
    );
    fs::remove_dir_all(run_directory(base, id)?)?;
    Ok(())
}

fn complete(dir: &Path) -> bool {
    dir.join("virage.exe").is_file()
        && dir.join("tools/virage.dll").is_file()
        && dir.join("manifest.json").is_file()
}

fn install(base: &Path, cancel: &CancellationToken) -> Result<Option<PathBuf>> {
    let tools = base.join("benchmark-tools");
    let installed = tools.join(PACKAGE);
    if complete(&installed) {
        return Ok(Some(installed));
    }
    ensure!(
        !installed.exists(),
        "The VIrage installation is incomplete. Remove {} and try again.",
        installed.display()
    );
    if cancel.is_cancelled() {
        return Ok(None);
    }
    fs::create_dir_all(&tools)?;
    let staging = tempfile::tempdir_in(&tools)?;
    let client = reqwest::Client::builder()
        .https_only(true)
        .redirect(reqwest::redirect::Policy::custom(|attempt| {
            if matches!(attempt.previous(), [original] if original.as_str() == PACKAGE_URL)
                && package_redirect(attempt.url().as_str())
            {
                attempt.follow()
            } else {
                attempt.error("Unexpected VIrage package redirect")
            }
        }))
        .connect_timeout(Duration::from_secs(10))
        .read_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(900))
        .user_agent(format!(
            "VODKA-Launcher/{}",
            crate::updater::CURRENT_VERSION
        ))
        .build()?;
    if cancel.is_cancelled() {
        return Ok(None);
    }
    let Some(archive) = download(client.get(PACKAGE_URL), cancel, &tools)? else {
        return Ok(None);
    };
    zip::ZipArchive::new(archive)?.extract(staging.path())?;
    let unpacked = staging.path().join(PACKAGE);
    ensure!(complete(&unpacked), "The VIrage archive is incomplete");
    if cancel.is_cancelled() {
        return Ok(None);
    }
    fs::rename(unpacked, &installed)?;
    Ok(Some(installed))
}

fn download(
    request: reqwest::RequestBuilder,
    cancel: &CancellationToken,
    tools: &Path,
) -> Result<Option<File>> {
    // As in runtime installation, dropping the transfer interrupts both a
    // stalled send and a stalled body read, and discards the partial file.
    let transfer = async {
        let mut response = request.send().await?.error_for_status()?;
        let mut archive = tempfile::tempfile_in(tools)?;
        let mut hash = Sha256::new();
        let mut bytes = 0u64;
        while let Some(chunk) = response.chunk().await? {
            if cancel.is_cancelled() {
                return Ok(None);
            }
            bytes += chunk.len() as u64;
            ensure!(bytes <= DOWNLOAD_LIMIT, "The VIrage archive is too large");
            hash.update(&chunk);
            archive.write_all(&chunk)?;
        }
        let actual = format!("{:x}", hash.finalize());
        ensure!(
            actual.eq_ignore_ascii_case(SHA256),
            "SHA-256 mismatch for {PACKAGE}. Expected {SHA256}, received {actual}"
        );
        archive.seek(SeekFrom::Start(0))?;
        Ok::<_, anyhow::Error>(Some(archive))
    };
    let result = tauri::async_runtime::block_on(cancel.run_until_cancelled(transfer));
    if cancel.is_cancelled() {
        return Ok(None);
    }
    result.unwrap_or(Ok(None)).context("Downloading VIrage")
}

/// The run's configuration and the title settings it changes.
fn variant_config(
    base: &Config,
    variant: Option<&Variant>,
    uncapped: bool,
) -> Result<(Config, Values)> {
    let mut config = base.clone();
    // Measure rendered frames only: generated frames would inflate the result.
    let mut changes = Values::from([("frame_generation".to_owned(), "off".to_owned())]);
    if uncapped {
        config.launch.vsync = false;
        changes.insert("frame_pacing".into(), "off".into());
        changes.insert("frame_rate".into(), "unlimited".into());
    }
    if let Some(variant) = variant {
        if variant.resolution != "current" {
            config.launch.resolution = variant.resolution.clone();
        }
        match variant.profile.as_str() {
            "current" => (),
            "series-s" | "series-x" => config.launch.console = variant.profile.clone(),
            _ => anyhow::bail!("Unknown benchmark profile"),
        }
        for (key, value) in [
            ("upscaler", &variant.upscaler),
            ("upscaler_mode", &variant.upscaler_mode),
            ("texture_detail", &variant.texture_detail),
        ] {
            if value != "current" {
                changes.insert(key.to_owned(), value.clone());
            }
        }
    }
    config.validate()?;
    Ok((config, changes))
}

fn env_name(key: &str) -> Option<&'static str> {
    SETTINGS
        .iter()
        .find(|setting| setting.key == key)
        .and_then(|setting| setting.env)
}

/// What the core reads from a setting's launch variable.
fn launch_value(key: &str, value: &str) -> String {
    match key {
        // A numeric cap, 1 to 1000.
        "frame_rate" if value == "unlimited" => "1000".into(),
        // The render scale, not the mode's name.
        "upscaler_mode" => SETTINGS
            .iter()
            .find(|setting| setting.key == key)
            .and_then(|setting| setting.choices.iter().find(|choice| choice.text == value))
            .map_or_else(|| value.to_owned(), |choice| choice.value.to_string()),
        _ => value.to_owned(),
    }
}

fn env_value<'a>(command: &'a Command, name: &str) -> Option<&'a str> {
    command
        .get_envs()
        .find(|(var, _)| var.eq_ignore_ascii_case(name))
        .and_then(|(_, value)| value)
        .and_then(OsStr::to_str)
}

/// Copy Play's environment onto the runner, apply the run's settings through
/// their launch variables and return what the run measures.
fn settings_for_run(
    runner: &mut Command,
    play: &Command,
    config: &Config,
    values: &Values,
    overrides: &Values,
) -> Values {
    for (name, value) in play.get_envs() {
        if let Some(value) = value {
            runner.env(name, value);
        } else {
            runner.env_remove(name);
        }
    }
    // Play can request XeSS generation separately from the common multiplier.
    runner.env("LARP_XESS_FG", "0");
    let mut snapshot = Values::from([("profile".into(), config.launch.console.clone())]);
    snapshot.insert("render_workers".into(), config.launch.subrender_workers.to_string());
    let early_tail = env_value(play, "LARP_THIN_EARLY_TAIL")
        .map(str::to_owned)
        .or_else(|| std::env::var("LARP_THIN_EARLY_TAIL").ok())
        .unwrap_or_else(|| "0".into());
    let early_tail_on = matches!(early_tail.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes" | "on");
    snapshot.insert("early_tail".into(), if early_tail_on { "1" } else { "0" }.into());
    let group_read = env_value(play, "LARP_DESCRIPTOR_GROUP_READ")
        .map(str::to_owned).or_else(|| std::env::var("LARP_DESCRIPTOR_GROUP_READ").ok())
        .is_some_and(|v| v == "1");
    snapshot.insert("descriptor_group_read".into(), if group_read { "1" } else { "0" }.into());
    let reuse_probe = env_value(play, "LARP_LOG_DESCRIPTOR_REUSE_PROBE")
        .map(str::to_owned).or_else(|| std::env::var("LARP_LOG_DESCRIPTOR_REUSE_PROBE").ok())
        .is_some_and(|v| v == "1");
    snapshot.insert("descriptor_reuse_probe".into(), if reuse_probe { "1" } else { "0" }.into());
    snapshot.insert(
        "vsync".into(),
        if config.launch.vsync { "on" } else { "off" }.into(),
    );
    for &key in SNAPSHOT {
        let name = env_name(key);
        let mut effective = name
            .and_then(|name| env_value(play, name))
            .or_else(|| values.get(key).map(String::as_str))
            .unwrap_or(DEFAULT)
            .to_owned();
        if let Some(value) = overrides.get(key) {
            effective.clone_from(value);
            if let Some(name) = name {
                runner.env_remove(name);
                if value != DEFAULT {
                    runner.env(name, launch_value(key, value));
                }
            }
        }
        snapshot.insert(key.to_owned(), effective);
    }
    snapshot.insert("dlss_preset".into(), config.launch.dlss_preset.clone());
    snapshot.insert("rr_preset".into(), config.launch.rr_preset.clone());
    snapshot
}

/// Play's core arguments between `--execute` and the title's own arguments.
fn port_args(play: &Command) -> Vec<String> {
    play.get_args()
        .filter_map(OsStr::to_str)
        .skip_while(|arg| *arg != "--execute")
        .skip(1)
        .take_while(|arg| *arg != "--")
        .map(|arg| format!("--arg={arg}"))
        .collect()
}

#[cfg(windows)]
fn supervise(
    mut command: Command,
    cancel: &CancellationToken,
    dir: &Path,
) -> Result<ResourceSummary> {
    use std::{
        mem::size_of_val,
        os::windows::{
            io::{AsRawHandle, FromRawHandle, OwnedHandle},
            process::CommandExt,
        },
    };
    use windows::Win32::{
        Foundation::HANDLE,
        System::{
            Diagnostics::ToolHelp::{
                CreateToolhelp32Snapshot, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First,
                Thread32Next,
            },
            JobObjects::{
                AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
                JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
                SetInformationJobObject,
            },
            Threading::{
                CREATE_NO_WINDOW, CREATE_SUSPENDED, OpenThread, ResumeThread, THREAD_SUSPEND_RESUME,
            },
        },
    };
    // Keep the whole process tree together: the runner, the core and the game.
    let handle = unsafe { CreateJobObjectW(None, windows::core::PCWSTR::null()) }?;
    let job = unsafe { OwnedHandle::from_raw_handle(handle.0) };
    let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
    unsafe {
        SetInformationJobObject(
            handle,
            JobObjectExtendedLimitInformation,
            (&raw const limits).cast(),
            size_of_val(&limits) as u32,
        )?;
    }
    // The packaged runner starts a second process: assign the first before it can.
    command.creation_flags(CREATE_NO_WINDOW.0 | CREATE_SUSPENDED.0);
    let mut child = command.spawn().context("Starting VIrage")?;
    if let Err(error) = unsafe { AssignProcessToJobObject(handle, HANDLE(child.as_raw_handle())) } {
        let _ = child.kill();
        let _ = child.wait();
        return Err(error).context("Supervising the VIrage process tree");
    }
    let threads = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0) }?;
    let _threads = unsafe { OwnedHandle::from_raw_handle(threads.0) };
    let mut entry = THREADENTRY32 {
        dwSize: std::mem::size_of::<THREADENTRY32>() as u32,
        ..Default::default()
    };
    unsafe { Thread32First(threads, &mut entry) }?;
    while entry.th32OwnerProcessID != child.id() {
        entry.dwSize = std::mem::size_of::<THREADENTRY32>() as u32;
        unsafe { Thread32Next(threads, &mut entry) }.context("Finding VIrage's initial thread")?;
    }
    let initial = unsafe { OpenThread(THREAD_SUSPEND_RESUME, false, entry.th32ThreadID) }?;
    let _initial = unsafe { OwnedHandle::from_raw_handle(initial.0) };
    let resumed = unsafe { ResumeThread(initial) };
    ensure!(
        resumed != u32::MAX,
        "Resuming VIrage: {}",
        std::io::Error::last_os_error()
    );
    let mut metrics = ResourceSampler::new();
    let mut exit_status = None;
    let mut cancelled = false;
    loop {
        if metrics.due() {
            metrics.sample(handle);
        }
        if cancel.is_cancelled() {
            metrics.sample(handle);
            drop(job);
            child.wait()?;
            cancelled = true;
            break;
        }
        if let Some(status) = child.try_wait()? {
            exit_status = Some(status);
            break;
        }
        thread::sleep(Duration::from_millis(150));
    }
    if !cancelled {
        metrics.sample(handle);
    }
    let mut report = metrics.finish();
    diagnostics::collect(dir, &mut report);
    let mut bytes = serde_json::to_vec_pretty(&report)?;
    bytes.push(b'\n');
    settings::atomic_write(&dir.join("resources.json"), &bytes)?;
    if let Some(status) = exit_status {
        ensure!(status.success(), "VIrage failed ({status})");
    }
    Ok(report.summary)
}

#[cfg(windows)]
#[derive(Deserialize, Serialize)]
struct ResourceReport {
    schema: u8,
    summary: ResourceSummary,
    samples: Vec<ResourceSample>,
    #[serde(default)]
    runtime: Vec<diagnostics::RuntimeSample>,
    #[serde(default)]
    streaming: Vec<diagnostics::StreamSample>,
    #[serde(default)]
    frame_context: Vec<diagnostics::FrameContext>,
}

#[cfg(windows)]
struct ResourceSampler {
    started: Instant,
    previous_sample: Instant,
    previous_system: Option<(u64, u64, u64)>,
    previous_job_cpu: Option<u64>,
    samples: Vec<ResourceSample>,
}

#[cfg(windows)]
impl ResourceSampler {
    fn new() -> Self {
        Self {
            started: Instant::now(),
            previous_sample: Instant::now() - Duration::from_secs(2),
            previous_system: system_times(),
            previous_job_cpu: None,
            samples: Vec::new(),
        }
    }

    fn due(&self) -> bool {
        self.previous_sample.elapsed() >= Duration::from_secs(1)
    }

    fn sample(&mut self, job: windows::Win32::Foundation::HANDLE) {
        use windows::Win32::System::{
            JobObjects::{
                JOBOBJECT_BASIC_ACCOUNTING_INFORMATION,
                JOBOBJECT_BASIC_AND_IO_ACCOUNTING_INFORMATION,
                JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectBasicAccountingInformation,
                JobObjectBasicAndIoAccountingInformation, JobObjectExtendedLimitInformation,
                QueryInformationJobObject,
            },
            SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX},
        };

        let elapsed = self.started.elapsed();
        let mut memory = MEMORYSTATUSEX {
            dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
            ..Default::default()
        };
        // SAFETY: Win32 fills the correctly sized memory structure.
        let (ram_used, ram_total) = if unsafe { GlobalMemoryStatusEx(&mut memory) }.is_ok() {
            (
                Some(memory.ullTotalPhys.saturating_sub(memory.ullAvailPhys)),
                Some(memory.ullTotalPhys),
            )
        } else {
            (None, None)
        };

        let mut accounting = JOBOBJECT_BASIC_ACCOUNTING_INFORMATION::default();
        // SAFETY: the job handle is live until supervise returns and the output is sized.
        let job_cpu = unsafe {
            QueryInformationJobObject(
                Some(job),
                JobObjectBasicAccountingInformation,
                (&mut accounting as *mut JOBOBJECT_BASIC_ACCOUNTING_INFORMATION).cast(),
                std::mem::size_of::<JOBOBJECT_BASIC_ACCOUNTING_INFORMATION>() as u32,
                None,
            )
        }
        .ok()
        .map(|_| {
            accounting
                .TotalUserTime
                .saturating_add(accounting.TotalKernelTime)
                .max(0) as u64
        });
        let game_cpu_pct = job_cpu.and_then(|current| {
            let previous = self.previous_job_cpu.replace(current)?;
            let seconds = self.previous_sample.elapsed().as_secs_f64();
            (seconds > 0.0).then_some(
                (current.saturating_sub(previous) as f64 / 10_000_000.0) / seconds * 100.0,
            )
        });

        let mut extended = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        // SAFETY: the job handle is live and the output buffer matches the requested class.
        let process_tree_peak_ram = unsafe {
            QueryInformationJobObject(
                Some(job),
                JobObjectExtendedLimitInformation,
                (&mut extended as *mut JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
                std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
                None,
            )
        }
        .ok()
        .map(|_| extended.PeakJobMemoryUsed as u64);

        let mut io = JOBOBJECT_BASIC_AND_IO_ACCOUNTING_INFORMATION::default();
        // SAFETY: the job handle is live and the output buffer is correctly sized.
        let (process_read_bytes, process_write_bytes) = unsafe {
            QueryInformationJobObject(
                Some(job),
                JobObjectBasicAndIoAccountingInformation,
                (&mut io as *mut JOBOBJECT_BASIC_AND_IO_ACCOUNTING_INFORMATION).cast(),
                std::mem::size_of::<JOBOBJECT_BASIC_AND_IO_ACCOUNTING_INFORMATION>() as u32,
                None,
            )
        }
        .ok()
        .map_or((None, None), |_| {
            (
                Some(io.IoInfo.ReadTransferCount),
                Some(io.IoInfo.WriteTransferCount),
            )
        });

        self.samples.push(ResourceSample {
            elapsed_ms: elapsed.as_millis().min(u64::MAX as u128) as u64,
            qpc_ns: qpc_nanoseconds(),
            system_cpu_pct: system_cpu_pct(&mut self.previous_system),
            game_cpu_pct,
            system_ram_used_bytes: ram_used,
            system_ram_total_bytes: ram_total,
            process_tree_peak_ram_bytes: process_tree_peak_ram,
            vram_used_bytes: None,
            vram_budget_bytes: None,
            shared_gpu_used_bytes: None,
            shared_gpu_budget_bytes: None,
            process_read_bytes,
            process_write_bytes,
        });
        self.previous_sample = Instant::now();
    }

    fn finish(self) -> ResourceReport {
        fn mean(values: impl Iterator<Item = f64>) -> Option<f64> {
            let values: Vec<_> = values.filter(|value| value.is_finite()).collect();
            (!values.is_empty()).then(|| values.iter().sum::<f64>() / values.len() as f64)
        }
        fn peak(values: impl Iterator<Item = u64>) -> Option<u64> {
            values.max()
        }
        let summary = ResourceSummary {
            samples: self.samples.len(),
            system_cpu_avg_pct: mean(self.samples.iter().filter_map(|s| s.system_cpu_pct)),
            system_cpu_peak_pct: self
                .samples
                .iter()
                .filter_map(|s| s.system_cpu_pct)
                .reduce(f64::max),
            game_cpu_avg_pct: mean(self.samples.iter().filter_map(|s| s.game_cpu_pct)),
            game_cpu_peak_pct: self
                .samples
                .iter()
                .filter_map(|s| s.game_cpu_pct)
                .reduce(f64::max),
            system_ram_peak_bytes: peak(
                self.samples.iter().filter_map(|s| s.system_ram_used_bytes),
            ),
            system_ram_total_bytes: self.samples.iter().find_map(|s| s.system_ram_total_bytes),
            process_tree_ram_peak_bytes: peak(
                self.samples
                    .iter()
                    .filter_map(|s| s.process_tree_peak_ram_bytes),
            ),
            process_read_bytes: peak(self.samples.iter().filter_map(|s| s.process_read_bytes)),
            process_write_bytes: peak(self.samples.iter().filter_map(|s| s.process_write_bytes)),
            ..ResourceSummary::default()
        };
        ResourceReport {
            schema: 3,
            runtime: Vec::new(),
            streaming: Vec::new(),
            frame_context: Vec::new(),
            summary,
            samples: self.samples,
        }
    }
}

#[cfg(windows)]
fn filetime(value: windows::Win32::Foundation::FILETIME) -> u64 {
    (u64::from(value.dwHighDateTime) << 32) | u64::from(value.dwLowDateTime)
}

#[cfg(windows)]
fn qpc_nanoseconds() -> Option<u64> {
    use windows::Win32::System::Performance::{QueryPerformanceCounter, QueryPerformanceFrequency};
    let mut counter = 0i64;
    let mut frequency = 0i64;
    // SAFETY: Win32 fills the two counter values.
    unsafe { QueryPerformanceCounter(&mut counter) }.ok()?;
    // SAFETY: Win32 fills the monotonic counter frequency.
    unsafe { QueryPerformanceFrequency(&mut frequency) }.ok()?;
    (counter >= 0 && frequency > 0)
        .then_some((counter as u128 * 1_000_000_000 / frequency as u128) as u64)
}

#[cfg(windows)]
fn system_times() -> Option<(u64, u64, u64)> {
    use windows::Win32::{Foundation::FILETIME, System::Threading::GetSystemTimes};
    let mut idle = FILETIME::default();
    let mut kernel = FILETIME::default();
    let mut user = FILETIME::default();
    // SAFETY: Win32 writes all three FILETIME outputs.
    unsafe { GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)) }
        .ok()
        .map(|_| (filetime(idle), filetime(kernel), filetime(user)))
}

#[cfg(windows)]
fn system_cpu_pct(previous: &mut Option<(u64, u64, u64)>) -> Option<f64> {
    let current = system_times()?;
    let old = previous.replace(current)?;
    let idle = current.0.saturating_sub(old.0);
    let total = current
        .1
        .saturating_sub(old.1)
        .saturating_add(current.2.saturating_sub(old.2));
    (total > 0).then_some((1.0 - idle as f64 / total as f64).clamp(0.0, 1.0) * 100.0)
}

#[cfg(windows)]
fn execute_run(
    runner: Command,
    cancel: &CancellationToken,
    dir: &Path,
    meta: &mut Metadata,
) -> Result<RunDisposition> {
    write_metadata(dir, meta)?;
    let result = supervise(runner, cancel, dir);
    let mut frame_context = Vec::new();
    meta.resources = read_json::<ResourceReport>(&dir.join("resources.json")).map(|report| {
        frame_context = report.frame_context;
        report.summary
    });
    // Preflight failures can have a reason without complete track or pass data.
    let saved = report::<Outcome>(dir);
    // supervise writes the resource report only after the runner has exited.
    // Do not continue after a launch, supervision, or telemetry write failure.
    let partial = saved
        .as_ref()
        .and_then(|outcome| partial_counters(dir, outcome));
    meta.duration = Some(now().saturating_sub(meta.started));
    if cancel.is_cancelled() {
        meta.status = "cancelled".into();
    } else if let Err(error) = &result {
        meta.status = if saved.as_ref().is_some_and(|r| r.status == "contaminated") {
            "contaminated"
        } else {
            "failed"
        }
        .into();
        let reason = saved.as_ref().and_then(|r| r.reason.as_deref());
        meta.message = match reason.map(str::trim).filter(|s| !s.is_empty()) {
            Some(reason) => Some(format!("{reason} ({error:#})")),
            None if meta.status == "contaminated" => None,
            None if saved.is_none() => Some(format!(
                "{error:#}. Open the run folder to inspect runner-errors.log."
            )),
            None => Some(format!("{error:#}")),
        };
    } else if let Some(report) = saved {
        meta.status = match report.status.as_str() {
            "complete" | "contaminated" | "cancelled" => report.status,
            _ => "failed".into(),
        };
        meta.message = report.reason.filter(|s| !s.trim().is_empty());
    } else {
        meta.status = "failed".into();
        meta.message = Some(
            "VIrage produced no report. Open the run folder to inspect runner-errors.log.".into(),
        );
    }
    if meta.status == "contaminated" && meta.message.is_none() {
        meta.message = Some(DISTURBED.into());
    }
    if meta.status == "failed"
        && let Some(note) = &partial
        && let Some(message) = &mut meta.message
    {
        message.push(' ');
        message.push_str(note);
    }
    write_metadata(dir, meta)?;
    diagnostics::write_report(dir, meta, &frame_context);
    if meta.status == "cancelled" {
        return Ok(RunDisposition::Finished);
    }
    if meta.status == "failed" && partial.is_some() && meta.resources.is_some()
        && (!meta.warmup || meta.settings.contains_key("auto_compare")) {
        return Ok(RunDisposition::PartialCounters);
    }
    if result.is_err() || meta.status == "failed" {
        anyhow::bail!("{}", meta.message.as_deref().unwrap_or("VIrage run failed"));
    }
    Ok(RunDisposition::Finished)
}

#[cfg(windows)]
pub fn run(
    base: &Path,
    config: &Config,
    request: &Request,
    cancel: &CancellationToken,
) -> Result<()> {
    ensure!(
        TRACKS.contains(&request.track.as_str()),
        "Unknown VIrage track"
    );
    ensure!(
        matches!(request.repeats, 1 | 3 | 5)
            && request.variants.len() <= 3
            && matches!(request.translators, 0 | 4 | 5 | 6),
        "Invalid benchmark series"
    );
    config.validate()?;
    let cases = plan::cases(request)?;
    let variants: Vec<_> = std::iter::once(None)
        .chain(request.variants.iter().map(Some))
        .map(|variant| variant_config(config, variant, request.uncapped))
        .collect::<Result<_>>()?;
    // Ordinary Win32 paths: a verbatim prefix would reach the game's virtual drive.
    let core = std::path::absolute(&config.paths.larp_exe)?;
    let game = std::path::absolute(config.paths.game_dir.join(GAME_EXE))?;
    let data = config::data_dir(&config.paths.data_dir)?;
    let title_settings = settings::read_optional(&settings::path(&data))?;
    let Some(package) = install(base, cancel)? else {
        return Ok(());
    };
    let track = if matches!(
        request.track.as_str(),
        "virage-reference" | "atlantic" | "atlantic-day-night"
    ) {
        package.join("tracks")
    } else {
        package.join("tracks/zones")
    }
    .join(format!("{}.toml", request.track));
    ensure!(
        track.is_file(),
        "VIrage track is missing: {}",
        track.display()
    );
    let hardware = crate::hardware::detect();
    let adapter = hardware.gpu.clone();
    let host = HostSnapshot {
        os: hardware.os,
        processor: std::env::var("PROCESSOR_IDENTIFIER").ok(),
        logical_processors: hardware.logical_cores,
        gpu: hardware.gpu,
        gpu_driver: hardware.driver_version.or(hardware.driver),
        gpu_vram_bytes: hardware.vram_bytes,
    };
    let history = base.join("benchmarks");
    fs::create_dir_all(&history)?;
    let scratch = tempfile::tempdir_in(base)?;
    let batch = scratch
        .path()
        .file_name()
        .context("Invalid benchmark series directory")?
        .to_string_lossy()
        .into_owned();
    let mut partial_runs = 0;
    let mut comparison = request.compare_experiments.then(|| {
        series::Series::new(cases.iter().map(|(label, _)| *label).collect(), request.repeats, request.warmup)
    });
    let mut warmed = vec![false; cases.len()];
    for (variant, repeat) in plan::order(cases.len(), request) {
        if cancel.is_cancelled() {
            break;
        }
        let (config, overrides) = &variants[if request.compare_experiments { 0 } else { variant }];
        let (_, case) = &cases[variant];
        // The run's own copy of the title settings: the player's file is never changed.
        let isolated = scratch.path().join(variant.to_string());
        let ini = settings::path(&isolated);
        settings::atomic_write(&ini, title_settings.as_bytes())?;
        let values = settings::load(&isolated)?;
        let play = crate::process::benchmark_command(config.clone())?;
        // A fixed folder: LARP_MODS_DIR is part of the pipeline warm manifest's
        // identity, so a new path for every run would make the core rebuild
        // every pipeline at startup instead of reusing the previous run's list.
        let mods = base.join("benchmark-mods");
        for attempt in 0..=u8::from(request.compare_experiments) {
            if cancel.is_cancelled() {
                break;
            }
            fs::create_dir_all(&mods)?;
            clear_leftover_mod(&mods)?;
            let dir = tempfile::Builder::new()
                .prefix("run-")
                .tempdir_in(&history)?
                .keep();
            let mut runner = Command::new(package.join("virage.exe"));
            let mut snapshot = settings_for_run(&mut runner, &play, config, &values, overrides);
            diagnostics::configure(&mut runner, case, &mut snapshot);
            if request.compare_experiments {
                snapshot.insert("auto_compare".into(), "1".into());
                snapshot.insert("attempt".into(), (attempt + 1).to_string());
            }
            isolate_mods(&mut runner, &mods);
            runner
                .current_dir(&package)
                .stdin(Stdio::null())
                .stdout(File::create(dir.join("runner.log"))?)
                .stderr(File::create(dir.join("runner-errors.log"))?)
                .env_remove("BENCHMARK_BOOT_FALLBACK")
                .env_remove("VIRAGE_SCOUT")
                .arg("--track")
                .arg(&track)
                .arg("--executable")
                .arg(&core)
                .arg("--game")
                .arg(&game)
                .arg("--title-settings")
                .arg(ini.parent().context("Missing settings directory")?)
                .arg("--runs")
                .arg(&dir)
                .arg("--cache")
                .arg(&config.paths.cache_dir)
                .arg("--mods-dir")
                .arg(&mods)
                .args(["--env-prefix", "LARP_", "--startup-timeout", "900"])
                .args(port_args(&play));
            let mut meta = Metadata {
                batch: batch.clone(),
                variant,
                repeat,
                warmup: repeat == 0,
                warmed: warmed[variant],
                started: now(),
                duration: None,
                track: request.track.clone(),
                status: "running".into(),
                message: None,
                settings: snapshot,
                vodka: crate::updater::CURRENT_VERSION.to_owned(),
                virage: VERSION.to_owned(),
                adapter: adapter.clone(),
                host: Some(host.clone()),
                resources: None,
            };
            let outcome = match execute_run(runner, cancel, &dir, &mut meta) {
                Ok(outcome) => outcome,
                Err(_error)
                    if request.compare_experiments
                        && attempt == 0
                        && !cancel.is_cancelled()
                        && result_write_blocked(&dir, meta.message.as_deref()) =>
                {
                    continue;
                }
                Err(error) => return Err(error),
            };
            if let Some(series) = &mut comparison {
                series.record(&dir, &meta)?;
            }
            if let RunDisposition::PartialCounters = outcome {
                if request.compare_experiments && attempt == 0 && !cancel.is_cancelled() {
                    continue;
                }
                partial_runs += 1;
            }
            if meta.warmup {
                warmed[variant] = meta.status == "complete";
                if request.compare_experiments && !warmed[variant] && !cancel.is_cancelled() {
                    anyhow::bail!("Warm-up failed twice. Check the benchmark history.");
                }
            }
            break;
        }
    }
    ensure!(
        partial_runs == 0 || cancel.is_cancelled(),
        "Windows load counters stopped responding. Partial runs saved and excluded from comparisons: {partial_runs}. Open History for details."
    );
    Ok(())
}

#[cfg(not(windows))]
pub fn run(_: &Path, _: &Config, _: &Request, _: &CancellationToken) -> Result<()> {
    anyhow::bail!("VIrage requires Windows");
}

// Load VIrage's DLL without inheriting the player's executable-side mods.
fn isolate_mods(runner: &mut Command, mods: &Path) {
    runner
        .env("LARP_MODS_DIR", mods)
        .env("LARP_MODS_DIR_ONLY", "1")
        .env("VISE_XINPUT_NO_BOOTSTRAP", "1")
        .env_remove("LARP_NO_MODS");
}

/// VIrage refuses a mods folder that still holds its DLL. The core can keep
/// it open for a moment after the previous run's game exits, so wait for it.
fn clear_leftover_mod(mods: &Path) -> Result<()> {
    let dll = mods.join("virage.dll");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    loop {
        match fs::remove_file(&dll) {
            Ok(()) => return Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(e) if std::time::Instant::now() >= deadline => {
                anyhow::bail!("Cannot remove {}: {e}", dll.display())
            }
            Err(_) => std::thread::sleep(std::time::Duration::from_millis(500)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runner_loads_only_the_benchmark_mods() {
        let mut runner = Command::new("virage.exe");
        runner
            .env("LARP_NO_MODS", "1")
            .env("LARP_MODS_DIR", "player");
        isolate_mods(&mut runner, Path::new("benchmark-mods"));
        assert_eq!(env_value(&runner, "LARP_MODS_DIR"), Some("benchmark-mods"));
        assert_eq!(env_value(&runner, "LARP_MODS_DIR_ONLY"), Some("1"));
        assert_eq!(env_value(&runner, "VISE_XINPUT_NO_BOOTSTRAP"), Some("1"));
        assert!(
            runner
                .get_envs()
                .any(|(key, value)| key == "LARP_NO_MODS" && value.is_none())
        );
    }

    #[test]
    fn cache_needs_nonempty_compiled_entries() {
        for (folder, len) in [("shaders", 62), ("pipelines/blobs", 30)] {
            let base = tempfile::tempdir().unwrap();
            let root = base.path().join("cache");
            assert!(!cache_ready(&root));
            let shard = root.join(folder).join("af");
            fs::create_dir_all(&shard).unwrap();
            assert!(!cache_ready(&root));
            fs::write(shard.join("pending.tmp"), "partial").unwrap();
            let entry = shard.join("b".repeat(len));
            fs::write(&entry, []).unwrap();
            assert!(!cache_ready(&root));
            fs::write(entry, "compiled").unwrap();
            assert!(cache_ready(&root));
        }
    }

    #[cfg(windows)]
    #[test]
    fn runner_exit_one_is_reported() {
        let control = Control::default();
        let mut command = Command::new("cmd.exe");
        command.args(["/C", "exit", "1"]);
        let dir = tempfile::tempdir().unwrap();
        let error = supervise(command, &control.reset(), dir.path())
            .unwrap_err()
            .to_string();
        assert!(error.contains("1"), "{error}");
    }

    #[cfg(windows)]
    #[test]
    fn detects_result_conflict_without_stderr() {
        let dir = tempfile::tempdir().unwrap();
        assert!(result_write_blocked(dir.path(), Some("[WinError 5] Acesso negado: 'run.tmp' -> 'run.json'")));
        assert!(!result_write_blocked(dir.path(), Some("[WinError 5] Acesso negado: 'game.exe'")));
    }

    #[cfg(windows)]
    #[test]
    fn failed_warmup_stops_series_and_records_exit_code() {
        let base = tempfile::tempdir().unwrap();
        let history = base.path().join("benchmarks");
        fs::create_dir(&history).unwrap();
        let control = Control::default();
        let result = (|| -> Result<()> {
            for repeat in 0..=1 {
                let dir = history.join(format!("run-{repeat}"));
                fs::create_dir(&dir)?;
                let mut meta = Metadata {
                    batch: "test".into(),
                    variant: 0,
                    repeat,
                    warmup: repeat == 0,
                    warmed: false,
                    started: now(),
                    duration: None,
                    track: "jason-house".into(),
                    status: "running".into(),
                    message: None,
                    settings: Values::new(),
                    vodka: "test".into(),
                    virage: VERSION.into(),
                    adapter: None,
                    host: None,
                    resources: None,
                };
                let mut runner = Command::new("cmd.exe");
                runner.args(["/C", "exit", "1"]);
                execute_run(runner, &control.reset(), &dir, &mut meta)?;
            }
            Ok(())
        })();
        assert!(result.unwrap_err().to_string().contains("1"));
        let history = overview(base.path(), &control, base.path());
        assert_eq!(history.runs.len(), 1);
        let warmup = &history.runs[0].meta;
        assert!(warmup.warmup);
        assert_eq!(warmup.status, "failed");
        assert!(warmup.message.as_deref().unwrap().contains("1"));
        assert!(
            warmup
                .message
                .as_deref()
                .unwrap()
                .contains("runner-errors.log")
        );
        assert!(report::<Outcome>(&base.path().join("benchmarks/run-0")).is_none());
    }

    #[cfg(windows)]
    #[test]
    fn contaminated_exit_stops_the_series_and_keeps_the_reason() {
        let error = contaminated_exit(r#""Background CPU load too high""#, 19);
        assert!(error.contains("Background CPU load too high"), "{error}");
        assert!(error.contains("19"), "{error}");
    }

    #[cfg(windows)]
    #[test]
    fn contaminated_exit_three_explains_a_missing_reason() {
        assert_eq!(contaminated_exit("null", 3), DISTURBED);
        assert_eq!(contaminated_exit(r#""   ""#, 3), DISTURBED);
    }

    #[cfg(windows)]
    fn contaminated_exit(reason: &str, code: u8) -> String {
        let base = tempfile::tempdir().unwrap();
        let history = base.path().join("benchmarks");
        fs::create_dir(&history).unwrap();
        let control = Control::default();
        let result = (|| -> Result<()> {
            for repeat in 1..=3 {
                let dir = history.join(format!("run-{repeat}"));
                fs::create_dir(&dir)?;
                fs::write(
                    dir.join("runner.cmd"),
                    format!(
                        "@echo off\r\nmkdir result\r\necho {{\"status\":\"contaminated\",\"reason\":{reason}}} >result\\run.json\r\nexit /b {code}\r\n"
                    ),
                )?;
                let mut runner = Command::new("cmd.exe");
                runner.current_dir(&dir).args(["/D", "/C", r".\runner.cmd"]);
                let mut meta = Metadata {
                    batch: "test".into(),
                    variant: 0,
                    repeat,
                    warmup: false,
                    warmed: false,
                    started: now(),
                    duration: None,
                    track: "jason-house".into(),
                    status: "running".into(),
                    message: None,
                    settings: Values::new(),
                    vodka: "test".into(),
                    virage: VERSION.into(),
                    adapter: None,
                    host: None,
                    resources: None,
                };
                execute_run(runner, &control.reset(), &dir, &mut meta)?;
            }
            Ok(())
        })();
        let error = result.unwrap_err().to_string();
        let history = overview(base.path(), &control, base.path());
        assert_eq!(history.runs.len(), 1);
        assert_eq!(history.runs[0].meta.status, "contaminated");
        assert_eq!(
            history.runs[0].meta.message.as_deref(),
            Some(error.as_str())
        );
        error
    }

    #[test]
    fn only_existing_run_directories_can_be_managed() {
        let base = tempfile::tempdir().unwrap();
        let control = Control::default();
        let run = base.path().join("benchmarks/run-1");
        fs::create_dir_all(&run).unwrap();
        for other in [base.path().join("foo"), base.path().join("benchmarks/a/b")] {
            fs::create_dir_all(&other).unwrap();
            fs::write(other.join("vodka.json"), "{}").unwrap();
        }
        for drive in 'A'..='Z' {
            assert!(run_directory(base.path(), &format!(r"{drive}:\x")).is_err());
        }
        for id in ["../foo", "..", "a/b", "", "run-1"] {
            assert!(run_directory(base.path(), id).is_err());
            assert!(delete_run(base.path(), id, &control).is_err());
        }
        fs::write(run.join("vodka.json"), "{}").unwrap();
        for id in [
            "run-1/",
            "run-1/.",
            "run-1.",
            "run-1 ",
            r"run-1\",
            "run-1:stream",
        ] {
            assert!(run_directory(base.path(), id).is_err());
        }
        assert_eq!(run_directory(base.path(), "run-1").unwrap(), run);
        control.active.store(true, Ordering::Release);
        assert!(delete_run(base.path(), "run-1", &control).is_err());
        assert!(run.is_dir());
        control.active.store(false, Ordering::Release);
        delete_run(base.path(), "run-1", &control).unwrap();
        assert!(!run.exists());
    }

    #[test]
    fn installed_package_skips_download() {
        let base = tempfile::tempdir().unwrap();
        let package = base.path().join("benchmark-tools").join(PACKAGE);
        fs::create_dir_all(package.join("tools")).unwrap();
        for file in ["virage.exe", "tools/virage.dll", "manifest.json"] {
            fs::write(package.join(file), []).unwrap();
        }
        let control = Control::default();
        control.active.store(true, Ordering::Release);
        let status = overview(base.path(), &control, base.path());
        assert!(status.virage_installed && !status.downloading);
        assert_eq!(
            install(base.path(), &control.reset()).unwrap(),
            Some(package)
        );
    }

    #[test]
    fn stop_interrupts_stalled_headers_and_partial_downloads() {
        use std::{io::Read, net::TcpListener, sync::mpsc};
        for partial in [false, true] {
            let base = tempfile::tempdir().unwrap();
            let control = Control::default();
            let cancel = control.reset();
            let server = TcpListener::bind("127.0.0.1:0").unwrap();
            let request = reqwest::Client::builder()
                .no_proxy()
                .timeout(Duration::from_secs(10))
                .build()
                .unwrap()
                .get(format!("http://{}", server.local_addr().unwrap()));
            let (tx, rx) = mpsc::channel();
            thread::scope(|scope| {
                scope.spawn(|| {
                    tx.send(download(request, &cancel, base.path())).unwrap();
                });
                let (mut socket, _) = server.accept().unwrap();
                let mut buf = [0; 1024];
                assert!(socket.read(&mut buf).unwrap() > 0);
                if partial {
                    socket
                        .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 42\r\n\r\nx")
                        .unwrap();
                }
                control.stop();
                assert!(
                    rx.recv_timeout(Duration::from_secs(2))
                        .unwrap()
                        .unwrap()
                        .is_none()
                );
            });
            assert_eq!(fs::read_dir(base.path()).unwrap().count(), 0);
            assert!(install(base.path(), &cancel).unwrap().is_none());
        }
    }

    #[cfg(windows)]
    #[test]
    fn explicit_cancellation_is_recorded_separately() {
        let dir = tempfile::tempdir().unwrap();
        let control = Control::default();
        let cancel = control.reset();
        control.stop();
        let mut meta = Metadata {
            batch: "test".into(),
            variant: 0,
            repeat: 0,
            warmup: true,
            warmed: false,
            started: now(),
            duration: None,
            track: "jason-house".into(),
            status: "running".into(),
            message: None,
            settings: Values::new(),
            vodka: "test".into(),
            virage: VERSION.into(),
            adapter: None,
            host: None,
            resources: None,
        };
        let mut runner = Command::new("cmd.exe");
        runner.args(["/C", "exit", "1"]);
        execute_run(runner, &cancel, dir.path(), &mut meta).unwrap();
        let saved: Metadata = read_json(&dir.path().join("vodka.json")).unwrap();
        assert_eq!(saved.status, "cancelled");
        assert!(saved.message.is_none());
    }

    #[test]
    fn uncapped_runs_use_the_numeric_cap_and_never_generate_frames() {
        let mut base = Config::default();
        base.launch.vsync = true;
        let values = Values::from([("frame_pacing".into(), "on".into())]);
        let (config, overrides) = variant_config(&base, None, true).unwrap();
        assert!(!config.launch.vsync);
        let mut runner = Command::new("virage.exe");
        let snapshot = settings_for_run(
            &mut runner,
            Command::new("vodka-continued.exe").env("LARP_XESS_FG", "3"),
            &config,
            &values,
            &overrides,
        );
        assert_eq!(env_value(&runner, "LARP_XESS_FG"), Some("0"));
        assert_eq!(snapshot["vsync"], "off");
        assert_eq!(snapshot["frame_pacing"], "off");
        assert_eq!(env_value(&runner, "LARP_FRAME_PACING"), Some("off"));
        assert_eq!(snapshot["frame_rate"], "unlimited");
        assert_eq!(snapshot["frame_generation"], "off");
        assert_eq!(env_value(&runner, "LARP_FRAME_RATE"), Some("1000"));
        assert_eq!(env_value(&runner, "LARP_FRAME_GENERATION"), Some("off"));

        let (config, overrides) = variant_config(&base, None, false).unwrap();
        assert!(config.launch.vsync);
        let mut runner = Command::new("virage.exe");
        let snapshot = settings_for_run(
            &mut runner,
            &Command::new("vodka-continued.exe"),
            &config,
            &values,
            &overrides,
        );
        assert_eq!(snapshot["vsync"], "on");
        assert_eq!(snapshot["frame_pacing"], "on");
        assert_eq!(env_value(&runner, "LARP_FRAME_PACING"), None);
        assert_eq!(env_value(&runner, "LARP_FRAME_RATE"), None);
    }

    #[test]
    fn the_core_arguments_reach_virage_without_the_title_arguments() {
        let mut play = Command::new("vodka-continued.exe");
        play.args([
            "run",
            "game.exe",
            "--execute",
            "--console",
            "series-x",
            "--",
            "-skipToIIS",
        ]);
        assert_eq!(port_args(&play), ["--arg=--console", "--arg=series-x"]);
    }

    #[test]
    fn the_upscaler_mode_reaches_the_core_as_its_render_scale() {
        assert_eq!(launch_value("upscaler_mode", "performance"), "0.5");
        assert_eq!(launch_value("upscaler", "dlss"), "dlss");
    }

    #[test]
    fn a_variant_changes_only_what_it_names() {
        let variant = Variant {
            resolution: "current".into(),
            profile: "series-x".into(),
            upscaler: "dlss".into(),
            upscaler_mode: "current".into(),
            texture_detail: "current".into(),
        };
        let (config, overrides) =
            variant_config(&Config::default(), Some(&variant), false).unwrap();
        assert_eq!(config.launch.console, "series-x");
        assert_eq!(overrides.get("upscaler").map(String::as_str), Some("dlss"));
        assert!(!overrides.contains_key("upscaler_mode"));
        assert!(!overrides.contains_key("frame_rate"));
    }

    #[test]
    #[ignore = "Downloads VIrage from GitHub"]
    fn the_published_package_installs() {
        let base = tempfile::tempdir().unwrap();
        let installed = install(base.path(), &CancellationToken::new())
            .unwrap()
            .unwrap();
        assert!(complete(&installed));
        for track in TRACKS {
            assert!(
                ["tracks", "tracks/zones"]
                    .iter()
                    .any(|dir| installed.join(dir).join(format!("{track}.toml")).is_file()),
                "{track}"
            );
        }
    }
}
