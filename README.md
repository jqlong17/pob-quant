<p align="center">
  <img src="assets/hero.jpg" alt="pob-quant hero banner" width="100%" />
</p>

<h1 align="center">pob-quant</h1>

<p align="center">
  <strong>零依赖、单二进制、AI-First 的 A 股个人量化纪律与组合引擎（Rust CLI）</strong><br/>
  把《量化交易》（Ernest Chan）7 大铁律 + 32 只主流 ETF 行情直拉 + IOPV 溢价熔断 + 独立网格回测 + 全天候/动量组合引擎写进一条命令
</p>

<p align="center">
  <a href="README.md">中文文档</a> · <a href="README.en.md">English</a> · <a href="SKILL.md">AI Agent SKILL.md</a>
</p>

---

## v0.2.0 核心升级（开箱即用）

1. **内置行情直拉 + IOPV 溢价熔断（`pob-quant fetch`）**：无需 Python / AKShare，一条命令直连拉取 **32 只 A 股主流高流动性 ETF** 的前复权日线（覆盖宽基、红利、科技、消费、医药、金融、周期、商品、跨境、国债）及东方财富实时 IOPV 折溢价率。凡场内溢价 **> 3.0%** 的标的（如高溢价 QDII 纳指/标普/日经）自动熔断拒绝，严防高位接盘套利盘。
2. **独立路径依赖网格回测器（`GRID_ONLY` 专属指标）**：震荡市不再误套趋势三屏障数据，独立模拟 4 格东财条件单（含万五佣金、5 元最低佣金、100 股整数手及跌破箱体下沿 -5% 破箱熔断），直接输出网格步长、完成轮次、年化、夏普与最大回撤。
3. **多资产组合引擎（`pob-quant portfolio`）**：内置 **50% 全天候风险平价（红利低波/黄金/纳指/国债 60 日波动率倒数加权）+ 50% 周度 Top-2 动量（25 日收益 > 0）+ Carver 调仓死区缓冲（L1 偏离 < 6% 不换仓）**，全链路执行 IOPV 溢价熔断，按 100 股/手精确输出目标持仓与现金余量。
4. **纯 Rust 零外部依赖**：单一静态二进制，原生支持 macOS (Apple Silicon) / Linux (x86_64) / Windows (x86_64)，同时支持人类可读报表与 `--json`（供 Claude Code / Antigravity / OpenClaw 等 AI Agent 直接调用）。

---

## 快速上手（3 条命令跑通）

```bash
# 1. 拉取 32 只主流 ETF 前复权日线 + 实时 IOPV 溢价率
pob-quant fetch --dir ./data

# 2. 扫描全市场 32 只 ETF，输出排行榜 + Top 3 东财条件单卡片
pob-quant scan --dir ./data --capital 50000 --top 3

# 3. 运行多资产组合引擎（50% 全天候风险平价 + 50% 周度 Top-2 动量）
pob-quant portfolio --dir ./data --capital 50000
```

### 其他子命令

```bash
# 单标的分析（自动读取同目录 iopv.csv，也可用 --iopv 手动模拟溢价测试）
pob-quant analyze --csv ./data/512890.csv --capital 50000 --json

# Law 7 纪律门禁（12 个月生活费安全垫 + 资金爬坡 + 盘中防手抖锁）
pob-quant guard --liquid 300000 --expense 10000 --capital 50000 --time 10:30
```

---

## 安装

- **预编译二进制**：前往 [GitHub Releases](https://github.com/jqlong17/pob-quant/releases) 下载对应平台包（macOS arm64 / Linux x86_64 / Windows x86_64）。
- **源码编译**（需 Rust 1.75+，零外部 crate，离线 1 秒编译）：
  ```bash
  git clone https://github.com/jqlong17/pob-quant.git
  cd pob-quant && cargo build --release
  ```

---

## 内置 7 大量化铁律

| 铁律 | 含义 | CLI 实现 |
|---|---|---|
| Law 1 奥卡姆剃刀 | 样本不足 3 年（<756 日）强制告警 | `occam_passed` 样本检验 |
| Law 2 真实摩擦 + IOPV 熔断 | 双边万五 + 5 元最低佣金 + 单手成本预警 + IOPV > 3% 熔断 | `friction_warnings` + `REJECT_WAIT` |
| Law 3 零前视偏差审计 | 截断最后 20 根 K 线复跑，历史信号必须 100% 一致 | `lookahead_audit_passed` |
| Law 4 体制分流 | 趋势（`ACTIONABLE`）/ 震荡网格（`GRID_ONLY`）/ 空头观望（`REJECT_WAIT`） | 独立三屏障回测 + 独立网格回测 |
| Law 5 半凯利 + 尾部风控 | 半凯利与“历史最惨周回撤 <= 5%”取严，100 股整数手 | `half_kelly_exposure` + `max_risk_cny` |
| Law 6 跨资产组合分散 | 50% 全天候风险平价 + 50% 周度 Top-2 动量 + 6% 死区缓冲 | `pob-quant portfolio` |
| Law 7 纪律门禁 | 锁死 12 个月生活费、25%→100% 爬坡、盘中交易时段锁单去健身 | `pob-quant guard` |

---

> **免责声明**：本工具仅用于量化策略研究、历史回测与交易纪律辅助计算，不构成任何投资建议或收益承诺。市场有风险，决策须谨慎。
