use crate::data::{adv_at, atr_at, etf_name, ma_at, rolling_ret_vol, worst_week_loss, Bar};
use crate::grid::{run_grid_backtest, GridBacktestStats};

#[derive(Debug, Clone, PartialEq)]
pub enum Regime {
    BullTrend,
    MeanReversionGrid,
    BearReject,
}

impl Regime {
    pub fn as_str(&self) -> &'static str {
        match self {
            Regime::BullTrend => "BULL_TREND",
            Regime::MeanReversionGrid => "MEAN_REVERSION_GRID",
            Regime::BearReject => "BEAR_REJECT",
        }
    }
}

#[derive(Debug, Clone)]
pub struct TripleBarrierStats {
    pub trades: usize,
    #[allow(dead_code)]
    pub wins: usize,
    pub win_rate: f64,
    pub avg_win_pct: f64,
    pub avg_loss_pct: f64,
    pub expectancy_pct: f64,
    pub sharpe: f64,
    pub max_dd_pct: f64,
    pub max_ddd_days: usize,
    pub lookahead_audit_passed: bool,
}

#[derive(Debug, Clone)]
pub struct AnalysisReport {
    pub code: String,
    pub name: String,
    pub as_of: String,
    pub last_close: f64,
    pub ma20: f64,
    pub ma60: f64,
    pub atr14: f64,
    pub iopv_premium_pct: Option<f64>,
    pub regime: Regime,
    pub decision: String,
    pub buy_low: f64,
    pub buy_high: f64,
    pub stop_loss: f64,
    pub take_profit: f64,
    pub rr_ratio: f64,
    pub recommended_shares: u64,
    pub estimated_amount: f64,
    pub max_risk_cny: f64,
    pub half_kelly_exposure: f64,
    pub occam_passed: bool,
    pub friction_warnings: Vec<String>,
    pub stats: TripleBarrierStats,
    pub grid_stats: GridBacktestStats,
    pub score: f64,
}

pub fn classify_regime(bars: &[Bar], idx: usize) -> Regime {
    let c = bars[idx].close;
    let ma20 = ma_at(bars, idx, 20).unwrap_or(c);
    let ma60 = ma_at(bars, idx, 60).unwrap_or(c);
    let slope_ok = if idx >= 5 {
        ma_at(bars, idx, 20).unwrap_or(c) > ma_at(bars, idx - 5, 20).unwrap_or(c)
    } else {
        false
    };
    if c > ma20 && ma20 > ma60 && slope_ok {
        Regime::BullTrend
    } else if c < ma60 * 0.97 {
        Regime::BearReject
    } else {
        Regime::MeanReversionGrid
    }
}

pub fn audit_no_lookahead(bars: &[Bar], cutoff: usize) -> bool {
    if bars.len() <= cutoff + 65 {
        return true;
    }
    let full_signals: Vec<Regime> = (65..bars.len() - cutoff)
        .map(|i| classify_regime(bars, i))
        .collect();
    let cut_slice = &bars[..bars.len() - cutoff];
    let cut_signals: Vec<Regime> = (65..cut_slice.len())
        .map(|i| classify_regime(cut_slice, i))
        .collect();
    full_signals == cut_signals
}

