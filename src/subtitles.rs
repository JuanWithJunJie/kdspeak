//! Sentence timings for SRT and WebVTT sidecar files.

/// One subtitle cue. Times are milliseconds from the start of the audio.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cue {
    pub start_ms: u32,
    pub end_ms: u32,
    pub text: String,
}

/// Subtitle file format.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Srt,
    Vtt,
}

impl Format {
    pub fn parse(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "srt" => Some(Self::Srt),
            "vtt" | "webvtt" => Some(Self::Vtt),
            _ => None,
        }
    }
}

/// Format cues as SRT or WebVTT.
pub fn format(cues: &[Cue], format: Format) -> String {
    match format {
        Format::Srt => format_srt(cues),
        Format::Vtt => format_vtt(cues),
    }
}

fn format_srt(cues: &[Cue]) -> String {
    let mut out = String::new();
    for (i, cue) in cues.iter().enumerate() {
        if i > 0 {
            out.push('\n');
        }
        out.push_str(&(i + 1).to_string());
        out.push('\n');
        out.push_str(&stamp(cue.start_ms, ','));
        out.push_str(" --> ");
        out.push_str(&stamp(cue.end_ms, ','));
        out.push('\n');
        out.push_str(cue.text.trim());
        out.push('\n');
    }
    out
}

fn format_vtt(cues: &[Cue]) -> String {
    let mut out = String::from("WEBVTT\n\n");
    for cue in cues {
        out.push_str(&stamp(cue.start_ms, '.'));
        out.push_str(" --> ");
        out.push_str(&stamp(cue.end_ms, '.'));
        out.push('\n');
        out.push_str(cue.text.trim());
        out.push_str("\n\n");
    }
    out
}

fn stamp(ms: u32, frac: char) -> String {
    let hours = ms / 3_600_000;
    let minutes = (ms / 60_000) % 60;
    let seconds = (ms / 1000) % 60;
    let millis = ms % 1000;
    format!("{hours:02}:{minutes:02}:{seconds:02}{frac}{millis:03}")
}

/// Build cues from sentence texts and durations in milliseconds.
pub fn cues_from_durations(sentences: &[(String, u32, u32)]) -> Vec<Cue> {
    sentences
        .iter()
        .filter(|(text, _, _)| !text.trim().is_empty())
        .map(|(text, start_ms, end_ms)| Cue {
            start_ms: *start_ms,
            end_ms: (*end_ms).max(*start_ms),
            text: text.trim().to_string(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_srt_and_vtt() {
        let cues = vec![Cue {
            start_ms: 0,
            end_ms: 1250,
            text: "ආයුබෝවන්".into(),
        }];
        let srt = format(&cues, Format::Srt);
        assert!(srt.contains("00:00:00,000 --> 00:00:01,250"), "{srt}");
        assert!(srt.contains("ආයුබෝවන්"));
        let vtt = format(&cues, Format::Vtt);
        assert!(vtt.starts_with("WEBVTT"));
        assert!(vtt.contains("00:00:00.000 --> 00:00:01.250"), "{vtt}");
        assert!(format(&[], Format::Srt).is_empty());
        assert_eq!(format(&[], Format::Vtt), "WEBVTT\n\n");
    }
}
