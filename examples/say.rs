//! cargo run --release --example say -- voice.onnx voice.onnx.json "ආයුබෝවන්" out.wav
use std::{fs, time::Instant};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let [model, config, text, out] = &a[..] else { return Err("usage: say MODEL CONFIG TEXT OUT.wav".into()) };
    let mut tts = kdspeak::engine::Tts::new(fs::read(model)?, &fs::read_to_string(config)?)?;
    if let Ok(e) = std::env::var("EXPRESSIVENESS") {
        tts.expressiveness = Some(e.parse()?);
    }
    let (plan, skipped) = tts.plan(text);
    plan.iter().for_each(|s| println!("{}", tts.ipa(s)));
    if !skipped.is_empty() {
        println!("skipped (add to the lexicon): {skipped:?}");
    }
    let start = Instant::now();
    let audio = tts.synthesize(text)?;
    let (took, long) = (start.elapsed().as_secs_f32(), audio.len() as f32 / tts.sample_rate as f32);
    println!("{long:.2} s of speech in {took:.2} s");
    let (rate, bytes) = (tts.sample_rate, audio.len() as u32 * 2);
    let mut w = Vec::new();
    w.extend(b"RIFF"); w.extend((36 + bytes).to_le_bytes()); w.extend(b"WAVEfmt ");
    w.extend(16u32.to_le_bytes()); w.extend(1u16.to_le_bytes()); w.extend(1u16.to_le_bytes());
    w.extend(rate.to_le_bytes()); w.extend((rate * 2).to_le_bytes()); w.extend(2u16.to_le_bytes()); w.extend(16u16.to_le_bytes());
    w.extend(b"data"); w.extend(bytes.to_le_bytes());
    audio.iter().for_each(|v| w.extend(((v.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes()));
    fs::write(out, w)?;
    Ok(())
}
