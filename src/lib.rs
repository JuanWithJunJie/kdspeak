//! Sinhala text-to-speech on any CPU, in pure Rust.
pub mod engine;
pub mod g2p;
pub mod normalize;

#[cfg(target_arch = "wasm32")]
mod wasm {
    use crate::engine::Tts;
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen]
    pub struct KDSpeak(Tts);

    #[wasm_bindgen]
    impl KDSpeak {
        /// `model`: bytes of the .onnx file. `config`: text of its .json file.
        #[wasm_bindgen(constructor)]
        pub fn new(model: Vec<u8>, config: &str) -> Result<KDSpeak, String> {
            Tts::new(model, config).map(KDSpeak)
        }

        #[wasm_bindgen(getter, js_name = sampleRate)]
        pub fn sample_rate(&self) -> u32 {
            self.0.sample_rate
        }

        #[wasm_bindgen(setter)]
        pub fn set_speed(&mut self, v: f32) {
            self.0.speed = v;
        }

        #[wasm_bindgen(setter)]
        pub fn set_expressiveness(&mut self, v: f32) {
            self.0.expressiveness = Some(v);
        }

        /// How many sentences `text` has; speak them one at a time to stream.
        #[wasm_bindgen(js_name = sentenceCount)]
        pub fn sentence_count(&self, text: &str) -> usize {
            self.0.plan(text).0.len()
        }

        #[wasm_bindgen(js_name = speakSentence)]
        pub fn speak_sentence(&self, text: &str, index: usize) -> Result<Vec<f32>, String> {
            let plan = self.0.plan(text).0;
            self.0.speak(plan.get(index).ok_or("no such sentence")?)
        }

        pub fn synthesize(&self, text: &str) -> Result<Vec<f32>, String> {
            self.0.synthesize(text)
        }

        /// The phonemes the voice is given, for checking a pronunciation.
        pub fn phonemes(&self, text: &str) -> String {
            self.0.plan(text).0.iter().map(|s| self.0.ipa(s)).collect::<Vec<_>>().join("\n")
        }

        /// English words with no known Sinhala spelling; these are not spoken.
        #[wasm_bindgen(js_name = skippedWords)]
        pub fn skipped_words(&self, text: &str) -> Vec<String> {
            self.0.plan(text).1
        }

        /// Teach a pronunciation: addWord("Colombo", "කලම්බෝ").
        #[wasm_bindgen(js_name = addWord)]
        pub fn add_word(&mut self, word: &str, sinhala: &str) {
            let key = if word.is_ascii() { word.to_lowercase() } else { word.into() };
            self.0.normalizer.lexicon.insert(key, sinhala.into());
        }
    }
}
