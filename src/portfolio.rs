use std::collections::{BTreeSet, HashMap};
use crate::data::Bar;
use crate::fetch::lookup_etf_name;

#[derive(Debug, Clone)]
pub struct PortfolioAllocation {
    pub code: String,
    pub name: String,
    pub weight_pct: f64,
    pub last_close: f64,
    pub shares: u64,
    pub amount_cny: f64,
    pub role: String,
}

#[derive(Debug, Clone)]
pub struct PortfolioReport {
    pub start_date: String,
    pub end_date: String,
    pub trading_days: usize,
    pub total_return_pct: f64,
    pub cagr_pct: f64,
    pub max_dd_pct: f64,
    pub max_ddd_days: usize,
    pub sharpe: f64,
    pub annual_turnover: f64,
    pub allocations: Vec<PortfolioAllocation>,
    pub cash_left_cny: f64,
}

/// 50% All-Weather Risk Parity (60d inverse-vol on 红利低波/黄金/纳指/国债)
/// + 50% Weekly Top-2 Momentum (25d return > 0 across entire pool, else 国债)
/// + Carver Dead-Band Buffer (skip rebalancing if L1 drift < 0.06)
pub fn run_portfolio_engine(
    universe: &HashMap<String, Vec<Bar>>,
    iopv_map: &HashMap<String, f64>,
    capital: f64,
) -> Result<PortfolioReport, String> {
    let bench_code = if universe.contains_key("510300") {
        "510300"
    } else {
        return Err("Portfolio engine requires 510300.csv as calendar benchmark".to_string());
    };
    let defensive_code = if universe.contains_key("511010") {
        "511010"
    } else if universe.contains_key("511260") {
        "511260"
    } else {
        return Err("Portfolio engine requires 511010.csv or 511260.csv as defensive anchor".to_string());
    };

    // Build per-code date -> index map
    let mut date_idx: HashMap<String, HashMap<String, usize>> = HashMap::new();
    for (c, bars) in universe {
        let mut m = HashMap::with_capacity(bars.len());
        for (i, b) in bars.iter().enumerate() {
            m.insert(b.date.clone(), i);
        }
        date_idx.insert(c.clone(), m);
    }

    let dates: Vec<String> = universe[bench_code].iter().map(|b| b.date.clone()).collect();
    if dates.len() < 150 {
        return Err("Not enough calendar days for portfolio backtest".to_string());
    }

    let core_rp = ["512890", "518880", "513100", defensive_code];
    let mut all_risky: Vec<String> = universe
        .keys()
        .filter(|c| c.as_str() != "511010" && c.as_str() != "511260")
        .cloned()
        .collect();
    all_risky.sort();

    let vol60 = |code: &str, d: &str| -> Option<f64> {
        let bars = universe.get(code)?;
        let &i = date_idx.get(code)?.get(d)?;
        if i < 60 {
            return None;
        }
        let mut rets = Vec::with_capacity(60);
        for j in (i - 59)..=i {
            rets.push(bars[j].close / bars[j - 1].close - 1.0);
        }
        let mu = rets.iter().sum::<f64>() / 60.0;
        let var = rets.iter().map(|r| (r - mu).powi(2)).sum::<f64>() / 60.0;
        Some((var.sqrt() * (243.0_f64).sqrt()).max(0.04))
    };

    let ret25 = |code: &str, d: &str| -> Option<f64> {
        let bars = universe.get(code)?;
        let &i = date_idx.get(code)?.get(d)?;
        if i < 25 {
            return None;
        }
        Some(bars[i].close / bars[i - 25].close - 1.0)
    };

    let target_weights = |d: &str, apply_iopv_filter: bool| -> (HashMap<String, f64>, Vec<String>) {
        let mut w: HashMap<String, f64> = HashMap::new();
        // 50% Risk Parity Core
        let mut invs = Vec::new();
        for c in &core_rp {
            if apply_iopv_filter {
                if let Some(&prem) = iopv_map.get(*c) {
                    if prem > 3.0 {
                        continue; // IOPV premium > 3% circuit breaker on All-Weather leg too
                    }
                }
            }
            if let Some(v) = vol60(c, d) {
                invs.push((*c, 1.0 / v));
            }
        }
        let sum_inv: f64 = invs.iter().map(|x| x.1).sum();
        if sum_inv > 0.0 {
            for (c, iv) in invs {
                *w.entry(c.to_string()).or_insert(0.0) += 0.50 * (iv / sum_inv);
            }
        } else {
            *w.entry(defensive_code.to_string()).or_insert(0.0) += 0.50;
        }

        // 50% Top-2 Momentum (25d > 0)
        let mut scored: Vec<(f64, String)> = Vec::new();
        for c in &all_risky {
            if apply_iopv_filter {
                if let Some(&prem) = iopv_map.get(c) {
                    if prem > 3.0 {
                        continue; // IOPV premium > 3% circuit breaker!
                    }
                }
            }
            if let Some(r) = ret25(c, d) {
                if r > 0.0 {
                    scored.push((r, c.clone()));
                }
            }
        }
        scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
        let top: Vec<String> = scored.into_iter().take(2).map(|x| x.1).collect();
        if top.is_empty() {
            *w.entry(defensive_code.to_string()).or_insert(0.0) += 0.50;
        } else {
            for c in &top {
                *w.entry(c.clone()).or_insert(0.0) += 0.25;
            }
            if top.len() == 1 {
                *w.entry(defensive_code.to_string()).or_insert(0.0) += 0.25;
            }
        }
        (w, top)
    };

    // Weekly rebalance every 5 trading days
    let start_idx = 65usize;
    let mut nav = 1.0_f64;
    let mut peak = 1.0_f64;
    let mut peak_idx = start_idx;
    let mut max_dd = 0.0_f64;
    let mut max_ddd = 0usize;
    let mut total_turnover = 0.0_f64;

    let mut cur_w: HashMap<String, f64> = HashMap::new();
    cur_w.insert(defensive_code.to_string(), 1.0);
    let mut pend_w: Option<HashMap<String, f64>> = None;
    let mut daily_navs = Vec::with_capacity(dates.len() - start_idx);

    for i in start_idx..dates.len() {
        let d = &dates[i];
        let prev_d = &dates[i - 1];

        if let Some(new_w) = pend_w.take() {
            // Carver dead-band buffer: only trade if total L1 drift >= 0.06
            let mut keys: BTreeSet<&String> = BTreeSet::new();
            for k in cur_w.keys() { keys.insert(k); }
            for k in new_w.keys() { keys.insert(k); }
            let drift: f64 = keys
                .iter()
                .map(|k| (new_w.get(*k).copied().unwrap_or(0.0) - cur_w.get(*k).copied().unwrap_or(0.0)).abs())
                .sum();

            if drift >= 0.06 {
                let mut oret = 0.0;
                for (c, wv) in &cur_w {
                    if let (Some(&pi), Some(&ci)) = (date_idx[c].get(prev_d), date_idx[c].get(d)) {
                        oret += wv * (universe[c][ci].open / universe[c][pi].close - 1.0);
                    }
                }
                nav *= 1.0 + oret;
                nav *= 1.0 - drift * 0.0005;
                total_turnover += drift;
                cur_w = new_w;
                let mut iret = 0.0;
                for (c, wv) in &cur_w {
                    if let Some(&ci) = date_idx[c].get(d) {
                        let op = universe[c][ci].open;
                        if op > 0.0 {
                            iret += wv * (universe[c][ci].close / op - 1.0);
                        }
                    }
                }
                nav *= 1.0 + iret;
            } else {
                let mut dret = 0.0;
                for (c, wv) in &cur_w {
                    if let (Some(&pi), Some(&ci)) = (date_idx[c].get(prev_d), date_idx[c].get(d)) {
                        dret += wv * (universe[c][ci].close / universe[c][pi].close - 1.0);
                    }
                }
                nav *= 1.0 + dret;
            }
        } else {
            let mut dret = 0.0;
            for (c, wv) in &cur_w {
                if let (Some(&pi), Some(&ci)) = (date_idx[c].get(prev_d), date_idx[c].get(d)) {
                    dret += wv * (universe[c][ci].close / universe[c][pi].close - 1.0);
                }
            }
            nav *= 1.0 + dret;
        }

        if nav > peak {
            peak = nav;
            peak_idx = i;
        }
        let dd = nav / peak - 1.0;
        if dd < max_dd {
            max_dd = dd;
        }
        let ddd = i.saturating_sub(peak_idx);
        if ddd > max_ddd {
            max_ddd = ddd;
        }
        daily_navs.push(nav);

        if (i - start_idx) % 5 == 0 {
            let (tw, _) = target_weights(d, false);
            pend_w = Some(tw);
        }
    }

    let n_days = daily_navs.len();
    let yrs = (n_days as f64 / 243.0).max(0.5);
    let cagr = nav.powf(1.0 / yrs) - 1.0;
    let mut d_rets = Vec::with_capacity(n_days);
    for i in 1..n_days {
        d_rets.push(daily_navs[i] / daily_navs[i - 1] - 1.0);
    }
    let mu = d_rets.iter().sum::<f64>() / d_rets.len().max(1) as f64;
    let var = d_rets.iter().map(|r| (r - mu).powi(2)).sum::<f64>() / d_rets.len().max(1) as f64;
    let sharpe = if var > 1e-12 {
        (mu * 243.0 - 0.02) / (var.sqrt() * (243.0_f64).sqrt())
    } else {
        0.0
    };

    // Latest live allocation (with IOPV premium > 3% filter active!)
    let latest_d = dates.last().unwrap();
    let (latest_w, mom_top) = target_weights(latest_d, true);
    let mut alloc_vec: Vec<(String, f64)> = latest_w
        .into_iter()
        .filter(|(_, wv)| *wv >= 0.04)
        .collect();
    alloc_vec.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    let sum_w: f64 = alloc_vec.iter().map(|x| x.1).sum();

    let mut allocations = Vec::new();
    let mut used_cash = 0.0;
    for (c, wv) in alloc_vec {
        let norm_w = wv / sum_w.max(1e-6);
        let px = universe[&c].last().map(|b| b.close).unwrap_or(1.0);
        let shares = ((capital * norm_w / px / 100.0).floor() as u64) * 100;
        let amt = (shares as f64 * px).round();
        used_cash += amt;
        let role = if c == defensive_code {
            "全天候债底防守".to_string()
        } else if mom_top.contains(&c) {
            "周度 Top-2 动量进攻".to_string()
        } else {
            "全天候风险平价底仓".to_string()
        };
        allocations.push(PortfolioAllocation {
            name: lookup_etf_name(&c).to_string(),
            code: c,
            weight_pct: (norm_w * 1000.0).round() / 10.0,
            last_close: px,
            shares,
            amount_cny: amt,
            role,
        });
    }

    Ok(PortfolioReport {
        start_date: dates[start_idx].clone(),
        end_date: latest_d.clone(),
        trading_days: n_days,
        total_return_pct: ((nav - 1.0) * 10000.0).round() / 100.0,
        cagr_pct: (cagr * 10000.0).round() / 100.0,
        max_dd_pct: (max_dd * 10000.0).round() / 100.0,
        max_ddd_days: max_ddd,
        sharpe: (sharpe * 100.0).round() / 100.0,
        annual_turnover: ((total_turnover / yrs) * 10.0).round() / 10.0,
        allocations,
        cash_left_cny: (capital - used_cash).max(0.0).round(),
    })
}
