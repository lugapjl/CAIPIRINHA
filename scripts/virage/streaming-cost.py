"""Correlate a selected VIrage pass with cumulative runtime samples in a ZIP."""
import argparse
import csv
import io
import json
import re
import statistics
import zipfile
from pathlib import Path, PurePosixPath


def analyze(frames, log, number):
    stamps = []
    for row in csv.DictReader(frames):
        if row["pass"] == str(number):
            ns = int(row["qpc_ticks"]) * 1_000_000_000 // int(row["qpc_hz"])
            stamps.append((ns, float(row["frametime_ms"] or 0)))
    if not stamps or any(a[0] > b[0] for a, b in zip(stamps, stamps[1:])):
        raise ValueError("Pass missing or timestamps out of order")
    samples = []
    # Both samples share the same QPC stamp. Older builds do not have
    # the copy counters. Never substitute zero for missing measurements.
    graphics = {}
    copy_keys = ("copy_races", "copy_recheck_hits", "copy_discards")
    for line in log:
        if "benchmark: runtime sample" in line and "copy_races=" in line:
            fields = {k: int(v) for k, v in re.findall(r"(\w+)=(\d+)", line)}
            if all(k in fields for k in copy_keys):
                graphics[fields["qpc_ns"]] = {k: fields[k] for k in copy_keys}
        if "benchmark: streaming sample" in line:
            fields = {k: int(v) for k, v in re.findall(r"(\w+)=(\d+)", line)}
            if stamps[0][0] <= fields["qpc_ns"] <= stamps[-1][0]:
                samples.append(fields)
    if len(samples) < 2:
        raise ValueError("Need at least two streaming samples inside the pass")
    for sample in samples:
        sample.update(graphics.get(sample["qpc_ns"], {}))
    common = set.intersection(*(set(s) for s in samples))
    slow, normal = [], []
    index = 0
    worst = (0, None)
    for a, b in zip(samples, samples[1:]):
        duration = b["qpc_ns"] - a["qpc_ns"]
        if duration <= 0 or any(b[k] < a[k] for k in common):
            raise ValueError("Counter reset or non-monotonic sample")
        peak = 0
        while index < len(stamps) and stamps[index][0] <= b["qpc_ns"]:
            t, ms = stamps[index]
            if t > a["qpc_ns"]:
                peak = max(peak, ms)
            index += 1
        if peak:
            rate = (b["inflate_ns"] - a["inflate_ns"]) / duration
            (slow if peak > 75 else normal).append(rate)
            if peak > worst[0]:
                worst = (peak, rate)
    result = {k: samples[-1][k] - samples[0][k] for k in sorted(common)}
    result["sample_span_ns"] = result.pop("qpc_ns")
    for label, data in [("over75", slow), ("other", normal)]:
        result[label + "_windows"] = len(data)
        result[label + "_median_worker_s_per_s"] = statistics.median(data) if data else None
    result["max_ms_in_windows"], result["max_window_worker_s_per_s"] = worst
    if result["inflate_ns"] and "inflate_output_bytes" in result:
        result["decoded_MiB_per_worker_s"] = result["inflate_output_bytes"] * 1e9 / (2**20 * result["inflate_ns"])
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--pass-number", type=int, required=True)
    parser.add_argument("archives", nargs="+", type=Path)
    args = parser.parse_args()
    for path in args.archives:
        with zipfile.ZipFile(path) as archive:
            names = archive.namelist()
            logs = [PurePosixPath(n) for n in names if PurePosixPath(n).name == "victory.log"]
            if not logs:
                parser.error(f"{path.name} contains no victory.log")
            for log in logs:
                matches = [p / "frames.csv" for p in log.parents if str(p / "frames.csv") in names]
                if not matches:
                    parser.error(f"No frames.csv for {log}")
                with archive.open(str(matches[0])) as frames, archive.open(str(log)) as lines:
                    data = analyze(io.TextIOWrapper(frames, encoding="utf-8-sig"),
                                   io.TextIOWrapper(lines, encoding="utf-8", errors="replace"),
                                   args.pass_number)
                manifest = str(matches[0].with_name("run.json"))
                if manifest in names:
                    run = json.loads(archive.read(manifest))
                    data["executable_sha256"] = run.get("build", {}).get("executable_sha256")
                print(json.dumps(dict(archive=path.name, log=str(log), pass_number=args.pass_number, **data), indent=2))


if __name__ == "__main__":
    main()
