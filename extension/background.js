const MENU = "kdspeak-speak";
const VOICE = "https://huggingface.co/chaturadilan/dilu-tts/resolve/main/onnx/si_LK-dilu-medium.onnx";

chrome.runtime.onInstalled.addListener(() => {
  chrome.contextMenus.create({
    id: MENU,
    title: "Speak with KDSpeak",
    contexts: ["selection"],
  });
});

async function ensureOffscreen() {
  const contexts = await chrome.runtime.getContexts({ contextTypes: ["OFFSCREEN_DOCUMENT"] });
  if (contexts.length) return;
  await chrome.offscreen.createDocument({
    url: "offscreen.html",
    reasons: ["AUDIO_PLAYBACK"],
    justification: "Play Sinhala speech synthesized on this device.",
  });
}

// The offscreen document may not be listening yet when it is first created.
async function speakText(text) {
  await ensureOffscreen();
  for (let attempt = 0; attempt < 40; attempt++) {
    try {
      const reply = await chrome.runtime.sendMessage({ type: "speak", text });
      if (reply?.ok) return;
    } catch {
      // The offscreen document has not registered its listener yet.
    }
    await new Promise((resolve) => setTimeout(resolve, 50));
  }
  await chrome.storage.session.set({ status: "KDSpeak could not start playback.", bad: true });
}

async function voiceReady() {
  const cache = await caches.open("kdspeak-voices");
  return (await cache.match(VOICE)) && (await cache.match(VOICE + ".json"));
}

chrome.contextMenus.onClicked.addListener(async (info) => {
  const text = (info.selectionText || "").trim();
  if (!text) return;
  if (!(await voiceReady())) {
    await chrome.runtime.openOptionsPage();
    return;
  }
  await speakText(text);
});

chrome.runtime.onMessage.addListener((message, _sender, reply) => {
  if (message?.type === "status") {
    chrome.storage.session.set({ status: message.text, bad: !!message.bad });
  }
  if (message?.type === "speak-selection" && message.text) {
    voiceReady().then((ready) => {
      if (!ready) return chrome.runtime.openOptionsPage();
      return speakText(message.text);
    });
  }
  if (message?.type !== "speak") reply?.();
});
