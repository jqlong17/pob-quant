use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::process::Command;

pub const UNIVERSE_32: &[(&str, &str, &str)] = &[
    // 宽基
    ("510300", "沪深300ETF", "宽基"),
    ("510500", "中证500ETF", "宽基"),
    ("159915", "创业板ETF", "宽基"),
    ("588000", "科创50ETF", "宽基"),
    ("510050", "上证50ETF", "宽基"),
    ("512100", "中证1000ETF", "宽基"),
    // 红利价值
    ("512890", "红利低波ETF", "红利"),
    ("510880", "红利ETF", "红利"),
    ("515180", "中证红利ETF", "红利"),
    // 科技成长
    ("512480", "半导体ETF", "科技"),
    ("159995", "芯片ETF", "科技"),
    ("515030", "新能源车ETF", "科技"),
    ("515790", "光伏ETF", "科技"),
    ("512660", "军工ETF", "科技"),
    ("515050", "5G通信ETF", "科技"),
    ("512720", "计算机ETF", "科技"),
    // 消费医药金融周期
    ("512010", "医药ETF", "医药"),
    ("159928", "消费ETF", "消费"),
    ("512690", "酒ETF", "消费"),
    ("512000", "券商ETF", "金融"),
    ("512800", "银行ETF", "金融"),
    ("515220", "煤炭ETF", "周期"),
    ("512400", "有色金属ETF", "周期"),
    // 商品贵金属
    ("518880", "黄金ETF", "商品"),
    ("159985", "豆粕ETF", "商品"),
    // 跨境全球
    ("513100", "纳指ETF", "跨境"),
    ("513500", "标普500ETF", "跨境"),
    ("513180", "恒生科技ETF", "跨境"),
    ("513050", "中概互联ETF", "跨境"),
    ("513520", "日经ETF", "跨境"),
    // 债底防守
    ("511010", "国债ETF", "债底"),
    ("511260", "十年国债ETF", "债底"),
];

pub fn lookup_etf_name(code: &str) -> &str {
    for &(c, name, _) in UNIVERSE_32 {
        if c == code {
            return name;
        }
    }
    code
}

pub fn to_tencent_symbol(code: &str) -> String {
    let c = code.trim();
    if c.starts_with("sh") || c.starts_with("sz") {
        return c.to_string();
    }
    if c.starts_with('5') || c.starts_with('6') || c.starts_with("11") {
        format!("sh{}", c)
    } else {
        format!("sz{}", c)
    }
}

fn curl_get(url: &str) -> Result<String, String> {
    let out = Command::new("curl")
        .args([
            "-sS",
            "--max-time",
            "15",
            "--retry",
            "2",
            "-H",
            "User-Agent: Mozilla/5.0",
            url,
        ])
        .output()
        .map_err(|e| format!("curl exec failed: {}", e))?;
    if !out.status.success() {
        return Err(format!("curl failed for {}", url));
    }
    String::from_utf8(out.stdout).map_err(|e| e.to_string())
}

/// Extract JSON array of daily OHLCV rows from Tencent fqkline response without external JSON crate.
fn parse_tencent_kline_rows(body: &str) -> Vec<(String, f64, f64, f64, f64, f64, f64)> {
    let mut rows = Vec::new();
    // Locate "qfqday":[ or "day":[
    let key_pos = body.find("\"qfqday\":[").or_else(|| body.find("\"day\":["));
    let Some(start_idx) = key_pos else { return rows };
    let rest = &body[start_idx..];
    let Some(arr_start) = rest.find("[[") else { return rows };
    let slice = &rest[arr_start..];
    let Some(arr_end) = slice.find("]]") else { return rows };
    let inner = &slice[1..=arr_end]; // starts with [ ... ]

    for chunk in inner.split("],[") {
        let clean = chunk.trim_matches(|c| c == '[' || c == ']');
        let parts: Vec<&str> = clean
            .split(',')
            .map(|s| s.trim().trim_matches('"'))
            .collect();
        if parts.len() < 6 {
            continue;
        }
        let date = parts[0].to_string();
        if date.len() != 10 || !date.contains('-') {
            continue;
        }
        let Ok(open) = parts[1].parse::<f64>() else { continue };
        let Ok(close) = parts[2].parse::<f64>() else { continue };
        let Ok(high) = parts[3].parse::<f64>() else { continue };
        let Ok(low) = parts[4].parse::<f64>() else { continue };
        let volume = parts[5].parse::<f64>().unwrap_or(0.0);
        // Tencent ETF volume is in lots/shares; approximate turnover amount if absent
        let amount = if parts.len() >= 9 {
            parts[8].parse::<f64>().unwrap_or(volume * close * 100.0)
        } else {
            volume * close * 100.0
        };
        rows.push((date, open, close, high, low, volume, amount));
    }
    rows
}

