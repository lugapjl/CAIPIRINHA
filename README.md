# <img src="launcher/public/brand/icon.png" width="48" alt=""> CAIPIRINHA

> **Next release is in preparation.** The refreshed launcher layout is awaiting visual review. Experimental runtime options and benchmark diagnostics are being evaluated; no general FPS improvement is claimed without comparable measurements. The `vidra-1.0.5` tag is the baseline used for this review.

> **Validation status:** the benchmark-specific frontend tests pass, but the full launcher test suite has a catalog coverage failure that needs review. The benchmark runner has also reported a locked `virage.dll` during cleanup.

CAIPIRINHA is an open-source continuation of the original VODKA project. It uses **VODKA Continued** as its runtime and game-integration base, then adds a new launcher identity, refreshed in-game overlays, reproducible benchmark tooling and experimental runtime improvements. VODKA Continued itself is built on the lower-level **LARP** runtime foundation. This README keeps that lineage explicit so each upstream project receives appropriate credit.

CAIPIRINHA is an independent community project. It is not an official release of VODKA, VODKA Continued, Rockstar Games or any other game publisher. The project does not include game files, proprietary assets or user data.

> [!IMPORTANT]
> The upstream results below are from one RTX 4070 SUPER PC. The local CAIPIRINHA baseline is from one Ryzen 5 5500 / RTX 2060 12 GB PC. Neither result predicts performance on other hardware. Back up your saves before you try it, and see [Good to know](#good-to-know).

**[CAIPIRINHA downloads](https://github.com/luisgabriel-eng/VIdra/releases)** · **[CAIPIRINHA issue tracker](https://github.com/luisgabriel-eng/VIdra/issues)** · **[Guide to settings, HDR, mods and Linux](docs/vodka-guide.md)**

Source releases and binary packages are published through the [CAIPIRINHA releases page](https://github.com/luisgabriel-eng/VIdra/releases). Packages from upstream downloads keep the original launcher branding and do not contain CAIPIRINHA's launcher or overlay changes.

## Project status

The project is intended for local testing and community review. Earlier revisions have been compiled on Windows; the current release candidate has not been rebuilt as part of this review. The benchmark interface has automated coverage, but the game and final package still require validation. Performance claims remain hardware-dependent.

The main goals are:

- preserve the stability and compatibility of the VODKA Continued runtime;
- make the launcher and overlays consistent, readable and easy to configure;
- measure CPU, RAM, streaming and frame-time behavior with repeatable runs;
- reduce stutters and host-side overhead without hiding visual regressions;
- document every change well enough for independent reproduction.

## Benchmark

Measured with [VIrage](https://github.com/VIrage-bench/VIrage) 0.7.3, which flies the same fixed routes on every PC. You can run it too: **System → Benchmark** in the launcher, with **VIrage Reference**, three repeats, a warm-up run and the uncapped frame rate.

Upstream Vodka Continued 1.0.0 on RTX 4070 SUPER (12 GB, driver 621.47), Ryzen 9 7900X3D, 32 GB RAM, Windows 11 at 2560×1440, Series X, DLSS Quality, **Neural Rendering on**, Reflex and Frame Warp on. Frame generation and the frame rate limit are off, so these are rendered frames only. These figures do not measure the CAIPIRINHA launcher or the user's hardware.

| Route | Average FPS | 1% low |
| --- | ---: | ---: |
| Abismo Key Road | 47.2 | 37.9 |
| Vice City Downtown | 43.6 | 33.6 |
| Atlantic Coast | 40.6 | 31.6 |
| Port Gellhorn Road | 43.9 | 36.9 |
| Jason's House | 43.6 | 32.0 |
| Fast Drive (220 km/h) | 39.6 | 27.9 |
| **Whole track** | **42.2** | **29.8** |

Each figure is the median of three runs after a warm-up. The three averages for the whole track were 42.3, 42.2 and 42.0 FPS. The 1% low is 1000 divided by the mean of the slowest 1% of frame times in milliseconds. In 22 minutes of measured flight, 26 frames took longer than 50 ms and 2 longer than 100 ms, most of them in Fast Drive. This is one PC. It is not a comparison with the original.

### Local CAIPIRINHA baseline: Ryzen 5 5500 and RTX 2060 12 GB

These are the user's benchmark captures from the original 1.0.5 build on Windows 11, 16 GB RAM, at 1920×1080 on Series S with the Atlantic Coast route. Each mode has one warm-up and three measured runs. Frame generation was off. The game reported DLSS Balanced or Ultra Performance; other game settings were held to the captured profile. These are baseline results from before the next code changes, not a measurement of a performance improvement.

| DLSS mode | Average FPS | Average frame time p50 | Average p95 | Average p99 |
| --- | ---: | ---: | ---: | ---: |
| Balanced | 24.24 | 40.99 ms | 52.56 ms | 59.67 ms |
| Ultra Performance | 25.10 | 39.61 ms | 50.70 ms | 57.37 ms |

Ultra Performance was about 3.5% faster in these runs. That small change suggests that reducing pixel workload alone did not remove the limit, but the captures did not include GPU utilization, so they cannot establish whether the GPU is a bottleneck. The process tree averaged about 1,040–1,055% CPU (roughly 10.4–10.6 logical CPUs at 100% each), while whole-system CPU averaged about 94–95%. System physical RAM peaked around 16.5–16.7 GB of 17.1 GB; the game's working set peaked around 9.5–10 GiB. Runtime-observed VRAM peaked around 4.7–4.9 GB, with no reported memory pressure. The benchmark's `resources.json` VRAM field was zero and is invalid for this capture; it is excluded here. These aggregate counters show host pressure, but do not identify a hot thread or allocation. See [CPU diagnosis](docs/development/performance.md#diagnose-cpu-use-by-thread) before attributing the result to a specific code path.

### Benchmark methodology and limitations

The benchmark is intended for comparisons within the same machine and the same build. It is not a universal hardware ranking. For a useful comparison, keep the route, resolution, graphics preset, upscaler, frame-generation state, thread count, cache state and driver unchanged. Run one warm-up followed by at least three measured repetitions, then compare medians and frame-time percentiles.

The automatic comparison mode runs a control and each selected experiment in isolated processes. It rotates the order between rounds, records the configuration next to every capture, retries the known Windows load-counter interruption once, and excludes incomplete captures from the final percentage. `Comparacao.md` is generated in the benchmark history folder. A partial capture can still be useful for diagnosing the interruption, but it must not be treated as a performance result.

The current baseline is a diagnostic reference, not a promised improvement. The next measurements should report at least average FPS, 1% low, p95, p99, frames above 50 ms, frames above 100 ms, process CPU, system CPU, physical RAM, runtime VRAM and the experiment counters. If a field is unavailable or invalid, the report should say so instead of estimating it.

## Roadmap

The near-term roadmap is deliberately measurement-driven:

1. Validate the current CPU, descriptor-table and streaming experiments on additional NVIDIA and AMD systems.
2. Improve GPU and Windows memory-counter collection so missing values are explicit and diagnosable.
3. Investigate the remaining long-frame sources with thread traces and frame-context samples.
4. Promote an optimization to the default only after repeatable gains and a visual regression check.
5. Keep launcher, overlay and release documentation synchronized with every version.

Community reports with reproducible captures are more valuable than an isolated FPS number. Please include the exact build, hardware, driver, route, settings, cache state and the relevant `launcher.log` or benchmark folder after removing personal paths.

### Comparing CPU, RAM and streaming settings

[Roteiro de comparação em português](docs/roteiro-benchmark.md)

**Compare experiments automatically** runs the control and then each checked experiment separately. The starting configuration rotates between rounds. Use a fixed translator count to keep it identical across runs. Turn off tracing and remove graphics variants first. The launcher keeps a partial capture after a Windows load-counter timeout and makes one additional attempt for that run. Other failures do not trigger automatic retries.

Open the most recent run folder for `Comparacao.md`. Each attempt saves a snapshot of the series so far. The report shows medians and, once all runs are valid, the median percentage change in FPS against the corresponding control repetitions. Zero recorded actions means the experiment may not have affected the measured section.

For regular play, use **Settings → Advanced → Experimental performance for Play**. These local choices take effect on the next launch and stay out of exported profiles. **Default** inherits manual environment settings. **Automatic** explicitly lets the runtime size its translation pool. Benchmark settings remain independent.

In **System → Benchmark**, choose **Automatic** and leave all experiment switches and CPU tracing off for the control. Keep the same graphics settings, track and warm-up for every comparison. Change one setting per series. The switches override inherited values for benchmarks only. Normal play keeps the existing scheduler, 128 MiB read cache and streaming policy by default.

| Experiment | What changes | What to check in `resources.json` → `summary` |
| --- | --- | --- |
| Command translation threads | Automatic, 4, 5 or 6 workers | `translatorsStarted` and `translatorTarget` |
| Group queue scans | Combine concurrent requests before a scan starts. Forced presents always run. For manual play use `LARP_QUEUE_SCHEDULER=1` with `LARP_OPT_RELEASE_HELD` off. | `queueScheduler`, `queueCombined`, `queueWaitUs`, `queueHoldUs`, `prepUs` and `thinWaitUs`. See the per-frame breakdown in `VIdra.md`. |
| CPU · start translating long command lists earlier | Look up to 24 queued lists ahead and use spare translation capacity during submission. Enable with `LARP_THIN_LONG_FIRST=1` for manual play. | `longFirst` and `longListPicks` |
| CPU · skip unused descriptor slots | Track temporary descriptor tables with a bit mask and check only possible overlaps on lists with up to 64 slots per binding point. Requires unified binding, enabled by default. | `tableMask` and `tableSlotsSkipped` |
| CPU · translate short tasks while workers wake up | The submitting thread may take one short surplus task from its own batch | `adaptiveClaims` |
| RAM · release idle buffers under critical pressure | Release cold surplus blocks early after sustained occupancy above 75% of the current limit | `adaptiveSamples` and `adaptiveRetiredBytes` |
| Streaming · reuse decompression buffers | Preserve the allocation of exclusively owned zlib blocks and look for exact sizes first | `storageReusedBuffers`, `storageFailed` and `inflateNs` |

The small command batch and 64 MiB cache switches remain independent. The new settings leave the shader cache keys unchanged. Manual environment overrides include `LARP_THIN_THREADS` (0 for automatic), `LARP_THIN_LONG_FIRST`, `LARP_THIN_TABLE_MASK`, `LARP_THIN_ADAPTIVE_STEAL`, `LARP_MIPS_ADAPTIVE_POOL` and `LARP_DSTORAGE_REUSE` (1 to enable). Start the launcher from that shell after closing the previous instance.

For timing, use Atlantic with one warm-up and three repeats. The launcher excludes partial captures, CPU traces and unconfirmed experiments from new comparisons. A 64 MiB run needs at least one sample with the reduced limit during capture. If VIrage loses Windows counters during a measured run, it can terminate that pass. The launcher keeps the partial data and can continue the remaining repeats.

For a separate diagnostic pass, enable **Trace CPU threads and slow submissions**. F9 can stay closed. Open **History → Details → Open folder** for `VIdra.md`, `resources.json` and the VIrage subfolder containing `victory.log`. Schema 3 matches `runtime` and `streaming` on `qpc_ns` during the capture. Totals use the differences between the first and last in-flight readings. Queue activity estimates how often the runtime had work queued. VRAM comes from the game process.

With tracing on, `frame_context` records up to four intervals before a long frame and two after it. Overlapping windows share records. The default trigger is 65 ms. Submission gaps can span presents and worker times can overlap. The frame's read counter covers process I/O, while streaming reads cover source files. Both can be served from cache. Page faults include soft faults, so a spike alone cannot prove disk paging. Inspect image quality and texture loading in a separate play session before promoting any setting.

## What is different from the original

Each line says where the change comes from. **This fork** marks our own work. A number names the pull request for the original VODKA, followed by its author. The original's pages are gone, so those links no longer open. "Adapted" means that we took only a part of it or changed it to fit.

### The launcher

- CAIPIRINHA identity. The launcher uses a graphite and silver palette, a silver lime slice, and a caipirinha illustration on its home screen. The layout remains subject to visual review. (this fork)
- All pages are one long page. You scroll from **Play** through **Settings**, **Saves** and **Mods** to **System** without a stop, and the menu shows where you are. **Settings → Launcher → One long page** switches back to separate pages. (this fork)
- The CAIPIRINHA graphite theme is the default. The other launcher themes remain available. (this fork)
- The CAIPIRINHA wordmark and icon are used by the launcher. Existing executable names and runtime paths stay in place so installation and update behavior remain compatible. (this fork)
- Links to the original's website, chat and donation page are gone. **GTA Hub** at the top right opens this project. (this fork)
- The panels in the game match the launcher: the performance panel (**F9**), the settings (**F10**) and the messages at the top of the picture. (this fork)
- **Settings → Game → Quit Game in the pause menu** adds that entry to the game's own menu. It is off by default. When you turn it on, the launcher asks and then downloads two add-ons by other authors from their own pages: [NativeQuit](https://github.com/0xAuro/NativeQuit) 0.4.4 by 0xAuro and the mod loader [VISE](https://github.com/letilav0/VISE) 0.9.10 by letilav0. They are not part of this package. VISE is set up so that frame generation keeps working. Windows only. (this fork)
- **System → Benchmark** works again. It uses the official release of [VIrage](https://github.com/VIrage-bench/VIrage), because the copy that the original offered is gone. (this fork)

### Video memory and PC memory

- 12 GB cards now let render targets share video memory, which the original does only on smaller cards. (this fork)
- Cards under 14 GB reserve general and geometry memory in smaller blocks, and 12 GB cards do the same for textures, so less of it sits unused. (this fork)
- With shared memory, a texture or buffer that the game has let go now stays until the graphics card is done with it. This is a safeguard found while reading [issue 287](https://git.gtahub.st/skuza/vodka/issues/287). It is not proven to fix any reported crash. (this fork)
- Textures kept for later are trimmed down to the real limit. The old count stopped too early and kept too much video memory. ([#38](https://git.gtahub.st/skuza/vodka/pulls/38), `@Ibn_batutta`)
- A card close to its memory limit no longer retries the same few textures when it tidies up, so the others get their turn. ([#34](https://git.gtahub.st/skuza/vodka/pulls/34), `@Ibn_batutta`)
- Memory held for copies back to the PC is freed when the copy is done, not when its command list happens to be used again. ([#165](https://git.gtahub.st/skuza/vodka/pulls/165), `@corych`)
- Resting command lists no longer hold on to upload buffers. ([#63](https://git.gtahub.st/skuza/vodka/pulls/63), `@Ibn_batutta`)
- Upload memory that nobody uses is given back even while the game is busy, and sooner when the PC is short of memory. ([#48](https://git.gtahub.st/skuza/vodka/pulls/48), `@Ibn_batutta`)
- When the PC is short of memory, streaming blocks that a late read was still using are freed too. ([#41](https://git.gtahub.st/skuza/vodka/pulls/41), `@Ibn_batutta`)
- With less than 6 GB of RAM free, empty parts of the game's memory leave RAM first. That was about 180 MB in one session, and more with a mod that reads all of the game's memory. Nothing is thrown away, and with enough free RAM nothing changes. (this fork)
- Two memory blocks for copies between the PC and the card start at 32 MB instead of 128 MB each. (this fork)
- Looking for changed data in a memory page needs less temporary memory. ([#47](https://git.gtahub.st/skuza/vodka/pulls/47), `@Ibn_batutta`)
- Ray tracing work memory that was just freed under pressure no longer fills up again with old buffers. ([#44](https://git.gtahub.st/skuza/vodka/pulls/44), `@Ibn_batutta`)

### Freezes and loading

- All shaders that one frame needs now share a single second of waiting. Before, a frame could wait for several slow ones in turn. A few essential shaders keep their own limits. (this fork)
- The game no longer slows down for as long as one very slow shader takes to build. It stops waiting for it after a second and leaves it to the background. (this fork)
- **Prepare Shaders** reads only the game files that hold shaders. It went through about 44 GB of other files before. (this fork)
- The first start after an update is as fast as any other, if the update does not touch the code that prepares shaders. Every update made the game go through all its shaders again. Each start checks a few hundred of them. (this fork)
- A finished shader reaches the picture at once and is saved to disk afterwards. It could wait up to five seconds for a busy disk queue. ([#53](https://git.gtahub.st/skuza/vodka/pulls/53), `@Ibn_batutta`)
- When a frame needs several textures, those that can be finished right away come first, and only then does it wait for the rest. ([#220](https://git.gtahub.st/skuza/vodka/pulls/220), `@Ibn_batutta`)
- Tidying up texture memory blocks the loading threads for a shorter time. ([#39](https://git.gtahub.st/skuza/vodka/pulls/39), `@Ibn_batutta`)
- The queue that prepares textures drops finished entries, so it no longer refuses new work while it is full of old ones. ([#52](https://git.gtahub.st/skuza/vodka/pulls/52), `@Ibn_batutta`)
- Texture reads that are finished or cancelled no longer count as loading work. ([#245](https://git.gtahub.st/skuza/vodka/pulls/245), `@Ibn_batutta`)
- A thread that waits for upload memory wakes as soon as enough is free, and not up to two seconds later. ([#37](https://git.gtahub.st/skuza/vodka/pulls/37), `@Ibn_batutta`)
- Small reads that slip past a large one no longer push other loading queues back. ([#55](https://git.gtahub.st/skuza/vodka/pulls/55), `@Ibn_batutta`, adapted)
- Loading threads reuse their work buffers instead of making new ones of several megabytes. ([#72](https://git.gtahub.st/skuza/vodka/pulls/72), `@Ibn_batutta`)
- Changing an audio, vibration or controller variable no longer throws away the list that makes the next start fast. ([#204](https://git.gtahub.st/skuza/vodka/pulls/204), `@rodziggy`)

### Picture

- Headlights should leave fewer bright speckles on roads. The original corrected one road shader. This fork corrects 41 more with the same fault. A few road shaders are built differently and are not covered. (this fork)
- Busy scenes have more room for the views each draw needs. When that room ran out, objects were missing until older work finished. (this fork)
- Some shader data is now read from the copy made for its own frame. It could already belong to the next one. ([#262](https://git.gtahub.st/skuza/vodka/pulls/262), `@groster17800`)
- Some geometry data near the start of a memory block was read as zeros and is now read correctly. ([#259](https://git.gtahub.st/skuza/vodka/pulls/259), `@groster17800`)
- After a list of draw commands is split, buffers are refreshed before they are used again, so no old data shows. ([#90](https://git.gtahub.st/skuza/vodka/pulls/90), `@lixonik`, adapted, only the case after a split)
- The step that picks the lit windows of distant buildings is no longer skipped when its shader is late. This is related to the reports about window lights, but not proven to fix them. ([#189](https://git.gtahub.st/skuza/vodka/pulls/189), `@Ibn_batutta`)
- With raw reflections, two threads can no longer set up the same reflection shader at the same moment. No picture fault is known to come from this. ([#234](https://git.gtahub.st/skuza/vodka/pulls/234), `@Ibn_batutta`)

### Crashes and stability

- On some PCs the game ended on its title screen because of one missing check. That exact case is now answered and the game goes on. ([#206](https://git.gtahub.st/skuza/vodka/pulls/206), `@hombagay`)
- When Windows has no memory left for another thread, sound keeps working and the game still writes its queued saves as it closes. This covers some refused threads, not all of them. ([#127](https://git.gtahub.st/skuza/vodka/pulls/127), `@rodziggy`)
- Large game files with a damaged copy in the Windows file cache are read again from the drive, up to 16 MB instead of 4 MB. ([#138](https://git.gtahub.st/skuza/vodka/pulls/138), `@hombagay`)
- A background task that is queued just as its queue closes still runs. ([#125](https://git.gtahub.st/skuza/vodka/pulls/125), `@rodziggy`)
- An internal error in the input code no longer leaves the game's controls locked. ([#190](https://git.gtahub.st/skuza/vodka/pulls/190), `@Ibn_batutta`)

### DLSS, frame generation and Neural Rendering

- After a pause for memory, Neural Rendering returns only when its model fits too. It used to come back too early, pause again within a second, and repeat that with a hitch each time. (this fork)
- Neural Rendering accepts its file on FAT32 and exFAT drives and through short folder names. If the check fails, the log says at which step. ([#253](https://git.gtahub.st/skuza/vodka/pulls/253), `@hombagay`)
- DLSS frame generation pauses while the game is minimized and comes back reliably. Going on while minimized is the likely, but unproven, cause of [a reported crash](https://git.gtahub.st/skuza/vodka/issues/168). ([#179](https://git.gtahub.st/skuza/vodka/pulls/179), `@Ibn_batutta`)
- Frame generation frees extra copies of its input that no frame has used for a while. ([#21](https://git.gtahub.st/skuza/vodka/pulls/21), `@HabibX34`, submitted by `@adwen-007`)
- Frame generation now waits for async compute work that may still be drawing the picture. ([#280](https://git.gtahub.st/skuza/vodka/pulls/280), `@xicvz`, adapted, only this ordering)

### Controls

- Nitro can have a second key on keyboard, besides holding the horn key: **F10 → Key bindings → Nitro**, or the launcher. No key is set at first. (this fork)
- With **Keyboard and mouse** off, the button choices for cars, boats, aircraft and drones now apply on a controller. The game did not know which seat you were in. (this fork)
- With **Keyboard and mouse** off, `VehicleAutoCenter = off` is respected too. ([#223](https://git.gtahub.st/skuza/vodka/pulls/223), `@hombagay`)
- The right stick works again after the mouse was moved on the weapon wheel and similar screens. ([#188](https://git.gtahub.st/skuza/vodka/pulls/188), `@Ibn_batutta`, adapted)
- The mouse steers the weapon and radio wheel also with `NativeAim = 0`. ([#185](https://git.gtahub.st/skuza/vodka/pulls/185), `@Nikita-P`)
- On the pause map, **Space** and **Shift** act where the mouse points and no longer jump to the middle. ([#251](https://git.gtahub.st/skuza/vodka/pulls/251), `@zDiazG`)
- Switching weapons with the mouse wheel is set up only once the game's controls are ready. If that happened too early, the wheel could stay wrong for the whole session. ([#248](https://git.gtahub.st/skuza/vodka/pulls/248), `@hombagay`)
- Chinese, Japanese and Korean input methods no longer open over the game. ([#112](https://git.gtahub.st/skuza/vodka/pulls/112), `@rodziggy`)
- One unreadable line in `bindings.ini` no longer blocks every change made in F10. The line becomes a comment. ([#201](https://git.gtahub.st/skuza/vodka/pulls/201), `@rodziggy`)

### Launcher and overlay

- The launcher checks the configured CAIPIRINHA GitHub releases endpoint. Upstream VODKA packages do not contain the CAIPIRINHA launcher branding. (this fork)
- The estimate of video memory learns from your last run, if that run used more than expected. It never goes down because of it. (this fork)
- If your last run with the same settings ran short of memory, the launcher shows a tight fit. (this fork)
- With **Ultrawide** on and **Resolution** on **Auto**, the estimate uses the size set in `uw-options.ini` and not the whole display. (this fork)
- Words such as `yes`, `no`, `true` and `false` now mean the same in all the shared on/off environment variables. (this fork)
- The launcher and the performance overlay show the fork's version. (this fork)
- The performance panel (**F9**) can also sit at the top center or bottom center. ([#283](https://git.gtahub.st/skuza/vodka/pulls/283), `@xicvz`, adapted)
- Its position and the overlay opacity can be set in the launcher under **Settings → Display → Overlays**. ([#181](https://git.gtahub.st/skuza/vodka/pulls/181), `@Nikita-P`)
- A frame rate limit of 25 FPS is offered in F10 and the launcher. ([#162](https://git.gtahub.st/skuza/vodka/pulls/162), `@hombagay`)
- The first processor figure after you reopen the full panel is correct, and the busiest thread is no longer mixed up with an older one. ([#193](https://git.gtahub.st/skuza/vodka/pulls/193), `@Ibn_batutta`, adapted)
- The launcher and F10 now say that async compute only works with 5 rendering threads. On most PCs more are used, so the switch did nothing. ([#116](https://git.gtahub.st/skuza/vodka/pulls/116), `@rodziggy`, adapted), ([#167](https://git.gtahub.st/skuza/vodka/pulls/167), `@Ibn_batutta`)
- If the launcher's page cannot start, it tries once more with a separate browser profile. ([#241](https://git.gtahub.st/skuza/vodka/pulls/241), `@hombagay`)
- The error box at startup opens in front of other windows. ([#230](https://git.gtahub.st/skuza/vodka/pulls/230), `@hombagay`)
- `vodka-continued.exe` has the VODKA icon. ([#256](https://git.gtahub.st/skuza/vodka/pulls/256), `@hombagay`)
- 28 error messages were translated to Simplified Chinese, and about a dozen others to all launcher languages. ([#257](https://git.gtahub.st/skuza/vodka/pulls/257), `@hombagay`), ([#203](https://git.gtahub.st/skuza/vodka/pulls/203), `@rodziggy`, adapted)
- On Linux laptops, the launcher waits long enough for a sleeping NVIDIA card to answer. ([#237](https://git.gtahub.st/skuza/vodka/pulls/237), `@imbusy`)

### For troubleshooting

These changes explain a problem better. They do not repair it.

- System checks and crash cards mention processor and memory errors that Windows has logged. Only their number is read. ([#240](https://git.gtahub.st/skuza/vodka/pulls/240), `@hombagay`)
- Crash cards now name heap corruption and a full thread stack. ([#202](https://git.gtahub.st/skuza/vodka/pulls/202), `@rodziggy`, adapted)
- Faults inside Windows' own D3D12 file get a card of their own, without advice that does not apply. ([#207](https://git.gtahub.st/skuza/vodka/pulls/207), `@hombagay`, adapted)
- If a native mod was involved in a crash, the card names mods as a possible cause and says how to test without them. ([#211](https://git.gtahub.st/skuza/vodka/pulls/211), `@hombagay`)
- If the game ended because the graphics card did not answer for 20 seconds or more, the card says so. ([#169](https://git.gtahub.st/skuza/vodka/pulls/169), `@Ibn_batutta`)
- Any damaged `.rpf` file is recognised, not only `packs.rpf`. ([#212](https://git.gtahub.st/skuza/vodka/pulls/212), `@hombagay`, adapted)
- If Windows lost the drive while playing, the launcher says that and no longer blames the game files. ([#229](https://git.gtahub.st/skuza/vodka/pulls/229), `@hombagay`)
- `LARP_COMPUTE_RUN` can now be tried on NVIDIA cards under Windows against graphics card hangs. It is off unless you set it, and not proven to help. ([#249](https://git.gtahub.st/skuza/vodka/pulls/249), `@hombagay`)
- The warning about slow shader building names the driver calls that are running. ([#243](https://git.gtahub.st/skuza/vodka/pulls/243), `@hombagay`)
- The log says when `LARP_DEFER_LISTS` has switched deferred lists off. ([#143](https://git.gtahub.st/skuza/vodka/pulls/143), `@hombagay`)
- Graphics card crash reports also name the work before the point where the card stopped. ([#141](https://git.gtahub.st/skuza/vodka/pulls/141), `@hombagay`)
- Reports about waiting for the graphics card leave room for the work that matters. ([#210](https://git.gtahub.st/skuza/vodka/pulls/210), `@Ibn_batutta`)
- The log shows both limits for shader building while you play. ([#213](https://git.gtahub.st/skuza/vodka/pulls/213), `@Ibn_batutta`, adapted)
- `LARP_LOG_HITCH_DETAIL` accepts more ways to say "on", and the log says at the start whether it is on. ([#208](https://git.gtahub.st/skuza/vodka/pulls/208), `@Ibn_batutta`, adapted)
- Detailed hitch reports split the time spent on streamed textures into five steps. ([#221](https://git.gtahub.st/skuza/vodka/pulls/221), `@hombagay`, adapted)
- Hitch reports give three different waits their own names. ([#43](https://git.gtahub.st/skuza/vodka/pulls/43), `@Ibn_batutta`)
- The optional trace of submissions no longer subtracts work that was done earlier on another thread. ([#42](https://git.gtahub.st/skuza/vodka/pulls/42), `@Ibn_batutta`)

### Developers and packaging

- Release programs no longer contain the folder names of the PC that built them, and the release script refuses a package that does. (this fork)
- The package holds the licence texts of libopus and libdeflate. (this fork)
- The project lives on GTA Hub. A workflow for GitHub Actions can build and publish releases by hand. It skips four tests that need a graphics card and leaves the comparison of shader bytes to packaging. (this fork)
- Source files keep fixed line endings, so builds from different PCs can use the same shader cache. (this fork)
- The shader table and its tests match this fork's road fix. (this fork)
- Code, launcher styles and shader sources that nothing used are gone. (this fork)
- The code graph used for development covers fewer folders. (this fork)
- Dead GitHub links in the documents lead to the copies on GTA Hub. ([#216](https://git.gtahub.st/skuza/vodka/pulls/216), `@rodziggy`, adapted)
- The Linux link in the issue form works again. ([#114](https://git.gtahub.st/skuza/vodka/pulls/114), `@rodziggy`, adapted, only this link)
- PS5 Pro can be chosen in bug reports. ([#219](https://git.gtahub.st/skuza/vodka/pulls/219), `@Ibn_batutta`)
- The run record accepts the same upscaler and colour filter values as the game. ([#215](https://git.gtahub.st/skuza/vodka/pulls/215), `@rodziggy`)
- In input scripts, a new press of a button is no longer ended by the release of an earlier one. ([#115](https://git.gtahub.st/skuza/vodka/pulls/115), `@rodziggy`)
- The list of regression tests points to the right file again. ([#117](https://git.gtahub.st/skuza/vodka/pulls/117), `@rodziggy`)

## Good to know

Watch for these while you play:

- **The first start can take longer.** Coming from the original or from an early version of this fork, the list of prepared shaders is made again, and coming from the original the changed road shaders too. Keep your shader cache.
- **Objects may appear a moment late.** That is the price of shorter freezes. An object that stays missing is worth a report.
- **One wait has no limit.** The first time the shader for distant window lights is built, the game waits until it is ready.
- **Flickering, wrong colours or textures that load again** can point to the memory changes. Sharing can be switched off, see below.
- **Neural Rendering may stay paused for longer** when video memory is short.
- **Only DLSS frame generation pauses while minimized.** FSR and XeSS are unchanged.
- **A drifting right stick** that rests past about 25% keeps the mouse off the weapon wheel and similar screens.
- **Playing with a controller only, and Reflex 2 Frame Warp on:** it now uses its gentler profile in vehicles, because the seat is known. Frame Warp is off by default.
- **After saving keys in F10**, look for a new comment in `bindings.ini`. It marks a line that could not be read.
- **The title screen fix leaves no line in the log** when it steps in.

What you can switch off or on:

| Setting | Effect |
| --- | --- |
| `LARP_ALIAS_SHARE=0` | Render targets no longer share video memory. Uses more of it. |
| `LARP_TRIM_EMPTY_PAGES=0` | Empty game memory stays in RAM even when RAM is short. |
| `LARP_KIND_LOOKUP_GUARD=0` | Turns off the title screen fix. |
| `LARP_COMPUTE_RUN=8` | Adds a wait after every 8 compute steps, or any number you choose. NVIDIA under Windows. May cost speed. Remove it to turn it off. |
| `LARP_LOG_HITCH_DETAIL=1` | More detail about long frames in the log. |
| `LARP_LOG_THREAD_CPU=1` | Logs the busiest threads while the full performance panel is open. |
| **Neural Rendering**, **Frame generation**, **Async compute** | Can be turned off in the launcher's settings. |

The names in capitals are environment variables. Close the launcher, set the variable and start the launcher from the same PowerShell window:

```powershell
$env:LARP_ALIAS_SHARE = '0'
.\vodka-continued-launcher.exe
```

The other changes have no switch. To go back, restore the copy of your folder.

This fork's builds do not use the performance profile that the original's builds use, so they may run slightly slower.

## Install the upstream runtime

The steps below install the upstream runtime files. To use CAIPIRINHA's launcher name, icon and palette, build the launcher from this checkout after installing the runtime.

You need a working VODKA folder. If you have none, follow the [quick start in the guide](https://git.gtahub.st/ClemEsBot1/vodka-continued/src/branch/main/docs/vodka-guide.md#quick-start) with the files from this fork.

1. Close the game and the launcher.
2. Copy your CAIPIRINHA folder, your saves and your launcher settings to a safe place. **Settings → Launcher → Folders** shows where your saves are. The launcher settings are in `launcher-config.json`, in `%APPDATA%\app.skuza.vodka` or beside the launcher.
3. Download `VIdra-win64.zip` and `SHA256SUMS.txt` from the [releases page](https://github.com/luisgabriel-eng/VIdra/releases). Compare the checksum with `Get-FileHash -Algorithm SHA256 .\VIdra-win64.zip`.
4. Extract the ZIP over your CAIPIRINHA folder and replace the files. Your runtimes and mods stay in place.
5. Start `vodka-continued-launcher.exe` from that folder. It should show **v1.0.6**.
6. Delete `vodka.exe` and `vodka-launcher.exe` if they are still in the folder. They are the old programs under their old names. Point your own shortcuts, and anything that watches for `vodka.exe`, to the new names. If you raised the driver's shader heap or chose the graphics card for `vodka.exe`, **System → Health** offers it again for the new name.

**Coming from the original or from an earlier version of this fork, install this one by hand once.** The project's address has changed, and the older launchers only look at the old one. They do not show this update.

From 1.0.0 on, the launcher tells you about later versions and installs them when you choose **Update**. It checks the download against the published checksum and backs up your saves first. **Other versions**, in the menu of the version number, goes back to an older release, 1.0.0 at the earliest. Go back further by hand, with the files from the releases page.

Installing a release of the original by hand replaces this fork's changes.

### Linux (experimental)

Nobody has played this build on Linux yet. The launcher was tested on Ubuntu 22.04 without the game. Reports are welcome.

Download `vodka-continued-linux-x86_64.tar.gz` and `SHA256SUMS.txt` from the [releases page](https://github.com/luisgabriel-eng/VIdra/releases), extract it into a new folder and start `vodka-continued-launcher`. You need Proton with [umu-launcher](https://github.com/Open-Wine-Components/umu-launcher), or Wine with vkd3d-proton. The [Linux guide](linux/README.md) has every step. Updates on Linux are installed by hand.

## Report a problem

Use [this fork's issues page](https://github.com/luisgabriel-eng/VIdra/issues), not the original project's tracker. Say what you did, which graphics card and driver you have, and add `launcher.log`. Check the log for personal details first.

## Requirements

- Windows 10 or 11 (64-bit) and a processor with AVX2. For Linux, see [above](#linux-experimental).
- An NVIDIA RTX card with 8 GB of video memory or more. AMD Radeon RX 6000 and newer, and Linux, are experimental.
- Your own copy of the Xbox Series title. No game files are included.

Everything else, such as settings, HDR, mods, ultrawide, controls, Linux and troubleshooting, is in the [original VODKA guide](https://git.gtahub.st/ClemEsBot1/vodka-continued/src/branch/main/docs/vodka-guide.md).

## Build from source

You need Rust through rustup, Visual Studio Build Tools with the C++ workload and Windows SDK, the DirectX Shader Compiler, Node.js 24 and pnpm 11. NSIS is needed only for the installer.

Run `VIdra-Manager.bat` from the checkout to open the project builder. Choose **3** for a normal local build: it compiles the launcher and runtime and prepares `dist\VIdra-win64.zip` plus `dist\SHA256SUMS.txt` at the current version. You do **not** need option 4 after option 3.

Choose **5** to build a test package in a new, separate `vidra-test-...` directory. This preserves an existing `dist` installation, including its D3D12 runtime and personal files. The manager prints the package path when it finishes. This is a test build, not an automatically published release.

Choose **4** only when preparing a new release. It asks for the next version and release notes, updates the version manifests, lockfiles, README example and changelog, then builds a package. It does not commit or publish anything. Review and commit those version changes, then run **3** again so the final package contains the build ID for that commit. To publish, push the commit and manually run the **Release** workflow from GitHub Actions with **Publish the release** enabled.

If pnpm is unavailable but `launcher\dist` already exists, the launcher and combined build reuse that compiled frontend. Install Node.js and pnpm to rebuild frontend source changes.

```powershell
.\scripts\check.ps1            # Run the checks
.\scripts\build-release.ps1    # Build the package into dist\
```

Details are in the [guide](https://git.gtahub.st/ClemEsBot1/vodka-continued/src/branch/main/docs/vodka-guide.md#build-from-source).

## Project and license

CAIPIRINHA is an open-source continuation of the original VODKA project by skuza. Its technical lineage is VODKA → VODKA Continued → LARP, with CAIPIRINHA adding launcher branding, overlay styling, benchmark diagnostics and experimental runtime work on top of that base. CAIPIRINHA is not an official VODKA release, and the original project does not support this customization. LARP and VODKA Continued retain their own upstream authorship and license notices.

The licence is **GPL-3.0-or-later**, as for the original. See [LICENSE](https://git.gtahub.st/ClemEsBot1/vodka-continued/src/branch/main/LICENSE). The licence texts of bundled libraries are in the `licenses` folder of the package.

No game files are included. Some shaders in [`shaders/replace`](https://git.gtahub.st/ClemEsBot1/vodka-continued/src/branch/main/shaders/replace) are adapted from translations of the title's own shaders.

## Credits

Thanks to skuza and to everyone whose work VODKA is built on. They are named in the [credits of the original](https://git.gtahub.st/ClemEsBot1/vodka-continued/src/branch/main/docs/vodka-guide.md#license-and-credits).

Thanks to the authors of the pull requests used here: `@Ibn_batutta`, `@hombagay`, `@rodziggy`, `@groster17800`, `@Nikita-P`, `@xicvz`, `@adwen-007`, `@corych`, `@HabibX34`, `@imbusy`, `@lixonik`, `@zDiazG`.
