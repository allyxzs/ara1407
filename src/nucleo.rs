//! Astrophoto planning core: f-ratio, image scale, stack SNR (simplified).

#[derive(Debug, Clone)]
pub struct Setup {
    pub target: String,
    pub bortle: f64,
    pub exposure_sec: f64,
    pub frames: f64,
    pub iso: f64,
    pub focal_mm: f64,
    pub aperture_mm: f64,
    pub pixel_um: f64,
    pub target_snr: f64,
}

#[derive(Debug, Clone)]
pub struct CurvePoint {
    pub frames: f64,
    pub snr: f64,
}

#[derive(Debug, Clone)]
pub struct Plan {
    pub target: String,
    pub f_ratio: f64,
    pub image_scale: f64, // arcsec per pixel
    pub total_minutes: f64,
    pub snr: f64,
    pub frames_needed: f64,
    pub trailing_sec: f64, // 500 rule, untracked
    pub recommendation: String,
    pub curve: Vec<CurvePoint>,
}

fn round(v: f64, places: i32) -> f64 {
    let m = 10f64.powi(places);
    (v * m).round() / m
}

/// Simplified SNR: signal grows with exposure and 1/f^2; sky noise grows
/// with Bortle brightness (~2.5x per class); stacking adds sqrt(frames).
fn snr_for(s: &Setup, frames: f64) -> f64 {
    let f_ratio = s.focal_mm / s.aperture_mm;
    let sky = 2.5f64.powf(s.bortle - 4.0); // relative to Bortle 4
    let per_frame = 2.2 * s.exposure_sec.sqrt() / f_ratio / sky.sqrt();
    per_frame * frames.sqrt()
}

pub fn plan(s: &Setup) -> Result<Plan, String> {
    if s.target.trim().is_empty() {
        return Err("target is required".into());
    }
    if !(1.0..=9.0).contains(&s.bortle) {
        return Err("bortle must be 1-9".into());
    }
    if s.exposure_sec <= 0.0 || s.exposure_sec > 3600.0 {
        return Err("exposureSec must be 1-3600".into());
    }
    if s.frames < 1.0 || s.frames > 100_000.0 {
        return Err("frames must be 1-100000".into());
    }
    if s.iso < 50.0 || s.iso > 409_600.0 {
        return Err("iso must be 50-409600".into());
    }
    if s.focal_mm <= 0.0 || s.aperture_mm <= 0.0 || s.pixel_um <= 0.0 {
        return Err("focalMm, apertureMm and pixelUm must be positive".into());
    }
    if s.target_snr <= 0.0 {
        return Err("targetSnr must be positive".into());
    }
    let f_ratio = s.focal_mm / s.aperture_mm;
    let image_scale = 206.265 * s.pixel_um / s.focal_mm;
    let snr = snr_for(s, s.frames);
    let per_frame = snr_for(s, 1.0);
    let frames_needed = ((s.target_snr / per_frame).powi(2)).ceil();
    let trailing_sec = 500.0 / s.focal_mm;
    let recommendation = if s.exposure_sec > trailing_sec * 20.0 && s.bortle >= 7.0 {
        "darker_sky"
    } else if frames_needed > s.frames * 2.0 {
        "more_frames"
    } else if snr >= s.target_snr {
        "good_plan"
    } else {
        "more_integration"
    }
    .to_string();
    let curve = [10.0, 20.0, 40.0, 60.0, 90.0, 120.0]
        .iter()
        .map(|&f| CurvePoint { frames: f, snr: round(snr_for(s, f), 2) })
        .collect();
    Ok(Plan {
        target: s.target.clone(),
        f_ratio: round(f_ratio, 2),
        image_scale: round(image_scale, 3),
        total_minutes: round(s.exposure_sec * s.frames / 60.0, 1),
        snr: round(snr, 2),
        frames_needed,
        trailing_sec: round(trailing_sec, 2),
        recommendation,
        curve,
    })
}

pub fn demo_setup() -> Setup {
    Setup {
        target: "Orion Nebula (M42)".into(),
        bortle: 5.0,
        exposure_sec: 120.0,
        frames: 60.0,
        iso: 800.0,
        focal_mm: 400.0,
        aperture_mm: 80.0,
        pixel_um: 3.76,
        target_snr: 30.0,
    }
}

pub fn plan_json(p: &Plan) -> String {
    let max_snr = p.curve.iter().map(|c| c.snr).fold(0.0f64, f64::max);
    let curve: Vec<String> = p
        .curve
        .iter()
        .map(|c| {
            format!(
                "{{\"frames\":{},\"framesLabel\":\"{} frames\",\"snr\":{},\"snrPct\":{}}}",
                c.frames,
                c.frames as i64,
                c.snr,
                round(c.snr / max_snr * 100.0, 1)
            )
        })
        .collect();
    format!(
        "{{\"target\":\"{}\",\"fRatio\":{},\"imageScaleArcsecPx\":{},\"totalMinutes\":{},\"snr\":{},\"framesNeeded\":{},\"trailingSec\":{},\"recommendation\":\"{}\",\"curve\":[{}]}}",
        crate::json::escape(&p.target),
        p.f_ratio,
        p.image_scale,
        p.total_minutes,
        p.snr,
        p.frames_needed,
        p.trailing_sec,
        p.recommendation,
        curve.join(",")
    )
}
