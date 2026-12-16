#[derive(Debug, Clone)]
pub struct GuardReport {
    pub max_safe_capital: f64,
    pub ramp_factor: f64,
    pub active_budget: f64,
    pub gym_lock_active: bool,
    pub time_str: String,
    pub advice: String,
}

pub fn evaluate_guard(
    liquid_cash: f64,
    monthly_expense: f64,
    plan_capital: f64,
    live_sharpe: f64,
    live_dd: f64,
    current_ramp: f64,
    hhmm: &str,
) -> GuardReport {
    let after_cushion = (liquid_cash - 12.0 * monthly_expense).max(0.0);
    let twenty_pct = liquid_cash * 0.20;
    let max_safe_capital = plan_capital.min(after_cushion).min(twenty_pct);

    let ramp_factor = if live_sharpe > 0.8 && live_dd > -0.08 {
        (current_ramp + 0.25).min(1.0)
    } else if live_dd <= -0.10 {
        (current_ramp - 0.25).max(0.25)
    } else {
        current_ramp.clamp(0.25, 1.0)
    };
    let active_budget = (max_safe_capital * ramp_factor).round();

    let gym_lock_active = hhmm >= "09:30" && hhmm <= "15:00";
    let advice = if gym_lock_active {
        "盘中防手抖锁已激活（09:30-15:00）：禁止人工盯盘改单！请交给东方财富云端条件单执行，去上班或去健身房。".to_string()
    } else {
        "盘后冷静窗口：允许复盘、审计回测与挂设下一交易日东方财富云端条件单。".to_string()
    };

    GuardReport {
        max_safe_capital,
        ramp_factor,
        active_budget,
        gym_lock_active,
        time_str: hhmm.to_string(),
        advice,
    }
}
