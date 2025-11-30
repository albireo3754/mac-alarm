# Project Roadmap & TODOs

## ✅ Completed

- [x] **Basic pmset wrapper**: Schedule wake/power-on events via CLI
- [x] **Status checking**: View currently scheduled repeating power events
- [x] **Workflow system**: Define and execute workflows in YAML format
- [x] **Time validation**: Only run workflows within 10-minute window of scheduled time
- [x] **Day validation**: Only run workflows on scheduled days
- [x] **Sleepwatcher integration**: Automatic workflow execution on system wake
- [x] **Auto-update config**: `alarm` binary updates `workflows.yaml` with schedule info

## 🚧 In Progress

### Workflow Types
- [x] `open_url`: Open URLs in default browser
- [ ] `open_app`: Launch macOS applications
- [ ] `run_command`: Execute shell commands/scripts
- [ ] `play_sound`: Play audio files
- [ ] `send_notification`: Display macOS notifications

## 📋 Planned Features

### 1. Enhanced Workflow System

- [ ] **Conditional Workflows**: Run workflows based on conditions
  - [ ] Time-based conditions (e.g., only before 10 AM)
  - [ ] Day-based conditions (e.g., different workflows for weekdays vs weekends)
  - [ ] System state conditions (battery level, network status)

- [ ] **Workflow Sequencing**:
  - [ ] Add delay between workflows
  - [ ] Add dependencies (workflow B runs only if workflow A succeeds)
  - [ ] Parallel vs sequential execution options

- [ ] **Error Handling**:
  - [ ] Retry logic for failed workflows
  - [ ] Fallback workflows
  - [ ] Better error logging and notifications

### 2. UI Integration

**Goal:** Create a user-friendly interface for managing alarms and workflows.

- [ ] **Choose Tech Stack**: Tauri vs native macOS app
- [ ] **Core Features**:
  - [ ] Visual schedule editor (time picker, day selector)
  - [ ] Workflow builder with drag-and-drop
  - [ ] Live preview of scheduled alarms
  - [ ] Log viewer for workflow execution history
- [ ] **Menu Bar App**:
  - [ ] Quick access to enable/disable alarms
  - [ ] Status indicator showing next scheduled wake time
  - [ ] Quick workflow trigger

### 3. Advanced Scheduling

- [ ] **Multiple Schedules**: Support different schedules for different workflows
- [ ] **One-time Alarms**: Schedule non-repeating wake events
- [ ] **Smart Scheduling**:
  - [ ] Skip holidays (integrate with calendar)
  - [ ] Adjust for daylight saving time
  - [ ] "Smart wake" - wake up earlier if calendar shows early meeting

### 4. Testing & Reliability

- [ ] **Unit Tests**: Add comprehensive test coverage
- [ ] **Integration Tests**: Test pmset interaction
- [ ] **Mock Mode**: Test workflows without actually executing them
- [ ] **Dry Run**: Preview what workflows would execute without running them

### 5. Configuration Management

- [ ] **Multiple Profiles**: Switch between different workflow sets (weekday, weekend, vacation)
- [ ] **Import/Export**: Share workflow configurations
- [ ] **Validation**: Validate `workflows.yaml` syntax before saving
- [ ] **Migration**: Handle config format changes gracefully

### 6. Monitoring & Logging

- [ ] **Dashboard**: View execution history and statistics
- [ ] **Metrics**: Track workflow success/failure rates
- [ ] **Alerts**: Notify if workflows consistently fail
- [ ] **Log Rotation**: Prevent log files from growing too large

### 7. Documentation

- [ ] **User Guide**: Step-by-step setup and usage instructions
- [ ] **Workflow Examples**: Collection of useful workflow configurations
- [ ] **Troubleshooting Guide**: Common issues and solutions
- [ ] **API Documentation**: For potential third-party integrations

## 🐛 Known Issues

- [ ] Time validation doesn't handle midnight crossover well (23:55 → 00:05)
- [ ] No validation for invalid time formats in YAML
- [ ] Sleepwatcher may not trigger if system wakes from hibernation

## 💡 Ideas for Future

- **Cloud Sync**: Sync configurations across multiple Macs
- **Mobile App**: iOS companion app to manage alarms remotely
- **Voice Control**: Siri shortcuts integration
- **Smart Home Integration**: Trigger HomeKit scenes on wake
- **Focus Modes**: Different workflows for different macOS Focus modes
- **Weather Integration**: Adjust workflows based on weather (e.g., skip outdoor reminder if raining)
