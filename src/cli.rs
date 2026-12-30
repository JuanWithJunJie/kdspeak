//! Shared command-line entry used by the `kdspeak` binary and the `say` example.

use crate::engine::Tts;
use crate::wav::wav_bytes;
use std::{
    env, fs,
    io::{self, Write},
    time::Instant,
};

const USAGE: &str = "\
usage: kdspeak [OPTIONS] MODEL CONFIG TEXT OUT.wav

Options:
  --speed <value>           Speech speed (default 1.0; larger is faster)
  --expressiveness <value>  Piper expressiveness from 0 to 1
  --volume <value>          Loudness (default 1.0; 0 is silence)
  --lexicon <file.json>     Extra pronunciations as a JSON object
  --singlish                Read unknown Latin words as romanised Sinhala
  --help                    Show this help

TEXT is the Sinhala (or mixed) text to speak. Use - or omit TEXT to read it from stdin.
Put -- before arguments to treat all following arguments as positional, for example text that starts with -.
OUT.wav is the output path. Use - to write the WAV to stdout.

The EXPRESSIVENESS environment variable is still read when --expressiveness is omitted.
";

#[derive(Debug)]
struct Args {
    model: String,
    config: String,
    text: String,
    out: String,
    speed: Option<f32>,
    expressiveness: Option<f32>,
    volume: Option<f32>,
    lexicon: Option<String>,
    singlish: bool,
}

fn parse_args(raw: impl IntoIterator<Item = String>) -> Result<Args, String> {
    let mut speed = None;
    let mut expressiveness = None;
    let mut volume = None;
    let mut lexicon = None;
    let mut singlish = false;
    let mut positional = Vec::new();
    let mut args = raw.into_iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--" => {
                positional.extend(args.by_ref());
                break;
            }
            "--help" | "-h" => return Err("help".into()),
            "--speed" => {
                let value = args.next().ok_or("--speed needs a value")?;
                speed = Some(
                    value
                        .parse()
                        .map_err(|_| format!("invalid --speed value: {value}"))?,
                );
            }
            "--expressiveness" => {
                let value = args.next().ok_or("--expressiveness needs a value")?;
                expressiveness = Some(
                    value
                        .parse()
                        .map_err(|_| format!("invalid --expressiveness value: {value}"))?,
                );
            }
            "--volume" => {
                let value = args.next().ok_or("--volume needs a value")?;
                volume = Some(
                    value
                        .parse()
                        .map_err(|_| format!("invalid --volume value: {value}"))?,
                );
            }
            "--lexicon" => {
                lexicon = Some(args.next().ok_or("--lexicon needs a file path")?);
            }
            "--singlish" => singlish = true,
            other if other.starts_with("--speed=") => {
                let value = &other["--speed=".len()..];
                speed = Some(
                    value
                        .parse()
                        .map_err(|_| format!("invalid --speed value: {value}"))?,
                );
            }
            other if other.starts_with("--expressiveness=") => {
                let value = &other["--expressiveness=".len()..];
                expressiveness = Some(
                    value
                        .parse()
                        .map_err(|_| format!("invalid --expressiveness value: {value}"))?,
                );
            }
            other if other.starts_with("--volume=") => {
                let value = &other["--volume=".len()..];
                volume = Some(
                    value
                        .parse()
                        .map_err(|_| format!("invalid --volume value: {value}"))?,
                );
            }
            other if other.starts_with("--lexicon=") => {
                lexicon = Some(other["--lexicon=".len()..].to_string());
            }
            other if other.starts_with('-') && other != "-" => {
                return Err(format!("unknown option {other}\n{USAGE}"));
            }
            other => positional.push(other.to_string()),
        }
    }
    let (model, config, text, out) = match positional.as_slice() {
        [model, config, text, out] => (model.clone(), config.clone(), text.clone(), out.clone()),
        [model, config, out] => (model.clone(), config.clone(), "-".into(), out.clone()),
        _ => return Err(USAGE.into()),
    };
    Ok(Args {
        model,
        config,
        text,
        out,
        speed,
        expressiveness,
        volume,
        lexicon,
        singlish,
    })
}

