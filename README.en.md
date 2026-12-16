<p align="center">
  <img src="assets/hero.jpg" alt="pob-quant hero banner" width="100%" />
</p>

<h1 align="center">pob-quant</h1>

<p align="center">
  <strong>Zero-Dependency, Single-Binary, AI-First Quantitative Discipline & Portfolio CLI for China A-Share ETFs (Rust)</strong>
</p>

<p align="center">
  <a href="README.md">中文文档</a> · <a href="README.en.md">English</a> · <a href="SKILL.md">AI Agent SKILL.md</a>
</p>

---

## What's New in v0.2.0

1. **Built-in Market Fetcher + IOPV Premium Circuit Breaker (`pob-quant fetch`)**: Zero Python required. Fetches front-adjusted daily OHLCV bars for **32 liquid China A-Share ETFs** (broad-based, dividend, tech, consumer, healthcare, financials, cyclicals, commodities, cross-border QDII, and treasury bonds) plus real-time IOPV premium/discount rates. Automatically halts (`REJECT_WAIT`) any ETF trading at **> 3.0% premium** over IOPV.
2. **Dedicated Path-Dependent OHLC Grid Backtester**: `GRID_ONLY` verdicts run an authentic 4-grid conditional-order simulation (0.05% fee, ¥5 min commission, 100-share lots, -5% box-break circuit breaker) instead of trend Triple-Barrier metrics.
3. **Multi-Asset Portfolio Engine (`pob-quant portfolio`)**: Combines **50% All-Weather Risk Parity** (60-day inverse-vol across Dividend / Gold / Nasdaq / Treasury) + **50% Weekly Top-2 Momentum** (25-day positive return) + **Carver Dead-Band Rebalancing Buffer** (skip trades if L1 weight drift < 6%), with IOPV > 3% filtering across both legs.
4. **Pure Rust, Zero External Crates**: Fast offline builds for macOS (arm64), Linux (x86_64), and Windows (x86_64), with `--json` output designed for AI agents (`SKILL.md` included).

## Quickstart

```bash
# 1. Fetch 32 mainstream A-share ETFs + real-time IOPV premiums
pob-quant fetch --dir ./data

# 2. Scan all 32 ETFs and inspect Top 3 actionable/grid conditional order cards
pob-quant scan --dir ./data --capital 50000 --top 3

# 3. Run the multi-asset portfolio engine (50% Risk Parity + 50% Top-2 Momentum)
pob-quant portfolio --dir ./data --capital 50000

# 4. Run Law 7 Discipline Guard (12-month emergency cushion + ramp-up + trading-hours gym lock)
pob-quant guard --liquid 300000 --expense 10000 --capital 50000 --time 10:30
```

> **Disclaimer**: For quantitative research, backtesting, and trading discipline assistance only. Not financial advice.