pub fn fetch_single_etf(code: &str, out_dir: &Path, days: usize) -> Result<usize, String> {
    let sym = to_tencent_symbol(code);
    // Pull up to 2200 days (2018-2026) in chunks if needed; Tencent supports up to 640-1000 per call,
    // or year-by-year; 1000 bars (~4 years) cleanly satisfies Law 1 (756+ days) in 1 single fast request!
    let url = format!(
        "https://web.ifzq.gtimg.cn/appstock/app/fqkline/get?param={},day,,,{},qfq",
        sym, days
    );
    let body = curl_get(&url)?;
    let rows = parse_tencent_kline_rows(&body);
    if rows.is_empty() {
        return Err(format!("no klines parsed for {}", code));
    }
    fs::create_dir_all(out_dir).map_err(|e| e.to_string())?;
    let csv_path = out_dir.join(format!("{}.csv", code));
    let mut content = String::from("date,open,close,high,low,volume,amount\n");
    for (d, o, c, h, l, v, a) in &rows {
        content.push_str(&format!("{},{:.4},{:.4},{:.4},{:.4},{:.1},{:.1}\n", d, o, c, h, l, v, a));
    }
    fs::write(&csv_path, content).map_err(|e| e.to_string())?;
    Ok(rows.len())
}

/// Fetch Eastmoney real-time ETF IOPV premium/discount map (f12=code, f402=discount_pct -> premium = -f402).
/// Saved to `<out_dir>/iopv.csv` as `code,premium_pct`.
pub fn fetch_iopv_map(out_dir: &Path) -> HashMap<String, f64> {
    let _ = fs::create_dir_all(out_dir);
    let mut map = HashMap::new();
    // Query top 200 liquid ETFs by turnover (fid=f6)
    for page in 1..=3 {
        let url = format!(
            "https://push2delay.eastmoney.com/api/qt/clist/get?pn={}&pz=100&po=1&np=1&ut=bd1d9ddb04089700cf9c27f6f7426281&fltt=2&invt=2&fid=f6&fs=b:MK0021,b:MK0022,b:MK0023,b:MK0024&fields=f12,f402,f441",
            page
        );
        let Ok(body) = curl_get(&url) else { continue };
        for item in body.split("{\"f12\":\"").skip(1) {
            let Some(code_end) = item.find('"') else { continue };
            let code = &item[..code_end];
            if code.len() != 6 {
                continue;
            }
            if let Some(p) = item.find("\"f402\":") {
                let tail = &item[p + 7..];
                let num_str: String = tail
                    .chars()
                    .take_while(|c| c.is_ascii_digit() || *c == '.' || *c == '-')
                    .collect();
                if let Ok(discount_pct) = num_str.parse::<f64>() {
                    // Eastmoney f402 is 折价率 (positive = discount, negative = premium)
                    let premium_pct = -discount_pct;
                    map.insert(code.to_string(), (premium_pct * 100.0).round() / 100.0);
                }
            }
        }
    }
    if !map.is_empty() {
        let mut csv = String::from("code,premium_pct\n");
        let mut keys: Vec<&String> = map.keys().collect();
        keys.sort();
        for k in keys {
            csv.push_str(&format!("{},{:.2}\n", k, map[k]));
        }
        let _ = fs::write(out_dir.join("iopv.csv"), csv);
    }
    map
}

pub fn load_iopv_cache(dir: &Path) -> HashMap<String, f64> {
    let mut map = HashMap::new();
    let p = dir.join("iopv.csv");
    if let Ok(text) = fs::read_to_string(p) {
        for (i, line) in text.lines().enumerate() {
            if i == 0 || line.trim().is_empty() {
                continue;
            }
            let cols: Vec<&str> = line.split(',').collect();
            if cols.len() >= 2 {
                if let Ok(v) = cols[1].trim().parse::<f64>() {
                    map.insert(cols[0].trim().to_string(), v);
                }
            }
        }
    }
    map
}
