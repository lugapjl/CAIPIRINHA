//! Checkpoint the automatic comparison beside each attempt. Only this
//! invocation contributes results, including when older folders still exist.
use super::*;
use std::fmt::Write as _;

pub(super) struct Series {
    labels: Vec<&'static str>,
    repeats: u8,
    warmup: bool,
    attempts: Vec<Attempt>,
}

struct Attempt {
    variant: usize,
    repeat: u8,
    folder: String,
    result: std::result::Result<Measurement, &'static str>,
}

#[derive(PartialEq)]
struct Conditions {
    track: String,
    title: Option<String>,
    workers: u64,
    recording_workers: Option<u64>,
    executable: Option<String>,
    early_tail: Option<bool>,
    transient_table_mode: Option<String>,
    descriptor_group_read: Option<bool>,
}

struct Measurement {
    conditions: Conditions,
    fps: f64,
    low: f64,
    p99: f64,
    over50: f64,
    over100: f64,
    activity: &'static str,
}

fn activity(s: &ResourceSummary) -> &'static str {
    for (enabled, count) in [
        (s.long_first, s.long_list_picks),
        (s.adaptive_steal, s.adaptive_claims),
        (s.adaptive_pool, s.adaptive_retired_bytes),
        (s.storage_reuse, s.storage_reused_buffers),
        (s.table_mask, s.table_slots_skipped),
        (s.queue_scheduler, s.queue_combined),
    ] {
        if enabled == Some(true) {
            return match count {
                Some(0) => "válida, sem ação registrada",
                None => "válida, atividade desconhecida",
                Some(_) => "válida, com atividade",
            };
        }
    }
    "válida"
}

fn measure(
    dir: &Path,
    meta: &Metadata,
    warmup: bool,
) -> std::result::Result<Measurement, &'static str> {
    if meta.status != "complete" {
        return Err(match meta.status.as_str() {
            "cancelled" => "cancelada",
            "contaminated" => "interferência externa",
            _ if meta
                .message
                .as_deref()
                .is_some_and(|s| s.contains("Windows load counters stopped responding")) =>
            {
                "falha nos contadores do Windows"
            }
            _ => "falha na execução",
        });
    }
    if meta.warmup {
        return Err("aquecimento");
    }
    if warmup && !meta.warmed {
        return Err("sem aquecimento confirmado");
    }
    if meta.settings.get("trace_cpu").is_some_and(|v| v == "1") {
        return Err("diagnóstico");
    }
    if meta.settings.get("descriptor_reuse_probe").is_some_and(|v| v == "1") {
        return Err("diagnóstico de descritores");
    }
    if !diagnostics::confirmed(meta) {
        return Err("configuração sem confirmação");
    }
    let resources = meta.resources.as_ref().ok_or("sem telemetria")?;
    let run = report::<serde_json::Value>(dir).ok_or("sem run.json")?;
    let summary = &run["summary"];
    let positive = |key: &str| {
        summary[key]
            .as_f64()
            .filter(|n| *n > 0.0 && n.is_finite())
            .ok_or("resumo inválido")
    };
    let nanos = run["capture_end_qpc_ns"]
        .as_u64()
        .zip(run["capture_start_qpc_ns"].as_u64())
        .and_then(|(end, start)| end.checked_sub(start))
        .filter(|n| *n > 0)
        .ok_or("duração inválida")?;
    let (low, over50, over100, _) =
        diagnostics::frame_metrics(dir, summary).ok_or("quadros incompletos")?;
    let minutes = nanos as f64 / 60e9;
    Ok(Measurement {
        conditions: Conditions {
            track: run["track"]["sha256"]
                .as_str()
                .filter(|s| !s.is_empty())
                .ok_or("rota sem identificação")?
                .into(),
            title: run["title_settings_sha256"].as_str().map(str::to_owned),
            workers: resources
                .translators_started
                .ok_or("threads sem confirmação")?,
            recording_workers: resources.recording_effective,
            executable: run["build"]["executable_sha256"].as_str().map(str::to_owned),
            early_tail: resources.early_tail,
            transient_table_mode: resources.transient_table_mode.clone(),
            descriptor_group_read: resources.descriptor_group_read,
        },
        fps: positive("fps_mean")?,
        low,
        p99: positive("frametime_p99_ms")?,
        over50: over50 as f64 / minutes,
        over100: over100 as f64 / minutes,
        activity: activity(resources),
    })
}

