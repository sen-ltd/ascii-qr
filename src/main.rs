//! ascii-qr — render QR codes in the terminal with half-block characters.
//!
//! Pipeline: parse args → resolve text (positional arg or stdin) → encode
//! with the qrcode crate → render with our half-block printer → write to
//! stdout.
//!
//! Pure rendering lives in `render.rs` so unit tests can exercise it
//! without going through the qrcode encoder.

mod render;

use std::io::{self, Read, Write};
use std::process::ExitCode;

use clap::Parser;
use qrcode::{EcLevel, QrCode};

use crate::render::{render, Theme};

/// Render a QR code in your terminal using half-block characters.
#[derive(Parser, Debug)]
#[command(
    name = "ascii-qr",
    version,
    about = "Render QR codes in the terminal using half-block characters",
    long_about = "Encodes the given text into a QR code and prints it to stdout \
                  using ▀ ▄ █ block characters. Two QR modules per character row \
                  keep the result roughly square in a typical terminal cell."
)]
struct Cli {
    /// Text to encode. Reads from stdin if omitted.
    text: Option<String>,

    /// Error correction level: l (7%), m (15%), q (25%), h (30%).
    #[arg(long, value_name = "LEVEL", default_value = "m")]
    ec: String,

    /// Quiet-zone (border) size in modules. QR spec recommends 4; we
    /// default to 2 because the rendered output is already roomy.
    #[arg(long, default_value_t = 2)]
    border: usize,

    /// Invert: render light cells instead of dark cells. Useful on
    /// light-background terminals.
    #[arg(long)]
    invert: bool,
}

fn parse_ec(s: &str) -> Result<EcLevel, String> {
    match s.to_ascii_lowercase().as_str() {
        "l" | "low"      => Ok(EcLevel::L),
        "m" | "medium"   => Ok(EcLevel::M),
        "q" | "quartile" => Ok(EcLevel::Q),
        "h" | "high"     => Ok(EcLevel::H),
        other => Err(format!("invalid --ec value: {} (use l/m/q/h)", other)),
    }
}

fn read_text(arg: Option<String>) -> io::Result<String> {
    if let Some(s) = arg {
        return Ok(s);
    }
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf)?;
    Ok(buf.trim_end_matches(['\n', '\r']).to_string())
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    let ec = match parse_ec(&cli.ec) {
        Ok(v) => v,
        Err(e) => { eprintln!("error: {}", e); return ExitCode::from(2); }
    };

    let text = match read_text(cli.text) {
        Ok(s) => s,
        Err(e) => { eprintln!("error: failed to read input: {}", e); return ExitCode::FAILURE; }
    };

    if text.is_empty() {
        eprintln!("error: nothing to encode (empty text)");
        return ExitCode::from(2);
    }

    let code = match QrCode::with_error_correction_level(text.as_bytes(), ec) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("error: failed to encode QR: {}", e);
            return ExitCode::FAILURE;
        }
    };

    let width = code.width();
    let dark_at = |x: usize, y: usize| code[(x, y)] == qrcode::Color::Dark;
    let theme = if cli.invert { Theme::Inverted } else { Theme::Dark };
    let rendered = render(width, cli.border, theme, dark_at);

    let stdout = io::stdout();
    let mut h = stdout.lock();
    if h.write_all(rendered.as_bytes()).is_err() { return ExitCode::FAILURE; }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::parse_ec;
    use qrcode::EcLevel;

    #[test]
    fn parse_ec_accepts_short_and_long_forms() {
        for s in &["l", "L", "low"]      { assert_eq!(parse_ec(s).unwrap(), EcLevel::L); }
        for s in &["m", "M", "medium"]   { assert_eq!(parse_ec(s).unwrap(), EcLevel::M); }
        for s in &["q", "Q", "quartile"] { assert_eq!(parse_ec(s).unwrap(), EcLevel::Q); }
        for s in &["h", "H", "high"]     { assert_eq!(parse_ec(s).unwrap(), EcLevel::H); }
    }

    #[test]
    fn parse_ec_rejects_garbage() {
        assert!(parse_ec("xyz").is_err());
        assert!(parse_ec("").is_err());
    }
}
