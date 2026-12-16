mod data;
mod fetch;
mod grid;
mod guard;
mod portfolio;
mod rules;

use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn arg_val(args: &[String], flag: &str) -> Option<String> {
    for i in 0..args.len() {
        if args[i] == flag && i + 1 < args.len() {
            return Some(args[i + 1].clone());
        }
    }
    None
}

fn has_flag(args: &[String], flag: &str) -> bool {
    args.iter().any(|a| a == flag)
}

fn json_escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn report_to_json(r: &rules::AnalysisReport) -> String {
    let warns: Vec<String> = r
        .friction_warnings
        .iter()
        .map(|w| format!("\"{}\"", json_escape(w)))
        .collect();
    let iopv_str = match r.iopv_premium_pct {
        Some(v) => format!("{:.3}", v),
        None => "null".to_string(),
    };
    format!(
        "{{\"code\":\"{}\",\"name\":\"{}\",\"as_of\":\"{}\",\"last_close\":{:.4},\"ma20\":{:.4},\"ma60\":{:.4},\"atr14\":{:.4},\"iopv_premium_pct\":{},\"regime\":\"{}\",\"decision\":\"{}\",\"buy_low\":{:.3},\"buy_high\":{:.3},\"stop_loss\":{:.3},\"take_profit\":{:.3},\"rr_ratio\":{:.2},\"recommended_shares\":{},\"estimated_amount\":{:.0},\"max_risk_cny\":{:.0},\"half_kelly_exposure\":{:.2},\"occam_passed\":{},\"score\":{:.2},\"friction_warnings\":[{}],\"stats\":{{\"trades\":{},\"win_rate\":{:.1},\"avg_win_pct\":{:.2},\"avg_loss_pct\":{:.2},\"expectancy_pct\":{:.2},\"sharpe\":{:.2},\"max_dd_pct\":{:.2},\"max_ddd_days\":{},\"lookahead_audit_passed\":{}}},\"grid_stats\":{{\"round_trips\":{},\"total_return_pct\":{:.2},\"cagr_pct\":{:.2},\"max_dd_pct\":{:.2},\"sharpe\":{:.2},\"step_pct\":{:.2},\"circuit_breakers\":{}}}}}",
        r.code,
        json_escape(&r.name),
        r.as_of,
        r.last_close,
        r.ma20,
        r.ma60,
        r.atr14,
        iopv_str,
        r.regime.as_str(),
        r.decision,
        r.buy_low,
        r.buy_high,
        r.stop_loss,
        r.take_profit,
        r.rr_ratio,
        r.recommended_shares,
        r.estimated_amount,
        r.max_risk_cny,
        r.half_kelly_exposure,
        r.occam_passed,
        r.score,
        warns.join(","),
        r.stats.trades,
        r.stats.win_rate,
        r.stats.avg_win_pct,
        r.stats.avg_loss_pct,
        r.stats.expectancy_pct,
        r.stats.sharpe,
        r.stats.max_dd_pct,
        r.stats.max_ddd_days,
        r.stats.lookahead_audit_passed,
        r.grid_stats.round_trips,
        r.grid_stats.total_return_pct,
        r.grid_stats.cagr_pct,
        r.grid_stats.max_dd_pct,
        r.grid_stats.sharpe,
        r.grid_stats.step_pct,
        r.grid_stats.circuit_breakers
    )
}

fn portfolio_to_json(p: &portfolio::PortfolioReport) -> String {
    let allocs: Vec<String> = p
        .allocations
        .iter()
        .map(|a| {
            format!(
                "{{\"code\":\"{}\",\"name\":\"{}\",\"weight_pct\":{:.1},\"last_close\":{:.4},\"shares\":{},\"amount_cny\":{:.0},\"role\":\"{}\"}}",
                a.code,
                json_escape(&a.name),
                a.weight_pct,
                a.last_close,
                a.shares,
                a.amount_cny,
                json_escape(&a.role)
            )
        })
        .collect();
    format!(
        "{{\"start_date\":\"{}\",\"end_date\":\"{}\",\"trading_days\":{},\"total_return_pct\":{:.2},\"cagr_pct\":{:.2},\"max_dd_pct\":{:.2},\"max_ddd_days\":{},\"sharpe\":{:.2},\"annual_turnover\":{:.2},\"cash_left_cny\":{:.0},\"allocations\":[{}]}}",
        p.start_date,
        p.end_date,
        p.trading_days,
        p.total_return_pct,
        p.cagr_pct,
        p.max_dd_pct,
        p.max_ddd_days,
        p.sharpe,
        p.annual_turnover,
        p.cash_left_cny,
        allocs.join(",")
    )
}