fn median(mut values: Vec<f64>) -> f64 {
    values.sort_unstable_by(f64::total_cmp);
    let mid = values.len() / 2;
    (values[(values.len() - 1) / 2] + values[mid]) * 0.5
}

impl Series {
    pub(super) fn new(labels: Vec<&'static str>, repeats: u8, warmup: bool) -> Self {
        Self {
            labels,
            repeats,
            warmup,
            attempts: Vec::new(),
        }
    }

    pub(super) fn record(&mut self, dir: &Path, meta: &Metadata) -> Result<()> {
        ensure!(
            meta.variant < self.labels.len() && meta.repeat <= self.repeats,
            "Invalid series attempt"
        );
        self.attempts.push(Attempt {
            variant: meta.variant,
            repeat: meta.repeat,
            folder: dir
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned(),
            result: measure(dir, meta, self.warmup),
        });
        settings::atomic_write(
            &dir.join("Comparacao.md"),
            self.render(&meta.track).as_bytes(),
        )
    }

    fn render(&self, track: &str) -> String {
        // A candidate can run before the first successful control after a
        // counter failure. Re-evaluate eligibility on every checkpoint.
        let reference = self
            .attempts
            .iter()
            .filter(|a| a.variant == 0)
            .find_map(|a| a.result.as_ref().ok())
            .map(|v| &v.conditions);
        let mut groups = vec![vec![None; self.repeats as usize]; self.labels.len()];
        let mut log = String::from(
            "## Execuções\n\n| Pasta | Configuração | Repetição | Situação |\n| --- | --- | ---: | --- |\n",
        );
        for attempt in &self.attempts {
            let state = match &attempt.result {
                Err(why) => *why,
                Ok(_) if reference.is_none() => "aguardando controle",
                Ok(m) if Some(&m.conditions) != reference => {
                    "rota, ajustes do jogo ou threads diferentes"
                }
                Ok(_) if attempt.repeat == 0 => "aquecimento",
                Ok(m) => {
                    let slot = &mut groups[attempt.variant][usize::from(attempt.repeat - 1)];
                    if slot.is_some() {
                        "repetição duplicada"
                    } else {
                        *slot = Some(m);
                        m.activity
                    }
                }
            };
            let _ = writeln!(
                log,
                "| `{}` | {} | {} | {} |",
                attempt.folder, self.labels[attempt.variant], attempt.repeat, state
            );
        }
        let complete = groups.iter().flatten().all(Option::is_some);
        let status = if complete {
            "Série completa"
        } else {
            "Série incompleta"
        };
        let mut doc = format!(
            "# CAIPIRINHA | {track}\n\n**{status}** · {} repetições por configuração · {} tentativas incluindo aquecimentos\n\n",
            self.repeats,
            self.attempts.len()
        );
        doc.push_str("Medianas das passagens válidas. A variação de FPS compara cada repetição com a de mesmo número no controle e usa a mediana dos percentuais. Ela aparece apenas com a série completa. Menores valores de p99 e de picos por minuto indicam maior regularidade.\n\n");
        doc.push_str("| Configuração | Válidas | FPS médio | Variação | 1% low | p99 (ms) | >50 ms/min | >100 ms/min |\n| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |\n");
        for (index, group) in groups.iter().enumerate() {
            let valid = group.iter().flatten().count();
            let _ = write!(doc, "| {} | {valid}/{} |", self.labels[index], self.repeats);
            if valid == 0 {
                doc.push_str(" — | — | — | — | — | — |\n");
                continue;
            }
            let mid = |field: fn(&Measurement) -> f64| {
                median(group.iter().flatten().map(|m| field(m)).collect())
            };
            let change = if complete && index != 0 {
                let percent = median(
                    group
                        .iter()
                        .flatten()
                        .zip(groups[0].iter().flatten())
                        .map(|(m, base)| (m.fps / base.fps - 1.0) * 100.0)
                        .collect(),
                );
                format!("{percent:+.2}%")
            } else {
                "—".to_owned()
            };
            let _ = writeln!(
                doc,
                " {:.2} | {change} | {:.2} | {:.2} | {:.2} | {:.2} |",
                mid(|m| m.fps),
                mid(|m| m.low),
                mid(|m| m.p99),
                mid(|m| m.over50),
                mid(|m| m.over100)
            );
        }
        doc.push_str("\nUma opção sem ação registrada pode ter atuado apenas no carregamento. Confira a atividade em `VIdra.md` e valide a imagem separadamente. A cópia na pasta mais recente reúne todas as tentativas até aquele momento.\n\n");
        doc.push_str(&log);
        doc
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn descriptor_probe_is_never_scored_as_a_benchmark() {
        let meta: Metadata = serde_json::from_str(
            r#"{"batch":"test","variant":0,"repeat":1,"warmup":false,"warmed":true,"started":0,"track":"atlantic","status":"complete","settings":{"descriptor_reuse_probe":"1"},"vodka":"","virage":""}"#
        ).unwrap();
        let dir = tempfile::tempdir().unwrap();
        assert!(matches!(measure(dir.path(), &meta, false), Err("diagnóstico de descritores")));
    }

    fn measured(variant: usize, repeat: u8, fps: f64, workers: u64) -> Attempt {
        Attempt {
            variant,
            repeat,
            folder: "run-example".into(),
            result: Ok(Measurement {
                conditions: Conditions {
                    track: "atlantic".into(),
                    title: None,
                    workers,
                    recording_workers: None,
                    executable: None,
                    early_tail: None,
                    transient_table_mode: None,
                    descriptor_group_read: None,
                },
                fps,
                low: 13.,
                p99: 58.,
                over50: 70.,
                over100: 0.2,
                activity: "válida",
            }),
        }
    }

    #[test]
    fn waits_for_confirmed_control_and_counts_only_one_valid_retry() {
        let mut series = Series::new(vec!["Controle", "CPU"], 1, true);
        series.attempts.push(measured(1, 1, 22., 6));
        assert!(series.render("Atlantic").contains("aguardando controle"));
        series.attempts.push(Attempt {
            variant: 0,
            repeat: 1,
            folder: "partial".into(),
            result: Err("falha"),
        });
        series.attempts.push(measured(0, 1, 20., 6));
        series.attempts.push(measured(1, 1, 99., 6));
        let report = series.render("Atlantic");
        assert!(report.contains("Série completa"));
        assert!(report.contains("1/1 | 22.00 | +10.00%"));
        assert!(report.contains("repetição duplicada"));
        assert!(report.contains("partial"));
    }

    #[test]
    fn paired_deltas_use_matching_repeats_and_ignore_mismatches() {
        let mut series = Series::new(vec!["Controle", "CPU"], 3, true);
        series.attempts.extend([
            measured(0, 1, 20., 6),
            measured(0, 2, 40., 6),
            measured(0, 3, 25., 6),
            measured(1, 3, 30., 6),
            measured(1, 2, 41., 6),
            measured(1, 1, 22., 5),
        ]);
        let partial = series.render("Atlantic");
        assert!(partial.contains("Série incompleta"));
        assert!(partial.contains("2/3 | 35.50 | —"));
        assert!(partial.contains("threads diferentes"));
        series.attempts.push(measured(1, 1, 22., 6));
        assert!(series.render("Atlantic").contains("3/3 | 30.00 | +10.00%"));
    }

    #[test]
    fn cancelled_attempt_writes_a_checkpoint_without_raw_error_messages() {
        let dir = tempfile::tempdir().unwrap();
        let meta: Metadata = serde_json::from_str(
            r#"{"batch":"test","variant":0,"repeat":1,"warmup":false,"warmed":true,"started":0,"track":"atlantic","status":"cancelled","message":"private","settings":{},"vodka":"","virage":""}"#
        ).unwrap();
        let mut series = Series::new(vec!["Controle", "CPU"], 1, true);
        series.record(dir.path(), &meta).unwrap();
        let doc = fs::read_to_string(dir.path().join("Comparacao.md")).unwrap();
        assert!(doc.contains("cancelada"));
        assert!(!doc.contains("private"));
    }
}
