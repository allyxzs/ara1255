<p align="center"><img src="assets/demo.gif" alt="ARA 1255 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1255 logo" width="120"></p>

# ARA 1255 — Gestor de Flujo de Caja

**Un río de entradas y salidas — procesos e indicadores organizados, solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1255/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1255 organiza procesos e indicadores de flujo de caja (familia ARA 12xx — Trabajo, Negocios y Producción). Diseño: verde esmeralda / río de caja con entradas y salidas.

- Interfaz trilingüe EN (predeterminado) / PT / ES con selector y preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG del propio código
- Solo biblioteca estándar, cero dependencias

## Interfaz

![ARA 1255](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Cómo ejecutarlo

Rust, standard library only.

```bash
./bin/ara1255 demo
./bin/ara1255 plan exemplo/lancamentos.json
./bin/ara1255 grafico assets/grafico.svg
./bin/ara1255 serve   # http://127.0.0.1:12550
make check
```

## Demo determinista

```text
ARA 1255 - Cash Flow Manager (demo, 2026-12-17)
balance 14450.00 · inflows 33700.00 · outflows 19250.00 · pending net 800.00
paid balance 13650.00 · 5/7 entries reconciled
categories:
- revenue +27600.00
- people -9800.00
- receivables +6100.00
- suppliers -5300.00
- facilities -2400.00
- taxes -1750.00
```

## Ejemplo de entrada

Consulta [`exemplo/`](exemplo/) — datos ficticios fijos (fecha de referencia 2026-12-17), totalmente sin conexión.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1255","porta":12550}` |
| GET | `/api/demo` | deterministic demo summary |
| POST | `/api/plan` | ejecuta el análisis principal sobre el JSON de entrada |

## Pruebas

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidad

Funciona solo en `127.0.0.1`, sin conexión, sin telemetría, sin CDN y sin nube. Tus datos nunca salen de tu máquina.

## Límites honestos

Es un organizador local de los números que proporcionas. **No** sustituye a un contador, asesor financiero ni registros oficiales, y sus indicadores son ilustrativos, no asesoramiento financiero. Confirma las decisiones con un profesional cualificado.

## Licencia

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
