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

chrome.contextMenus.onClicked.addListener(async (info) => {
  const text = (info.selectionText || "").trim();
  if (!text) return;
  const cache = await caches.open("kdspeak-voices");
  if (!(await cache.match(VOICE))) {
    await chrome.runtime.openOptionsPage();
    return;
  }
  await ensureOffscreen();
  chrome.runtime.sendMessage({ type: "speak", text });
});

chrome.runtime.onMessage.addListener((message, _sender, reply) => {
  if (message?.type === "status") {
    chrome.storage.session.set({ status: message.text, bad: !!message.bad });
  }
  if (message?.type === "speak-selection" && message.text) {
    ensureOffscreen().then(() => chrome.runtime.sendMessage({ type: "speak", text: message.text }));
  }
  reply?.();
});
