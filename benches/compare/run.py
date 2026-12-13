#!/usr/bin/env python3
"""Run each benchmark in Aether, Python, Node and Rust; print median wall time.

Usage: python3 benches/compare/run.py [--runs N] [bench ...]

Every language must print the same checksum line, or the run is flagged.
Build Aether first: cargo build --release. Rust programs are compiled with
`rustc -O` into target/compare/ before timing.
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

BUILD_DIR = ROOT / "target" / "compare"

# language -> (file extension, command prefix, compiler or None)
# A compiled language has an empty prefix: its binary is the whole command.
LANGS = {
    "aether": ("ae", [str(ROOT / "target" / "release" / "aether")], None),
    "python": ("py", ["python3"], None),
    "node": ("js", ["node"], None),
    "rust": ("rs", [], "rustc"),
}


def available(cmd, compiler):
    """Return True if the executable (or compiler) for a language exists."""
    exe = compiler or cmd[0]
    return Path(exe).exists() or shutil.which(exe) is not None


def compile_rust(path):
    """Compile `path` with optimisations; return the binary path (not timed)."""
    BUILD_DIR.mkdir(parents=True, exist_ok=True)
    out = BUILD_DIR / path.stem
    proc = subprocess.run(
        ["rustc", "-O", "--edition", "2021", "-o", str(out), str(path)],
        capture_output=True,
        text=True,
    )
    if proc.returncode != 0:
        raise RuntimeError(f"{path.name}: {proc.stderr.strip()}")
    return out


def run_once(argv):
    """Run one program; return (seconds, stripped stdout)."""
    start = time.perf_counter()
    proc = subprocess.run(argv, capture_output=True, text=True)
    elapsed = time.perf_counter() - start
    if proc.returncode != 0:
        raise RuntimeError(f"{argv[-1]}: {proc.stderr.strip()}")
    return elapsed, proc.stdout.strip()


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--runs", type=int, default=5)
    ap.add_argument("benches", nargs="*", default=BENCHES)
    args = ap.parse_args()

    langs = {n: v for n, v in LANGS.items() if available(v[1], v[2])}
    for name in LANGS.keys() - langs.keys():
        print(f"skipping {name}: not found", file=sys.stderr)
    if "aether" not in langs:
        sys.exit("release binary missing: run `cargo build --release`")

    print(f"{'bench':<8}{'lang':<9}{'median s':>10}{'min s':>9}{'vs aether':>11}  check")
    for bench in args.benches:
        medians, outputs = {}, {}
        rows = []
        for lang, (ext, cmd, compiler) in langs.items():
            path = HERE / f"{bench}.{ext}"
            argv = [str(compile_rust(path))] if compiler else cmd + [str(path)]
            times = []
            for _ in range(args.runs):
                t, out = run_once(argv)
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
