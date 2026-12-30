const VOICE = "https://huggingface.co/chaturadilan/dilu-tts/resolve/main/onnx/si_LK-dilu-medium.onnx";
const status = (text) => {
  document.getElementById("status").textContent = text;
};

async function download(url) {
  const cache = await caches.open("kdspeak-voices");
  if (await cache.match(url)) return;
  const response = await fetch(url);
  if (!response.ok) throw new Error(`Download failed (${response.status})`);
  await cache.put(url, response);
}

document.getElementById("download").onclick = async () => {
  try {
    status("Downloading the Dilu voice…");
    await download(VOICE);
    await download(VOICE + ".json");
    status("Voice saved on this device. Select Sinhala text and choose Speak with KDSpeak.");
  } catch (error) {
    status(String(error.message || error));
  }
};

caches.open("kdspeak-voices").then(async (cache) => {
  if ((await cache.match(VOICE)) && (await cache.match(VOICE + ".json"))) {
    status("The Dilu voice is already stored on this device.");
  }
});
