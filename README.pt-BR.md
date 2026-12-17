<p align="center"><img src="assets/demo.gif" alt="ARA 1255 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1255 logo" width="120"></p>

# ARA 1255 — Gestor de Fluxo de Caixa

**Um rio de entradas e saídas — processos e indicadores organizados, só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1255/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1255 organiza processos e indicadores de fluxo de caixa (família ARA 12xx — Trabalho, Negócios & Produção). Layout: verde-esmeralda / rio de caixa com entradas e saídas.

- Interface trilíngue EN (padrão) / PT / ES com seletor e preferência salva
- CLI + API JSON local, demo determinística offline, gráfico SVG do próprio código
- Só biblioteca padrão, zero dependências

## Interface

![ARA 1255](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Como rodar

Rust, standard library only.

```bash
./bin/ara1255 demo
./bin/ara1255 plan exemplo/lancamentos.json
./bin/ara1255 grafico assets/grafico.svg
./bin/ara1255 serve   # http://127.0.0.1:12550
make check
```

## Demo determinística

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

## Exemplo de entrada

Veja [`exemplo/`](exemplo/) — dados fictícios fixos (data de referência 2026-12-17), totalmente offline.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1255","porta":12550}` |
| GET | `/api/demo` | deterministic demo summary |
| POST | `/api/plan` | executa a análise principal sobre o JSON de entrada |

## Testes

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidade

Roda só em `127.0.0.1`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina.

## Limites honestos

É um organizador local dos números que você fornece. **Não** substitui contador, consultor financeiro nem registros oficiais, e seus indicadores são ilustrativos, não recomendação financeira. Confirme decisões com um profissional qualificado.

## Licença

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
