# Rattle Orderbook

Offline, fixed-point order-book depth simulation for [Anthropic Rattle](https://github.com/anthropics/rattle). Its quantity and distance kernels target formal verification with AnTT. It walks one ordered side of a static book and reports filled/unfilled quantity, volume-weighted average price, worst consumed price, quote notional and slippage from the best level.

使用 8 位定点数的 Rattle 订单簿模拟库，含 AnTT 形式化验证契约。输入买入或卖出数量与一组价格档位，计算已成交、未成交、数量加权均价、最差成交价、成交额和相对最优价的滑点。不连接交易所，不读取账户。

## Run / 运行

```sh
./orderbook buy 1.5 100:1 101:1
./orderbook sell 2 100:0.5 99:0.5
./orderbook test
```

The first example consumes 1 unit at 100 and 0.5 at 101:

```text
requested = 1.50000000
filled = 1.50000000
unfilled = 0.00000000
average_price = 100.33333333
worst_price = 101.00000000
notional = 150.50000000
slippage_bps = 33
```

- Buy orders consume asks from **lowest to highest**. Sell orders consume bids from **highest to lowest**. Invalid ordering is rejected.
- Prices and quantities use unsigned integers scaled by 100,000,000. Input accepts at most eight decimals; scientific notation is not accepted.
- A request larger than available depth returns a partial fill with an explicit unfilled quantity. The simulator never invents liquidity.
- Notional and average price round half up to eight decimals. Slippage uses the unrounded weighted average relative to the best price, rounded to the nearest basis point.
- This is a static market-order estimate. It excludes fees, latency, hidden liquidity, book changes and exchange-specific quantity rules.

## API · 成交规则

| Input / 输入 | Rule / 定义 | Example / 示例 |
| --- | --- | --- |
| `simulate(Buy, 1.5, asks)` | VWAP = Σ(price × fill) / Σ(fill) | 150.5 / 1.5 → 100.33333333 |
| `simulate(Sell, 2, bids)` | Unfilled = request − filled | 2 − 1 → 1 |
| Slippage / 滑点 | Absolute VWAP deviation from best price × 10,000 / best price | 33 bps on the buy above |

API examples show decimal units for readability. Pass integer ticks (`SCALE = 100_000_000`) to the library.

## Native Rattle

Prepare Rattle in sibling directory `../anthropics-rattle/rattle` on x86-64 Linux with AVX2, following the [upstream build guide](https://github.com/anthropics/rattle/blob/main/rattle/README.md#building-from-source).

```sh
bazel build //:rattle_orderbook
bazel test //:orderbook_test
bazel run //cli:orderbook -- buy 1.5 100:1 101:1
./orderbook --native buy 1.5 100:1 101:1
```

[`src/pricing.rt`](src/pricing.rt) is plain Rattle and declares `requires` / `ensures` contracts for per-level fill quantity and price distance. The engine and CLI use Rattle's Rust dialect. [`proofs/Lib.antt`](proofs/Lib.antt) enables the default automatic tactic.

`./orderbook` uses native Rattle on a supported configured host; `./orderbook --local` is a rustc preview that reuses the engine but substitutes the small pricing kernel from [`compat/lib.rs`](compat/lib.rs). Local preview does **not** check Rattle contracts. Native compilation and AnTT proofs remain unverified until run on the required host.

## Interactive Web Counterparts · 在线交互工具

Related browser workflows by [HoldWins Quant Engineering](https://holdwins.com). These references do not imply identical implementation or rounding.

- [Derivatives market monitor](https://holdwins.com/en/market-intel/) · [合约异动监测](https://holdwins.com/market-intel/)

## Status & License · 验证与许可

Only the local rustc preview was tested. Native x86-64 Linux AVX2 Rattle compilation and AnTT proof checking have not been run. Experimental formal-methods reference, not exchange settlement advice.

仅验证了本地兼容版，尚未执行原生 Rattle 构建及 AnTT 证明检查。本项目用于研究，不作为交易所结算依据。

[MIT License](LICENSE) — Copyright (c) 2026 HoldWins Quant Engineering
