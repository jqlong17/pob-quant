mod data;
mod guard;
mod rules;

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn arg_val(args: &[String], flag: &str) -> Option<String> {
    args.windows(2).find(|w| w[0] == flag).map(|w| w[1].clone())
}

fn has_flag(args: &[String], flag: &str) -> bool {
    args.iter().any(|a| a == flag)
}

fn print_report_human(r: &rules::AnalysisReport) {
    println!("============================================================");
    println!("{} ({}) | 截至 {} | 收盘 {:.3} | MA20={:.3} MA60={:.3}", r.name, r.code, r.as_of, r.last_close, r.ma20, r.ma60);
    println!("状态机: {}  |  裁决: {}  |  综合分: {:.2}", r.regime.as_str(), r.decision, r.score);
    println!("------------------------------------------------------------");
    if r.decision == "REJECT_WAIT" {
        println!("  [禁止左侧接飞刀] 当前不满足多头/盈亏比条件，建议观望。");
        println!("  右侧突破观察触发位: {:.3} (放量站稳 MA20 后再考虑)", r.buy_high);
    } else if r.decision == "GRID_ONLY" {
        println!("  [震荡网格条件单] 区间 [{:.3}, {:.3}] | 跌破箱体-5%熔断线: {:.3}", r.buy_low, r.take_profit, r.stop_loss);
        println!("  建议仓位: {} 股 (约 ¥{:.0}) | 半凯利建议仓位系数: {:.0}%", r.recommended_shares, r.estimated_amount, r.half_kelly_exposure * 100.0);
    } else {
        println!("  [多头趋势条件单] 买入区间 {:.3} ~ {:.3} | 止盈线 {:.3} | 止损线 {:.3} | 盈亏比 {:.2}:1", r.buy_low, r.buy_high, r.take_profit, r.stop_loss, r.rr_ratio);
        println!("  建议委托: {} 股 (约 ¥{:.0}) | 触发止损最大风险: -¥{:.0} | 半凯利系数: {:.0}%", r.recommended_shares, r.estimated_amount, r.max_risk_cny, r.half_kelly_exposure * 100.0);
    }
    println!("  [三重障碍历史同规则实测] 触发 {} 次 | 胜率 {:.1}% | 均盈 +{:.2}% / 均亏 -{:.2}% | 期望 {:+.2}%",
        r.stats.trades, r.stats.win_rate, r.stats.avg_win_pct, r.stats.avg_loss_pct, r.stats.expectancy_pct);
    println!("  [风控与自检] 夏普 {:.2} | 最大回撤 {:.2}% | 最长水下 {} 交易日 | 奥卡姆门禁: {} | 60天防未来函数: {}",
        r.stats.sharpe, r.stats.max_dd_pct, r.stats.max_ddd_days,
        if r.occam_passed { "PASS" } else { "FAIL" },
        if r.stats.lookahead_audit_passed { "PASS" } else { "FAIL" });
    for w in &r.friction_warnings {
        println!("  [摩擦警告] {}", w);
    }
}

fn report_to_json(r: &rules::AnalysisReport) -> String {
    format!(
        "{{\"code\":\"{}\",\"name\":\"{}\",\"asOf\":\"{}\",\"lastClose\":{:.3},\"regime\":\"{}\",\"decision\":\"{}\",\"buyLow\":{:.3},\"buyHigh\":{:.3},\"stopLoss\":{:.3},\"takeProfit\":{:.3},\"rrRatio\":{:.2},\"shares\":{},\"estimatedAmount\":{:.0},\"maxRiskCny\":{:.0},\"halfKellyExposure\":{:.2},\"occamPassed\":{},\"lookaheadPassed\":{},\"trades\":{},\"winRate\":{:.1},\"expectancyPct\":{:.2},\"sharpe\":{:.2},\"maxDdPct\":{:.2},\"maxDddDays\":{},\"score\":{:.2}}}",
        r.code, r.name, r.as_of, r.last_close, r.regime.as_str(), r.decision,
        r.buy_low, r.buy_high, r.stop_loss, r.take_profit, r.rr_ratio,
        r.recommended_shares, r.estimated_amount, r.max_risk_cny, r.half_kelly_exposure,
        r.occam_passed, r.stats.lookahead_audit_passed,
        r.stats.trades, r.stats.win_rate, r.stats.expectancy_pct,
        r.stats.sharpe, r.stats.max_dd_pct, r.stats.max_ddd_days, r.score
    )
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("pob-quant — A股 7 大量化铁律与东方财富条件单 CLI\n\n用法:\n  pob-quant analyze --csv <path> [--code 512890] [--capital 50000] [--json]\n  pob-quant scan --dir <csv_dir> [--capital 50000] [--json]\n  pob-quant guard --liquid <存款> --expense <月开支> [--capital 50000] [--time 10:30] [--live-sharpe 0.9] [--live-dd -0.05]");
        std::process::exit(1);
    }

    let cmd = args[1].as_str();
    let as_json = has_flag(&args, "--json");

    match cmd {
        "analyze" => {
            let csv = arg_val(&args, "--csv").expect("missing --csv");
            let path = Path::new(&csv);
            let code = arg_val(&args, "--code").unwrap_or_else(|| {
                path.file_stem().and_then(|s| s.to_str()).unwrap_or("UNKNOWN").to_string()
            });
            let capital: f64 = arg_val(&args, "--capital").and_then(|v| v.parse().ok()).unwrap_or(50_000.0);
            let bars = data::load_csv(path).expect("failed to load csv");
            let rep = rules::analyze_bars(&code, &bars, capital);
            if as_json {
                println!("{}", report_to_json(&rep));
            } else {
                print_report_human(&rep);
            }
        }
        "scan" => {
            let dir = arg_val(&args, "--dir").expect("missing --dir");
            let capital: f64 = arg_val(&args, "--capital").and_then(|v| v.parse().ok()).unwrap_or(50_000.0);
            let mut files: Vec<PathBuf> = fs::read_dir(&dir)
                .expect("read dir failed")
                .filter_map(|e| e.ok().map(|x| x.path()))
                .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("csv"))
                .collect();
            files.sort();

            let mut reports = Vec::new();
            for p in files {
                let code = p.file_stem().and_then(|s| s.to_str()).unwrap_or("UNKNOWN").to_string();
                if let Ok(bars) = data::load_csv(&p) {
                    reports.push(rules::analyze_bars(&code, &bars, capital));
                }
            }
            reports.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal));

            if as_json {
                let items: Vec<String> = reports.iter().map(report_to_json).collect();
                println!("[{}]", items.join(","));
            } else {
                println!("=== pob-quant 全市场 7 大铁律扫描结果（本金 ¥{:.0}）===", capital);
                for r in &reports {
                    print_report_human(r);
                }
                if let Some(best) = reports.first() {
                    println!("\n>>> 综合排第 1 标的: {} ({}) | 裁决: {} | 综合分: {:.2}", best.name, best.code, best.decision, best.score);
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
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
