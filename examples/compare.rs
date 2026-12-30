//! Reads JSON [[text, ipa], ...] on stdin and prints the mismatches.
use kdspeak::{engine::ipa, g2p::Style, normalize::Normalizer};

fn main() {
    let rows: Vec<(String, String)> = serde_json::from_reader(std::io::stdin()).unwrap();
    let norm = Normalizer {
        lexicon: Default::default(),
    };
    let mut bad = 0;
    for (text, want) in &rows {
        let got = ipa(&norm.tokens(text).0, Style::Espeak);
        if got != *want {
            bad += 1;
            println!("{text}\n  espeak {want}\n  ours   {got}");
        }
    }
    println!(
        "{} of {} match ({:.2}%)",
        rows.len() - bad,
        rows.len(),
        100.0 * (1.0 - bad as f64 / rows.len() as f64)
    );
}
