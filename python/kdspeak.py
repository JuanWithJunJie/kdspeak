"""ctypes wrapper around the KDSpeak C ABI.

Build the shared library first:

    cargo build --release

Then, from the repository root:

    python3 python/example.py voice.onnx voice.onnx.json "ආයුබෝවන්" hello.wav

The caller supplies the model paths. Synthesis stays on this machine.
"""

from __future__ import annotations

import ctypes
import os
import sys
from pathlib import Path


def _library_path() -> Path:
    env = os.environ.get("KDSPEAK_LIB")
    if env:
        return Path(env)
    root = Path(__file__).resolve().parents[1]
    names = {
        "darwin": "libkdspeak.dylib",
        "win32": "kdspeak.dll",
    }
    name = names.get(sys.platform, "libkdspeak.so")
    for folder in (root / "target" / "release", root / "target" / "debug"):
        candidate = folder / name
        if candidate.exists():
            return candidate
    raise FileNotFoundError(
        "libkdspeak not found; run cargo build --release or set KDSPEAK_LIB"
    )


class Kdspeak:
    def __init__(self, model_path: str, config_path: str):
        self._lib = ctypes.CDLL(str(_library_path()))
        self._lib.kdspeak_new.restype = ctypes.c_void_p
        self._lib.kdspeak_new.argtypes = [
            ctypes.POINTER(ctypes.c_uint8),
            ctypes.c_size_t,
            ctypes.c_char_p,
        ]
        self._lib.kdspeak_free.argtypes = [ctypes.c_void_p]
        self._lib.kdspeak_set_speed.argtypes = [ctypes.c_void_p, ctypes.c_float]
        self._lib.kdspeak_set_volume.argtypes = [ctypes.c_void_p, ctypes.c_float]
        self._lib.kdspeak_set_pitch.argtypes = [ctypes.c_void_p, ctypes.c_float]
        self._lib.kdspeak_add_word.argtypes = [
            ctypes.c_void_p,
            ctypes.c_char_p,
            ctypes.c_char_p,
        ]
        self._lib.kdspeak_add_word.restype = ctypes.c_int
        self._lib.kdspeak_synthesize.argtypes = [
            ctypes.c_void_p,
            ctypes.c_char_p,
            ctypes.POINTER(ctypes.POINTER(ctypes.c_uint8)),
            ctypes.POINTER(ctypes.c_size_t),
        ]
        self._lib.kdspeak_synthesize.restype = ctypes.c_int
        self._lib.kdspeak_free_bytes.argtypes = [
            ctypes.POINTER(ctypes.c_uint8),
            ctypes.c_size_t,
        ]
        self._lib.kdspeak_last_error.argtypes = [ctypes.c_void_p]
        self._lib.kdspeak_last_error.restype = ctypes.c_char_p
        self._lib.kdspeak_sample_rate.argtypes = [ctypes.c_void_p]
        self._lib.kdspeak_sample_rate.restype = ctypes.c_uint32

        model = Path(model_path).read_bytes()
        config = Path(config_path).read_text(encoding="utf-8")
        buf = (ctypes.c_uint8 * len(model)).from_buffer_copy(model)
        handle = self._lib.kdspeak_new(buf, len(model), config.encode("utf-8"))
        if not handle:
            raise RuntimeError("could not load the voice")
        self._handle = handle

    @property
    def sample_rate(self) -> int:
        return int(self._lib.kdspeak_sample_rate(self._handle))

    def set_speed(self, speed: float) -> None:
        self._lib.kdspeak_set_speed(self._handle, float(speed))

    def set_volume(self, volume: float) -> None:
        self._lib.kdspeak_set_volume(self._handle, float(volume))

    def set_pitch(self, pitch: float) -> None:
        self._lib.kdspeak_set_pitch(self._handle, float(pitch))

    def add_word(self, word: str, sinhala: str) -> None:
        rc = self._lib.kdspeak_add_word(
            self._handle, word.encode("utf-8"), sinhala.encode("utf-8")
        )
        if rc != 0:
            raise RuntimeError("could not add the word")

    def synthesize_wav(self, text: str) -> bytes:
        wav = ctypes.POINTER(ctypes.c_uint8)()
        wav_len = ctypes.c_size_t()
        rc = self._lib.kdspeak_synthesize(
            self._handle, text.encode("utf-8"), ctypes.byref(wav), ctypes.byref(wav_len)
        )
        if rc != 0:
            err = self._lib.kdspeak_last_error(self._handle)
            message = err.decode("utf-8") if err else "synthesis failed"
            raise RuntimeError(message)
        try:
            return ctypes.string_at(wav, wav_len.value)
        finally:
            self._lib.kdspeak_free_bytes(wav, wav_len)

    def close(self) -> None:
        if getattr(self, "_handle", None):
            self._lib.kdspeak_free(self._handle)
            self._handle = None

    def __enter__(self) -> "Kdspeak":
        return self

    def __exit__(self, *exc) -> None:
        self.close()

    def __del__(self) -> None:
        try:
            self.close()
        except Exception:
            pass
