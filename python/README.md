# KDSpeak Python bindings

These bindings call the KDSpeak C ABI. They stay offline: you pass local model paths, and synthesis runs on this machine.

```sh
cargo build --release
python3 python/example.py si_LK-dilu-medium.onnx si_LK-dilu-medium.onnx.json "ආයුබෝවන්" hello.wav
```

```python
from kdspeak import Kdspeak

with Kdspeak("voice.onnx", "voice.onnx.json") as tts:
    tts.set_speed(1.0)
    tts.set_spell_unknown(True)
    tts.add_word("Colombo", "කොළඹ")
    tts.add_phonemes("KDSpeak", "keː dˈiː spiːk")
    print(tts.phonemes("ආයුබෝවන්"))
    wav = tts.synthesize_wav("ආයුබෝවන්")
```

Set `KDSPEAK_LIB` if the shared library is not in `target/release`. The package is MIT-licensed with the crate.
