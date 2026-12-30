# KDSpeak

Sinhala text-to-speech in pure Rust. KDSpeak runs in the browser through WebAssembly and natively on the CPU. Your text is turned into speech on your own device and is never uploaded anywhere.

**Live demo:** https://kdjayakody.github.io/kdspeak/

## Features

- **Pure Rust engine.** The ONNX voice runs on [RTen](https://github.com/robertknight/rten), so there is no Python or native library to install.
- **Browser and native.** The same code builds to WebAssembly for the web and to a normal library or command-line tool.
- **On-device and offline-first.** After the voice is downloaded once, the browser keeps it in its cache and synthesis happens locally.
- **Sinhala text normalizer.** Numbers (including Sinhala digits `෦`–`෯`), rupees and cents, percentages, clock times, dates such as `2026-12-26`, ordinals such as `1st`, fractions, ranges, phone numbers, email addresses, URLs, and short acronyms are turned into the words a reader would say. For example, `රු. 1,250.50` is read as `රුපියල් එක්දහස් දෙසිය පනහයි සත පනහක්`.
- **Sinhala letters to phonemes.** One style matches the eSpeak NG `si` phonemes that Piper voices are trained on, and a second, natural style is meant for voices trained from scratch.
- **English words.** A built-in word list covers common English words such as "computer", "YouTube", month names and days of the week. You can teach more with `addWord`, and unknown English words are reported instead of being mispronounced.
- **Streaming playback.** The web demo speaks one sentence at a time, so long text starts playing quickly.
- **Speed, expressiveness and volume controls**, punctuation-aware pauses, pause and resume, sentence highlighting, keyboard shortcuts, WAV download, an audio player, a phoneme view with a copy button, and a panel for teaching word pronunciations, including JSON import and export.
- **Installable demo.** The GitHub Pages demo can be installed as an offline app after the first visit.
- **Units and abbreviations.** Forms such as `5km`, `30°C`, `7:30 AM` and `පෙ.ව.` are read in Sinhala.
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
cargo run --release -- si_LK-dilu-medium.onnx si_LK-dilu-medium.onnx.json "ආයුබෝවන්" hello.wav
```

The `kdspeak` binary accepts `--speed`, `--volume`, `--expressiveness`, `--lexicon`, `--singlish` and `--help`. Use `-` as the text to read stdin, and `-` as the output path to write the WAV to stdout. The `say` example still works with the same flags. `--singlish` reads unknown Latin words such as `ayubowan` as romanised Sinhala; leave it off to keep today's skip behaviour.

```sh
echo "ආයුබෝවන්" | cargo run --release -- --speed 1.1 --volume 0.9 si_LK-dilu-medium.onnx si_LK-dilu-medium.onnx.json - hello.wav
```

Set `EXPRESSIVENESS` (0 to 1) to change how much the voice varies, for example `EXPRESSIVENESS=0.2 cargo run ...`. The `--expressiveness` flag overrides that variable.

### From JavaScript

Use the typed helper in `js/`, or import a WebAssembly build directly:

```js
import { createEngine } from "./js/index.js";

const tts = await createEngine({ model: modelBytes, config: configText, wasmBase: "./web" });
tts.addWord("Colombo", "කොළඹ");          // teach a word
tts.volume = 1;
const samples = tts.synthesize("ආයුබෝවන්"); // Float32Array at tts.sampleRate
```

`web/worker.js` shows how to pick the fastest build the browser supports and how to speak sentence by sentence. The worker client `synthesize` method waits for that stream and returns the full audio. See [js/README.md](js/README.md).

A small SSML subset is accepted when the text starts with `<speak>`: `<break time="400ms"/>`, `<say-as interpret-as="characters|spell-out|cardinal">`, and `<sub alias="...">`. Plain text is unchanged.

### From Rust

```rust
use kdspeak::engine::Tts;

let mut tts = Tts::new(std::fs::read("voice.onnx")?, std::fs::read_to_string("voice.onnx.json")?)?;
tts.volume = 1.0;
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

- `src/normalize.rs`: numbers, rupees, percent, units, abbreviations, acronyms, sentence splitting, and the word list for English words
- `src/ssml.rs`: a small SSML subset for pauses, spelling, and substitutions
- `src/g2p.rs`: Sinhala letters to phonemes
- `src/engine.rs`: runs the voice with RTen
- `src/lib.rs`: the public crate docs and the WebAssembly bindings
- `src/bin/kdspeak.rs`: the command-line synthesizer
- `web/`: the demo page, the worker, and the WebAssembly builds
- `js/`: typed JavaScript helpers for embedding the engine
- `examples/`: `say` writes a WAV file, `compare` checks phonemes against expected output

## Contributing

Contributions are welcome, from fixing a mispronounced word to adding tests or improving the demo. See [CONTRIBUTING.md](CONTRIBUTING.md) and the [open issues](https://github.com/kdjayakody/kdspeak/issues).

## Roadmap

- A voice picker in the web demo
- More Sinhala voices, including a Sinhala tiny-voca voice
- Python bindings, a local HTTP server, and a C ABI
- Pitch control, synthesis benchmarks, and a browser extension

## License

KDSpeak is released under the [MIT License](LICENSE). Copyright (c) 2026 KD Jayakody.
