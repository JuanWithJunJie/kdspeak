//! Local HTTP server that keeps the voice loaded between requests.

use crate::engine::Tts;
use crate::wav::wav_bytes;
use serde_json::Value;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::time::Duration;

const MAX_BODY: usize = 1_000_000;

/// Bind `addr` and serve `POST /speak` until the process is stopped.
pub fn run(mut tts: Tts, addr: &str) -> Result<(), String> {
    let listener = TcpListener::bind(addr).map_err(|e| format!("bind {addr}: {e}"))?;
    eprintln!("KDSpeak listening on http://{addr}");
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                if let Err(error) = handle(stream, &mut tts) {
                    eprintln!("{error}");
                }
            }
            Err(error) => eprintln!("accept: {error}"),
        }
    }
    Ok(())
}

fn handle(mut stream: TcpStream, tts: &mut Tts) -> Result<(), String> {
    stream
        .set_read_timeout(Some(Duration::from_secs(30)))
        .map_err(|e| e.to_string())?;
    stream
        .set_write_timeout(Some(Duration::from_secs(30)))
        .map_err(|e| e.to_string())?;
    let request = match read_request(&mut stream) {
        Ok(request) => request,
        Err(error) => {
            let body = format!(r#"{{"error":{}}}"#, json_string(&error));
            stream
                .write_all(&json_response(400, &body))
                .map_err(|e| format!("write: {e}"))?;
            return Ok(());
        }
    };
    let response = route(&request, tts);
    stream
        .write_all(&response)
        .map_err(|e| format!("write: {e}"))?;
    Ok(())
}

struct Request {
    method: String,
    path: String,
    body: Vec<u8>,
}

fn read_request(stream: &mut TcpStream) -> Result<Request, String> {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 1024];
    loop {
        let n = stream.read(&mut tmp).map_err(|e| format!("read: {e}"))?;
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&tmp[..n]);
        if buf.windows(4).any(|w| w == b"\r\n\r\n") {
            break;
        }
        if buf.len() > 16_384 {
            return Err("headers too large".into());
        }
    }
    let header_end = buf
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or("incomplete request")?;
    let header_text =
        std::str::from_utf8(&buf[..header_end]).map_err(|_| "headers must be UTF-8")?;
    let mut lines = header_text.split("\r\n");
    let start = lines.next().ok_or("empty request")?;
    let mut parts = start.split_whitespace();
    let method = parts.next().unwrap_or("").to_string();
    let path = parts.next().unwrap_or("").to_string();
    let mut content_length = 0usize;
    for line in lines {
        let Some((name, value)) = line.split_once(':') else {
            continue;
        };
        if name.eq_ignore_ascii_case("content-length") {
            content_length = value.trim().parse().map_err(|_| "bad Content-Length")?;
        }
    }
    if content_length > MAX_BODY {
        return Err("body too large".into());
    }
    let mut body = buf[header_end + 4..].to_vec();
    while body.len() < content_length {
        let n = stream.read(&mut tmp).map_err(|e| format!("read: {e}"))?;
        if n == 0 {
            break;
        }
        body.extend_from_slice(&tmp[..n]);
        if body.len() > MAX_BODY {
            return Err("body too large".into());
        }
    }
    body.truncate(content_length);
    Ok(Request { method, path, body })
}

fn route(request: &Request, tts: &mut Tts) -> Vec<u8> {
    match (request.method.as_str(), request.path.as_str()) {
        ("GET", "/health") => json_response(200, r#"{"ok":true}"#),
        ("POST", "/speak") => speak(tts, &request.body),
        ("GET" | "POST", _) => json_response(404, r#"{"error":"not found"}"#),
        _ => json_response(405, r#"{"error":"method not allowed"}"#),
    }
}

fn speak(tts: &mut Tts, body: &[u8]) -> Vec<u8> {
    let parsed: Value = match serde_json::from_slice(body) {
        Ok(value) => value,
        Err(_) => return json_response(400, r#"{"error":"invalid JSON"}"#),
    };
    let Some(text) = parsed.get("text").and_then(Value::as_str) else {
        return json_response(400, r#"{"error":"text is required"}"#);
    };
    if text.trim().is_empty() {
        return json_response(400, r#"{"error":"text is required"}"#);
    }
    let saved = (tts.speed, tts.volume, tts.pitch);
    if let Some(speed) = parsed.get("speed").and_then(Value::as_f64) {
        tts.speed = speed as f32;
    }
    if let Some(volume) = parsed.get("volume").and_then(Value::as_f64) {
        tts.volume = volume as f32;
    }
    if let Some(pitch) = parsed.get("pitch").and_then(Value::as_f64) {
        tts.pitch = pitch as f32;
    }
    let result = tts.synthesize(text);
    tts.speed = saved.0;
    tts.volume = saved.1;
    tts.pitch = saved.2;
    match result {
        Ok(audio) => wav_response(&wav_bytes(tts.sample_rate, &audio)),
        Err(error) => json_response(500, &format!(r#"{{"error":{}}}"#, json_string(&error))),
    }
}

fn wav_response(wav: &[u8]) -> Vec<u8> {
    let mut out = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: audio/wav\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        wav.len()
    )
    .into_bytes();
    out.extend_from_slice(wav);
    out
}

fn json_response(status: u16, body: &str) -> Vec<u8> {
    let reason = match status {
        200 => "OK",
        400 => "Bad Request",
        404 => "Not Found",
        405 => "Method Not Allowed",
        _ => "Internal Server Error",
    };
    format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
    .into_bytes()
}

fn json_string(text: &str) -> String {
    serde_json::to_string(text).unwrap_or_else(|_| "\"error\"".into())
}

/// Returns 400 for bodies the server would reject before synthesis.
pub fn request_error_status(body: &[u8]) -> Option<u16> {
    match serde_json::from_slice::<Value>(body) {
        Ok(value)
            if value
                .get("text")
                .and_then(Value::as_str)
                .is_some_and(|text| !text.trim().is_empty()) =>
        {
            None
        }
        _ => Some(400),
    }
}
