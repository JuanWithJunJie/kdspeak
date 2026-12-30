//! 16-bit mono WAV encoding for synthesised speech.

/// Encode `audio` samples as a little-endian 16-bit PCM WAV file.
pub fn wav_bytes(sample_rate: u32, audio: &[f32]) -> Vec<u8> {
    let bytes = audio.len() as u32 * 2;
    let mut w = Vec::with_capacity(44 + bytes as usize);
    w.extend(b"RIFF");
    w.extend((36 + bytes).to_le_bytes());
    w.extend(b"WAVEfmt ");
    w.extend(16u32.to_le_bytes());
    w.extend(1u16.to_le_bytes());
    w.extend(1u16.to_le_bytes());
    w.extend(sample_rate.to_le_bytes());
    w.extend((sample_rate * 2).to_le_bytes());
    w.extend(2u16.to_le_bytes());
    w.extend(16u16.to_le_bytes());
    w.extend(b"data");
    w.extend(bytes.to_le_bytes());
    audio
        .iter()
        .for_each(|v| w.extend(((v.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes()));
    w
}
