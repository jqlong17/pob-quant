---
name: pob-quant
description: >-
  Deterministic, zero-dependency Rust CLI enforcing 7 quantitative trading discipline laws
  (Occam gate, friction/lot check, 60-day look-ahead audit, Triple-Barrier historical win rate,
  market regime & R:R >= 1.8 gate, Half-Kelly sizing, and Gym-Time Lock) before generating
  A-share conditional order plans. Use whenever an AI Agent needs to audit an A-share ETF/stock
  CSV, scan a universe for the highest-conviction conditional order, or check capital & trading-hour
  discipline without hallucinating prices or probabilities.
---

# `pob-quant` — AI-First Quantitative Discipline CLI

## When to Use
- Before proposing **any** A-share conditional order (buy trigger, stop-loss, take-profit, or grid range).
- To verify a strategy has **zero look-ahead bias** (60-day truncation audit) and positive **Triple-Barrier historical expectancy**.
- To enforce **refusal to trade** (`REJECT_WAIT`) during bear trends or low Reward-to-Risk (`R:R < 1.8`).
- To check personal capital cushion and intraday **Gym-Time Lock** (`09:30–15:00`).

## Commands (Always Prefer `--json` for AI Consumption)

### 1. Analyze a Single Ticker CSV
```bash
pob-quant analyze --csv <path/to/512890.csv> --code 512890 --capital 50000 --json
```
Expected CSV header: `date,open,close,high,low,volume,amount`.

### 2. Scan a Directory of ETFs / Stocks
```bash
pob-quant scan --dir <path/to/data_dir> --capital 50000 --json
```
Returns a JSON array sorted descending by composite `score`. Any ticker failing bear-trend, R:R, or look-ahead checks receives `decision: "REJECT_WAIT"` and `score: -100`.

### 3. Check Personal Discipline & Gym-Time Lock (Law 7)
```bash
pob-quant guard --liquid 300000 --expense 10000 --capital 50000 --time 10:30
```

## Agent Output Rules
1. Never override a `REJECT_WAIT` verdict into a left-side buy recommendation.
2. Always report `trades`, `winRate`, `expectancyPct`, `sharpe`, `maxDdPct`, `maxDddDays`, and `lookaheadPassed` verbatim from JSON output.
3. Always append a brief disclaimer: quantitative model calculation only, not investment advice.
