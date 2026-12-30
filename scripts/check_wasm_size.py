#!/usr/bin/env python3
"""Fail if a committed WebAssembly build grows past the documented budget."""

from pathlib import Path

BUDGET = 5_000_000  # 5 MB each, as documented in the README
ROOT = Path(__file__).resolve().parents[1]
BUILDS = ("relaxed", "simd", "basic")


def main() -> None:
    failed = False
    for name in BUILDS:
        path = ROOT / "web" / name / "kdspeak_bg.wasm"
        size = path.stat().st_size
        print(f"{path.relative_to(ROOT)}: {size} bytes")
        if size > BUDGET:
            print(f"  exceeds the {BUDGET} byte budget")
            failed = True
    if failed:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
