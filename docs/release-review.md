# Next release review

Comparison baseline: local and remote tag `vidra-1.0.5`. The remote `main` was observed at `31c80ef` during this review. No new release or tag has been published.

## Evidence and status

| Area | Evidence | Release decision |
| --- | --- | --- |
| Launcher and overlays | User tested earlier layout; current visual changes remain subject to the user's final review. | Keep as work in progress, do not describe as visually approved. |
| Pipeline binding plan | Adapted from VODKA Continued 1.1.2; no controlled performance gain recorded in the repository. | Review for correctness and release value; do not advertise an FPS gain. |
| Queue, descriptor and storage experiments | `experimentos-cpu-atlantic.md` describes experimental switches and `diagnostico-reuso-descritores.md` describes an invasive probe. Neither proves a performance benefit. | Descriptor equality probe removed from the runtime; historical benchmark handling remains. Audit the remaining switches and dependencies. Do not enable by default based on these documents. |
| Earlier CPU and memory experiments | `comparacao-abc.md` reports no proven improvement. | Preserve the evidence; do not claim a gain or promote an experimental mode. |
| Benchmark runner | Result-write retries exist, but a later capture reported access denied while the VIrage runner removed `virage.dll`. CAIPIRINHA's separate 30-second cleanup runs before the next attempt and cannot by itself fix an error raised inside the runner. | Known issue; retain the evidence and investigate the runner's cleanup before declaring the issue fixed. |
| Release packaging | Test-package output is isolated, but full release validation has not been rerun. | Do not publish or create a version tag yet. |

The 4K Series X PIX capture was contaminated and the exact cause of the long GPU executions remains unknown. It is not a valid A/B comparison. Keep private benchmark archives and game-derived files out of Git.

## Checks without a rebuild

`node --test tests/greetings.test.mjs tests/benchmark.test.mjs tests/home-shortcuts.test.mjs` passed 13 tests during this review. These checks cover frontend behavior, including hiding the experiment controls and comparison, greetings, and home shortcuts. They do not validate the Rust runtime, packaging, gameplay, or the final visual appearance. The project was not rebuilt as part of this release preparation.

## Atlantic and Abismo Key experiment archive

`Atlantic&Abismo.zip` contains three completed control runs and three completed runs with both `early_tail=1` and `descriptor_group_read=1` per route. The reports mark each as having no prior warm-up. FPS below is taken from each `VIdra.md`, not a claim about the latest build:

| Route | Control FPS | Both enabled FPS | Median difference |
| --- | --- | --- | --- |
| Atlantic, 300 s | 25.71, 25.71, 24.57 | 25.09, 25.12, 25.62 | 25.12 vs 25.71, about -2.3% |
| Abismo Key, 60 s | 40.78, 40.06, 41.47 | 40.85, 41.42, 41.64 | 41.42 vs 40.78, about +1.6% |

The effects are mixed, the archive reports no prior warm-up, and the two switches were tested together. These results do not establish a reliable overall gain or isolate either switch. In particular, a faster Abismo Key median does not validate the combined mode for Atlantic. Neither experiment should be made default based on this archive. Preserve the archive outside Git.
