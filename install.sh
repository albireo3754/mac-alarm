#!/bin/bash

set -e

echo "🔧 Alarm Workflow System Installation"
echo "======================================"
echo ""

# Check if sleepwatcher is installed
if ! command -v sleepwatcher &> /dev/null; then
    echo "❌ sleepwatcher is not installed"
    echo ""
    echo "Please install it using Homebrew:"
    echo "  brew install sleepwatcher"
    echo ""
    exit 1
fi

SLEEPWATCHER_PATH=$(which sleepwatcher)
echo "✓ Found sleepwatcher at: $SLEEPWATCHER_PATH"
echo ""

# Build workflow_runner
echo "🔨 Building workflow_runner..."
cargo build --release --bin workflow_runner
echo "✓ Build complete"
echo ""

# Set up paths
PROJECT_DIR="$(pwd)"
WAKEUP_SCRIPT="$PROJECT_DIR/scripts/wakeup.sh"
WORKFLOWS_CONFIG="$PROJECT_DIR/workflows.yaml"
LOGS_PATH="$HOME/Library/Logs/alarm"
LAUNCH_AGENTS_DIR="$HOME/Library/LaunchAgents"
PLIST_NAME="com.alarm.sleepwatcher.plist"
PLIST_PATH="$LAUNCH_AGENTS_DIR/$PLIST_NAME"

echo "📝 Configuration:"
echo "  Project directory: $PROJECT_DIR"
echo "  Wakeup script: $WAKEUP_SCRIPT"
echo "  Workflows config: $WORKFLOWS_CONFIG"
echo "  Logs directory: $LOGS_PATH"
echo ""

# Create logs directory
mkdir -p "$LOGS_PATH"

# Create plist from template
echo "📄 Creating LaunchAgent plist..."
sed -e "s|SLEEPWATCHER_PATH|$SLEEPWATCHER_PATH|g" \
    -e "s|WAKEUP_SCRIPT_PATH|$WAKEUP_SCRIPT|g" \
    -e "s|LOGS_PATH|$LOGS_PATH|g" \
    com.alarm.sleepwatcher.plist > "$PLIST_PATH"

echo "✓ Created $PLIST_PATH"
echo ""

# Unload if already loaded
if launchctl list | grep -q "com.alarm.sleepwatcher"; then
    echo "🔄 Unloading existing LaunchAgent..."
    launchctl unload "$PLIST_PATH" 2>/dev/null || true
fi

# Load the LaunchAgent
echo "🚀 Loading sleepwatcher LaunchAgent..."
launchctl load "$PLIST_PATH"

echo ""
echo "✅ Installation complete!"
echo ""
echo "The sleepwatcher daemon is now running and will:"
echo "  • Start automatically on login"
echo "  • Execute workflows when the system wakes up"
echo "  • Keep running in the background"
echo ""
echo "You can check the logs at:"
echo "  $LOGS_PATH/wakeup.log"
echo "  $LOGS_PATH/sleepwatcher.log"
echo ""
echo "To test manually, run:"
echo "  $WAKEUP_SCRIPT"
echo ""
echo "To check if sleepwatcher is running:"
echo "  launchctl list | grep com.alarm.sleepwatcher"
echo ""
echo "To uninstall, run:"
echo "  launchctl unload $PLIST_PATH"
echo "  rm $PLIST_PATH"
