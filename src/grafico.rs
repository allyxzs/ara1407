use crate::nucleo::{demo_setup, plan};

/// Deterministic SVG: SNR growth curve of the demo stack.
pub fn chart_svg() -> String {
    let p = plan(&demo_setup()).expect("demo plan");
    let max_snr = p.curve.iter().map(|c| c.snr).fold(0.0f64, f64::max);
    let mut s = String::from(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 860 420\" font-family=\"sans-serif\">\
         <rect width=\"860\" height=\"420\" rx=\"24\" fill=\"#070b14\"/>\
         <text x=\"36\" y=\"52\" fill=\"#eef4ff\" font-size=\"26\" font-weight=\"bold\">Stack SNR vs frames — demo (M42, Bortle 5)</text>",
    );
    for (i, c) in p.curve.iter().enumerate() {
        let y = 92 + i * 52;
        let w = c.snr / max_snr * 520.0;
        s.push_str(&format!(
            "<text x=\"36\" y=\"{}\" fill=\"#c9d6ee\" font-size=\"17\">{} frames</text>\
             <rect x=\"170\" y=\"{}\" width=\"{:.1}\" height=\"26\" rx=\"13\" fill=\"#38bdf8\"/>\
             <text x=\"{:.1}\" y=\"{}\" fill=\"#eef4ff\" font-size=\"16\">{:.2}</text>",
            y + 18, c.frames as i64, y, w, 182.0 + w, y + 18, c.snr
        ));
    }
    s.push_str("</svg>");
    s
}
