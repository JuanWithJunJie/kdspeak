//! Sinhala script -> phonemes.
//!
//! Two styles:
//! * `Style::Espeak` reproduces the eSpeak NG `si` phoneme strings that Piper
//!   voices are trained on, quirks included (a ZWJ splits a word in two, a
//!   final "ව" loses its vowel). A voice only sounds right when it is given
//!   the same symbols it saw in training.
//! * `Style::Natural` drops those quirks. Use it for a voice trained from
//!   scratch, such as a Sinhala tiny-voca.

use unicode_normalization::UnicodeNormalization;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Style {
    Espeak,
    Natural,
}

/// One phoneme. `stress`: 0 none, 1 primary, 2 secondary (vowels only).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Phone {
    pub ipa: &'static str,
    pub stress: u8,
    pub vowel: bool,
}

pub type Word = Vec<Phone>;

const HAL: char = '\u{0dca}';
const ZWJ: char = '\u{200d}';

fn consonant(c: char) -> Option<&'static [&'static str]> {
    Some(match c {
        'ක' => &["k"],
        'ඛ' => &["kʰ"],
        'ග' => &["ɡ"],
        'ඝ' => &["ɡʰ"],
        'ඞ' => &["ŋ"],
        'ඟ' => &["ᵑɡ"],
        'ච' => &["tʃ"],
        'ඡ' => &["tʃ", "h"],
        'ජ' => &["dʒ"],
        'ඣ' => &["dʒʰ"],
        'ඤ' => &["ɲ"],
        'ඥ' => &["ɡ", "n"],
        'ට' => &["ʈ"],
        'ඨ' => &["ʈʰ"],
        'ඩ' | 'ඪ' => &["ɖ"],
        'ණ' => &["ɳ"],
        'ඬ' => &["ɳ", "ɖ"],
        'ත' => &["t"],
        'ථ' => &["tʰ"],
        'ද' => &["d"],
        'ධ' => &["dʰ"],
        'න' => &["n"],
        'ඳ' => &["ⁿd"],
        'ප' => &["p"],
        'ඵ' => &["pʰ"],
        'බ' => &["b"],
        'භ' => &["bʰ"],
        'ම' => &["m"],
        'ඹ' => &["ᵐb"],
        'ය' => &["j"],
        'ර' => &["ɹ"],
        'ල' => &["l"],
        'ව' => &["w"],
        'ශ' | 'ස' => &["s"],
        'ෂ' => &["ʃ"],
        'හ' => &["h"],
        'ළ' => &["ɭ"],
        'ෆ' => &["f"],
        _ => return None,
    })
}

/// Vowel sign -> (extra consonant, vowel).
fn vowel_sign(c: char) -> Option<(Option<&'static str>, &'static str)> {
    Some(match c {
        'ා' => (None, "aː"),
        'ැ' => (None, "æ"),
        'ෑ' => (None, "æː"),
        'ි' => (None, "i"),
        'ී' => (None, "iː"),
        'ු' => (None, "u"),
        'ූ' => (None, "uː"),
        'ෙ' => (None, "e"),
        'ේ' => (None, "eː"),
        'ෛ' => (None, "aɪ"),
        'ො' => (None, "o"),
        'ෝ' => (None, "oː"),
        'ෞ' => (None, "aʊ"),
        'ෘ' => (Some("ɹ"), "u"),
        'ෲ' => (Some("ɹ"), "uː"),
        _ => return None,
    })
}

fn vowel_letter(c: char) -> Option<(Option<&'static str>, &'static str)> {
    Some(match c {
        'අ' => (None, "ə"),
        'ආ' => (None, "aː"),
        'ඇ' => (None, "æ"),
        'ඈ' => (None, "æː"),
        'ඉ' => (None, "i"),
        'ඊ' => (None, "iː"),
        'උ' => (None, "u"),
        'ඌ' => (None, "uː"),
        'ඍ' => (Some("ɹ"), "u"),
        'ඎ' => (Some("ɹ"), "uː"),
        'එ' => (None, "e"),
        'ඒ' => (None, "eː"),
        'ඓ' => (None, "aɪ"),
        'ඔ' => (None, "o"),
        'ඕ' => (None, "oː"),
        'ඖ' => (None, "aʊ"),
        _ => return None,
    })
}

pub fn is_sinhala(c: char) -> bool {
    ('\u{0d80}'..='\u{0dff}').contains(&c) && c != '\u{0df4}'
}

