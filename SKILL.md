---
name: pob-quant
description: Run A-share ETF market data fetching, IOPV premium circuit-breaker checks, 32-ETF discipline scanning (Ernest Chan 7 Laws + dedicated OHLC grid backtesting), multi-asset portfolio allocation, and capital/time guardrails via the zero-dependency `pob-quant` Rust CLI.
---

# pob-quant Skill

Use `pob-quant` whenever the user asks for A-share ETF screening, conditional-order parameters (Eastmoney / 东方财富), grid backtesting, IOPV premium checks, or multi-asset ETF portfolio allocation.

## Standard Workflow

1. **Refresh Market Data & Real-Time IOPV** (no Python required):
   ```bash
   pob-quant fetch --dir ./data
   ```
   Downloads front-adjusted daily bars for 32 liquid A-share ETFs plus `iopv.csv` (real-time IOPV premium/discount).

2. **Check Law 7 Discipline Guard** (optional, if user shares savings/expenses or asks during trading hours):
   ```bash
   pob-quant guard --liquid 300000 --expense 10000 --capital 50000 --time 16:30
   ```

3. **Scan 32-ETF Pool** (JSON for structured reasoning):
   ```bash
   pob-quant scan --dir ./data --capital 50000 --json
   ```
   - Respect `decision`: `ACTIONABLE` (trend conditional order), `GRID_ONLY` (use `grid_stats`, never trend stats), `REJECT_WAIT` (do not recommend buying; check `friction_warnings` for `IOPV 溢价熔断`).

4. **Run Multi-Asset Portfolio Engine** (recommended for diversified capital):
   ```bash
   pob-quant portfolio --dir ./data --capital 50000 --json
   ```
   Outputs 50% All-Weather Risk Parity + 50% Weekly Top-2 Momentum + Carver 6% dead-band buffer with exact 100-share lots and remaining cash.

## Hard Rules for Agents
- Never override an `IOPV 溢价熔断` (> 3.0% premium) or `REJECT_WAIT` verdict into a buy recommendation.
- Report real backtest metrics verbatim (including drawdown, Sharpe, and turnover).
- Always append a concise compliance disclaimer noting that outputs are quantitative calculations, not investment advice.