fn read_text(text: &str) -> Result<String, Box<dyn std::error::Error>> {
    if text != "-" {
        return Ok(text.to_string());
    }
    let mut buf = String::new();
    io::Read::read_to_string(&mut io::stdin(), &mut buf)?;
    Ok(buf)
}

/// Run the command-line synthesizer. `program` is only used in messages.
pub fn run(program: &str) -> Result<(), Box<dyn std::error::Error>> {
    let parsed = match parse_args(env::args().skip(1)) {
        Ok(args) => args,
        Err(msg) if msg == "help" => {
            print!(
                "{}",
                USAGE.replace("usage: kdspeak", &format!("usage: {program}"))
            );
            return Ok(());
        }
        Err(msg) => {
            return Err(msg
                .replace("usage: kdspeak", &format!("usage: {program}"))
                .into())
        }
    };
    let mut tts = Tts::new(
        fs::read(&parsed.model)?,
        &fs::read_to_string(&parsed.config)?,
    )?;
    if let Some(speed) = parsed.speed {
        tts.speed = speed;
    }
    if let Some(volume) = parsed.volume {
        tts.volume = volume;
    }
    if let Some(expressiveness) = parsed.expressiveness {
        tts.expressiveness = Some(expressiveness);
    } else if let Ok(e) = env::var("EXPRESSIVENESS") {
        tts.expressiveness = Some(e.parse()?);
    }
    if let Some(path) = parsed.lexicon {
        tts.normalizer
            .load_lexicon_json(&fs::read_to_string(path)?)?;
    }
    if parsed.singlish {
        tts.set_singlish(true);
    }
    let text = read_text(&parsed.text)?;
    let to_stdout = parsed.out == "-";
    let mut log: Box<dyn Write> = if to_stdout {
        Box::new(io::stderr())
    } else {
        Box::new(io::stdout())
    };
    let (plan, skipped) = tts.plan(&text);
    for s in &plan {
        writeln!(log, "{}", tts.ipa(s))?;
    }
    if !skipped.is_empty() {
        writeln!(log, "skipped (add to the lexicon): {skipped:?}")?;
    }
    let start = Instant::now();
    let audio = tts.synthesize(&text)?;
    let (took, long) = (
        start.elapsed().as_secs_f32(),
        audio.len() as f32 / tts.sample_rate as f32,
    );
    writeln!(log, "{long:.2} s of speech in {took:.2} s")?;
    let wav = wav_bytes(tts.sample_rate, &audio);
    if to_stdout {
        io::stdout().write_all(&wav)?;
    } else {
        fs::write(&parsed.out, wav)?;
    }
    Ok(())
}

/// Parse-only helper for tests.
pub fn parse_for_test(args: &[&str]) -> Result<(), String> {
    parse_args(args.iter().map(|s| s.to_string())).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Args, String> {
        parse_args(args.iter().map(|s| s.to_string()))
    }

    #[test]
    fn keeps_positional_form() {
        let a = parse(&["voice.onnx", "voice.onnx.json", "ආයුබෝවන්", "out.wav"]).unwrap();
        assert_eq!(a.model, "voice.onnx");
        assert_eq!(a.config, "voice.onnx.json");
        assert_eq!(a.text, "ආයුබෝවන්");
        assert_eq!(a.out, "out.wav");
        assert_eq!(a.speed, None);
        assert_eq!(a.expressiveness, None);
        assert_eq!(a.volume, None);
    }

    #[test]
    fn reads_flags_and_stdout_path() {
        let a = parse(&[
            "--speed",
            "1.2",
            "--expressiveness=0.2",
            "--volume",
            "0.5",
            "--lexicon",
            "words.json",
            "voice.onnx",
            "voice.onnx.json",
            "ආයුබෝවන්",
            "-",
        ])
        .unwrap();
        assert_eq!(a.speed, Some(1.2));
        assert_eq!(a.expressiveness, Some(0.2));
        assert_eq!(a.volume, Some(0.5));
        assert_eq!(a.lexicon.as_deref(), Some("words.json"));
        assert_eq!(a.out, "-");
    }
}