fn print_report_human(r: &rules::AnalysisReport) {
    let iopv_tag = match r.iopv_premium_pct {
        Some(v) => format!(" | IOPV溢价 {:+.2}%", v),
        None => String::new(),
    };
    println!(
        "\n==========================================================\n{} ({}) | 截至 {} | 收盘 {:.3}{} | 裁决: {} (综合分 {:.2})\n==========================================================",
        r.name, r.code, r.as_of, r.last_close, iopv_tag, r.decision, r.score
    );
    println!(
        "【体制分流 Law 4】{}  |  MA20={:.3}  MA60={:.3}  ATR14={:.4}  |  样本检验(Law 1): {}",
        r.regime.as_str(),
        r.ma20,
        r.ma60,
        r.atr14,
        if r.occam_passed { "PASS (>=3年)" } else { "WARN (<3年)" }
    );
    println!(
        "【东财条件单建议】买入区间 {:.3} ~ {:.3}  |  止损 {:.3}  |  止盈 {:.3}  |  盈亏比 {:.2}:1",
        r.buy_low, r.buy_high, r.stop_loss, r.take_profit, r.rr_ratio
    );
    println!(
        "【仓位与风控 Law 5】半凯利建议仓位 {:.0}%  |  建议委托 {} 股（约 ¥{:.0}） |  极限止损风险 ¥{:.0}",
        r.half_kelly_exposure * 100.0,
        r.recommended_shares,
        r.estimated_amount,
        r.max_risk_cny
    );
    if r.decision == "GRID_ONLY" {
        println!(
            "【网格专用回测 v0.2】步长 {:.2}% | 完成轮次 {} 次 | 区间收益 {:+.2}% | 年化 {:+.2}% | 夏普 {:.2} | 最大回撤 {:.2}% | 破箱熔断 {} 次",
            r.grid_stats.step_pct,
            r.grid_stats.round_trips,
            r.grid_stats.total_return_pct,
            r.grid_stats.cagr_pct,
            r.grid_stats.sharpe,
            r.grid_stats.max_dd_pct,
            r.grid_stats.circuit_breakers
        );
    } else {
        println!(
            "【趋势三屏障回测 Law 2/3】交易 {} 次 | 胜率 {:.1}% | 均盈 +{:.2}% / 均亏 -{:.2}% | 净期望 {:+.2}% | 夏普 {:.2} | 最大回撤 {:.2}% (水下 {} 天) | 无前视审计: {}",
            r.stats.trades,
            r.stats.win_rate,
            r.stats.avg_win_pct,
            r.stats.avg_loss_pct,
            r.stats.expectancy_pct,
            r.stats.sharpe,
            r.stats.max_dd_pct,
            r.stats.max_ddd_days,
            if r.stats.lookahead_audit_passed { "PASS" } else { "FAIL" }
        );
    }
    if !r.friction_warnings.is_empty() {
        println!("【A股摩擦与溢价预警】");
        for w in &r.friction_warnings {
            println!("  ! {}", w);
        }
    }
}

fn load_universe_dir(dir: &Path) -> Result<HashMap<String, Vec<data::Bar>>, String> {
    let mut universe = HashMap::new();
    let entries = fs::read_dir(dir).map_err(|e| format!("read dir {}: {}", dir.display(), e))?;
    for e in entries.flatten() {
        let p = e.path();
        if p.extension().and_then(|s| s.to_str()) != Some("csv") {
            continue;
        }
        let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("");
        if stem.eq_ignore_ascii_case("iopv") {
            continue;
        }
        if let Ok(bars) = data::load_csv(&p) {
            universe.insert(stem.to_string(), bars);
        }
    }
    Ok(universe)
}

