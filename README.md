# KDSpeak

Sinhala text-to-speech in pure Rust. KDSpeak runs in the browser through WebAssembly and natively on the CPU. Your text is turned into speech on your own device and is never uploaded anywhere.

**Live demo:** https://kdjayakody.github.io/kdspeak/

## Features

- **Pure Rust engine.** The ONNX voice runs on [RTen](https://github.com/robertknight/rten), so there is no Python or native library to install.
- **Browser and native.** The same code builds to WebAssembly for the web and to a normal library or command-line tool.
- **On-device and offline-first.** After the voice is downloaded once, the browser keeps it in its cache and synthesis happens locally.
- **Sinhala text normalizer.** Numbers, rupees and cents, percentages, clock times, dates such as `2026-12-26`, ordinals such as `1st`, phone numbers read digit by digit, and short acronyms spelled out are turned into the words a reader would say. For example, `රු. 1,250.50` is read as `රුපියල් එක්දහස් දෙසිය පනහයි සත පනහක්`.
- **Sinhala letters to phonemes.** One style matches the eSpeak NG `si` phonemes that Piper voices are trained on, and a second, natural style is meant for voices trained from scratch.
- **English words.** A small built-in word list covers common English words such as "computer" and "YouTube". You can teach more with `addWord`, and unknown English words are reported instead of being mispronounced.
- **Streaming playback.** The web demo speaks one sentence at a time, so long text starts playing quickly.
- **Speed and expressiveness controls**, WAV download, and a phoneme view in the web demo.
- **Voice support.** Piper VITS voices work today. The runner also supports tiny-voca voices trained with Sinhala symbols.

## Quick start

### Web demo on your machine

The repository already includes the WebAssembly builds in `web/`.

```sh
cd web
python3 -m http.server 8000
```

Open http://localhost:8000. On the first visit the page downloads the Dilu voice (about 61 MB) and keeps it in the browser cache.

### Command line

Download the voice files:

```sh
curl -LO https://huggingface.co/chaturadilan/dilu-tts/resolve/main/onnx/si_LK-dilu-medium.onnx
curl -LO https://huggingface.co/chaturadilan/dilu-tts/resolve/main/onnx/si_LK-dilu-medium.onnx.json
```

Then synthesize a WAV file:

```sh
cargo run --release --example say -- si_LK-dilu-medium.onnx si_LK-dilu-medium.onnx.json "ආයුබෝවන්" hello.wav
```

`say` also accepts `--speed`, `--expressiveness` and `--help`. Use `-` as the text to read stdin, omit the text argument for the same effect, and use `-` as the output path to write the WAV to stdout:

```sh
echo "ආයුබෝවන්" | cargo run --release --example say -- --speed 1.1 si_LK-dilu-medium.onnx si_LK-dilu-medium.onnx.json - hello.wav
```

Set `EXPRESSIVENESS` (0 to 1) to change how much the voice varies, for example `EXPRESSIVENESS=0.2 cargo run ...`. The `--expressiveness` flag overrides that variable.

### From JavaScript

```js
import init, { KDSpeak } from "./simd/kdspeak.js";

await init();
const tts = new KDSpeak(modelBytes, configText);
tts.addWord("Colombo", "කොළඹ");          // teach a word
const samples = tts.synthesize("ආයුබෝවන්"); // Float32Array at tts.sampleRate
```

`web/worker.js` shows how to pick the fastest build the browser supports and how to speak sentence by sentence.

### From Rust

```rust
use kdspeak::engine::Tts;

let mut tts = Tts::new(std::fs::read("voice.onnx")?, std::fs::read_to_string("voice.onnx.json")?)?;
let audio: Vec<f32> = tts.synthesize("ආයුබෝවන්")?;
```

## Building

KDSpeak needs Rust 1.94 or newer.

```sh
cargo test --release

# WebAssembly builds (writes web/relaxed, web/simd and web/basic)
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.131
./build.sh
```

The worker checks which WebAssembly features the browser supports and loads `relaxed`, `simd` or `basic`.

## Voices

| Voice type | Status |
|---|---|
| Piper VITS, eSpeak `si` voice | Works. The default is [chaturadilan/dilu-tts](https://huggingface.co/chaturadilan/dilu-tts), a Sinhala female voice released under the MIT license. |
| tiny-voca ONNX | The runner supports it, but the published tiny-voca voice is English only and is refused. It needs a voice trained with Sinhala symbols (`Style::Natural` in `src/g2p.rs`). |

A tiny-voca voice's JSON needs `sample_rate` and `symbols`, as written by `tiny_voca.export`.

The voice model is not part of this repository. It is downloaded from Hugging Face, and its license belongs to its authors. If you run KDSpeak in production, consider hosting your own copy of the voice files.

## Privacy and fair use

- KDSpeak does not send your text anywhere. Synthesis runs in your browser or on your computer.
- The web demo makes one network request to download the voice model, and nothing else.
- Please do not use synthesized speech to impersonate real people or to mislead listeners. Follow the license of any voice you use.

## Project layout

- `src/normalize.rs`: numbers, rupees, percent, acronyms, sentence splitting, and the word list for English words
- `src/g2p.rs`: Sinhala letters to phonemes
- `src/engine.rs`: runs the voice with RTen
- `src/lib.rs`: the WebAssembly bindings
- `web/`: the demo page, the worker, and the WebAssembly builds
- `examples/`: `say` writes a WAV file, `compare` checks phonemes against expected output

## Contributing

Contributions are welcome, from fixing a mispronounced word to adding tests or improving the demo. See [CONTRIBUTING.md](CONTRIBUTING.md) and the [open issues](https://github.com/kdjayakody/kdspeak/issues).

## Roadmap

- More normalizer coverage: units and mixed Sinhala and English text
- A larger English-to-Sinhala word list, and a way to load your own list in the web demo
- A voice picker in the web demo
- More Sinhala voices, including a Sinhala tiny-voca voice

## License

KDSpeak is released under the [MIT License](LICENSE). Copyright (c) 2026 KD Jayakody.
