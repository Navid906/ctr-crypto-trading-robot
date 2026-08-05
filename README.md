# CTR — Crypto Trading Robot

[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)]()
[![Rust](https://img.shields.io/badge/rust-1.85%2B-orange.svg)]()
[![Tests](https://img.shields.io/badge/tests-108%2B-brightgreen)]()

A production-grade autonomous crypto trading platform built in Rust with a 20-crate workspace architecture. Features an AI advisory module (llama.cpp), absolute-authority risk engine, multi-exchange support, and a web dashboard.

## Architecture

```
┌─────────────────────────────────────────────────────────┐
│                    CTR Binary (CLI)                       │
├─────────────────────────────────────────────────────────┤
│  Dashboard API (Axum)  │  CLI (Clap)  │  Scheduler       │
├─────────────────────────────────────────────────────────┤
│  Strategy Framework  │  AI Advisory (llama.cpp)          │
├─────────────────────────────────────────────────────────┤
│  Risk Engine (ABSOLUTE AUTHORITY)  │  Execution Engine  │
├─────────────────────────────────────────────────────────┤
│  Portfolio  │  Indicators  │  Market Data  │  Memory     │
├─────────────────────────────────────────────────────────┤
│  Exchange Adapters: Binance │ Bybit │ OKX               │
├─────────────────────────────────────────────────────────┤
│  Core Types  │  Config  │  Telemetry  │  Storage        │
└─────────────────────────────────────────────────────────┘
```

## Crates

| Crate | Description |
|-------|-------------|
| `ctr-core` | Core domain types, identifiers, order types |
| `ctr-config` | Configuration with hot-reload and env overrides |
| `ctr-telemetry` | Structured logging, Prometheus metrics |
| `ctr-market-data` | WebSocket streaming, reconnection, sequence validation |
| `ctr-indicators` | SMA, EMA, RSI, ATR technical indicators |
| `ctr-risk` | Risk engine with absolute authority (kill switch, max loss) |
| `ctr-execution` | Idempotent order execution with circuit breaker |
| `ctr-portfolio` | Position tracking, mark-to-market, equity calculation |
| `ctr-strategy` | Strategy framework with signal generation |
| `ctr-backtesting` | Historical replay backtesting engine |
| `ctr-exchange-common` | Exchange traits and shared types |
| `ctr-exchange-binance` | Binance exchange adapter |
| `ctr-exchange-bybit` | Bybit exchange adapter |
| `ctr-exchange-okx` | OKX exchange adapter |
| `ctr-storage` | Database persistence layer |
| `ctr-memory` | Strategy memory and trade journal |
| `ctr-scheduler` | Task scheduling and cron jobs |
| `ctr-ai` | AI advisory module (llama.cpp integration, advisory-only) |
| `ctr-cli` | Command-line interface |
| `ctr-dashboard-api` | REST API and WebSocket dashboard |

## Safety Design

### Risk Engine Has Absolute Authority

The Risk Engine is the **single gatekeeper** for all order execution:

- **Kill Switch** — Instantly halts all trading
- **Max Daily Loss** — Stops trading when daily P&L hits threshold
- **Max Drawdown** — Stops trading when drawdown from peak exceeds limit
- **Max Position Size** — Rejects orders exceeding per-symbol limit
- **Max Exposure** — Rejects orders exceeding total exposure limit
- **News Pause** — Pauses trading during high-impact news events
- **Emergency Flatten** — Force-closes all positions

### AI Is Advisory-Only

The AI module (llama.cpp) can:
- ✅ Analyze market conditions
- ✅ Suggest trading actions
- ✅ Evaluate risk scenarios
- ✅ Generate strategy parameters

The AI module **cannot**:
- ❌ Place orders
- ❌ Modify orders
- ❌ Cancel orders
- ❌ Override the Risk Engine
- ❌ Access exchange API keys

## Hardware Requirements

See [HARDWARE.md](HARDWARE.md) for detailed hardware analysis and AI model recommendations.

### Minimum
- CPU: 4 cores
- RAM: 8 GB
- Storage: 10 GB

### Recommended (Tested)
- CPU: AMD Ryzen 5 5600H (6 cores / 12 threads)
- RAM: 24 GB
- GPU: NVIDIA GTX 1650 (4 GB VRAM)
- Storage: 50 GB SSD

### AI Model Recommendations

| Tier | Model | Hardware | Use Case |
|------|-------|----------|----------|
| GPU | Phi-3.5 Mini (3.8B) | 4 GB VRAM | Fast signal validation |
| GPU | Qwen2.5-3B | 4 GB VRAM | Financial analysis |
| CPU | Llama-3.1-8B | 8 GB RAM | Deep market analysis |
| CPU | Mistral-7B | 8 GB RAM | Strategy reasoning |

## Quick Start

### Prerequisites

1. **Rust** (1.85+): `rustup default stable`
2. **PostgreSQL** (15+): For trade storage
3. **Redis** (7+): For caching and pub/sub
4. **NATS** (2.10+): For event messaging
5. **llama.cpp**: For AI advisory (optional)

### Build

```bash
cargo build --release
```

### Run

```bash
# Run the trading bot
ctr run --config ctr.toml

# Run a backtest
ctr backtest --config backtest.toml

# Check status
ctr status

# Arm kill switch (emergency stop)
ctr kill-switch
```

### Configuration

Create `ctr.toml`:

```toml
app_name = "ctr"
environment = "dev"
log_level = "info"
database_url = "postgres://localhost/ctr"
redis_url = "redis://localhost:6379"
nats_url = "nats://localhost:4222"
dashboard_bind = "127.0.0.1:8080"

[risk]
max_daily_loss = 0.05
max_drawdown = 0.10
max_leverage = 3.0
max_position_size = 0.20
max_exposure = 0.50
kill_switch_armed = false

[exchanges.binance]
enabled = true
testnet = true
rest_url = "https://testnet.binancefuture.com"
ws_url = "wss://stream.binance.com:9443"
symbols = ["BTCUSDT", "ETHUSDT"]
```

Environment overrides use `CTR__` prefix:
```bash
export CTR__RISK__MAX_DAILY_LOSS=0.02
export CTR__RISK__KILL_SWITCH_ARMED=true
```

## Testing

```bash
# Run all tests
cargo test

# Run tests for a specific crate
cargo test -p ctr-risk

# Run with output
cargo test -- --nocapture
```

## Strategy Skills

CTR includes a strategy skill library:

| Strategy | Type | Description |
|----------|------|-------------|
| Grid Trading | Market Making | Places buy/sell orders at grid intervals |
| DCA | Accumulation | Dollar-cost averaging with timing optimization |
| Momentum | Trend Following | Enters on momentum breakouts |
| Mean Reversion | Statistical | Fades extreme moves back to mean |
| Arbitrage | Cross-Exchange | Exploits price differences across exchanges |
| Breakout | Trend Following | Enters on range breakouts |
| VWAP | Execution | Minimizes market impact via VWAP tracking |
| Funding Rate | Carry Trade | Exploits funding rate differentials |

## Dashboard

The dashboard API runs on `http://127.0.0.1:8080`:

- `GET /health` — Health check
- `GET /api/v1/status` — System status
- `GET /api/v1/positions` — Open positions
- `GET /api/v1/risk` — Risk metrics
- `GET /api/v1/metrics` — Prometheus metrics

## License

MIT — See [LICENSE](LICENSE)