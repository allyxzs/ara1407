//! Minimal JSON helpers (no external crates): field extraction + escaping.
use crate::nucleo::Setup;

pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' || c == 'e' || c == 'E' || c == '+' {
            end = j + c.len_utf8();
        } else {
            break;
        }
    }
    rest[..end].parse().ok()
}

pub fn parse_setup(input: &str) -> Result<Setup, String> {
    Ok(Setup {
        target: field_str(input, "target").ok_or("missing target")?,
        bortle: field_num(input, "bortle").ok_or("missing bortle")?,
        exposure_sec: field_num(input, "exposureSec").ok_or("missing exposureSec")?,
        frames: field_num(input, "frames").ok_or("missing frames")?,
        iso: field_num(input, "iso").unwrap_or(800.0),
        focal_mm: field_num(input, "focalMm").ok_or("missing focalMm")?,
        aperture_mm: field_num(input, "apertureMm").ok_or("missing apertureMm")?,
        pixel_um: field_num(input, "pixelUm").ok_or("missing pixelUm")?,
        target_snr: field_num(input, "targetSnr").unwrap_or(30.0),
    })
}
