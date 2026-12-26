//! Written text -> speakable Sinhala: numbers, money, percent, acronyms,
//! and splitting into sentences.

use crate::g2p::is_sinhala;
use std::collections::HashMap;

const UNITS: [&str; 20] = [
    "බින්දුව", "එක", "දෙක", "තුන", "හතර", "පහ", "හය", "හත", "අට", "නවය", "දහය", "එකොළහ", "දොළහ",
    "දහතුන", "දාහතර", "පහළොව", "දහසය", "දාහත", "දහඅට", "දහනවය",
];
/// Forms used in front of සිය / දහස් / ලක්ෂ.
const JOINED: [&str; 20] = [
    "", "එක්", "දෙ", "තුන්", "හාර", "පන්", "හය", "හත්", "අට", "නව", "දස", "එකොළොස්", "දොළොස්",
    "දහතුන්", "දාහතර", "පහළොස්", "දහසය", "දාහත්", "දහඅට", "දහනව",
];
const TENS: [&str; 10] = ["", "", "විස්ස", "තිහ", "හතළිහ", "පනහ", "හැට", "හැත්තෑව", "අසූව", "අනූව"];
const TENS_JOINED: [&str; 10] = ["", "", "විසි", "තිස්", "හතළිස්", "පනස්", "හැට", "හැත්තෑ", "අසූ", "අනූ"];

fn under_100(n: u64) -> String {
    match n {
        0..=19 => UNITS[n as usize].into(),
        _ if n % 10 == 0 => TENS[(n / 10) as usize].into(),
        _ => format!("{}{}", TENS_JOINED[(n / 10) as usize], UNITS[(n % 10) as usize]),
    }
}

fn joined_under_100(n: u64) -> String {
    match n {
        0..=19 => JOINED[n as usize].into(),
        _ if n % 10 == 0 => TENS_JOINED[(n / 10) as usize].into(),
        _ => format!("{}{}", TENS_JOINED[(n / 10) as usize], JOINED[(n % 10) as usize]),
    }
}

fn hundreds_prefix(h: u64) -> String {
    match h {
        1 => "එකසිය".into(),
        _ => format!("{}සිය", JOINED[h as usize]),
    }
}

pub fn number(n: u64) -> String {
    let mut parts: Vec<String> = Vec::new();
    let mut rest = n;
    if rest >= 1_000_000 {
        parts.push(format!("මිලියන {}", number(rest / 1_000_000)));
        rest %= 1_000_000;
        if rest == 0 {
            return parts.join(" ");
        }
    }
    if rest >= 100_000 {
        let l = rest / 100_000;
        rest %= 100_000;
        parts.push(format!("{}ලක්ෂ{}", joined_under_100(l), if rest == 0 { "ය" } else { "" }));
    }
    if rest >= 1000 {
        let t = rest / 1000;
        rest %= 1000;
        parts.push(format!("{}{}", joined_under_100(t), if rest == 0 { "දහස" } else { "දහස්" }));
    }
    if rest >= 100 {
        let h = rest / 100;
        rest %= 100;
        if rest == 0 {
            parts.push(if n == 100 { "සියය".into() } else { format!("{}ය", hundreds_prefix(h)) });
        } else {
            parts.push(hundreds_prefix(h));
        }
    }
    if rest > 0 || parts.is_empty() {
        parts.push(under_100(rest));
    }
    parts.join(" ")
}

fn digits(s: &str) -> String {
    s.chars().filter_map(|c| c.to_digit(10)).map(|d| UNITS[d as usize]).collect::<Vec<_>>().join(" ")
}

/// "1,250.50" / "0771234567" / "12"
fn numeral(s: &str) -> String {
    let (whole, fraction) = match s.split_once('.') {
        Some((w, f)) => (w, Some(f)),
        None => (s, None),
    };
    let plain: String = whole.chars().filter(|c| *c != ',').collect();
    // Phone numbers and codes are read digit by digit.
    let mut out = if (plain.len() > 1 && plain.starts_with('0')) || plain.len() > 12 {
        digits(&plain)
    } else {
        number(plain.parse().unwrap_or(0))
    };
    if let Some(f) = fraction {
        out.push_str(" දශම ");
        out.push_str(&digits(f));
    }
    out
}

