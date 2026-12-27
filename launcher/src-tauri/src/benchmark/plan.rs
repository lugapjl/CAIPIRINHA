//! Build isolated CPU, RAM and storage comparisons without changing Play.
use super::*;

pub(super) fn cases(req: &Request) -> Result<Vec<(&'static str, Request)>> {
    if !req.compare_experiments {
        return Ok(vec![("", req.clone()); req.variants.len() + 1]);
    }
    ensure!(
        !req.trace_cpu && req.variants.is_empty(),
        "Automatic comparison requires tracing off and no graphics variants."
    );
    let control = Request {
        long_first: false,
        table_mask: false,
        queue_scheduler: false,
        adaptive_steal: false,
        small_batch: false,
        adaptive_pool: false,
        low_memory: false,
        storage_reuse: false,
        ..req.clone()
    };
    let mut cases = vec![("Controle", control.clone())];
    macro_rules! experiment {
        ($field:ident, $label:literal) => {
            if req.$field {
                cases.push((
                    $label,
                    Request {
                        $field: true,
                        ..control.clone()
                    },
                ));
            }
        };
    }
    experiment!(long_first, "Listas longas");
    experiment!(table_mask, "Máscara de descritores");
    experiment!(queue_scheduler, "Agrupamento de pedidos das filas");
    experiment!(adaptive_steal, "Tarefas curtas");
    experiment!(small_batch, "Lotes pequenos");
    experiment!(adaptive_pool, "Liberação adaptativa");
    experiment!(low_memory, "Cache de 64 MiB");
    experiment!(storage_reuse, "Reutilização no streaming");
    ensure!(cases.len() > 1, "Select at least one experiment.");
    Ok(cases)
}

pub(super) fn order(count: usize, req: &Request) -> Vec<(usize, u8)> {
    let mut steps = Vec::new();
    let rounds = u8::from(!req.warmup)..=req.repeats;
    if req.compare_experiments {
        for repeat in rounds {
            // Rotate the first case so control does not always run coldest.
            let offset = usize::from(repeat.saturating_sub(1));
            steps.extend((0..count).map(|i| ((i + offset) % count, repeat)));
        }
    } else {
        for variant in 0..count {
            steps.extend(rounds.clone().map(|repeat| (variant, repeat)));
        }
    }
    steps
}

#[cfg(test)]
mod tests {
    use super::*;
    fn request() -> Request {
        serde_json::from_str(r#"{"track":"atlantic","uncapped":true,"warmup":true,"repeats":3,"translators":6,"variants":[],"compareExperiments":true,"longFirst":true,"storageReuse":true}"#).unwrap()
    }

    #[test]
    fn isolates_switches_and_rotates_after_warming_each_case() {
        let req = request();
        let cases = cases(&req).unwrap();
        let opts: Vec<_> = cases
            .iter()
            .map(|(_, r)| (r.long_first, r.storage_reuse, r.translators))
            .collect();
        assert_eq!(
            opts,
            [(false, false, 6), (true, false, 6), (false, true, 6)]
        );
        assert_eq!(
            order(cases.len(), &req),
            [
                (0, 0),
                (1, 0),
                (2, 0),
                (0, 1),
                (1, 1),
                (2, 1),
                (1, 2),
                (2, 2),
                (0, 2),
                (2, 3),
                (0, 3),
                (1, 3)
            ]
        );
    }

    #[test]
    fn rejects_empty_and_diagnostic_comparisons_and_keeps_manual_order() {
        let mut req = request();
        req.trace_cpu = true;
        assert!(cases(&req).is_err());
        req.queue_scheduler = true;
        assert!(cases(&req).is_err());
        req.trace_cpu = false;
        req.long_first = false;
        req.storage_reuse = false;
        let pair = cases(&req).unwrap();
        assert_eq!(pair.len(), 2);
        assert!(!pair[0].1.queue_scheduler && pair[1].1.queue_scheduler);
        req.queue_scheduler = false;
        assert!(cases(&req).is_err());
        req.compare_experiments = false;
        req.warmup = false;
        assert_eq!(
            order(2, &req),
            [(0, 1), (0, 2), (0, 3), (1, 1), (1, 2), (1, 3)]
        );
    }
}
