use chrono::{Datelike, Local, NaiveTime};
use std::fmt;
use std::process::Command;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Day {
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
    Sunday,
}

impl Day {
    pub fn as_char(&self) -> char {
        match self {
            Day::Monday => 'M',
            Day::Tuesday => 'T',
            Day::Wednesday => 'W',
            Day::Thursday => 'R',
            Day::Friday => 'F',
            Day::Saturday => 'S',
            Day::Sunday => 'U',
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum EventType {
    WakeOrPowerOn,
    // Add others as needed: PowerOn, Wake, Sleep, etc.
}

impl fmt::Display for EventType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EventType::WakeOrPowerOn => write!(f, "wakeorpoweron"),
        }
    }
}

pub struct Schedule {
    pub days: Vec<Day>,
    pub event_type: EventType,
    pub time: String, // Format: HH:mm:ss
}

impl Schedule {
    pub fn new(days: Vec<Day>, event_type: EventType, time: String) -> Self {
        Self {
            days,
            event_type,
            time,
        }
    }

    pub fn to_args(&self) -> Vec<String> {
        let mut days_str = String::new();
        // pmset expects days like MTWFSU
        // Order usually doesn't matter, but let's keep them in input order or sort them if needed.
        // For now, simple concatenation.
        for day in &self.days {
            days_str.push(day.as_char());
        }

        vec![
            "repeat".to_string(),
            self.event_type.to_string(),
            days_str,
            self.time.clone(),
        ]
    }

    pub fn apply(&self) -> std::io::Result<std::process::Output> {
        let args = self.to_args();
        println!("Executing: sudo pmset {}", args.join(" "));
        Command::new("sudo").arg("pmset").args(args).output()
    }
}

pub fn get_status() -> std::io::Result<String> {
    let output = Command::new("pmset").arg("-g").arg("sched").output()?;

    if output.status.success() {
        let raw_output = String::from_utf8_lossy(&output.stdout).to_string();
        Ok(filter_status_output(&raw_output))
    } else {
        Err(std::io::Error::other(
            String::from_utf8_lossy(&output.stderr).to_string(),
        ))
    }
}

fn filter_status_output(output: &str) -> String {
    if output.contains("Repeating power events:") {
        let mut result = String::new();
        let mut in_repeating = false;
        for line in output.lines() {
            if line.trim().starts_with("Repeating power events:") {
                in_repeating = true;
                result.push_str(line);
                result.push('\n');
                continue;
            }
            if line.trim().starts_with("Scheduled power events:") {
                in_repeating = false;
            }
            if in_repeating {
                result.push_str(line);
                result.push('\n');
            }
        }
        return result.trim().to_string();
    } else if output.contains("Scheduled power events:") {
        return "No repeating power events scheduled.".to_string();
    }

    output.to_string()
}

// ============================================================================
// Workflow System
// ============================================================================

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

/// Trait for executable workflows
pub trait Workflow {
    fn execute(&self) -> Result<(), String>;
    fn name(&self) -> &str;
}

/// Configuration for opening a URL
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenUrlWorkflow {
    pub name: String,
    pub url: String,
}

impl Workflow for OpenUrlWorkflow {
    fn execute(&self) -> Result<(), String> {
        println!("Executing workflow: {}", self.name);
        println!("Opening URL: {}", self.url);

        #[cfg(target_os = "macos")]
        let result = Command::new("open").arg(&self.url).output();

        #[cfg(not(target_os = "macos"))]
        let result = Err(std::io::Error::new(
            std::io::ErrorKind::Other,
            "Not supported on this OS",
        ));

        match result {
            Ok(output) => {
                if output.status.success() {
                    println!("✓ Successfully opened URL");
                    Ok(())
                } else {
                    let error = String::from_utf8_lossy(&output.stderr).to_string();
                    Err(format!("Failed to open URL: {}", error))
                }
            }
            Err(e) => Err(format!("Failed to execute command: {}", e)),
        }
    }

    fn name(&self) -> &str {
        &self.name
    }
}