pub fn run_triple_barrier_backtest(bars: &[Bar], capital: f64) -> TripleBarrierStats {
    let mut nav = 1.0_f64;
    let mut peak = 1.0_f64;
    let mut peak_idx = 0usize;
    let mut max_dd = 0.0_f64;
    let mut max_ddd = 0usize;

    let mut trades = 0usize;
    let mut wins = 0usize;
    let mut sum_win = 0.0_f64;
    let mut sum_loss = 0.0_f64;
    let mut trade_rets = Vec::new();

    let mut i = 65usize;
    while i + 2 < bars.len() {
        let regime = classify_regime(bars, i);
        if regime == Regime::BullTrend {
            let atr = atr_at(bars, i, 14).unwrap_or(bars[i].close * 0.015);
            let entry_idx = i + 1;
            let entry_px = bars[entry_idx].open;
            let stop_px = entry_px - 2.0 * atr;
            let tp_px = entry_px + 3.6 * atr;

            let mut exit_idx = (entry_idx + 20).min(bars.len() - 1);
            let mut exit_px = bars[exit_idx].close;
            for j in (entry_idx + 1)..=(entry_idx + 20).min(bars.len() - 1) {
                if bars[j].low <= stop_px {
                    exit_idx = j;
                    exit_px = stop_px.min(bars[j].open);
                    break;
                }
                if bars[j].high >= tp_px {
                    exit_idx = j;
                    exit_px = tp_px.max(bars[j].open);
                    break;
                }
            }

            let order_val = (capital * 0.5).max(10_000.0);
            let comm_rate = (5.0 / order_val).max(0.0005);
            let net_ret = (exit_px / entry_px - 1.0) - 2.0 * comm_rate;

            trades += 1;
            if net_ret > 0.0 {
                wins += 1;
                sum_win += net_ret;
            } else {
                sum_loss += net_ret.abs();
            }
            trade_rets.push(net_ret);

            nav *= 1.0 + net_ret;
            if nav > peak {
                peak = nav;
                peak_idx = exit_idx;
            }
            let dd = nav / peak - 1.0;
            if dd < max_dd {
                max_dd = dd;
            }
            let ddd = exit_idx.saturating_sub(peak_idx);
            if ddd > max_ddd {
                max_ddd = ddd;
            }
            i = exit_idx + 1;
        } else {
            i += 1;
        }
    }

    let win_rate = if trades > 0 { wins as f64 / trades as f64 } else { 0.0 };
    let avg_win = if wins > 0 { sum_win / wins as f64 } else { 0.0 };
    let losses = trades.saturating_sub(wins);
    let avg_loss = if losses > 0 { sum_loss / losses as f64 } else { 0.0 };
    let expectancy = win_rate * avg_win - (1.0 - win_rate) * avg_loss;

    let sharpe = if trade_rets.len() >= 3 {
        let mu = trade_rets.iter().sum::<f64>() / trade_rets.len() as f64;
        let var = trade_rets.iter().map(|r| (r - mu).powi(2)).sum::<f64>() / trade_rets.len() as f64;
        let trades_per_yr = (trades as f64) / ((bars.len() as f64) / 243.0).max(0.5);
        if var > 1e-12 {
            (mu / var.sqrt()) * trades_per_yr.sqrt()
        } else {
            0.0
        }
    } else {
        0.0
    };

    TripleBarrierStats {
        trades,
        wins,
        win_rate: (win_rate * 1000.0).round() / 10.0,
        avg_win_pct: (avg_win * 10000.0).round() / 100.0,
        avg_loss_pct: (avg_loss * 10000.0).round() / 100.0,
        expectancy_pct: (expectancy * 10000.0).round() / 100.0,
        sharpe: (sharpe * 100.0).round() / 100.0,
        max_dd_pct: (max_dd * 10000.0).round() / 100.0,
        max_ddd_days: max_ddd,
        lookahead_audit_passed: audit_no_lookahead(bars, 20),
    }
}

