#!/usr/bin/env python3
"""Run each benchmark in Aether, Python and Node; print median wall time.

Usage: python3 benches/compare/run.py [--runs N] [bench ...]

Every language must print the same checksum line, or the run is flagged.
Build Aether first: cargo build --release
"""
import argparse
import shutil
import statistics
import subprocess
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
BENCHES = ["fib", "loop", "dict", "string"]

# language -> (file extension, command prefix)
LANGS = {
    "aether": ("ae", [str(ROOT / "target" / "release" / "aether")]),
    "python": ("py", ["python3"]),
    "node": ("js", ["node"]),
}


def available(cmd):
    """Return True if the executable behind `cmd` exists."""
    return Path(cmd[0]).exists() or shutil.which(cmd[0]) is not None


def run_once(cmd, path):
    """Run one program; return (seconds, stripped stdout)."""
    start = time.perf_counter()
    proc = subprocess.run(cmd + [str(path)], capture_output=True, text=True)
    elapsed = time.perf_counter() - start
    if proc.returncode != 0:
        raise RuntimeError(f"{path.name}: {proc.stderr.strip()}")
    return elapsed, proc.stdout.strip()


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--runs", type=int, default=5)
    ap.add_argument("benches", nargs="*", default=BENCHES)
    args = ap.parse_args()

    langs = {n: v for n, v in LANGS.items() if available(v[1])}
    for name in LANGS.keys() - langs.keys():
        print(f"skipping {name}: not found", file=sys.stderr)
    if "aether" not in langs:
        sys.exit("release binary missing: run `cargo build --release`")

    print(f"{'bench':<8}{'lang':<9}{'median s':>10}{'min s':>9}{'vs aether':>11}  check")
    for bench in args.benches:
        medians, outputs = {}, {}
        rows = []
        for lang, (ext, cmd) in langs.items():
            path = HERE / f"{bench}.{ext}"
            times = []
            for _ in range(args.runs):
                t, out = run_once(cmd, path)
                times.append(t)
            medians[lang], outputs[lang] = statistics.median(times), out
            rows.append((lang, min(times)))
        same = len(set(outputs.values())) == 1
        for lang, best in rows:
            ratio = medians[lang] / medians["aether"]
            check = "ok" if same else f"MISMATCH {outputs[lang]!r}"
            print(f"{bench:<8}{lang:<9}{medians[lang]:>10.3f}{best:>9.3f}{ratio:>10.2f}x  {check}")
        print()


if __name__ == "__main__":
    main()