/// Root configuration structure
#[derive(Debug, Serialize, Deserialize)]
pub struct WorkflowConfig {
    pub workflows: Vec<WorkflowItem>,
    pub scheduled_time: Option<String>,
    pub scheduled_days: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum WorkflowItem {
    #[serde(rename = "open_url")]
    OpenUrl(OpenUrlWorkflow),
}

impl WorkflowConfig {
    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self, String> {
        let content =
            fs::read_to_string(path).map_err(|e| format!("Failed to read config file: {}", e))?;

        serde_yaml::from_str(&content).map_err(|e| format!("Failed to parse YAML: {}", e))
    }

    pub fn save<P: AsRef<Path>>(&self, path: P) -> Result<(), String> {
        let content = serde_yaml::to_string(self)
            .map_err(|e| format!("Failed to serialize config: {}", e))?;
        fs::write(path, content).map_err(|e| format!("Failed to write config file: {}", e))
    }

    pub fn validate_execution_time(&self) -> bool {
        // Check days first if configured
        if let Some(scheduled_days) = &self.scheduled_days {
            let now = Local::now();
            let current_weekday = now.weekday();

            // Map chrono Weekday to our char representation
            let current_char = match current_weekday {
                chrono::Weekday::Mon => 'M',
                chrono::Weekday::Tue => 'T',
                chrono::Weekday::Wed => 'W',
                chrono::Weekday::Thu => 'R',
                chrono::Weekday::Fri => 'F',
                chrono::Weekday::Sat => 'S',
                chrono::Weekday::Sun => 'U',
            };

            if !scheduled_days.contains(current_char) {
                println!(
                    "Current day {} ({}) is not in scheduled days {}",
                    current_weekday, current_char, scheduled_days
                );
                return false;
            }
        }

        if let Some(scheduled_str) = &self.scheduled_time {
            let scheduled = match NaiveTime::parse_from_str(scheduled_str, "%H:%M:%S") {
                Ok(t) => t,
                Err(e) => {
                    eprintln!("Failed to parse scheduled time: {}", e);
                    return false;
                }
            };

            let now = Local::now().time();
            // Calculate difference in minutes, handling potential day wrap-around roughly by just checking absolute difference
            // For a robust solution around midnight, we'd need Date info, but we only have Time.
            // Assuming the machine wakes up on the same day or we just compare time components.
            // If scheduled is 23:55 and now is 00:05, this simple diff won't work well without dates.
            // But `alarm` sets repeat wakeups, usually for morning. Let's stick to simple time diff for now.
            // If the user sets it for 10:00, and it runs at 10:05, diff is 5.

            let diff = now - scheduled;
            let diff_minutes = diff.num_minutes().abs();

            if diff_minutes <= 10 {
                true
            } else {
                println!(
                    "Current time {} is not within 10 minutes of scheduled time {}",
                    now.format("%H:%M:%S"),
                    scheduled_str
                );
                false
            }
        } else {
            // No schedule set, allow execution
            true
        }
    }

    pub fn execute_all(&self) -> Result<(), String> {
        println!("Executing {} workflow(s)...\n", self.workflows.len());

        let mut errors = Vec::new();

        for (i, item) in self.workflows.iter().enumerate() {
            println!("[{}/{}]", i + 1, self.workflows.len());

            let result = match item {
                WorkflowItem::OpenUrl(workflow) => workflow.execute(),
            };

            if let Err(e) = result {
                errors.push(e);
            }

            println!();
        }

        if errors.is_empty() {
            println!("✓ All workflows completed successfully");
            Ok(())
        } else {
            Err(format!("Some workflows failed:\n{}", errors.join("\n")))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_days_string() {
        let days = vec![
            Day::Monday,
            Day::Tuesday,
            Day::Wednesday,
            Day::Friday,
            Day::Saturday,
            Day::Sunday,
        ];
        let schedule = Schedule::new(days, EventType::WakeOrPowerOn, "08:30:00".to_string());
        let args = schedule.to_args();
        assert_eq!(args[2], "MTWFSU");
    }
}
