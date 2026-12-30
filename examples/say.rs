//! cargo run --release --example say -- voice.onnx voice.onnx.json "ආයුබෝවන්" out.wav
fn main() -> Result<(), Box<dyn std::error::Error>> {
    kdspeak::cli::run("say")
}
