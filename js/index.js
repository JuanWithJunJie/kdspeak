const valid = (bytes) => WebAssembly.validate(new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0, 1, 5, 1, 96, 0, 1, 123, 3, 2, 1, 0, ...bytes]));

export function pickBuild() {
  if (valid([10, 15, 1, 13, 0, 65, 1, 253, 15, 65, 2, 253, 15, 253, 128, 2, 11])) return "relaxed";
  if (valid([10, 10, 1, 8, 0, 65, 0, 253, 15, 253, 98, 11])) return "simd";
  return "basic";
}

export async function createEngine({ model, config, wasmBase = "../web" }) {
  const build = pickBuild();
  const wasm = await import(`${wasmBase}/${build}/kdspeak.js`);
  await wasm.default();
  const bytes = model instanceof Uint8Array ? model : new Uint8Array(model);
  return new wasm.KDSpeak(bytes, config);
}

function joinSpeech(chunks, pauses, sampleRate) {
  const gaps = chunks.map((_, i) => Math.round(sampleRate * ((pauses[i] ?? 220) / 1000)));
  const size = chunks.reduce((n, clip, i) => n + clip.length + gaps[i], 0);
  const out = new Float32Array(size);
  let at = 0;
  chunks.forEach((clip, i) => {
    out.set(clip, at);
    at += clip.length + gaps[i];
  });
  return out;
}

export function createWorkerClient(workerUrl = "../web/worker.js") {
  const worker = new Worker(workerUrl, { type: "module" });
  let nextId = 1;
  let sampleRate = 22050;
  worker.addEventListener("message", ({ data }) => {
    if (data?.type === "ready" && data.sampleRate) sampleRate = data.sampleRate;
  });
  const pending = new Set();
  const client = {
    get sampleRate() {
      return sampleRate;
    },
    load(model, config) {
      worker.postMessage({ type: "load", model, config });
    },
    speak(text, options = {}) {
      // A newer request replaces the running one, which then never sends "done".
      for (const cancel of [...pending]) cancel();
      const id = options.id ?? nextId++;
      worker.postMessage({
        type: "speak",
        id,
        text,
        speed: options.speed ?? 1,
        volume: options.volume ?? 1,
        expressiveness: options.expressiveness ?? 0.5,
        pitch: options.pitch ?? 1,
        singlish: !!options.singlish,
        spellUnknown: !!options.spellUnknown,
      });
      return id;
    },
    synthesize(text, options = {}) {
      return new Promise((resolve, reject) => {
        const chunks = [];
        const pauses = [];
        const id = client.speak(text, options);
        const finish = () => {
          worker.removeEventListener("message", onMessage);
          pending.delete(cancel);
        };
        const cancel = () => {
          finish();
          reject(new Error("synthesis stopped"));
        };
        const onMessage = ({ data: m }) => {
          if (m.id && m.id !== id) return;
          if (m.type === "audio") {
            chunks.push(m.audio);
            pauses.push(m.pause ?? 220);
            options.onChunk?.(m.audio, m.pause ?? 220);
          }
          if (m.type === "error") {
            finish();
            reject(new Error(m.message));
          }
          if (m.type === "done") {
            finish();
            resolve(joinSpeech(chunks, pauses, sampleRate));
          }
        };
        pending.add(cancel);
        worker.addEventListener("message", onMessage);
      });
    },
    addWord(word, sinhala) {
      worker.postMessage({ type: "addWord", word, sinhala });
    },
    removeWord(word) {
      worker.postMessage({ type: "removeWord", word });
    },
    setSinglish(on) {
      worker.postMessage({ type: "setSinglish", on: !!on });
    },
    setSpellUnknown(on) {
      worker.postMessage({ type: "setSpellUnknown", on: !!on });
    },
    addPhonemes(word, ipa) {
      worker.postMessage({ type: "addPhonemes", word, ipa });
    },
    stop() {
      worker.postMessage({ type: "stop" });
      for (const cancel of [...pending]) cancel();
    },
    terminate() {
      worker.terminate();
    },
    onMessage(handler) {
      worker.onmessage = ({ data }) => handler(data);
    },
  };
  return client;
}
