# Fast Drive queue review

## Evidence before the patch

Virage pass 6, Fast Drive. The window spans the first through last recorded frame using the median runtime log to QPC offset. The PGO column uses run-MkPedn, excluding training. These are single runs, so they cannot isolate the effect of PGO.

| Hitch log metric | PGO_OFF.zip | PGO.zip |
| --- | ---: | ---: |
| Rounded duration at least 75 ms | 20 | 188 |
| Nonzero gpu_wait_ms | 0 | 1 |
| Median / max thin_wait_ms | 29.2 / 38.4 | 24.0 / 75.6 |
| Median / max preparation (ms) | 20.25 / 43.8 | 20.1 / 61.9 |
| Median present (ms) | 0.7 | 0.7 |

The exact CSV threshold above 75 ms gives 20 and 187. The log rounds to tenths. Explicit host waits cover only part of GPU synchronization. They cannot rule out a GPU bottleneck. Batch time includes translation on the calling thread. The 510 ms outlier remains unexplained. Old logs cannot quantify allocation races.

## Changes and limits

- A worker waiting on a grouped list now checks the actual notifier under its lock within the original timeout. Published work behind a blocked prefix no longer forces repeated polling.
- A bounded hint on eligible copy misses allows a second lookup after a concurrent allocation. Only a validated cache lookup can supply a copy. A missed opportunity falls back to ordinary allocation. No long blocking wait was introduced.
- Queue checks use already ordered fence values and avoid building resource maps where the newest fence is required anyway. Boolean checks scan the smaller texture map and stop at the first conflict. Diagnostic classification remains available.

## Local checks

272 focused tests passed, 13 ignored. Both runtime binary checks and the GPU diagnostics check passed. Hardware-dependent integration and actual gameplay remain unverified.

Synthetic CPU probe with rustc -O, previous HEAD meet versus meet_impl::<false>, production hasher, write textures only, no buffer ranges. Two executions, each using the upper median of eight alternating batches of 100,000 calls with black-boxed inputs and ordering result. Times in ns per call.

| Textures A / B | Keys | Previous | New |
| --- | --- | ---: | ---: |
| 256 / 8 | disjoint | 444 | 18-20 |
| 8 / 256 | disjoint | 17 | 18-19 |
| 64 / 64 | disjoint | 117 | 116-118 |
| 64 / 64 | identical | 148 | 3 |
| 256 / 8 | subset | 447-453 | 3-4 |

This measures one CPU decision. Actual call frequency, map sizes and frame impact are unknown.

## Next validation

Use the normal runtime without PGO, same Fast Drive settings, cache state and warmup as the control. Keep launcher experiments unchanged. Compare frame time percentiles, FPS, hitches above 75 ms per minute and visual correctness. Check Atlantic separately before claiming a gain there.

In victory.log, translate_inline_us measures caller work. translate_sleep_us includes wake and lock reacquisition. dependency_sleep_us is part of that sleep. Do not add these fields to thin_wait_ms. The runtime samples count copy_races (matching hints), copy_recheck_hits (successful retries) and copy_discards (including invalidations). They are not a direct count of duplicate allocations. The streaming report joins matching sample timestamps and omits unavailable counters from older logs.

    python scripts/virage/streaming-cost.py --pass-number 6 PGO_OFF.zip new-run.zip
