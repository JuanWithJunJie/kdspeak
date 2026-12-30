# KDSpeak browser extension

This Manifest V3 extension speaks the selected text with the same offline WebAssembly engine as the web demo. Selected text is not sent to a server. The only network use is the Dilu voice download that you start from the options page.

## Load the unpacked extension

```sh
./extension/sync.sh
```

Then open `chrome://extensions`, turn on Developer mode, choose Load unpacked, and select the `extension` folder.

Open the extension options and download the Dilu voice once. After that, select Sinhala text, right-click, and choose **Speak with KDSpeak**.

The extension is MIT-licensed with the rest of KDSpeak. The Dilu voice is MIT-licensed by its authors and is not stored in this repository.
