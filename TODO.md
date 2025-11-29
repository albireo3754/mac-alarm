# Project Roadmap & TODOs

## 1. UI Integration
**Goal:** Create a user-friendly interface for the alarm scheduler.

- [ ] **Design Interface**: Sketch out a simple UI for setting time and days.
- [ ] **Choose Tech Stack**: Decide on a UI framework (e.g., Tauri, Iced, or a separate frontend).
- [ ] **Connect to CLI**:
    - [ ] Make the CLI output machine-readable (e.g., JSON mode) for easier parsing by the UI.
    - [ ] Implement IPC or command execution from the UI to the Rust binary.

## 2. Post-Wake Workflow
**Goal:** Automate tasks to run immediately after the system wakes up.

- [ ] **Wake Detection**:
    - [ ] Research how to detect when the system has just woken up (polling or system listeners).
- [ ] **Task List Definition**:
    - [ ] Define a configuration format (YAML/JSON) for users to list tasks.
    - [ ] Example tasks:
        - Open specific applications (Calendar, Email).
        - Run terminal commands (git pull, system updates).
        - Play music/sound.
- [ ] **Execution Engine**:
    - [ ] Implement a runner that executes these tasks sequentially or in parallel.