fn print_usage() {
    eprintln!("pob-quant v0.2.0 — A股个人量化纪律引擎（Ernest Chan 7 大铁律 + 32只ETF池 + 网格回测 + 组合引擎）");
    eprintln!("Usage:");
    eprintln!("  pob-quant fetch [--dir ./data] [--codes 512890,518880] [--days 1000]");
    eprintln!("  pob-quant analyze --csv <path> [--code 512890] [--capital 50000] [--iopv <pct>] [--json]");
    eprintln!("  pob-quant scan --dir <csv_dir> [--capital 50000] [--top 5] [--all] [--json]");
    eprintln!("  pob-quant portfolio --dir <csv_dir> [--capital 50000] [--json]");
    eprintln!("  pob-quant guard --liquid <存款> --expense <月开支> [--capital 50000] [--time 10:30] [--live-sharpe 0.9] [--live-dd -0.05]");
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 || has_flag(&args, "--help") || has_flag(&args, "-h") {
        print_usage();
        std::process::exit(if args.len() < 2 { 1 } else { 0 });
    }

    let cmd = args[1].as_str();
    let as_json = has_flag(&args, "--json");

    match cmd {
        "fetch" => {
            let dir_str = arg_val(&args, "--dir").unwrap_or_else(|| "./data".to_string());
            let dir = Path::new(&dir_str);
            let days: usize = arg_val(&args, "--days").and_then(|v| v.parse().ok()).unwrap_or(1000);
            let codes: Vec<String> = match arg_val(&args, "--codes") {
                Some(s) => s
                    .split(',')
                    .map(|x| x.trim().to_string())
                    .filter(|x| !x.is_empty())
                    .collect(),
                None => fetch::UNIVERSE_32.iter().map(|(c, _, _)| c.to_string()).collect(),
            };

            println!("=== pob-quant fetch: 拉取 {} 只 A 股 ETF 前复权日线（{} 交易日）+ 实时 IOPV ===", codes.len(), days);
            let mut ok = 0usize;
            let mut fail = 0usize;
            for c in &codes {
                match fetch::fetch_single_etf(c, dir, days) {
                    Ok(rows) => {
                        ok += 1;
                        println!("  [OK] {} {:<12} -> {} 根 K 线", c, fetch::lookup_etf_name(c), rows);
                    }
                    Err(e) => {
                        fail += 1;
                        eprintln!("  [ERR] {} -> {}", c, e);
                    }
                }
            }
            let iopv = fetch::fetch_iopv_map(dir);
            println!("=== 完成: K线成功 {}/{}（失败 {}），IOPV 实时溢价率缓存 {} 条 -> {} ===", ok, codes.len(), fail, iopv.len(), dir.display());
        }
        "analyze" => {
            let csv = arg_val(&args, "--csv").expect("missing --csv");
            let path = Path::new(&csv);
            let code = arg_val(&args, "--code").unwrap_or_else(|| {
                path.file_stem().and_then(|s| s.to_str()).unwrap_or("UNKNOWN").to_string()
            });
            let capital: f64 = arg_val(&args, "--capital").and_then(|v| v.parse().ok()).unwrap_or(50_000.0);
            let iopv_opt = arg_val(&args, "--iopv")
                .and_then(|v| v.parse::<f64>().ok())
                .or_else(|| {
                    path.parent()
                        .and_then(|p| fetch::load_iopv_cache(p).get(&code).copied())
                });
            let bars = data::load_csv(path).expect("failed to load csv");
            let rep = rules::analyze_bars(&code, &bars, capital, iopv_opt);
            if as_json {
                println!("{}", report_to_json(&rep));
            } else {
                print_report_human(&rep);
            }
        }
        "scan" => {
            let dir = arg_val(&args, "--dir").expect("missing --dir");
            let dir_path = Path::new(&dir);
            let capital: f64 = arg_val(&args, "--capital").and_then(|v| v.parse().ok()).unwrap_or(50_000.0);
            let top_n: usize = arg_val(&args, "--top").and_then(|v| v.parse().ok()).unwrap_or(5);
            let show_all = has_flag(&args, "--all");
            let iopv_map = fetch::load_iopv_cache(dir_path);

            let mut files: Vec<PathBuf> = fs::read_dir(dir_path)
                .expect("read dir failed")
                .filter_map(|e| e.ok().map(|x| x.path()))
                .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("csv"))
                .filter(|p| p.file_stem().and_then(|s| s.to_str()).map(|s| !s.eq_ignore_ascii_case("iopv")).unwrap_or(false))
                .collect();
            files.sort();

            let mut reports = Vec::new();
            for p in files {
                let code = p.file_stem().and_then(|s| s.to_str()).unwrap_or("UNKNOWN").to_string();
                if let Ok(bars) = data::load_csv(&p) {
                    let prem = iopv_map.get(&code).copied();
                    reports.push(rules::analyze_bars(&code, &bars, capital, prem));
                }
            }
            reports.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal));

            if as_json {
                let items: Vec<String> = reports.iter().map(report_to_json).collect();
                println!("[{}]", items.join(","));
            } else {
                println!("=== pob-quant v0.2.0 全市场扫描排行榜（共 {} 只 ETF | 本金 ¥{:.0}）===", reports.len(), capital);
                println!("{:<4} {:<8} {:<14} {:<12} {:>7} {:>8} {:>8} {:>8}", "排名", "代码", "名称", "裁决", "收盘", "IOPV%", "综合分", "建议股数");
                println!("{}", "-".repeat(78));
                for (i, r) in reports.iter().enumerate() {
                    let prem_s = r.iopv_premium_pct.map(|v| format!("{:+.2}%", v)).unwrap_or_else(|| "N/A".to_string());
                    println!(
                        "{:<4} {:<8} {:<14} {:<12} {:>7.3} {:>8} {:>8.2} {:>8}",
                        i + 1, r.code, r.name, r.decision, r.last_close, prem_s, r.score, r.recommended_shares
                    );
                }
                let detail_count = if show_all { reports.len() } else { top_n.min(reports.len()) };
                println!("\n>>> 展示 Top {} 详细条件单卡片：", detail_count);
                for r in reports.iter().take(detail_count) {
                    print_report_human(r);
                }
            }
        }
        "portfolio" => {
            let dir = arg_val(&args, "--dir").expect("missing --dir");
            let dir_path = Path::new(&dir);
            let capital: f64 = arg_val(&args, "--capital").and_then(|v| v.parse().ok()).unwrap_or(50_000.0);
            let iopv_map = fetch::load_iopv_cache(dir_path);
            let universe = load_universe_dir(dir_path).expect("failed to load universe csvs");
            match portfolio::run_portfolio_engine(&universe, &iopv_map, capital) {
                Ok(p) => {
                    if as_json {
                        println!("{}", portfolio_to_json(&p));
                    } else {
                        println!("\n==========================================================");
                        println!("pob-quant v0.2.0 多资产组合引擎（50% 全天候风险平价 + 50% 周度 Top-2 动量 + Carver 死区缓冲）");
                        println!("==========================================================");
                        println!(
                            "回测区间: {} ~ {}（{} 个交易日 | 已含双边万五佣金与 0.06 调仓死区）",
                            p.start_date, p.end_date, p.trading_days
                        );
                        println!(
                            "组合表现: 累计收益 {:+.2}%  |  年化 CAGR {:+.2}%  |  最大回撤 {:.2}% (最长水下 {} 天)  |  夏普 {:.2}  |  年均换手 {:.2}x",
                            p.total_return_pct, p.cagr_pct, p.max_dd_pct, p.max_ddd_days, p.sharpe, p.annual_turnover
                        );
                        println!("\n【本期目标持仓分配（本金 ¥{:.0}，按 100 股/手向下取整）】", capital);
                        println!("{:<8} {:<14} {:>7} {:>8} {:>8} {:>10}  {}", "代码", "名称", "权重", "最新价", "建议股数", "预计金额", "角色");
                        println!("{}", "-".repeat(76));
                        for a in &p.allocations {
                            println!(
                                "{:<8} {:<14} {:>6.1}% {:>8.3} {:>8} {:>10.0}  {}",
                                a.code, a.name, a.weight_pct, a.last_close, a.shares, a.amount_cny, a.role
                            );
                        }
                        println!("现金余量（用于零股与手续费缓冲）: ¥{:.0}", p.cash_left_cny);
                        println!("注：以上为历史数据与量化规则运算结果，不构成投资建议。");
                    }
                }
                Err(e) => {
                    eprintln!("Portfolio engine error: {}", e);
                    std::process::exit(1);
                }
            }
        }
        "guard" => {
            let liquid: f64 = arg_val(&args, "--liquid").and_then(|v| v.parse().ok()).unwrap_or(300_000.0);
            let expense: f64 = arg_val(&args, "--expense").and_then(|v| v.parse().ok()).unwrap_or(10_000.0);
            let capital: f64 = arg_val(&args, "--capital").and_then(|v| v.parse().ok()).unwrap_or(50_000.0);
            let live_sharpe: f64 = arg_val(&args, "--live-sharpe").and_then(|v| v.parse().ok()).unwrap_or(0.0);
            let live_dd: f64 = arg_val(&args, "--live-dd").and_then(|v| v.parse().ok()).unwrap_or(0.0);
            let current_ramp: f64 = arg_val(&args, "--ramp").and_then(|v| v.parse().ok()).unwrap_or(0.25);
            let hhmm = arg_val(&args, "--time").unwrap_or_else(|| "16:30".to_string());
            let g = guard::evaluate_guard(liquid, expense, capital, live_sharpe, live_dd, current_ramp, &hhmm);
            println!("=== pob-quant 纪律门禁（Law 7: DisciplineGuard）===");
            println!("安全垫上限本金: ¥{:.0}（已锁死 12 个月生活费 ¥{:.0}）", g.max_safe_capital, 12.0 * expense);
            println!("当前资金爬坡系数: {:.0}%  ->  本期允许实盘预算: ¥{:.0}", g.ramp_factor * 100.0, g.active_budget);
            println!("当前时间: {}  |  盘中防手抖锁: {}", g.time_str, if g.gym_lock_active { "LOCKED（去健身/别盯盘）" } else { "UNLOCKED（盘后可挂单）" });
            println!("执行建议: {}", g.advice);
        }
        _ => {
            eprintln!("Unknown command: {}", cmd);
            print_usage();
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn synthetic_bars(n: usize, base: f64, drift: f64, wave: f64) -> Vec<data::Bar> {
        let mut out = Vec::with_capacity(n);
        for i in 0..n {
            let close = (base + drift * i as f64 + wave * (i as f64 * 0.35).sin()).max(0.5);
            out.push(data::Bar {
                date: format!("2024-{:02}-{:02}", (i / 28) % 12 + 1, (i % 28) + 1),
                open: close * 0.998,
                close,
                high: close * 1.015,
                low: close * 0.985,
                volume: 1_000_000.0,
                amount: 100_000_000.0,
            });
        }
        out
    }

    #[test]
    fn test_gym_time_lock() {
        let g1 = guard::evaluate_guard(300_000.0, 10_000.0, 50_000.0, 0.0, 0.0, 0.25, "10:30");
        assert!(g1.gym_lock_active);
        assert_eq!(g1.active_budget, 12_500.0);

        let g2 = guard::evaluate_guard(300_000.0, 10_000.0, 50_000.0, 1.1, -0.04, 0.25, "16:30");
        assert!(!g2.gym_lock_active);
        assert_eq!(g2.ramp_factor, 0.50);
        assert_eq!(g2.active_budget, 25_000.0);
    }

    #[test]
    fn test_cushion_protection() {
        let g = guard::evaluate_guard(100_000.0, 10_000.0, 50_000.0, 0.0, 0.0, 0.25, "17:00");
        assert_eq!(g.max_safe_capital, 0.0);
    }

    #[test]
    fn test_iopv_circuit_breaker() {
        let bars = synthetic_bars(200, 2.0, 0.0, 0.0);
        let ok_rep = rules::analyze_bars("513100", &bars, 50_000.0, Some(0.5));
        assert_ne!(ok_rep.decision, "REJECT_WAIT");

        let halt_rep = rules::analyze_bars("513100", &bars, 50_000.0, Some(4.8));
        assert_eq!(halt_rep.decision, "REJECT_WAIT");
        assert_eq!(halt_rep.recommended_shares, 0);
        assert!(halt_rep.friction_warnings.iter().any(|w| w.contains("IOPV 溢价熔断")));
    }

    #[test]
    fn test_grid_backtest_runs() {
        let bars = synthetic_bars(300, 2.0, 0.0, 0.08);
        let gs = grid::run_grid_backtest(&bars, 50_000.0);
        assert!(gs.round_trips > 0);
        assert!(gs.step_pct >= 1.5 && gs.step_pct <= 4.5);
    }

    #[test]
    fn test_portfolio_engine_basic() {
        let mut univ = HashMap::new();
        univ.insert("510300".to_string(), synthetic_bars(160, 4.0, 0.002, 0.03));
        univ.insert("511010".to_string(), synthetic_bars(160, 100.0, 0.01, 0.05));
        univ.insert("512890".to_string(), synthetic_bars(160, 1.1, 0.001, 0.01));
        univ.insert("518880".to_string(), synthetic_bars(160, 6.0, 0.005, 0.02));
        let iopv = HashMap::new();
        let rep = portfolio::run_portfolio_engine(&univ, &iopv, 50_000.0).expect("portfolio ok");
        assert!(rep.trading_days > 50);
        assert!(!rep.allocations.is_empty());
    }
}
