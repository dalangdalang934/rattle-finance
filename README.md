# Rattle Finance

面向 [Anthropic Rattle](https://github.com/anthropics/rattle) 的离线金融计算库与 12 个命令。输入价格、数量和费率即可计算，不接交易所、不读取账户，也不需要网络行情。

An independent, offline [Rattle](https://github.com/anthropics/rattle) library and CLI for cost basis, trading fees, net P&L, break-even prices, periodic investing, moving averages and drawdown. All monetary inputs use eight decimal places. No exchange credentials or market data feed required.

## 运行 · Quick start

```sh
./finance --help
./finance pnl 59000 0.10 60000:0.01 54000:0.02
./finance dca 100 100 50
./finance ema 3 10 20 30 70
```

The P&L example buys 0.01 at 60,000 and 0.02 at 54,000, then sells both at 59,000. At 0.10% per fill, gross profit is 90, total fees are 3.45 and net profit is **86.55**.

Use `./finance --local test` for the Rust preview (rustc 1.85+). Native mode requires [the upstream toolchain](https://github.com/anthropics/rattle/blob/main/rattle/README.md#building-from-source) at `../anthropics-rattle/rattle` on x86-64 Linux with AVX2. The native build and AnTT contracts have not been checked.

- **原生 Rattle**：在 x86-64 Linux 上默认走 Bazel 和 Rattle。使用 `./finance --native` 可以强制要求原生模式，缺少环境时直接退出，不会静默改用 Rust。
- **本地预览**：其他平台默认使用 `./finance --local` 模式，直接调用 Rust 2024 编译器（rustc 1.85+），不经过 Cargo。第一次或源码变化时会编译。此模式用 [Rust 参考实现](compat/lib.rs) 替代三个带契约的定价函数，其余计算和命令行复用 .rt 源码，**不能验证 Rattle 契约**。
- `./finance test` 运行当前模式的库测试。调试时可显式指定 `./finance --local test` 或 `./finance --native test`。

## 命令速查

`价格:数量` 可连续输入多笔。费率/每期利率填百分数，`0.10` 表示 0.10%，不是 10%。序列按时间从早到晚排列。

| 示例（前加 `./finance`） | 计算内容 | 示例结果 |
| --- | --- | --- |
| `avg 100:1 50:2` | 按数量加权的成交均价，不含费用 | 66.66666667 |
| `fee 1000 0.10` | 单笔成交额 × 费率 | 1 |
| `pnl 59000 0.10 60000:0.01 54000:0.02` | 全部卖出，扣除各笔买卖手续费 | 毛盈亏 90，手续费 3.45，净盈亏 86.55 |
| `breakeven 0.10 100:1` | 同一买卖费率下，净盈亏不为负的最低卖价 | 100.20020020 |
| `target 80 60 100:1` | 目标均价 80，在 60 买入，反推最小补仓量 | 数量 1，成本 60 |
| `quote 100 100.05` | 买一价、卖一价 → 价差和中间价 | 0.05，100.025 |
| `dca 100 100 50` | 每期 100，依次按 100、50 买入，不计费 | 数量 3，均价 66.66666667 |
| `compound 100 10 10 2` | 本金、期末追加、每期利率、期数 | 142 |
| `roi 100 80` | 初始成本、期末价值 → 收益率 | −20% |
| `sma 3 10 20 30 70` | 最近 3 期简单移动平均 | 40 |
| `ema 3 10 20 30 70` | 前 3 期均值为初值，之后逐期指数加权 | 45 |
| `drawdown 100 80 120 90` | 历史峰值到后续低点的最大跌幅 | 25% |

## 计算约定

- 金额、价格、数量用 8 位定点数，`SCALE = 100_000_000`。库费率单位为基点（10 基点 = 0.10%）。收益率与回撤以百分数 × SCALE 返回。拒绝超出输入精度的值。
- [现货](src/spot.rt)：均价只在最后舍入。每笔成交额和以报价币支付的手续费分别四舍五入到 8 位。回本价按同一舍入规则求最小价格刻度。目标均价按未舍入值判断，不含手续费，已达标返回零，无法达到则报错。
- [定投与复利](src/savings.rt)：每期定投数量向下截至 8 位，剩余现金单列，不滚入下一笔。复利每期先计息、再追加，利率 0–100%，最多 10,000 期。
- [指标](src/indicators.rt)：窗口为 1 至序列长度；EMA 权重为 2/(窗口+1)，逐期四舍五入。所有序列价格必须为正。

## 原生构建与契约

在支持 AVX2 的 x86-64 Linux 上，按[上游构建说明](https://github.com/anthropics/rattle/blob/main/rattle/README.md#building-from-source)准备 Bazel 和 Rattle。项目默认查找同级的 `../anthropics-rattle/rattle/build/rattle`。上游参考版本：[3237c14](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56)。

```sh
bazel build //:rattle_finance
./finance --native test
./finance --native quote 100 100.05
```

[库入口](src/lib.rt) 和 [CLI](cli/src/main.rt) 使用 Rattle 的 Rust 方言。[定价内核](src/pricing.rt) 切换到原生 Rattle，用 `requires`、`ensures` 和 `#[total]` 声明价差、中间价和手续费契约；[AnTT 配置](proofs/Lib.antt) 指定默认自动证明策略。中间价遇到半个最小刻度向下取整。

**状态**：当前仅验证了本地兼容模式，原生构建和 AnTT 证明尚未运行。实验用途，不是交易所账单，也不用于实盘结算。
