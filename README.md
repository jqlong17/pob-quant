<p align="center">
  <img src="./assets/hero.jpg" alt="pob-quant hero banner" width="100%" />
</p>

<p align="center">
  <strong>中文</strong> | <a href="./README.en.md">English</a>
</p>

# pob-quant

**零外部依赖、三端单文件、专为 AI Agent 与个人投资者打造的量化纪律与条件单 Rust CLI。**

延续 [`doctor-rs`](https://github.com/jqlong17/doctor-rs) 的 **AI-First 单文件 CLI** 设计哲学：`pob-quant` 将《Quantitative Trading》（Ernest P. Chan）、Qlib、Robert Carver 与 vectorbt 的 **7 条核心量化铁律** 固化为毫秒级确定性 Rust 工具。任何 AI Agent（Antigravity / Claude Code / Cursor / PobBot）只需通过 `--json` 调用，就能在给出条件单前完成**趋势裁决、防未来函数自检、三重障碍历史胜率回测与仓位纪律门禁**，彻底告别大模型拍脑袋编造买卖点。

---

## 内置 7 大量化铁律

| 法则 | 量化硬门禁 |
| --- | --- |
| **Law 1 · 奥卡姆剃刀** | 自由参数 ≤ 5，历史有效样本 ≥ `252 × 参数数` |
| **Law 2 · 摩擦与手数校验** | A 股 100 股/手取整、单手占本金 > 15% 预警、单笔 < ¥10,000（5 元最低佣金反噬）警告、流动性校验 |
| **Law 3 · 防未来函数自检** | 自动截断最近 60 个交易日重跑信号并逐日比对（`60天防未来函数: PASS`） |
| **Law 4 · 三重障碍历史胜率** | 次日开盘成交 + `wait ≥ 1` 天检测先撞止盈 / 止损 / 20 日到期，输出真实胜率、期望、夏普、最大回撤与最长水下天数 |
| **Law 5 · 状态机与盈亏比** | 空头直接 `REJECT_WAIT` 禁止左侧接飞刀；多头硬校验 `R:R ≥ 1.8`；震荡自动切 `GRID_ONLY` 网格条件单（不设紧止损防洗盘） |
| **Law 6 · 半凯利动态仓位** | 滚动 6 个月收益 ≤ 0 自动缩仓，叠加最差单周厚尾封顶，现金账户硬封顶 1.0 不上杠杆 |
| **Law 7 · 纪律门禁与防手抖锁** | 锁死 12 个月生活应急金 + 25% 初始资金爬坡阶梯 + `09:30–15:00` 盘中防手抖锁（交给券商云端条件单，别盯盘） |

---

## 安装与构建（macOS / Linux / Windows 三端）

- **直接下载预编译二进制**：前往 [GitHub Releases](https://github.com/jqlong17/pob-quant/releases) 下载对应平台单文件（无需安装任何运行时）。
- **从源码编译（零外部 Crate，离线 1 秒编译）**：
  ```bash
  git clone https://github.com/jqlong17/pob-quant.git
  cd pob-quant
  cargo test
  cargo build --release
  ```

---

## 快速使用

```bash
# 1. 全目录扫描，按 7 大铁律打分并自动淘汰空头/低赔率标的
pob-quant scan --dir ./data --capital 50000
pob-quant scan --dir ./data --capital 50000 --json

# 2. 单标的深度体检与条件单参数生成
pob-quant analyze --csv ./data/512890.csv --code 512890 --capital 50000 --json

# 3. 个人纪律门禁与盘中防手抖锁检查
pob-quant guard --liquid 300000 --expense 10000 --capital 50000 --time 10:30
```

> CSV 格式要求：`date,open,close,high,low,volume,amount`（标准前复权日线）。

---

## 给 AI Agent 使用（`SKILL.md`）

仓库根目录内置标准 [`SKILL.md`](./SKILL.md)，可被 Antigravity、Claude Code、Cursor 等智能体直接加载，统一通过 `--json` 获取确定性量化裁决与风控指标。

## 免责声明

本项目仅用于量化模型研究、历史数据统计与条件单参数计算工具演示，不构成任何证券投资建议或收益承诺。股市有风险，所有交易均由投资者在本人持牌券商账户内独立决策并自行承担风险。

## License

MIT
