# kdspeak JavaScript package

This folder is the typed browser entry for KDSpeak. It stays offline at runtime: you pass the voice bytes in, and synthesis runs in WebAssembly.

The WebAssembly builds live in `../web/relaxed`, `../web/simd` and `../web/basic`. Serve those files next to your page, or copy them into your app.

```js
import { createEngine } from "./index.js";

const model = new Uint8Array(await (await fetch("si_LK-dilu-medium.onnx")).arrayBuffer());
const config = await (await fetch("si_LK-dilu-medium.onnx.json")).text();
const tts = await createEngine({ model, config, wasmBase: "../web" });
tts.speed = 1;
tts.volume = 1;
tts.pitch = 1;
const samples = tts.synthesize("ආයුබෝවන්");
```

`createWorkerClient` talks to `web/worker.js` so synthesis does not block the page. The worker picks the fastest WebAssembly build the browser supports. `speak` streams sentence audio; `synthesize` waits for that stream and returns the full waveform.

Turn on romanised Sinhala with `tts.singlish = true` or `client.setSinglish(true)`. Leave it off to keep unknown English words skipped. `tts.spellUnknown = true` spells leftover Latin words with letter names. `tts.addPhonemes(word, ipa)` pins a pronunciation, and `tts.subtitles(text, "srt")` returns sentence timings.
