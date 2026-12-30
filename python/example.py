#!/usr/bin/env python3
"""Synthesize a WAV with the Python bindings.

    cargo build --release
    python3 python/example.py si_LK-dilu-medium.onnx si_LK-dilu-medium.onnx.json "ආයුබෝවන්" hello.wav
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from kdspeak import Kdspeak


def main() -> None:
    if len(sys.argv) != 5:
        raise SystemExit("usage: example.py MODEL CONFIG TEXT OUT.wav")
    model, config, text, out = sys.argv[1:]
    with Kdspeak(model, config) as tts:
        tts.set_speed(1.0)
        Path(out).write_bytes(tts.synthesize_wav(text))


if __name__ == "__main__":
    main()
