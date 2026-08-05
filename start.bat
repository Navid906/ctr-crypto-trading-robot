@echo off
REM ============================================================
REM  CTR - Crypto Trading Robot - Quick Start Script
REM ============================================================
REM  Usage:
REM    start.bat           - Run the trading bot (default)
REM    start.bat build     - Build the project first, then run
REM    start.bat status    - Show current status
REM    start.bat kill      - Arm the kill switch (emergency stop)
REM    start.bat backtest  - Run a backtest (needs config file arg)
REM    start.bat test      - Run all tests
REM    start.bat help      - Show help
REM ============================================================

setlocal
set "PROJECT_DIR=%~dp0"
cd /d "%PROJECT_DIR%"
set "ACTION=%1"

if "%ACTION%"=="" set "ACTION=run"

if "%ACTION%"=="build" goto do_build
if "%ACTION%"=="status" goto do_status
if "%ACTION%"=="kill" goto do_kill
if "%ACTION%"=="backtest" goto do_backtest
if "%ACTION%"=="test" goto do_test
if "%ACTION%"=="help" goto do_help
if "%ACTION%"=="run" goto do_run

echo Unknown command: %ACTION%
echo Usage: start.bat [build^|status^|kill^|backtest^|test^|help^|run]
goto :eof

:do_build
echo Building CTR (release mode)...
cargo build --release
if errorlevel 1 (
    echo Build failed!
    exit /b 1
)
echo Build successful!
echo.
echo Starting CTR trading bot...
target\release\ctr.exe --config ctr.toml run
goto :eof

:do_status
if not exist "target\release\ctr.exe" (
    echo Binary not found. Run 'start.bat build' first.
    exit /b 1
)
target\release\ctr.exe status
goto :eof

:do_kill
if not exist "target\release\ctr.exe" (
    echo Binary not found. Run 'start.bat build' first.
    exit /b 1
)
target\release\ctr.exe kill-switch
goto :eof

:do_backtest
if not exist "target\release\ctr.exe" (
    echo Binary not found. Run 'start.bat build' first.
    exit /b 1
)
if "%2"=="" (
    echo Usage: start.bat backtest ^<config-file^>
    echo Example: start.bat backtest backtest.toml
    exit /b 1
)
target\release\ctr.exe --config ctr.toml backtest --config %2
goto :eof

:do_test
echo Running all tests...
cargo test
goto :eof

:do_help
if not exist "target\release\ctr.exe" (
    echo Binary not found. Run 'start.bat build' first.
    exit /b 1
)
target\release\ctr.exe --help
goto :eof

:do_run
if not exist "target\release\ctr.exe" (
    echo Binary not found. Building first...
    echo.
    cargo build --release
    if errorlevel 1 (
        echo Build failed!
        exit /b 1
    )
    echo.
)

if not exist "ctr.toml" (
    echo WARNING: ctr.toml not found! Using default configuration.
    echo.
)

echo Starting CTR - Crypto Trading Robot...
echo.
target\release\ctr.exe --config ctr.toml run
goto :eof