pub fn analyze_bars(
    code: &str,
    bars: &[Bar],
    capital: f64,
    iopv_premium_pct: Option<f64>,
) -> AnalysisReport {
    let idx = bars.len() - 1;
    let last = &bars[idx];
    let close = last.close;
    let ma20 = ma_at(bars, idx, 20).unwrap_or(close);
    let ma60 = ma_at(bars, idx, 60).unwrap_or(close);
    let atr14 = atr_at(bars, idx, 14).unwrap_or(close * 0.015);
    let regime = classify_regime(bars, idx);

    let occam_passed = bars.len() >= 756;

    let mut friction_warnings = Vec::new();
    let lot_cost = close * 100.0;
    if lot_cost > capital * 0.15 {
        friction_warnings.push(format!(
            "单手成本 ¥{:.0} 超过本金 15%（小资金控仓颗粒度偏粗）",
            lot_cost
        ));
    }
    let adv20 = adv_at(bars, idx, 20);
    if adv20 > 0.0 && adv20 < 50_000_000.0 {
        friction_warnings.push(format!("近20日均成交额仅 ¥{:.0}万，流动性偏低", adv20 / 1e4));
    }

    let pivot_low = bars[idx.saturating_sub(20)..=idx]
        .iter()
        .map(|b| b.low)
        .fold(f64::INFINITY, f64::min);
    let pivot_high = bars[idx.saturating_sub(60)..=idx]
        .iter()
        .map(|b| b.high)
        .fold(f64::NEG_INFINITY, f64::max);

    let (buy_low, buy_high, stop_loss, take_profit, rr_ratio, mut decision) = match regime {
        Regime::BearReject => {
            let breakout = (ma20 * 1.005 * 1000.0).round() / 1000.0;
            let sl = ((breakout - 2.0 * atr14) * 1000.0).round() / 1000.0;
            let tp = ((breakout + 3.6 * atr14) * 1000.0).round() / 1000.0;
            (breakout, breakout, sl, tp, 1.8, "REJECT_WAIT".to_string())
        }
        Regime::BullTrend => {
            let bh = ((close.min(ma20.max(close - 0.2 * atr14))) * 1000.0).round() / 1000.0;
            let bl = ((bh - 0.6 * atr14) * 1000.0).round() / 1000.0;
            let sl = ((pivot_low * 0.99).min(bh - 2.0 * atr14) * 1000.0).round() / 1000.0;
            let tp = ((pivot_high.max(bh + 3.6 * atr14)) * 1000.0).round() / 1000.0;
            let rr = (tp - bh) / (bh - sl).max(1e-6);
            let dec = if rr >= 1.8 { "ACTIONABLE" } else { "REJECT_WAIT" };
            (bl, bh, sl, tp, (rr * 100.0).round() / 100.0, dec.to_string())
        }
        Regime::MeanReversionGrid => {
            let box_low = bars[idx.saturating_sub(40)..=idx]
                .iter()
                .map(|b| b.low)
                .fold(f64::INFINITY, f64::min);
            let box_high = bars[idx.saturating_sub(40)..=idx]
                .iter()
                .map(|b| b.high)
                .fold(f64::NEG_INFINITY, f64::max);
            let bl = (box_low * 1000.0).round() / 1000.0;
            let bh = (close * 1000.0).round() / 1000.0;
            let sl = (box_low * 0.95 * 1000.0).round() / 1000.0;
            let tp = (box_high * 1000.0).round() / 1000.0;
            let rr = (tp - bh) / (bh - sl).max(1e-6);
            (bl, bh, sl, tp, (rr * 100.0).round() / 100.0, "GRID_ONLY".to_string())
        }
    };

    // IOPV Premium Circuit Breaker (Law 2 Extension for A-Share Cross-Border / Commodity ETFs)
    if let Some(prem) = iopv_premium_pct {
        if prem > 3.0 {
            decision = "REJECT_WAIT".to_string();
            friction_warnings.push(format!(
                "IOPV 溢价熔断: 场内溢价 +{:.2}% > 3.00%（严禁追高接盘）",
                prem
            ));
        } else if prem > 1.5 {
            friction_warnings.push(format!(
                "IOPV 偏高提醒: 场内溢价 +{:.2}%（建议限价低挂，防套利砸盘）",
                prem
            ));
        }
    }

    let (r6m, v6m) = rolling_ret_vol(bars, 120);
    let worst_wk = worst_week_loss(bars);
    let half_kelly = if r6m > 0.0 { 0.5 * r6m / (v6m * v6m) } else { 0.0 };
    let tail_cap = 0.05 / worst_wk;
    let exposure = half_kelly.min(tail_cap).min(1.0).max(0.0);

    let target_budget = if decision == "REJECT_WAIT" {
        0.0
    } else {
        (capital * exposure.max(0.25)).min(capital)
    };
    let shares = ((target_budget / buy_high / 100.0).floor() as u64) * 100;
    let est_amt = (shares as f64 * buy_high).round();
    if est_amt > 0.0 && est_amt < 10_000.0 {
        friction_warnings.push(format!(
            "单笔委托 ¥{:.0} < ¥10,000（5元最低佣金占比 {:.2}%）",
            est_amt,
            500.0 / est_amt
        ));
    }
    let max_risk = ((buy_high - stop_loss).max(0.0) * shares as f64).round();
    let stats = run_triple_barrier_backtest(bars, capital);
    let grid_stats = run_grid_backtest(bars, capital);

    let score = if decision == "REJECT_WAIT" || !stats.lookahead_audit_passed {
        -100.0
    } else if decision == "GRID_ONLY" {
        grid_stats.cagr_pct * 0.4
            + grid_stats.sharpe * 3.0
            + (grid_stats.round_trips as f64).min(30.0) * 0.05
    } else {
        stats.expectancy_pct * 2.0 + stats.sharpe * 3.0 + rr_ratio
    };

    AnalysisReport {
        code: code.to_string(),
        name: etf_name(code).to_string(),
        as_of: last.date.clone(),
        last_close: close,
        ma20: (ma20 * 1000.0).round() / 1000.0,
        ma60: (ma60 * 1000.0).round() / 1000.0,
        atr14: (atr14 * 10000.0).round() / 10000.0,
        iopv_premium_pct,
        regime,
        decision,
        buy_low,
        buy_high,
        stop_loss,
        take_profit,
        rr_ratio,
        recommended_shares: shares,
        estimated_amount: est_amt,
        max_risk_cny: max_risk,
        half_kelly_exposure: (exposure * 100.0).round() / 100.0,
        occam_passed,
        friction_warnings,
        stats,
        grid_stats,
        score: (score * 100.0).round() / 100.0,
    }
}
