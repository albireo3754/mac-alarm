# Rust Alarm (pmset wrapper)

A Rust CLI tool to manage macOS power scheduling via `pmset`. It allows you to easily schedule wake or power-on events and check the current status.

## Features

- **Schedule Wake/Power On**: Set specific times and days for your Mac to wake up or power on.
- **Check Status**: View currently scheduled repeating power events (filters out system background events).

## Prerequisites

- macOS (uses `pmset`)
- Rust toolchain (cargo)

## Usage

### Check Status

View the current repeating power events:

```bash
cargo run -- --status
```

### Schedule Alarm

Schedule a wake/power-on event.

**Syntax:**
```bash
cargo run -- --time <HH:mm:ss> --days <Days>
```

- `--time`: Time in 24-hour format (default: "08:30:00")
- `--days`: Days of the week (M, T, W, R, F, S, U) (default: "MTWFSU")

**Example:**
Wake up at 7:00 AM on weekdays:
```bash
cargo run -- --time 07:00:00 --days MTWRF
```

**Note:** This command uses `sudo` internally to execute `pmset`, so you may be prompted for your password.

## Project Structure

- `src/main.rs`: CLI entry point and argument parsing.
- `src/lib.rs`: Core logic for `pmset` interaction and output parsing.


  launchctl unload 
  /Users/pray/Library/LaunchAgents/com.alarm.sleepwatcher.plist
  rm /Users/pray/Library/LaunchAgents/com.alarm.sleepwatcher.plist