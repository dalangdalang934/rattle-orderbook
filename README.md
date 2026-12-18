# Rattle Orderbook

Offline, fixed-point order-book depth simulation for [Anthropic Rattle](https://github.com/anthropics/rattle). It walks one ordered side of a static book and reports filled/unfilled quantity, volume-weighted average price, worst consumed price, quote notional and slippage from the best level.

Rattle 订单簿深度离线模拟库：输入买入或卖出数量与一组价格档位，计算已成交、未成交、数量加权均价、最差成交价、成交额和相对最优价的滑点。不连接交易所，不读取账户。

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

## Native Rattle

Prepare Rattle in sibling directory `../anthropics-rattle/rattle` on x86-64 Linux with AVX2, following the [upstream build guide](https://github.com/anthropics/rattle/blob/main/rattle/README.md#building-from-source).

```sh
bazel build //:rattle_orderbook
bazel test //:orderbook_test
bazel run //cli:orderbook -- buy 1.5 100:1 101:1
./orderbook --native buy 1.5 100:1 101:1
```

[`src/pricing.rt`](src/pricing.rt) is plain Rattle and declares contracts for per-level fill quantity and price distance. The engine and CLI use Rattle's Rust dialect. [`proofs/Lib.antt`](proofs/Lib.antt) enables the default automatic tactic.

`./orderbook` uses native Rattle on a supported configured host; `./orderbook --local` is a rustc preview that reuses the engine but substitutes the small pricing kernel from [`compat/lib.rs`](compat/lib.rs). Local preview does **not** check Rattle contracts. Native compilation and AnTT proofs remain unverified until run on the required host.
