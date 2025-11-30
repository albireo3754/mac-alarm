# Rust Alarm System

A Rust-based alarm system for macOS that combines `pmset` power scheduling with automated workflow execution. Schedule your Mac to wake up at specific times and automatically run workflows like opening URLs, launching applications, or executing scripts.

## Features

- **⏰ Power Scheduling**: Set specific times and days for your Mac to wake up or power on using `pmset`
- **🔄 Workflow Automation**: Execute predefined workflows when the system wakes up
- **🛡️ Time Validation**: Workflows only run within a 10-minute window of the scheduled time to prevent unwanted executions
- **📅 Day Validation**: Workflows only run on scheduled days of the week
- **📊 Status Checking**: View currently scheduled repeating power events

## Architecture

The system consists of three main binaries:

1. **`alarm`**: CLI tool to schedule wake times using `pmset`
2. **`workflow_runner`**: Executes workflows defined in `workflows.yaml` with time/day validation
3. **Sleepwatcher Integration**: Automatically triggers workflows when the system wakes up

## Prerequisites

- macOS (uses `pmset` and `sleepwatcher`)
- Rust toolchain (cargo)
- Homebrew (for sleepwatcher installation)

## Quick Start

### 1. Build the Project

```bash
cargo build --release
```

### 2. Schedule Your First Alarm

Set a wake/power-on event with specific time and days:

```bash
cargo run --bin alarm -- --time 08:00:00 --days MTWFSU
```

- `--time`: Time in 24-hour format (HH:mm:ss) (default: "08:00:00")
- `--days`: Days of the week using letters:
  - M = Monday, T = Tuesday, W = Wednesday, R = Thursday
  - F = Friday, S = Saturday, U = Sunday
  - (default: "MTWFSU" = all days)

**Examples:**

Wake up at 7:00 AM on weekdays:
```bash
cargo run --bin alarm -- --time 07:00:00 --days MTWRF
```

Wake up at 9:00 AM on weekends:
```bash
cargo run --bin alarm -- --time 09:00:00 --days SU
```

**Note:** This command uses `sudo` internally, so you may be prompted for your password.

### 3. Install Sleepwatcher (First Time Only)

After setting your alarm, install sleepwatcher to enable automatic workflow execution:

```bash
# Install sleepwatcher via Homebrew
brew install sleepwatcher

# Run the installation script
./install.sh
```

This will:
- Build the `workflow_runner` binary
- Create a LaunchAgent to run sleepwatcher on login
- Set up automatic workflow execution on system wake

**Note:** You only need to run `install.sh` once. After that, you can change your alarm schedule anytime by running the `alarm` command, and the workflows will automatically use the new schedule.

## Usage

## Usage

### Changing Your Alarm Schedule

You can change your alarm time or days anytime by running:

```bash
cargo run --bin alarm -- --time 09:00:00 --days MTWRF
```

The `workflows.yaml` file will be automatically updated with the new schedule.

### Check Status

View the current repeating power events:

```bash
cargo run --bin alarm -- --status
```

### Configure Workflows

Edit `workflows.yaml` to define what happens when your Mac wakes up:

```yaml
workflows:
  - type: open_url
    name: Morning YouTube Video
    url: https://www.youtube.com/watch?v=example
scheduled_time: 08:00:00
scheduled_days: MTWFSU
```

The `scheduled_time` and `scheduled_days` fields are automatically updated when you run the `alarm` binary.

### Manual Workflow Testing

Test your workflows manually:

```bash
cargo run --bin workflow_runner
```

## Time Validation

The workflow runner includes built-in safety features:

- **Time Window**: Workflows only execute if the current time is within ±10 minutes of `scheduled_time`
- **Day Validation**: Workflows only execute if the current day matches one of the days in `scheduled_days`

This prevents workflows from running if the system wakes up for other reasons (system updates, user activity, etc.).

## Project Structure

```
src/
├── lib.rs                      # Core library with pmset and workflow logic
└── bin/
    ├── alarm.rs                # CLI for scheduling wake times
    ├── workflow_runner.rs      # Executes workflows with validation
    └── workflow_test.rs        # Testing utilities
scripts/
└── wakeup.sh                   # Script triggered by sleepwatcher
workflows.yaml                  # Workflow configuration
com.alarm.sleepwatcher.plist    # LaunchAgent template
install.sh                      # Installation script
```

## Logs

Check logs for debugging:

```bash
# Workflow execution logs
tail -f ~/Library/Logs/alarm/wakeup.log

# Sleepwatcher daemon logs
tail -f ~/Library/Logs/alarm/sleepwatcher.log
```

## Uninstallation

To remove the sleepwatcher LaunchAgent:

```bash
launchctl unload ~/Library/LaunchAgents/com.alarm.sleepwatcher.plist
rm ~/Library/LaunchAgents/com.alarm.sleepwatcher.plist
```

To remove the scheduled alarm:

```bash
sudo pmset repeat cancel
```