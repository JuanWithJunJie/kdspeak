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

export function createWorkerClient(workerUrl = "../web/worker.js") {
  const worker = new Worker(workerUrl, { type: "module" });
  return {
    load(model, config) {
      worker.postMessage({ type: "load", model, config });
    },
    speak(text, options = {}) {
      worker.postMessage({
        type: "speak",
        id: Date.now(),
        text,
        speed: options.speed ?? 1,
        volume: options.volume ?? 1,
        expressiveness: options.expressiveness ?? 0.5,
      });
    },
    addWord(word, sinhala) {
      worker.postMessage({ type: "addWord", word, sinhala });
    },
    removeWord(word) {
      worker.postMessage({ type: "removeWord", word });
    },
    stop() {
      worker.postMessage({ type: "stop" });
    },
    terminate() {
      worker.terminate();
    },
    onMessage(handler) {
      worker.onmessage = ({ data }) => handler(data);
    },
  };
}
