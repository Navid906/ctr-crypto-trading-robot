# CTR Hardware Report & AI Model Recommendations

## Detected Hardware

| Component | Details |
|-----------|---------|
| **CPU** | AMD Ryzen 5 5600H with Radeon Graphics |
| **Cores/Threads** | 6 cores / 12 logical processors |
| **RAM** | ~24 GB DDR4 |
| **GPU** | NVIDIA GeForce GTX 1650 |
| **VRAM** | 4 GB GDDR5 |
| **OS** | Windows 11 |

## AI Model Recommendations

### Tier 1: GPU-Accelerated (4 GB VRAM)

These models fit within the GTX 1650's 4 GB VRAM using Q4_K_M quantization:

| Model | Parameters | VRAM Usage | Speed (est.) | Best For |
|-------|-----------|------------|--------------|----------|
| **Phi-3.5 Mini Instruct** | 3.8B | ~2.5 GB | 25-40 tok/s | Fast reasoning, market analysis |
| **Qwen2.5-3B Instruct** | 3B | ~2.0 GB | 30-50 tok/s | Financial analysis, quick decisions |
| **Llama-3.2-3B Instruct** | 3B | ~2.0 GB | 30-50 tok/s | General trading logic |
| **Gemma-2-2B IT** | 2B | ~1.5 GB | 40-60 tok/s | Lightweight signal validation |

### Tier 2: CPU-Only (24 GB RAM, 6 cores)

These larger models run on CPU via llama.cpp:

| Model | Parameters | RAM Usage | Speed (est.) | Best For |
|-------|-----------|-----------|--------------|----------|
| **Llama-3.1-8B Instruct** | 8B | ~5.5 GB | 8-15 tok/s | Deep market analysis |
| **Mistral-7B Instruct v0.3** | 7B | ~5.0 GB | 10-18 tok/s | Strategy reasoning |
| **Qwen2.5-7B Instruct** | 7B | ~5.0 GB | 10-18 tok/s | Financial Q&A |
| **DeepSeek-R1-Distill-Qwen-7B** | 7B | ~5.0 GB | 8-15 tok/s | Advanced reasoning chains |

### Recommended Setup

**Primary model (GPU):** `Phi-3.5 Mini Instruct` Q4_K_M GGUF
- Fits in 4 GB VRAM with room for context
- Excellent structured reasoning for market analysis
- Fast enough for real-time signal generation

**Secondary model (CPU):** `Llama-3.1-8B Instruct` Q4_K_M GGUF
- Deeper analysis for complex market conditions
- Runs on CPU when GPU is busy or for background analysis

**Fallback model (GPU):** `Qwen2.5-3B Instruct` Q4_K_M GGUF
- Alternative if Phi-3.5 is unavailable
- Good financial domain knowledge

### Why These Models?

1. **Phi-3.5 Mini** — Microsoft's compact model punches above its weight in reasoning tasks, ideal for evaluating trading signals and risk assessment
2. **Llama-3.1-8B** — Meta's model has broad knowledge and strong instruction following for complex strategy decisions
3. **Qwen2.5 series** — Alibaba's models have strong multilingual and numerical reasoning, excellent for financial data

### Safety Note

All AI models in CTR are **strictly advisory-only**. The AI can analyze market conditions and suggest actions, but the Risk Engine has absolute authority over all order execution. No AI model can place, modify, or cancel orders directly.