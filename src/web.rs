//! Trilingual page for ARA 1407 (EN default, PT, ES) + tiny HTTP server.
pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1407 — Astrophoto Planner</title>
<style>
:root{--acc:#38bdf8}
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 10% -10%,#38bdf833,transparent),radial-gradient(800px 520px at 110% 110%,#38bdf822,transparent),#070b14;color:#eef4ff}
.wrap{max-width:1160px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#dbeafe;font-weight:700;cursor:pointer}
.pill button.on{background:var(--acc);color:#0b1020}
h1{font-size:clamp(30px,5vw,52px);margin:18px 0 4px}.sub{color:#b9c7de;max-width:760px;line-height:1.55}
.card{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:26px;padding:22px;backdrop-filter:blur(14px);margin-top:18px}
.hero{border-radius:18px;background-image:linear-gradient(rgba(255,255,255,.06) 1px,transparent 1px),linear-gradient(90deg,rgba(255,255,255,.06) 1px,transparent 1px);background-size:26px 26px}.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(240px,1fr));gap:16px}
.big{font-size:clamp(44px,8vw,76px);font-weight:900;color:var(--acc);line-height:1}
.row{display:flex;flex-wrap:wrap;gap:8px 14px;justify-content:space-between;align-items:center;padding:13px 16px;border-radius:16px;background:rgba(255,255,255,.06);margin-top:10px}
.bar{height:10px;border-radius:99px;background:rgba(255,255,255,.15);margin-top:8px;overflow:hidden;flex:1 1 140px}
.bar i{display:block;height:100%;background:linear-gradient(90deg,var(--acc),#fff)}
label{display:block;margin-top:12px;color:#c9d6ee;font-size:14px}
input,select,textarea{width:100%;margin-top:6px;border-radius:14px;border:1px solid rgba(255,255,255,.22);background:#0b1220;color:#eef4ff;padding:11px 13px;font-size:16px}
textarea{min-height:150px;font-family:monospace;font-size:13px}
.btn{border:0;border-radius:999px;padding:12px 24px;font-weight:800;background:var(--acc);color:#0b1020;cursor:pointer;margin-top:16px}
.note{color:#9fb2cf;font-size:14px;line-height:1.55;margin-top:16px}
.chip{border:1px solid var(--acc);color:var(--acc);border-radius:999px;padding:3px 12px;font-size:13px;font-weight:700}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1407</strong><span class="chip" data-i18n="badge"></span></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<section class="card hero"><svg viewBox="0 0 720 160" style="width:100%;max-width:720px" aria-hidden="true"><rect x="160" y="18" width="400" height="124" rx="10" fill="none" stroke="#38bdf8" stroke-width="3"/><g stroke="#38bdf8" opacity=".45"><line x1="200" y1="18" x2="200" y2="142"/><line x1="240" y1="18" x2="240" y2="142"/><line x1="280" y1="18" x2="280" y2="142"/><line x1="320" y1="18" x2="320" y2="142"/><line x1="360" y1="18" x2="360" y2="142"/><line x1="400" y1="18" x2="400" y2="142"/><line x1="440" y1="18" x2="440" y2="142"/><line x1="480" y1="18" x2="480" y2="142"/><line x1="520" y1="18" x2="520" y2="142"/><line x1="160" y1="49" x2="560" y2="49"/><line x1="160" y1="80" x2="560" y2="80"/><line x1="160" y1="111" x2="560" y2="111"/></g><circle cx="360" cy="80" r="30" fill="#38bdf8" opacity=".85"/><circle cx="360" cy="80" r="52" fill="none" stroke="#fff" stroke-width="2" stroke-dasharray="6 6"/><g fill="#fff"><circle cx="220" cy="50" r="3"/><circle cx="500" cy="115" r="3"/><circle cx="455" cy="45" r="2.5"/></g></svg><div class="big" id="heroValue">–</div><p class="note" data-i18n="heroLabel"></p></section>
<div class="grid">
<section class="card"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p><label><span data-i18n="f_target"></span><input id="in_target" type="text" value="Orion Nebula (M42)"></label><label><span data-i18n="f_bortle"></span><input id="in_bortle" type="number" step="1" value="5"></label><label><span data-i18n="f_exposureSec"></span><input id="in_exposureSec" type="number" step="1" value="120"></label><label><span data-i18n="f_frames"></span><input id="in_frames" type="number" step="1" value="60"></label><label><span data-i18n="f_iso"></span><input id="in_iso" type="number" step="1" value="800"></label><label><span data-i18n="f_focalMm"></span><input id="in_focalMm" type="number" step="1" value="400"></label><label><span data-i18n="f_apertureMm"></span><input id="in_apertureMm" type="number" step="1" value="80"></label><label><span data-i18n="f_pixelUm"></span><input id="in_pixelUm" type="number" step="0.01" value="3.76"></label><label><span data-i18n="f_targetSnr"></span><input id="in_targetSnr" type="number" step="1" value="30"></label>
<button class="btn" id="run" data-i18n="run"></button><p id="msg" class="note"></p></section>
<section class="card"><h2 data-i18n="results"></h2><div id="rows"></div></section>
</div>
<p class="note" data-i18n="limits"></p></div>
<script id="i18n-data" type="application/json">{"en": {"badge": "sensor grid", "title": "Astrophoto Planner", "subtitle": "A camera-sensor grid for planning astro photos: exposure, stacking and signal-to-noise from your focal length, aperture, pixel size and sky brightness (Bortle). Local and private.", "heroLabel": "estimated signal-to-noise of this stack", "try": "Plan your stack", "tryhint": "Set target, Bortle sky, sub-exposure, frames and optics; the planner recomputes locally.", "run": "Compute the plan", "results": "SNR growth as frames stack up", "limits": "Honest limits: a simplified SNR model (no read noise, dark current, filters or processing). Use it to compare plans, not as a guarantee of the final image.", "ok": "Plan updated.", "err": "Invalid input — check the numbers.", "f_target": "Target", "f_bortle": "Bortle sky (1–9)", "f_exposureSec": "Sub-exposure (seconds)", "f_frames": "Frames", "f_iso": "ISO", "f_focalMm": "Focal length (mm)", "f_apertureMm": "Aperture (mm)", "f_pixelUm": "Pixel size (µm)", "f_targetSnr": "Target SNR", "m_snr": "SNR"}, "pt": {"badge": "grade do sensor", "title": "Planejador de Astrofotografia", "subtitle": "Uma grade de sensor de câmera para planejar astrofotos: exposição, empilhamento e relação sinal-ruído a partir de distância focal, abertura, tamanho do pixel e brilho do céu (Bortle). Local e privado.", "heroLabel": "relação sinal-ruído estimada deste empilhamento", "try": "Planeje seu empilhamento", "tryhint": "Defina alvo, céu Bortle, subexposição, quadros e óptica; o planejador recalcula localmente.", "run": "Calcular o plano", "results": "Crescimento do SNR ao empilhar quadros", "limits": "Limites honestos: modelo simplificado de SNR (sem ruído de leitura, corrente escura, filtros ou processamento). Use para comparar planos, não como garantia da imagem final.", "ok": "Plano atualizado.", "err": "Entrada inválida — confira os números.", "f_target": "Alvo", "f_bortle": "Céu Bortle (1–9)", "f_exposureSec": "Subexposição (segundos)", "f_frames": "Quadros", "f_iso": "ISO", "f_focalMm": "Distância focal (mm)", "f_apertureMm": "Abertura (mm)", "f_pixelUm": "Tamanho do pixel (µm)", "f_targetSnr": "SNR alvo", "m_snr": "SNR"}, "es": {"badge": "rejilla del sensor", "title": "Planificador de Astrofotografía", "subtitle": "Una rejilla de sensor de cámara para planificar astrofotos: exposición, apilado y relación señal-ruido desde tu focal, apertura, tamaño de píxel y brillo del cielo (Bortle). Local y privado.", "heroLabel": "relación señal-ruido estimada de este apilado", "try": "Planifica tu apilado", "tryhint": "Define objetivo, cielo Bortle, subexposición, fotogramas y óptica; el planificador recalcula localmente.", "run": "Calcular el plan", "results": "Crecimiento del SNR al apilar fotogramas", "limits": "Límites honestos: modelo simplificado de SNR (sin ruido de lectura, corriente oscura, filtros ni procesado). Úsalo para comparar planes, no como garantía de la imagen final.", "ok": "Plan actualizado.", "err": "Entrada no válida: revisa los números.", "f_target": "Objetivo", "f_bortle": "Cielo Bortle (1–9)", "f_exposureSec": "Subexposición (segundos)", "f_frames": "Fotogramas", "f_iso": "ISO", "f_focalMm": "Distancia focal (mm)", "f_apertureMm": "Apertura (mm)", "f_pixelUm": "Tamaño de píxel (µm)", "f_targetSnr": "SNR objetivo", "m_snr": "SNR"}}</script>
<script>
const I18N=JSON.parse(document.getElementById("i18n-data").textContent);
const FIELDS=[{"key": "target", "type": "text"}, {"key": "bortle", "type": "number"}, {"key": "exposureSec", "type": "number"}, {"key": "frames", "type": "number"}, {"key": "iso", "type": "number"}, {"key": "focalMm", "type": "number"}, {"key": "apertureMm", "type": "number"}, {"key": "pixelUm", "type": "number"}, {"key": "targetSnr", "type": "number"}];
let lang=localStorage.getItem("ara1407-lang") || "en"; if(!I18N[lang])lang="en";
let data=null;
function fmt(v){return typeof v==="number"?(Math.round(v*100)/100).toString():String(v);}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]||e.dataset.i18n);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function render(){const t=I18N[lang];
 document.getElementById("heroValue").textContent=fmt(data["snr"]);
 const items=data["curve"]||[];
 document.getElementById("rows").innerHTML=items.map(it=>{
   const meta=["snr"].map(k=>'<span>'+(t["m_"+k]||k)+': <strong>'+(t[it[k]]||fmt(it[k]))+'</strong></span>').join("");
   const bar=it["snrPct"]!==undefined?'<div class="bar"><i style="width:'+Math.max(0,Math.min(100,it["snrPct"]))+'%"></i></div>':"";
   return '<div class="row"><strong>'+it["framesLabel"]+'</strong>'+meta+bar+'</div>';}).join("");}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1407-lang",lang);apply();});
document.getElementById("run").onclick=async()=>{try{
 let payload;
 const ta=document.getElementById("input");
 if(ta){payload=JSON.parse(ta.value);}
 else{payload={};FIELDS.forEach(f=>{const el=document.getElementById("in_"+f.key);
   payload[f.key]=f.type==="number"?parseFloat(el.value):el.value;});}
 const r=await fetch("/api/plan",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(payload)});
 if(!r.ok)throw 0; data=await r.json(); render();
 document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
apply();
</script></body></html>
"##;
use std::io::{Read, Write};
use std::net::TcpListener;

use crate::json::parse_setup;
use crate::nucleo::{demo_setup, plan, plan_json};

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let head = format!(
        "HTTP/1.1 {code}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body.as_bytes());
}

pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:14070")?;
    println!("ARA 1407 Astrophoto Planner at http://127.0.0.1:14070");
    for stream in listener.incoming() {
        let mut stream = match stream {
            Ok(s) => s,
            Err(_) => continue,
        };
        let mut buf = [0u8; 16384];
        let n = stream.read(&mut buf).unwrap_or(0);
        let req = String::from_utf8_lossy(&buf[..n]).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
        if first.starts_with("GET /api/health") {
            respond(&mut stream, "200 OK", "application/json",
                    "{\"ok\":true,\"agente\":\"ara1407\",\"porta\":14070}");
        } else if first.starts_with("GET /api/demo") {
            let p = plan(&demo_setup()).expect("demo");
            respond(&mut stream, "200 OK", "application/json", &plan_json(&p));
        } else if first.starts_with("POST /api/plan") {
            match parse_setup(body).and_then(|s| plan(&s)) {
                Ok(p) => respond(&mut stream, "200 OK", "application/json", &plan_json(&p)),
                Err(e) => respond(&mut stream, "400 Bad Request", "application/json",
                                   &format!("{{\"error\":\"{}\"}}", crate::json::escape(&e))),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index.html") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}");
        }
    }
    Ok(())
}
