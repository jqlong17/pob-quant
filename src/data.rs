use std::fs;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct Bar {
    pub date: String,
    pub open: f64,
    pub close: f64,
    pub high: f64,
    pub low: f64,
    #[allow(dead_code)]
    pub volume: f64,
    pub amount: f64,
}

pub fn load_csv(path: &Path) -> Result<Vec<Bar>, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("read {}: {}", path.display(), e))?;
    let mut bars = Vec::new();
    for (idx, line) in text.lines().enumerate() {
        let l = line.trim();
        if l.is_empty() || idx == 0 {
            continue;
        }
        let cols: Vec<&str> = l.split(',').collect();
        if cols.len() < 7 {
            continue;
        }
        let Ok(open) = cols[1].parse::<f64>() else { continue };
        let Ok(close) = cols[2].parse::<f64>() else { continue };
        let Ok(high) = cols[3].parse::<f64>() else { continue };
        let Ok(low) = cols[4].parse::<f64>() else { continue };
        let volume = cols[5].parse::<f64>().unwrap_or(0.0);
        let amount = cols[6].parse::<f64>().unwrap_or(0.0);
        bars.push(Bar {
            date: cols[0].to_string(),
            open,
            close,
            high,
            low,
            volume,
            amount,
        });
    }
    if bars.len() < 65 {
        return Err(format!("insufficient bars ({}) in {}", bars.len(), path.display()));
    }
    Ok(bars)
}

pub fn ma_at(bars: &[Bar], idx: usize, n: usize) -> Option<f64> {
    if idx + 1 < n {
        return None;
    }
    let sum: f64 = bars[idx + 1 - n..=idx].iter().map(|b| b.close).sum();
    Some(sum / n as f64)
}

pub fn atr_at(bars: &[Bar], idx: usize, n: usize) -> Option<f64> {
    if idx < n {
        return None;
    }
    let mut sum = 0.0;
    for i in (idx + 1 - n)..=idx {
        let prev_c = bars[i - 1].close;
        let tr = (bars[i].high - bars[i].low)
            .max((bars[i].high - prev_c).abs())
            .max((bars[i].low - prev_c).abs());
        sum += tr;
    }
    Some(sum / n as f64)
}

pub fn adv_at(bars: &[Bar], idx: usize, n: usize) -> f64 {
    let start = idx.saturating_sub(n.saturating_sub(1));
    let slice = &bars[start..=idx];
    let sum: f64 = slice.iter().map(|b| b.amount).sum();
    sum / slice.len().max(1) as f64
}

pub fn worst_week_loss(bars: &[Bar]) -> f64 {
    let mut worst = 0.0_f64;
    for i in 5..bars.len() {
        let r = bars[i].close / bars[i - 5].close - 1.0;
        if r < worst {
            worst = r;
        }
    }
    worst.abs().max(0.01)
}

pub fn rolling_ret_vol(bars: &[Bar], lookback: usize) -> (f64, f64) {
    let n = bars.len();
    let start = n.saturating_sub(lookback + 1);
    if n - start < 20 {
        return (0.0, 0.20);
    }
    let mut rets = Vec::with_capacity(n - start - 1);
    for i in (start + 1)..n {
        rets.push(bars[i].close / bars[i - 1].close - 1.0);
    }
    let mean = rets.iter().sum::<f64>() / rets.len() as f64;
    let var = rets.iter().map(|r| (r - mean).powi(2)).sum::<f64>() / rets.len() as f64;
    let ann_ret = mean * 243.0;
    let ann_vol = (var.sqrt() * (243.0_f64).sqrt()).max(0.05);
    (ann_ret, ann_vol)
}

pub fn etf_name(code: &str) -> &str {
    match code {
        "510300" => "沪深300ETF",
        "159915" => "创业板ETF",
        "510500" => "中证500ETF",
        "512890" => "红利低波ETF",
        "518880" => "黄金ETF",
        "513100" => "纳指ETF",
        "511010" => "国债ETF",
        _ => code,
    }
}
