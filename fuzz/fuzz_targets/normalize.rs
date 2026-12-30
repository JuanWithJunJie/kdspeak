#![no_main]

use kdspeak::normalize::{pause_ms, sentences, Normalizer};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Ok(text) = std::str::from_utf8(data) else {
        return;
    };
    let normalizer = Normalizer::default();
    let (tokens, _) = normalizer.tokens(text);
    for sentence in sentences(tokens) {
        let _ = pause_ms(&sentence);
    }
    let mut ssml = String::from("<speak>");
    ssml.push_str(text);
    ssml.push_str("</speak>");
    let _ = normalizer.tokens(&ssml);
});
