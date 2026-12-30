const VOICE = "https://huggingface.co/chaturadilan/dilu-tts/resolve/main/onnx/si_LK-dilu-medium.onnx";
const valid = (bytes) => WebAssembly.validate(new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0, 1, 5, 1, 96, 0, 1, 123, 3, 2, 1, 0, ...bytes]));
const build = valid([10, 15, 1, 13, 0, 65, 1, 253, 15, 65, 2, 253, 15, 253, 128, 2, 11]) ? "relaxed"
  : valid([10, 10, 1, 8, 0, 65, 0, 253, 15, 253, 98, 11]) ? "simd" : "basic";

let tts, context, playAt = 0, sources = [];

async function cached(url) {
  const cache = await caches.open("kdspeak-voices");
  const hit = await cache.match(url);
  if (!hit) throw new Error("Download the Dilu voice from the KDSpeak options page first.");
  return hit;
}

async function load() {
  if (tts) return;
  const model = new Uint8Array(await (await cached(VOICE)).arrayBuffer());
  const config = await (await cached(VOICE + ".json")).text();
  const wasm = await import(`./wasm/${build}/kdspeak.js`);
  await wasm.default();
  tts = new wasm.KDSpeak(model, config);
}

function stop() {
  sources.forEach((source) => source.stop());
  sources = [];
}

async function speak(text) {
  await load();
  stop();
  context ??= new AudioContext();
  await context.resume();
  playAt = context.currentTime + 0.05;
  const count = tts.sentenceCount(text);
  if (!count) throw new Error("Select Sinhala text to speak.");
  for (let i = 0; i < count; i++) {
    const audio = tts.speakSentence(text, i);
    const buffer = context.createBuffer(1, audio.length, tts.sampleRate);
    buffer.copyToChannel(audio, 0);
    const source = context.createBufferSource();
    source.buffer = buffer;
    source.connect(context.destination);
    source.start(playAt);
    playAt += buffer.duration + tts.sentencePause(text, i) / 1000;
    sources.push(source);
  }
}

chrome.runtime.onMessage.addListener((message, _sender, reply) => {
  if (message?.type !== "speak") return;
  reply({ ok: true });
  speak(message.text).catch((error) => {
    chrome.runtime.sendMessage({ type: "status", text: String(error.message || error), bad: true });
  });
});
