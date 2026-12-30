//! Time native synthesis of a fixed Sinhala paragraph.
//!
//!   cargo run --release --example bench -- voice.onnx voice.onnx.json
//!
//! Skips cleanly when the model files are missing.

use kdspeak::engine::Tts;
use std::{env, fs, path::Path, time::Instant};

const PARAGRAPH: &str = "ආයුබෝවන්. මම සිංහලෙන් කතා කරනවා. අද උදේ 7.30 ට කුරුණෑගල බස් එකේ සෙනඟ 45 ක් හිටියා. රු. 1,250.50 ක් ගෙවන්න ඕන. 2026-12-26 වෙනිදා එන්න.";

fn main() {
    let mut args = env::args().skip(1);
    let model = args
        .next()
        .unwrap_or_else(|| "si_LK-dilu-medium.onnx".into());
    let config = args
        .next()
        .unwrap_or_else(|| "si_LK-dilu-medium.onnx.json".into());
    if !Path::new(&model).exists() || !Path::new(&config).exists() {
        eprintln!("skip: voice files not found ({model}, {config})");
        return;
    }
    let tts = Tts::new(
        fs::read(&model).expect("read model"),
        &fs::read_to_string(&config).expect("read config"),
    )
    .expect("load voice");
    let start = Instant::now();
    let audio = tts.synthesize(PARAGRAPH).expect("synthesize");
    let took = start.elapsed().as_secs_f32();
    let speech = audio.len() as f32 / tts.sample_rate as f32;
    let rtf = if speech > 0.0 { took / speech } else { 0.0 };
    println!("{speech:.2} s of speech in {took:.2} s (real-time factor {rtf:.2})");
}
