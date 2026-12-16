use crate::data::{atr_at, Bar};

#[derive(Debug, Clone)]
pub struct GridBacktestStats {
    pub round_trips: usize,
    pub total_return_pct: f64,
    pub cagr_pct: f64,
    pub max_dd_pct: f64,
    pub sharpe: f64,
    pub step_pct: f64,
    pub circuit_breakers: usize,
}

/// Simulates a realistic 4-grid Eastmoney conditional grid strategy over the last ~750 bars (~3 years):
/// - Buy 1 grid every time low <= anchor * (1 - step), up to 4 grids;
/// - Sell 1 grid every time high >= last_buy_price * (1 + step * 1.15);
/// - Circuit breaker: if close < 40-day box low * 0.95, liquidate & pause 10 bars.
/// - Includes 0.05% one-way fee + ¥5 min commission on 100-share lots.
pub fn run_grid_backtest(bars: &[Bar], capital: f64) -> GridBacktestStats {
    let n = bars.len();
    let start = n.saturating_sub(750).max(60);
    if n <= start + 30 {
        return GridBacktestStats {
            round_trips: 0,
            total_return_pct: 0.0,
            cagr_pct: 0.0,
            max_dd_pct: 0.0,
            sharpe: 0.0,
            step_pct: 2.0,
            circuit_breakers: 0,
        };
    }

    let atr_now = atr_at(bars, n - 1, 14).unwrap_or(bars[n - 1].close * 0.015);
    let step = ((atr_now / bars[n - 1].close) * 1.2).clamp(0.015, 0.045);

    let grid_budget = capital * 0.50; // allocate 50% of capital to grid
    let per_grid_cash = grid_budget / 4.0;
    let mut cash = capital;
    let mut lots: Vec<(u64, f64)> = Vec::new(); // (shares, entry_px)
    let mut anchor = bars[start].close;
    let mut pause_until = 0usize;
    let mut round_trips = 0usize;
    let mut circuit_breakers = 0usize;

    let mut navs = Vec::with_capacity(n - start);
    let mut peak = capital;
    let mut max_dd = 0.0_f64;

    for i in start..n {
        let b = &bars[i];
        let box_low = bars[i.saturating_sub(40)..i]
            .iter()
            .map(|x| x.low)
            .fold(f64::INFINITY, f64::min);

        if i >= pause_until {
            // Circuit breaker check
            if !lots.is_empty() && b.close < box_low * 0.95 {
                let total_shares: u64 = lots.iter().map(|x| x.0).sum();
                let proceeds = total_shares as f64 * b.close;
                let fee = (proceeds * 0.0005).max(5.0);
                cash += proceeds - fee;
                lots.clear();
                circuit_breakers += 1;
                pause_until = i + 10;
                anchor = b.close;
            } else {
                // Sell top lot if high hits TP step
                if let Some(&(sh, entry_px)) = lots.last() {
                    let sell_px = entry_px * (1.0 + step * 1.15);
                    if b.high >= sell_px {
                        let fill_px = sell_px.max(b.open);
                        let proceeds = sh as f64 * fill_px;
                        let fee = (proceeds * 0.0005).max(5.0);
                        cash += proceeds - fee;
                        lots.pop();
                        round_trips += 1;
                        anchor = fill_px;
                    }
                }
                // Buy 1 grid if low hits buy step and < 4 grids held
                let buy_px = anchor * (1.0 - step);
                if lots.len() < 4 && b.low <= buy_px {
                    let fill_px = buy_px.min(b.open);
                    let sh = ((per_grid_cash / fill_px / 100.0).floor() as u64) * 100;
                    let cost = sh as f64 * fill_px;
                    let fee = (cost * 0.0005).max(5.0);
                    if sh >= 100 && cash >= cost + fee {
                        cash -= cost + fee;
                        lots.push((sh, fill_px));
                        anchor = fill_px;
                    }
                }
            }
        }

        let hold_val: f64 = lots.iter().map(|(sh, _)| *sh as f64 * b.close).sum();
        let equity = cash + hold_val;
        if equity > peak {
            peak = equity;
        }
        let dd = equity / peak - 1.0;
        if dd < max_dd {
            max_dd = dd;
        }
        navs.push(equity);
    }

    let final_eq = *navs.last().unwrap_or(&capital);
    let total_ret = final_eq / capital - 1.0;
    let yrs = (navs.len() as f64 / 243.0).max(0.5);
    let cagr = (final_eq / capital).powf(1.0 / yrs) - 1.0;

    let mut d_rets = Vec::with_capacity(navs.len());
    for i in 1..navs.len() {
        d_rets.push(navs[i] / navs[i - 1] - 1.0);
    }
    let sharpe = if d_rets.len() > 20 {
        let mu = d_rets.iter().sum::<f64>() / d_rets.len() as f64;
        let var = d_rets.iter().map(|r| (r - mu).powi(2)).sum::<f64>() / d_rets.len() as f64;
        if var > 1e-12 {
            (mu * 243.0 - 0.02) / (var.sqrt() * (243.0_f64).sqrt())
        } else {
            0.0
        }
    } else {
        0.0
    };

    GridBacktestStats {
        round_trips,
        total_return_pct: (total_ret * 10000.0).round() / 100.0,
        cagr_pct: (cagr * 10000.0).round() / 100.0,
        max_dd_pct: (max_dd * 10000.0).round() / 100.0,
        sharpe: (sharpe * 100.0).round() / 100.0,
        step_pct: (step * 1000.0).round() / 10.0,
        circuit_breakers,
    }
}
