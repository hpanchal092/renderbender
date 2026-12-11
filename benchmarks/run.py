#!/usr/bin/env python3
"""Times the scan example scenes and writes the results to csv files.

  threads  bvh on with 1, 2, 4 and 8 threads       -> thread_scaling.csv
  combos   multithreading on/off x bvh on/off      -> bvh_vs_threads.csv

"""

import argparse
import csv
import os
import re
import shutil
import statistics
import subprocess
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SCENES = ["drill", "bunny", "dragon"]
THREADS = [1, 2, 4, 8]

FIELDS = [
    "scene", "multithreading", "threads", "bvh", "resolution", "runs",
    "mean_s", "median_s", "min_s", "max_s", "stdev_s", "speedup",
]  # fmt: skip


def build(scene, mt, bvh, bin_dir):
    features = [f for f, on in (("multithreading", mt), ("no-bvh", not bvh)) if on]
    out = bin_dir / "-".join([scene, *features])
    if not out.exists():
        cmd = ["cargo", "build", "-q", "--release", "--example", scene]
        subprocess.run([*cmd, "--features", ",".join(features)], cwd=ROOT, check=True)
        # the next build with other features overwrites this one
        target = Path(os.environ.get("CARGO_TARGET_DIR", "target"))
        shutil.copy(ROOT / target / "release" / "examples" / scene, out)
    return out


def measure(scene, mt, bvh, args, bin_dir, threads=None):
    exe = build(scene, mt, bvh, bin_dir)
    runs = args.runs if bvh else args.no_bvh_runs
    warmup = 1 if bvh else 0

    env = dict(os.environ)
    env.pop("RAYON_NUM_THREADS", None)
    if threads:
        env["RAYON_NUM_THREADS"] = str(threads)

    cmd = [exe, "--size", args.size, "--repeat", str(runs + warmup)]
    out = subprocess.run(
        cmd, cwd=ROOT, env=env, stdout=subprocess.PIPE, text=True, check=True
    ).stdout

    workers = int(re.search(r"\((\d+) workers\)", out)[1])
    times = [float(t) for t in re.findall(r"Render \d+/\d+: ([\d.]+) s", out)][warmup:]
    assert len(times) == runs, out
    assert f"BVH {'on' if bvh else 'off'}" in out, out
    assert threads is None or workers == threads, out

    return {
        "scene": scene,
        "multithreading": "on" if mt else "off",
        "threads": workers,
        "bvh": "on" if bvh else "off",
        "resolution": args.size,
        "runs": runs,
        "mean_s": statistics.mean(times),
        "median_s": statistics.median(times),
        "min_s": min(times),
        "max_s": max(times),
        "stdev_s": statistics.stdev(times) if runs > 1 else 0.0,
    }


def show(row):
    print(
        f"{row['scene']:<8} mt {row['multithreading']:<4}"
        f"{row['threads']:>3} threads   bvh {row['bvh']:<4}"
        f"{row['mean_s']:>9.4f} s  +- {row['stdev_s']:.4f}"
        f"{row['speedup']:>10.2f}x",
        flush=True,
    )


# the first config of each scene is the one speedups are relative to
def benchmark(name, scenes, configs, args, bin_dir):
    path = args.out / name
    with open(path, "w", newline="") as f:
        writer = csv.DictWriter(f, FIELDS, lineterminator="\n")
        writer.writeheader()
        for scene in scenes:
            base = None
            for mt, bvh, threads in configs:
                row = measure(scene, mt, bvh, args, bin_dir, threads)
                base = base or row["mean_s"]
                # tiny images can round to 0.000 s
                row["speedup"] = base / row["mean_s"] if row["mean_s"] else float("nan")
                show(row)
                writer.writerow(
                    {k: f"{v:.4f}" if isinstance(v, float) else v for k, v in row.items()}
                )
                f.flush()
    print(f"wrote {path}\n")


def positive(value):
    n = int(value)
    if n < 1:
        raise argparse.ArgumentTypeError("must be at least 1")
    return n


def main():
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument(
        "which", nargs="?", choices=["threads", "combos", "all"], default="all"
    )
    parser.add_argument(
        "--scenes", nargs="+", choices=SCENES, default=SCENES, help="for threads"
    )
    parser.add_argument(
        "--combo-scenes", nargs="+", choices=SCENES, default=["drill"],
        help="for combos, anything but the drill takes very long with the bvh off",
    )  # fmt: skip
    parser.add_argument("--size", default="1280x800")
    parser.add_argument("--runs", type=positive, default=10, help="with the bvh on")
    parser.add_argument("--no-bvh-runs", type=positive, default=3)
    parser.add_argument("--out", type=Path, default=ROOT / "benchmarks")
    args = parser.parse_args()
    args.out.mkdir(parents=True, exist_ok=True)

    with tempfile.TemporaryDirectory() as tmp:
        bin_dir = Path(tmp)
        if args.which in ("threads", "all"):
            configs = [(True, True, n) for n in THREADS]
            benchmark("thread_scaling.csv", args.scenes, configs, args, bin_dir)
        if args.which in ("combos", "all"):
            configs = [(mt, bvh, None) for bvh in (False, True) for mt in (False, True)]
            benchmark("bvh_vs_threads.csv", args.combo_scenes, configs, args, bin_dir)


if __name__ == "__main__":
    main()
