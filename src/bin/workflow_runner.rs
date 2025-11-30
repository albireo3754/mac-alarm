#![allow(clippy::unwrap_used)]
use alarm::WorkflowConfig;
use chrono::Local;
use std::env;

fn main() {
    let config_path = env::args()
        .nth(1)
        .unwrap_or_else(|| "workflows.yaml".to_string());

    println!("Loading workflow configuration from: {}", config_path);
    println!("{}", "=".repeat(60));
    println!();

    match WorkflowConfig::from_file(&config_path) {
        Ok(config) => {
            if !config.validate_execution_time() {
                println!(
                    "Skipping workflow execution: Current time: {} is not within the scheduled: {} window.",
                    Local::now().format("%H:%M:%S"),
                    config.scheduled_time.unwrap_or("N/A".to_string()),
                );
                return;
            }

            if let Err(e) = config.execute_all() {
                eprintln!("\n❌ Error: {}", e);
                std::process::exit(1);
            }
        }
        Err(e) => {
            eprintln!("❌ Failed to load configuration: {}", e);
            std::process::exit(1);
        }
    }
}
