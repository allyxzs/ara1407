use std::process::ExitCode;

use ara1407::grafico::chart_svg;
use ara1407::json::parse_setup;
use ara1407::nucleo::{demo_setup, plan, Plan};
use ara1407::web::serve;

fn print_plan(p: &Plan, lang: &str) {
    let title = match lang {
        "pt" => "ARA 1407 — Planejador de Astrofotografia (demo: M42, Bortle 5)",
        "es" => "ARA 1407 — Planificador de Astrofotografía (demo: M42, Bortle 5)",
        _ => "ARA 1407 — Astrophoto Planner (demo: M42, Bortle 5)",
    };
    println!("{title}");
    println!("- target {} · f/{:.1} · scale {:.3} arcsec/px", p.target, p.f_ratio, p.image_scale);
    println!("- total integration {:.0} min · estimated stack SNR {:.2}", p.total_minutes, p.snr);
    println!("- frames needed for target SNR: {:.0} · untracked trailing limit {:.2} s (500 rule)",
             p.frames_needed, p.trailing_sec);
    for c in &p.curve {
        println!("  {:>3.0} frames -> SNR {:.2}", c.frames, c.snr);
    }
    println!("recommendation: {}", p.recommendation);
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut lang = "en";
    for w in args.windows(2) {
        if w[0] == "--lang" && (w[1] == "pt" || w[1] == "es") {
            lang = if w[1] == "pt" { "pt" } else { "es" };
        }
    }
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    let run = |setup| -> ExitCode {
        match plan(&setup) {
            Ok(p) => { print_plan(&p, lang); ExitCode::SUCCESS }
            Err(e) => { eprintln!("{e}"); ExitCode::FAILURE }
        }
    };
    match cmd {
        "--version" | "version" => { println!("ara1407 1.0.0"); ExitCode::SUCCESS }
        "demo" => run(demo_setup()),
        "plan" => {
            let Some(path) = args.get(1) else {
                eprintln!("usage: ara1407 plan exemplo/setup.json");
                return ExitCode::from(2);
            };
            match std::fs::read_to_string(path).map_err(|e| e.to_string())
                .and_then(|raw| parse_setup(&raw)) {
                Ok(setup) => run(setup),
                Err(e) => { eprintln!("{e}"); ExitCode::FAILURE }
            }
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            match std::fs::write(out, chart_svg()) {
                Ok(()) => { println!("wrote {out}"); ExitCode::SUCCESS }
                Err(e) => { eprintln!("{e}"); ExitCode::FAILURE }
            }
        }
        "serve" => match serve() {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => { eprintln!("{e}"); ExitCode::FAILURE }
        },
        _ => {
            eprintln!("commands: demo | plan <file.json> | grafico [out.svg] | serve | --version  [--lang en|pt|es]");
            ExitCode::from(2)
        }
    }
}
