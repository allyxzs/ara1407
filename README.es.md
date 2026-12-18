[English](README.md) · [Português](README.pt-BR.md) · **Español**

![demo](assets/demo.gif)

# <img src="assets/logo.svg" width="42" alt="logo"> ARA 1407 — Planificador de Astrofotografía

> Planificación de exposición, apilado y relación señal-ruido en una rejilla de sensor de cámara.

## Qué hace

Indica objetivo, cielo Bortle, subexposición, número de fotogramas, ISO, focal, apertura y tamaño de píxel: calcula relación focal, escala de imagen (arcsec/píxel), tiempo total de integración, SNR estimado del apilado, cuántos fotogramas exige tu SNR objetivo y el límite sin seguimiento (regla de 500).

- Relación focal + escala de imagen de tu óptica
- Modelo de SNR con brillo del cielo Bortle
- Fotogramas para el SNR objetivo + curva de crecimiento
- Interfaz trilingüe (EN/PT/ES), local-first, cero crates externas (stdlib Rust)

![print](assets/print.png)

## Demo (determinista, sin conexión)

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

## Cómo ejecutarlo

```console
./bin/ara1407 demo
./bin/ara1407 plan exemplo/setup.json
./bin/ara1407 serve   # http://127.0.0.1:14070
```

Then open <http://127.0.0.1:14070> — English by default, with PT/ES
selector (preference saved in your browser).

## API local

| Ruta | Descripción |
|---|---|
| `GET /` | Interfaz web trilingüe (EN por defecto, PT, ES) |
| `GET /api/health` | `{"ok":true,"agente":"ara1407","porta":14070}` |
| `GET /api/demo` | Resultado de la demo determinista en JSON |
| `POST /api/plan` | Cálculo principal con tu JSON |

Example input: [`exemplo/setup.json`](exemplo/setup.json).

## Pruebas

```console
make check
```

## Privacidad

Todo corre en tu máquina: el servidor escucha solo en `127.0.0.1:14070`, sin telemetría, sin CDN y sin llamadas externas. Tus datos nunca salen de la computadora.

## Límites honestos

Modelo simplificado de SNR: sin ruido de lectura, corriente oscura, filtros ni procesado. Compara planes con él; no garantiza la imagen final.

## Licencia

MIT © 2026 allyxzs. Ver [LICENSE](LICENSE).