/// Compose split vowel signs (ෙ + ් -> ේ) and drop signs that cannot be
/// pronounced: a second vowel sign or a hal on top of a vowel sign. eSpeak
/// reads those out by name ("al-kirima").
fn clean(word: &str) -> Vec<char> {
    let mut out: Vec<char> = Vec::new();
    for c in word.nfc() {
        let sign = vowel_sign(c).is_some() || c == HAL;
        if sign {
            match out.last() {
                Some(&p) if consonant(p).is_some() => {}
                _ => continue,
            }
        }
        if c == ZWJ && out.last() != Some(&HAL) {
            continue;
        }
        if is_sinhala(c) || c == ZWJ {
            out.push(c);
        }
    }
    while out.last() == Some(&ZWJ) {
        out.pop();
    }
    out
}

struct Unit {
    letter: char,
    onset: Vec<&'static str>,
    vowel: Option<&'static str>,
}

fn units(part: &[char]) -> Vec<Unit> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < part.len() {
        let c = part[i];
        let next = part.get(i + 1).copied();
        i += 1;
        if let Some(phones) = consonant(c) {
            let mut onset = phones.to_vec();
            let vowel = match next {
                Some(HAL) => {
                    i += 1;
                    None
                }
                Some(n) if vowel_sign(n).is_some() => {
                    i += 1;
                    let (extra, v) = vowel_sign(n).unwrap();
                    onset.extend(extra);
                    Some(v)
                }
                _ => Some("ə"),
            };
            out.push(Unit {
                letter: c,
                onset,
                vowel,
            });
        } else if let Some((extra, v)) = vowel_letter(c) {
            out.push(Unit {
                letter: c,
                onset: extra.into_iter().collect(),
                vowel: Some(v),
            });
        } else if c == 'ං' || c == 'ඃ' {
            let next_letter = next.unwrap_or(' ');
            let phone = match next_letter {
                _ if c == 'ඃ' => "h",
                'ක' | 'ඛ' | 'ග' | 'ඝ' | 'හ' => "ŋ",
                'ච' | 'ඡ' | 'ජ' | 'ඣ' => "ɲ",
                'ට' | 'ඨ' | 'ඩ' | 'ඪ' => "ɳ",
                _ => "m",
            };
            out.push(Unit {
                letter: c,
                onset: vec![phone],
                vowel: None,
            });
        }
    }
    out
}

fn part_to_word(part: &[char], style: Style) -> Word {
    let mut units = units(part);
    let count = units.len();
    let mut seen_vowel = false;
    for (k, unit) in units.iter_mut().enumerate() {
        if unit.vowel.is_none() {
            // Coda r is a trill/tap, not an approximant.
            if unit.letter == 'ර' {
                unit.onset = vec!["r"];
            }
            continue;
        }
        if unit.vowel == Some("ə") {
            if !seen_vowel && count > 1 {
                unit.vowel = Some("ɐ");
            } else if style == Style::Espeak && unit.letter == 'ව' && k + 1 == count && seen_vowel
            {
                unit.vowel = None;
                continue;
            }
        }
        seen_vowel = true;
    }
    let vowels = units.iter().filter(|u| u.vowel.is_some()).count();
    let mut word = Vec::new();
    let mut syllable = 0;
    for unit in units {
        word.extend(unit.onset.into_iter().map(|ipa| Phone {
            ipa,
            stress: 0,
            vowel: false,
        }));
        if let Some(ipa) = unit.vowel {
            let stress = match syllable {
                0 => 1,
                n if n % 2 == 0 && n + 1 < vowels => 2,
                _ => 0,
            };
            word.push(Phone {
                ipa,
                stress,
                vowel: true,
            });
            syllable += 1;
        }
    }
    word
}

/// Phonemes of one written word. `Style::Espeak` can return several words.
pub fn word(text: &str, style: Style) -> Vec<Word> {
    let chars = clean(text);
    let parts: Vec<Vec<char>> = match style {
        Style::Espeak => chars.split(|&c| c == ZWJ).map(|p| p.to_vec()).collect(),
        Style::Natural => vec![chars.into_iter().filter(|&c| c != ZWJ).collect()],
    };
    parts
        .iter()
        .map(|p| part_to_word(p, style))
        .filter(|w| !w.is_empty())
        .collect()
}

/// IPA string with stress marks in front of the vowels, as Piper expects.
pub fn to_ipa(words: &[Word]) -> String {
    let mut out = String::new();
    for (i, w) in words.iter().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        for p in w {
            match p.stress {
                1 => out.push('ˈ'),
                2 => out.push('ˌ'),
                _ => {}
            }
            out.push_str(p.ipa);
        }
    }
    out
}
