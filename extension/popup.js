document.getElementById("options").onclick = () => chrome.runtime.openOptionsPage();
chrome.storage.session.get(["status"]).then(({ status }) => {
  if (status) document.getElementById("status").textContent = status;
});
