<p align="center">
  <img src="./assets/hero.jpg" alt="pob-quant hero banner" width="100%" />
</p>

<p align="center">
  <a href="./README.md">中文</a> | <strong>English</strong>
</p>

# pob-quant

**A zero-dependency, cross-platform (macOS / Linux / Windows), AI-First Rust CLI that enforces 7 quantitative trading discipline laws before generating conditional orders.**

Following the **single-binary AI-First CLI** philosophy of [`doctor-rs`](https://github.com/jqlong17/doctor-rs), `pob-quant` distills the core risk and backtesting principles of *Quantitative Trading* (Ernest P. Chan), Qlib, Robert Carver (`pysystemtrade`), and `vectorbt` into a deterministic millisecond-speed Rust binary. Any AI Agent (Antigravity, Claude Code, Cursor, PobBot) can invoke it with `--json` to audit tickers, reject falling knives, run Triple-Barrier historical statistics, and enforce position/time discipline—zero hallucinations.

---

## The 7 Quantitative Discipline Laws

| Law | Deterministic Gate |
| --- | --- |
| **Law 1 · Occam's Razor** | Free parameters ≤ 5, required historical sample ≥ `252 × params` |
| **Law 2 · Friction & Lot Sizing** | Enforces 100-share board lots, warns when 1 lot > 15% of capital or order < ¥10,000 (minimum commission drag), checks 20-day ADV liquidity |
| **Law 3 · Zero Look-Ahead Audit** | Automatically truncates the latest 60 bars, reruns signals, and asserts bit-exact identity (`lookaheadPassed: true`) |
| **Law 4 · Triple-Barrier History** | Next-bar-open entry + `wait ≥ 1` bar barrier check (take-profit / stop-loss / 20-bar expiry) with real fees, reporting win rate, expectancy, Sharpe, MaxDD, and MaxDD Duration |
| **Law 5 · Regime & R:R ≥ 1.8 Gate** | Bear trends output `REJECT_WAIT` (no catching falling knives); bull trends enforce `R:R ≥ 1.8`; choppy ranges switch to `GRID_ONLY` (no tight stop-loss whipsaw) |
| **Law 6 · Half-Kelly & Tail Cap** | Rolling 6-month return ≤ 0 shrinks exposure to 0; caps position by worst historical weekly loss; hard cash cap 1.0 (no leverage) |
| **Law 7 · Discipline & Gym-Time Lock** | Locks 12 months of living expenses, ramps capital in 25% steps, and activates intraday lock (`09:30–15:00`) so cloud conditional orders execute while you work or hit the gym |

---

## Install & Build (macOS / Linux / Windows)

- **Prebuilt Binaries**: Download single-file executables from [GitHub Releases](https://github.com/jqlong17/pob-quant/releases).
- **Build from Source (Zero External Crates, Offline Build)**:
  ```bash
  git clone https://github.com/jqlong17/pob-quant.git
  cd pob-quant
  cargo test
  cargo build --release
  ```

---

## Usage

```bash
# 1. Scan a directory of OHLCV CSVs and rank passing tickers
pob-quant scan --dir ./data --capital 50000
pob-quant scan --dir ./data --capital 50000 --json

# 2. Audit a single ticker CSV
pob-quant analyze --csv ./data/512890.csv --code 512890 --capital 50000 --json

# 3. Check personal capital cushion & intraday Gym-Time Lock
pob-quant guard --liquid 300000 --expense 10000 --capital 50000 --time 10:30
```

> Expected CSV format: `date,open,close,high,low,volume,amount` (adjusted daily OHLCV).

---

## For AI Agents (`SKILL.md`)

Includes a ready-to-use [`SKILL.md`](./SKILL.md) so Antigravity, Claude Code, Cursor, and other agents can invoke `pob-quant` natively via `--json`.

## Disclaimer

This software is provided strictly for quantitative research, historical statistics, and conditional-order parameter calculation. It is not financial advice. All trading decisions and risks belong solely to the user.

## License

MIT
