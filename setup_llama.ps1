# CTR - llama.cpp Setup Script
# Downloads and builds llama.cpp with CUDA support for NVIDIA GTX 1650
# Downloads recommended AI models (Phi-3.5 Mini, Qwen2.5-3B)

param(
    [switch]$SkipModels,
    [switch]$CPUOnly
)

$ErrorActionPreference = "Stop"
$root = "g:\Test\ACTP V2 Rust"
$llamaDir = "$root\llama.cpp"
$modelsDir = "$root\models"

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "  CTR - llama.cpp Setup Script" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Check for git
if (-not (Get-Command git -ErrorAction SilentlyContinue)) {
    Write-Host "[ERROR] Git is not installed. Please install Git first." -ForegroundColor Red
    exit 1
}

# Check for CMake
if (-not (Get-Command cmake -ErrorAction SilentlyContinue)) {
    Write-Host "[ERROR] CMake is not installed. Please install CMake first." -ForegroundColor Red
    Write-Host "  Run: winget install Kitware.CMake" -ForegroundColor Yellow
    exit 1
}

# Clone llama.cpp
if (-not (Test-Path $llamaDir)) {
    Write-Host "[1/4] Cloning llama.cpp..." -ForegroundColor Green
    git clone https://github.com/ggerganov/llama.cpp.git $llamaDir
} else {
    Write-Host "[1/4] llama.cpp directory exists, updating..." -ForegroundColor Green
    Push-Location $llamaDir
    git pull
    Pop-Location
}

# Build llama.cpp
Write-Host "[2/4] Building llama.cpp..." -ForegroundColor Green
Push-Location $llamaDir

if ($CPUOnly) {
    Write-Host "  Building CPU-only version..." -ForegroundColor Yellow
    cmake -B build -DGGML_NATIVE=ON
    cmake --build build --config Release -j 6
} else {
    # Check for CUDA
    $cudaFound = $false
    try {
        $nvcc = Get-Command nvcc -ErrorAction SilentlyContinue
        if ($nvcc) {
            Write-Host "  CUDA detected, building with GPU support..." -ForegroundColor Yellow
            cmake -B build -DGGML_CUDA=ON -DGGML_NATIVE=ON
            cmake --build build --config Release -j 6
            $cudaFound = $true
        }
    } catch {
        # nvcc not found
    }

    if (-not $cudaFound) {
        Write-Host "  CUDA not found, building CPU-only version..." -ForegroundColor Yellow
        Write-Host "  (Install CUDA Toolkit for GPU acceleration)" -ForegroundColor Yellow
        cmake -B build -DGGML_NATIVE=ON
        cmake --build build --config Release -j 6
    }
}

Pop-Location
Write-Host "  llama.cpp build complete!" -ForegroundColor Green

# Create models directory
if (-not (Test-Path $modelsDir)) {
    New-Item -ItemType Directory -Path $modelsDir -Force | Out-Null
}

# Download models
if (-not $SkipModels) {
    Write-Host "[3/4] Downloading AI models..." -ForegroundColor Green

    # Phi-3.5 Mini (3.8B) - Primary GPU model
    $phi35Url = "https://huggingface.co/microsoft/Phi-3.5-mini-instruct-gguf/resolve/main/Phi-3.5-mini-instruct-q4_k_m.gguf"
    $phi35Path = "$modelsDir\phi-3.5-mini-q4_k_m.gguf"

    if (-not (Test-Path $phi35Path)) {
        Write-Host "  Downloading Phi-3.5 Mini (3.8B) Q4_K_M..." -ForegroundColor Yellow
        Write-Host "  URL: $phi35Url" -ForegroundColor Gray
        try {
            Invoke-WebRequest -Uri $phi35Url -OutFile $phi35Path -UseBasicParsing
            Write-Host "  Phi-3.5 Mini downloaded!" -ForegroundColor Green
        } catch {
            Write-Host "  [WARNING] Failed to download Phi-3.5 Mini: $_" -ForegroundColor Yellow
            Write-Host "  You can download manually from: $phi35Url" -ForegroundColor Yellow
        }
    } else {
        Write-Host "  Phi-3.5 Mini already exists, skipping." -ForegroundColor Yellow
    }

    # Qwen2.5-3B - Fallback GPU model
    $qwenUrl = "https://huggingface.co/Qwen/Qwen2.5-3B-Instruct-GGUF/resolve/main/qwen2.5-3b-instruct-q4_k_m.gguf"
    $qwenPath = "$modelsDir\qwen2.5-3b-q4_k_m.gguf"

    if (-not (Test-Path $qwenPath)) {
        Write-Host "  Downloading Qwen2.5-3B Q4_K_M..." -ForegroundColor Yellow
        try {
            Invoke-WebRequest -Uri $qwenUrl -OutFile $qwenPath -UseBasicParsing
            Write-Host "  Qwen2.5-3B downloaded!" -ForegroundColor Green
        } catch {
            Write-Host "  [WARNING] Failed to download Qwen2.5-3B: $_" -ForegroundColor Yellow
            Write-Host "  You can download manually from: $qwenUrl" -ForegroundColor Yellow
        }
    } else {
        Write-Host "  Qwen2.5-3B already exists, skipping." -ForegroundColor Yellow
    }
} else {
    Write-Host "[3/4] Skipping model download (--SkipModels)" -ForegroundColor Yellow
}

# Create model config
Write-Host "[4/4] Creating model configuration..." -ForegroundColor Green
$configPath = "$root\ctr-ai.toml"
$configContent = @"
# CTR AI Advisory Configuration
# All AI is strictly advisory-only - cannot place orders

[ai]
enabled = true
llama_cpp_path = "$llamaDir\build\bin\Release\llama-server.exe"
model_path = "$modelsDir\phi-3.5-mini-q4_k_m.gguf"
fallback_model_path = "$modelsDir\qwen2.5-3b-q4_k_m.gguf"

# Inference settings
n_gpu_layers = 35  # Offload layers to GPU (0 for CPU-only)
n_ctx = 4096       # Context window
n_threads = 6      # CPU threads
temperature = 0.3  # Low temperature for analytical tasks
top_p = 0.9

# Safety - AI is advisory only
can_place_orders = false
can_modify_orders = false
can_cancel_orders = false
can_override_risk = false
"@

Set-Content -Path $configPath -Value $configContent -Encoding UTF8
Write-Host "  Config written to: $configPath" -ForegroundColor Green

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "  Setup Complete!" -ForegroundColor Green
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""
Write-Host "Models location: $modelsDir" -ForegroundColor Gray
Write-Host "llama.cpp location: $llamaDir" -ForegroundColor Gray
Write-Host "Config: $configPath" -ForegroundColor Gray
Write-Host ""
Write-Host "To start the llama.cpp server:" -ForegroundColor White
Write-Host "  $llamaDir\build\bin\Release\llama-server.exe -m $modelsDir\phi-3.5-mini-q4_k_m.gguf --port 8081 --n-gpu-layers 35" -ForegroundColor Gray
Write-Host ""
Write-Host "CTR will connect to the llama.cpp server at http://127.0.0.1:8081" -ForegroundColor White