use ara1407::grafico::chart_svg;
use ara1407::json::parse_setup;
use ara1407::nucleo::{demo_setup, plan, plan_json};
use ara1407::web::PAGE;

#[test]
fn demo_plan_numbers() {
    let p = plan(&demo_setup()).unwrap();
    assert_eq!(p.f_ratio, 5.0);
    assert!((p.image_scale - 1.939).abs() < 0.01);
    assert_eq!(p.total_minutes, 120.0);
    assert!(p.snr > 5.0 && p.snr < 60.0, "snr {}", p.snr);
    assert!(p.frames_needed >= 1.0);
    assert!((p.trailing_sec - 1.25).abs() < 0.01);
}

#[test]
fn darker_sky_and_more_frames_raise_snr() {
    let base = demo_setup();
    let mut dark = base.clone();
    dark.bortle = 2.0;
    assert!(plan(&dark).unwrap().snr > plan(&base).unwrap().snr);
    let mut more = base.clone();
    more.frames = 240.0;
    let ratio = plan(&more).unwrap().snr / plan(&base).unwrap().snr;
    assert!((ratio - 2.0).abs() < 0.05, "sqrt stacking ratio {ratio}");
}

#[test]
fn validation() {
    let mut s = demo_setup();
    s.bortle = 12.0;
    assert!(plan(&s).is_err());
    let mut s = demo_setup();
    s.frames = 0.0;
    assert!(plan(&s).is_err());
    let mut s = demo_setup();
    s.target = "  ".into();
    assert!(plan(&s).is_err());
}

#[test]
fn parse_example_and_json_out() {
    let raw = std::fs::read_to_string("exemplo/setup.json").unwrap();
    let setup = parse_setup(&raw).unwrap();
    assert_eq!(setup.focal_mm, 400.0);
    let json = plan_json(&plan(&setup).unwrap());
    assert!(json.contains("\"snr\""));
    assert!(json.contains("framesLabel"));
}

#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(), chart_svg());
    assert!(chart_svg().starts_with("<svg"));
}

#[test]
fn trilingual_page() {
    let start = PAGE.find("i18n-data").expect("i18n embedded");
    let json_start = PAGE[start..].find('>').unwrap() + start + 1;
    let json_end = PAGE[json_start..].find("</script>").unwrap() + json_start;
    let dicts = &PAGE[json_start..json_end];
    for lang in ["\"en\"", "\"pt\"", "\"es\""] {
        assert!(dicts.contains(lang), "missing {lang}");
    }
    // every EN key appears in all three dictionaries (same key set by construction)
    for key in ["\"title\"", "\"subtitle\"", "\"limits\"", "\"run\"", "\"f_bortle\""] {
        assert_eq!(dicts.matches(key).count(), 3, "key {key} not in 3 languages");
    }
    for s in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
              "localStorage.getItem(\"ara1407-lang\") || \"en\"",
              "localStorage.setItem(\"ara1407-lang\"", "<html lang=\"en\">"] {
        assert!(PAGE.contains(s), "page missing {s}");
    }
    assert!(!PAGE.contains("http://") && !PAGE.contains("https://"));
}

#[test]
fn readmes_link_each_other() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(f).unwrap();
        let head = &text[..text.len().min(400)];
        for other in ["README.md", "README.pt-BR.md", "README.es.md"] {
            if other != f {
                assert!(head.contains(other), "{f} must link {other} at the top");
            }
        }
        assert!(text.contains("assets/demo.gif"));
        assert!(text.contains("127.0.0.1:14070"));
    }
}
