import { invoke } from '@tauri-apps/api/core'
import type { Config } from '../types'

export interface BenchmarkSummary {
  fps_mean: number
  frametime_p95_ms: number
  frametime_p99_ms: number
}

export interface BenchmarkResourceSummary {
  captureSystemCpuPct?: number | null
  captureGameCpuPct?: number | null
  captureRamMinBytes?: number | null
  recordingEffective?: number | null
  transientTableMode?: string | null
  descriptorGroupRead?: boolean | null
  descriptorTableSlots?: number | null
  descriptorEligibleSlots?: number | null
  descriptorGroupSizes?: number[] | null
  descriptorRetriedGroups?: number | null
  descriptorRetriedSlots?: number | null
  descriptorStripeChecks?: number | null
  earlyTail?: boolean | null
  earlyTailOpportunities?: number | null
  earlyTailGrants?: number | null
  runtimeSamples?: number | null
  queueBusyAvgPct?: number | null
  smallBatchEnabled?: boolean | null
  translatorTarget?: number | null
  translatorsStarted?: number | null
  adaptiveSteal?: boolean | null
  adaptiveClaims?: number | null
  longFirst?: boolean | null
  longListPicks?: number | null
  tableMask?: boolean | null
  queueScheduler?: boolean | null
  queueCombined?: number | null
  tableSlotsSkipped?: number | null
  adaptivePool?: boolean | null
  adaptiveSamples?: number | null
  adaptiveRetiredBytes?: number | null
  storageReuse?: boolean | null
  storageReadBytes?: number | null
  storageReusedBuffers?: number | null
  storageFailed?: number | null
  inflateNs?: number | null
  unpackNs?: number | null
  pageFaults?: number | null
  poolHitsBytes?: number | null
  poolMissesBytes?: number | null
  tracedHitches?: number | null
  criticalLimitMb?: number | null
  limitedSamples?: number | null
  limitRejections?: number | null
  workingSetPeakBytes?: number | null
  samples: number
  systemCpuAvgPct: number | null
  systemCpuPeakPct: number | null
  gameCpuAvgPct: number | null
  gameCpuPeakPct: number | null
  systemRamPeakBytes: number | null
  systemRamTotalBytes: number | null
  processTreeRamPeakBytes: number | null
  vramPeakBytes: number | null
  vramBudgetBytes: number | null
  sharedGpuPeakBytes: number | null
  sharedGpuBudgetBytes: number | null
  processReadBytes: number | null
  processWriteBytes: number | null
}

export interface BenchmarkHostSnapshot {
  os: string
  processor: string | null
  logicalProcessors: number
  gpu: string | null
  gpuDriver: string | null
  gpuVramBytes: number | null
}

export interface BenchmarkVariant {
  resolution: string
  profile: string
  upscaler: string
  upscalerMode: string
  textureDetail: string
}

/** One VIrage run as the launcher keeps it. Dates and durations are in seconds. */
export interface BenchmarkRun {
  id: string
  batch: string
  variant: number
  repeat: number
  warmup: boolean
  warmed: boolean
  started: number
  duration: number | null
  track: string
  status: string
  message: string | null
  settings: Record<string, string>
  vodka: string
  virage: string
  adapter: string | null
  host?: BenchmarkHostSnapshot | null
  resources?: BenchmarkResourceSummary | null
  trackHash: string | null
  summary: BenchmarkSummary | null
  passes: { name: string; summary: BenchmarkSummary | null }[]
}

export interface BenchmarkOverview {
  active: boolean
  cacheReady: boolean
  virageInstalled: boolean
  downloading: boolean
  virageVersion: string | null
  runs: BenchmarkRun[]
}

export interface BenchmarkRequest {
  compareExperiments: boolean
  tableMask: boolean
  queueScheduler: boolean
  translators: number
  adaptiveSteal: boolean
  longFirst: boolean
  adaptivePool: boolean
  storageReuse: boolean
  smallBatch: boolean
  lowMemory: boolean
  traceCpu: boolean
  track: string
  repeats: number
  warmup: boolean
  uncapped: boolean
  variants: BenchmarkVariant[]
}

export const benchmarkHistory = (cacheDir: string) => invoke<BenchmarkOverview>('benchmark_history', { cacheDir })
export const openBenchmarkRun = (id: string) => invoke<void>('open_benchmark_run', { id })
export const deleteBenchmarkRun = (id: string) => invoke<void>('delete_benchmark_run', { id })
export const startBenchmark = (config: Config, request: BenchmarkRequest) =>
  invoke<void>('start_benchmark', { config, request })
export const stopBenchmark = () => invoke<void>('stop_benchmark')
export const saveBenchmarkReport = (png: number[]) => invoke<boolean>('save_benchmark_report', { png })