fn letter_name(c: char) -> &'static str {
    match c.to_ascii_uppercase() {
        'A' => "ඒ", 'B' => "බී", 'C' => "සී", 'D' => "ඩී", 'E' => "ඊ", 'F' => "එෆ්", 'G' => "ජී",
        'H' => "එච්", 'I' => "අයි", 'J' => "ජේ", 'K' => "කේ", 'L' => "එල්", 'M' => "එම්", 'N' => "එන්",
        'O' => "ඕ", 'P' => "පී", 'Q' => "කිව්", 'R' => "ආර්", 'S' => "එස්", 'T' => "ටී", 'U' => "යූ",
        'V' => "වී", 'W' => "ඩබ්ලිව්", 'X' => "එක්ස්", 'Y' => "වයි", 'Z' => "ඉසෙඩ්",
        _ => "",
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Token {
    Word(String),
    Mark(char),
}

pub struct Normalizer {
    pub lexicon: HashMap<String, String>,
}

impl Default for Normalizer {
    fn default() -> Self {
        let lexicon = [
            ("computer", "කොම්පියුටර්"), ("phone", "ෆෝන්"), ("mobile", "මොබයිල්"), ("internet", "ඉන්ටර්නෙට්"),
            ("online", "ඔන්ලයින්"), ("video", "වීඩියෝ"), ("facebook", "ෆේස්බුක්"), ("youtube", "යූටියුබ්"),
            ("whatsapp", "වට්ස්ඇප්"), ("google", "ගූගල්"), ("email", "ඊමේල්"), ("bus", "බස්"), ("app", "ඇප්"),
            ("website", "වෙබ්සයිට්"), ("web", "වෙබ්"), ("software", "සොෆ්ට්වෙයාර්"), ("rust", "රස්ට්"), ("ok", "ඕකේ"),
            ("km", "කිලෝමීටර්"), ("kg", "කිලෝග්‍රෑම්"), ("cm", "සෙන්ටිමීටර්"), ("m", "මීටර්"), ("g", "ග්‍රෑම්"),
        ];
        Self { lexicon: lexicon.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() }
    }
}

impl Normalizer {
    /// Tokens, plus the Latin words nobody taught us to say.
    pub fn tokens(&self, text: &str) -> (Vec<Token>, Vec<String>) {
        let c: Vec<char> = text.chars().collect();
        let (mut out, mut unknown) = (Vec::new(), Vec::new());
        let say = |out: &mut Vec<Token>, s: &str| out.extend(s.split_whitespace().map(|w| Token::Word(w.into())));
        let mut i = 0;
        let mut in_money = false;
        while i < c.len() {
            let start = i;
            let ch = c[i];
            // Money: රු. 250 / Rs. 250 / Rs 250
            let money = [vec!['ර', 'ු'], vec!['R', 's'], vec!['R', 'S']].iter().find_map(|m| {
                if !c[i..].starts_with(m) || (i > 0 && is_sinhala(c[i - 1])) {
                    return None;
                }
                let mut j = i + m.len();
                while j < c.len() && matches!(c[j], '.' | ' ' | '\u{a0}') {
                    j += 1;
                }
                (j < c.len() && c[j].is_ascii_digit()).then_some(j)
            });
            if let Some(j) = money {
                say(&mut out, "රුපියල්");
                i = j;
                in_money = true;
                continue;
            }
            if ch.is_ascii_digit() {
                while i < c.len()
                    && (c[i].is_ascii_digit()
                        || (matches!(c[i], ',' | '.') && c.get(i + 1).is_some_and(|d| d.is_ascii_digit())))
                {
                    i += 1;
                }
                // Clock times: 7:30, and 7.30 when a separate "ට" (at) follows.
                let hour: String = c[start..].iter().take_while(|x| x.is_ascii_digit()).collect();
                let at = start + hour.len();
                let minute: String = c[at..].iter().skip(1).take_while(|x| x.is_ascii_digit()).collect();
                let mut after = c[at..].iter().skip(1 + minute.len()).skip_while(|x| **x == ' ');
                let is_time = minute.len() == 2 && match c.get(at) {
                    Some(':') => true,
                    Some('.') => !in_money && after.next() == Some(&'ට') && after.next().is_none_or(|x| !is_sinhala(*x)),
                    _ => false,
                };
                let time = hour.parse::<u64>().ok().zip(minute.parse::<u64>().ok()).filter(|(h, m)| is_time && *h <= 24 && *m < 60);
                if time.is_some() {
                    i = at + 3;
                }
                let s: String = c[start..i].iter().collect();
                let several = s.matches('.').count() > 1;
                let cents = s.split_once('.').filter(|(_, f)| std::mem::take(&mut in_money) && f.len() == 2);
                in_money = false;
                let spoken = if let Some((h, m)) = time {
                    if m == 0 { number(h) } else { format!("{}යි {}", number(h), number(m)) }
                } else if let Some((whole, f)) = cents {
                    match f.parse() {
                        Ok(0) => numeral(whole),
                        Ok(n) => format!("{}යි සත {}", numeral(whole), number(n)),
                        Err(_) => numeral(&s),
                    }
                } else if several { s.split('.').map(numeral).collect::<Vec<_>>().join(" ") } else { numeral(&s) };
                if c.get(i) == Some(&'%') {
                    say(&mut out, "සියයට");
                    i += 1;
                }
                say(&mut out, &spoken);
                // "250 ක්", "5ට", "10යි": the ending belongs to the number word.
                let mut j = i;
                while c.get(j) == Some(&' ') {
                    j += 1;
                }
                let end = (j..c.len()).find(|&k| !is_sinhala(c[k])).unwrap_or(c.len());
                let ending: String = c[j..end].iter().collect();
                if ["ක්", "කට", "කි", "ට", "යි", "න්", "ම"].contains(&ending.as_str()) {
                    if let Some(Token::Word(w)) = out.last_mut() {
                        w.push_str(&ending);
                    }
                    i = end;
                }
                continue;
            }
            if is_sinhala(ch) {
                while i < c.len() && (is_sinhala(c[i]) || matches!(c[i], '\u{200d}' | '\u{200c}')) {
                    i += 1;
                }
                let s: String = c[start..i].iter().collect();
                match self.lexicon.get(&s) {
                    Some(v) => say(&mut out, v),
                    None => out.push(Token::Word(s)),
                }
                continue;
            }
            if ch.is_ascii_alphabetic() {
                while i < c.len() && c[i].is_ascii_alphabetic() {
                    i += 1;
                }
                let s: String = c[start..i].iter().collect();
                if let Some(v) = self.lexicon.get(&s).or_else(|| self.lexicon.get(&s.to_lowercase())) {
                    say(&mut out, v);
                } else if s.len() <= 6 && s.chars().all(|x| x.is_ascii_uppercase()) {
                    s.chars().for_each(|x| say(&mut out, letter_name(x)));
                } else {
                    unknown.push(s);
                }
                continue;
            }
            let mark = match ch {
                '.' | '…' | '\u{0df4}' | '\n' => Some('.'),
                ',' | '–' | '—' | '(' | ')' => Some(','),
                '?' | '!' | ';' | ':' => Some(ch),
                _ => None,
            };
            if let Some(m) = mark {
                if matches!(out.last(), Some(Token::Word(_))) {
                    out.push(Token::Mark(m));
                }
            }
            if ch == '+' { say(&mut out, "එකතු කිරීම") }
            if ch == '=' { say(&mut out, "සමානයි") }
            i += 1;
        }
        (out, unknown)
    }
}

/// Split tokens into utterances: at . ? !, and at a comma (or a word gap)
/// when a sentence grows past what the voice handles well.
pub fn sentences(tokens: Vec<Token>) -> Vec<Vec<Token>> {
    const SOFT: usize = 22;
    const HARD: usize = 40;
    let (mut out, mut now, mut words) = (Vec::new(), Vec::new(), 0);
    for t in tokens {
        let end = match &t {
            Token::Word(_) => {
                words += 1;
                words >= HARD
            }
            Token::Mark('.' | '?' | '!') => true,
            Token::Mark(_) => words >= SOFT,
        };
        now.push(t);
        if end {
            out.push(std::mem::take(&mut now));
            words = 0;
        }
    }
    out.push(now);
    out.retain(|s| s.iter().any(|t| matches!(t, Token::Word(_))));
    out
}
