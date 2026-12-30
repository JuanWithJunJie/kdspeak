//! Property checks for the normalizer. These stay deterministic and need no extra crates.

use kdspeak::normalize::{pause_ms, sentences, Normalizer};

fn lcg(state: &mut u64) -> u64 {
    *state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
    *state
}

fn random_text(state: &mut u64, len: usize) -> String {
    const ALPHABET: &[char] = &[
        'අ', 'ක', 'ම', 'ා', '්', 'ද', 'ය', ' ', '.', '?', '!', ',', '*', '<', '>', '/', '-', '0',
        '1', '9', 'A', 'z', '\n', 'ර', 'ු',
    ];
    (0..len)
        .map(|_| ALPHABET[(lcg(state) as usize) % ALPHABET.len()])
        .collect()
}

#[test]
fn random_text_never_panics() {
    let mut state = 0xC0FFEE_u64;
    let normalizer = Normalizer::default();
    for _ in 0..400 {
        let len = (lcg(&mut state) % 80) as usize;
        let text = random_text(&mut state, len);
        let (tokens, _) = normalizer.tokens(&text);
        for sentence in sentences(tokens) {
            let pause = pause_ms(&sentence);
            assert!(pause <= 10_000, "pause {pause} for {text:?}");
        }
        let mut ssml = String::from("<speak>");
        ssml.push_str(&text);
        ssml.push_str("</speak>");
        let _ = normalizer.tokens(&ssml);
    }
}

#[test]
fn long_digit_strings_are_stable() {
    let normalizer = Normalizer::default();
    for n in [0usize, 1, 8, 12, 13, 24, 40] {
        let text = "9".repeat(n);
        let (tokens, skipped) = normalizer.tokens(&text);
        assert!(skipped.is_empty());
        let _ = sentences(tokens);
    }
}

#[test]
fn empty_and_ssml_fragments_return() {
    let normalizer = Normalizer::default();
    for text in [
        "",
        "   ",
        "<speak>",
        "<speak><break",
        "<speak><emphasis>මම",
        "<speak><emphasis><break time='100ms'/>මම</emphasis></speak>",
    ] {
        let (tokens, _) = normalizer.tokens(text);
        let _ = sentences(tokens);
    }
}
