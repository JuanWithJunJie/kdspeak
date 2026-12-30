use kdspeak::{engine::ipa, g2p::Style, normalize::*};

fn said(t: &str) -> String {
    Normalizer::default()
        .tokens(t)
        .0
        .iter()
        .map(|t| match t {
            Token::Word(w) => w.clone(),
            Token::Mark(c) => c.to_string(),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn numbers() {
    for (n, w) in [
        (0, "බින්දුව"),
        (7, "හත"),
        (20, "විස්ස"),
        (26, "විසිහය"),
        (75, "හැත්තෑපහ"),
        (100, "සියය"),
        (300, "තුන්සියය"),
        (138, "එකසිය තිස්අට"),
        (1000, "එක්දහස"),
        (2026, "දෙදහස් විසිහය"),
        (1948, "එක්දහස් නවසිය හතළිස්අට"),
        (250_000, "දෙලක්ෂ පනස්දහස"),
        (100_000, "එක්ලක්ෂය"),
        (3_000_000, "මිලියන තුන"),
    ] {
        assert_eq!(number(n), w);
    }
}

#[test]
fn written_forms() {
    assert_eq!(said("රු. 1,250.50 ක්"), "රුපියල් එක්දහස් දෙසිය පනහයි සත පනහක්");
    assert_eq!(said("Rs 500"), "රුපියල් පන්සියය");
    assert_eq!(said("25%"), "සියයට විසිපහ");
    assert_eq!(said("3.14"), "තුන දශම එක හතර");
    assert_eq!(said("7.30 ට එන්න"), "හතයි තිහට එන්න");
    assert_eq!(said("10:05"), "දහයයි පහ");
    assert_eq!(said("8.00ට"), "අටට");
    assert_eq!(said("7.30 ටිකක්"), "හත දශම තුන බින්දුව ටිකක්");
    assert_eq!(said("0712"), "බින්දුව හත එක දෙක");
    assert_eq!(said("DNA බස්"), "ඩී එන් ඒ බස්");
    assert_eq!(Normalizer::default().tokens("hello මම").1, ["hello"]);
}

#[test]
fn dates_and_ordinals() {
    assert_eq!(said("2026-12-26"), "දෙදහස් විසිහය දෙසැම්බර් විසිහයවෙනිදා");
    assert_eq!(said("26/12/2026"), "දෙදහස් විසිහය දෙසැම්බර් විසිහයවෙනිදා");
    assert_eq!(said("26.12.2026"), "දෙදහස් විසිහය දෙසැම්බර් විසිහයවෙනිදා");
    assert_eq!(said("2026/01/01"), "දෙදහස් විසිහය ජනවාරි පළවෙනිදා");
    assert_eq!(said("1-2-2024"), "දෙදහස් විසිහතර පෙබරවාරි පළවෙනිදා");
    assert_eq!(said("29.02.2024"), "දෙදහස් විසිහතර පෙබරවාරි විසිනවවෙනිදා");
    assert_eq!(said("26/12/2026 ට"), "දෙදහස් විසිහය දෙසැම්බර් විසිහයවෙනිදාට");
    assert_eq!(said("26.12.2026 දා"), "දෙදහස් විසිහය දෙසැම්බර් විසිහයවෙනිදා");
    // Invalid calendar dates stay as separate numbers.
    assert_eq!(said("32/13/2026"), "තිස්දෙක දහතුන දෙදහස් විසිහය");
    assert_eq!(said("1st"), "පළවෙනි");
    assert_eq!(said("2nd"), "දෙවෙනි");
    assert_eq!(said("3rd"), "තුන්වෙනි");
    assert_eq!(said("4th"), "හතරවෙනි");
    assert_eq!(said("11th"), "එකොළොස්වෙනි");
    assert_eq!(said("21st"), "විසිඑක්වෙනි");
    assert_eq!(said("22nd"), "විසිදෙවෙනි");
    assert_eq!(said("23rd"), "විසිතුන්වෙනි");
    assert_eq!(ordinal(1), "පළවෙනි");
    assert_eq!(ordinal(26), "විසිහයවෙනි");
    // Times and decimals stay as they were.
    assert_eq!(said("7.30 ට එන්න"), "හතයි තිහට එන්න");
    assert_eq!(said("3.14"), "තුන දශම එක හතර");
}

#[test]
fn english_words() {
    assert_eq!(said("December Monday"), "දෙසැම්බර් සඳුදා");
    assert_eq!(said("laptop wifi password"), "ලැප්ටොප් වයිෆයි පාස්වර්ඩ්");
    assert_eq!(said("YouTube Facebook"), "යූටියුබ් ෆේස්බුක්");
    assert_eq!(Normalizer::default().tokens("hello මම").1, ["hello"]);
    assert!(Normalizer::default().lexicon.len() > 23);
}

#[test]
fn phonemes() {
    let e = |t: &str, s| ipa(&Normalizer::default().tokens(t).0, s);
    assert_eq!(e("ආයුබෝවන්, මම.", Style::Espeak), "ˈaːjubˌoːwən, mˈɐmə.");
    assert_eq!(e("ශ්‍රී ලංකාව", Style::Espeak), "s ɹˈiː lˈɐŋkaːw");
    assert_eq!(e("ශ්‍රී ලංකාව", Style::Natural), "sɹˈiː lˈɐŋkaːwə");
    // Same letter typed as one sign or as two.
    assert_eq!(e("දේවල්", Style::Espeak), e("දේවල්", Style::Espeak));
}

#[test]
fn never_panics_on_odd_input() {
    for t in [
        "",
        "   ",
        "්",
        "ේ්",
        "\u{200d}",
        "...",
        "රු.",
        "99999999999999999999999",
        "1.2.3",
        "😀 a",
        "ං",
        "123456789012",
        "7:",
        "7:3",
        "7.30",
        "7.",
        "Rs",
    ] {
        for s in sentences(Normalizer::default().tokens(t).0) {
            let _ = ipa(&s, Style::Espeak);
        }
    }
    for t in [
        "2026-12-26",
        "26/12/2026",
        "26.12.2026",
        "32/13/2026",
        "1st",
        "11th",
        "2026-",
        "26/",
        "/12/2026",
    ] {
        for s in sentences(Normalizer::default().tokens(t).0) {
            let _ = ipa(&s, Style::Espeak);
        }
    }
}
