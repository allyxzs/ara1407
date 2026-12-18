[English](README.md) · **Português** · [Español](README.es.md)

![demo](assets/demo.gif)

# <img src="assets/logo.svg" width="42" alt="logo"> ARA 1407 — Planejador de Astrofotografia

> Planejamento de exposição, empilhamento e relação sinal-ruído numa grade de sensor de câmera.

## O que faz

Informe alvo, céu Bortle, subexposição, número de quadros, ISO, distância focal, abertura e tamanho do pixel: ele calcula razão focal, escala de imagem (arcsec/pixel), tempo total de integração, SNR estimado do empilhamento, quantos quadros o SNR alvo exige e o limite sem acompanhamento (regra dos 500).

- Razão focal + escala de imagem da sua óptica
- Modelo de SNR com brilho do céu Bortle
- Quadros para o SNR alvo + curva de crescimento
- Interface trilíngue (EN/PT/ES), local-first, zero crates externas (stdlib Rust)

![print](assets/print.png)

## Demo (determinística, offline)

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

## Como rodar

```console
./bin/ara1407 demo
./bin/ara1407 plan exemplo/setup.json
./bin/ara1407 serve   # http://127.0.0.1:14070
```

Then open <http://127.0.0.1:14070> — English by default, with PT/ES
selector (preference saved in your browser).

## API local

| Rota | Descrição |
|---|---|
| `GET /` | Interface web trilíngue (EN padrão, PT, ES) |
| `GET /api/health` | `{"ok":true,"agente":"ara1407","porta":14070}` |
| `GET /api/demo` | Resultado da demo determinística em JSON |
| `POST /api/plan` | Cálculo principal com o seu JSON |

Example input: [`exemplo/setup.json`](exemplo/setup.json).

## Testes

```console
make check
```

## Privacidade

Tudo roda na sua máquina: o servidor escuta só em `127.0.0.1:14070`, sem telemetria, sem CDN e sem chamadas externas. Suas entradas nunca saem do computador.

## Limites honestos

Modelo simplificado de SNR: sem ruído de leitura, corrente escura, filtros ou processamento. Compare planos com ele; não garante a imagem final.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
