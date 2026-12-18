**English** · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

# <img src="assets/logo.svg" width="42" alt="logo"> ARA 1407 — Astrophoto Planner

> Exposure, stacking and signal-to-noise planning on a camera-sensor grid.

## What it does

Give it target, Bortle sky, sub-exposure, frame count, ISO, focal length, aperture and pixel size: it computes f-ratio, image scale (arcsec/pixel), total integration time, an estimated stack SNR, how many frames your target SNR needs, and the untracked trailing limit (500 rule).

- f-ratio + image scale from your optics
- Stack SNR model with Bortle sky brightness
- Frames needed for a target SNR + SNR growth curve
- Trilingual UI (EN/PT/ES), local-first, zero external crates (Rust stdlib)

![print](assets/print.png)

## Demo (deterministic, offline)

```console
$ ./bin/ara1407 demo
ARA 1407 — Astrophoto Planner (demo: M42, Bortle 5)
- target Orion Nebula (M42) · f/5.0 · scale 1.939 arcsec/px
- total integration 120 min · estimated stack SNR 23.61
- frames needed for target SNR: 97 · untracked trailing limit 1.25 s (500 rule)
   10 frames -> SNR 9.64
   20 frames -> SNR 13.63
   40 frames -> SNR 19.28
   60 frames -> SNR 23.61
   90 frames -> SNR 28.92
  120 frames -> SNR 33.39
recommendation: more_integration
```

![grafico](assets/grafico.svg)

## Run it

```console
./bin/ara1407 demo
./bin/ara1407 plan exemplo/setup.json
./bin/ara1407 serve   # http://127.0.0.1:14070
```

Then open <http://127.0.0.1:14070> — English by default, with PT/ES
selector (preference saved in your browser).

## Local API

| Route | Description |
|---|---|
| `GET /` | Trilingual web UI (EN default, PT, ES) |
| `GET /api/health` | `{"ok":true,"agente":"ara1407","porta":14070}` |
| `GET /api/demo` | Deterministic demo result as JSON |
| `POST /api/plan` | Main computation with your JSON |

Example input: [`exemplo/setup.json`](exemplo/setup.json).

## Tests

```console
make check
```

## Privacy

Everything runs on your machine: the server binds only to `127.0.0.1:14070`, there is no telemetry, no CDN and no external network call. Your inputs never leave the computer.

## Honest limits

Simplified SNR model: no read noise, dark current, filters or processing. Compare plans with it; it does not guarantee the final image.

## License

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
