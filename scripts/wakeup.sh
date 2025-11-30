#!/bin/bash

# Wake event handler script
# This script is executed by sleepwatcher when the system wakes up

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_DIR="$(dirname "$SCRIPT_DIR")"
WORKFLOW_RUNNER="$PROJECT_DIR/target/release/workflow_runner"
WORKFLOWS_CONFIG="$PROJECT_DIR/workflows.yaml"
LOG_DIR="$HOME/Library/Logs/alarm"
LOG_FILE="$LOG_DIR/wakeup.log"

# Create log directory if it doesn't exist
mkdir -p "$LOG_DIR"

# Log function
log() {
    echo "[$(date '+%Y-%m-%d %H:%M:%S')] $1" >> "$LOG_FILE"
}

log "=========================================="
log "🌅 System woke up!"
log "=========================================="

# Check if workflow_runner exists
if [ ! -f "$WORKFLOW_RUNNER" ]; then
    log "❌ Error: workflow_runner not found at $WORKFLOW_RUNNER"
    log "Please run 'cargo build --release --bin workflow_runner' first"
    exit 1
fi

# Check if workflows.yaml exists
if [ ! -f "$WORKFLOWS_CONFIG" ]; then
    log "❌ Error: workflows.yaml not found at $WORKFLOWS_CONFIG"
    exit 1
fi

log "Executing workflows from: $WORKFLOWS_CONFIG"

# Execute workflow_runner and capture output
if "$WORKFLOW_RUNNER" "$WORKFLOWS_CONFIG" >> "$LOG_FILE" 2>&1; then
    log "✅ Workflows completed successfully"
else
    log "❌ Workflows failed with exit code: $?"
fi

log "Finished processing wake event"
log ""
