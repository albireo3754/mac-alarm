use alarm::{Day, EventType, Schedule, WorkflowConfig, get_status};
use clap::Parser;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Check the current schedule status
    #[arg(short, long)]
    status: bool,

    /// Time to schedule (format: HH:mm:ss)
    #[arg(short, long, default_value = "08:00:00")]
    time: String,

    /// Days to schedule (e.g., MTWFSU)
    #[arg(short, long, default_value = "MTWFSU")]
    days: String,
}

fn main() {
    let args = Args::parse();

    if args.status {
        match get_status() {
            Ok(status) => println!("{}", status),
            Err(e) => eprintln!("Failed to get status: {}", e),
        }
        return;
    }

    let days_vec: Vec<Day> = args
        .days
        .chars()
        .filter_map(|c| match c {
            'M' => Some(Day::Monday),
            'T' => Some(Day::Tuesday),
            'W' => Some(Day::Wednesday),
            'R' => Some(Day::Thursday),
            'F' => Some(Day::Friday),
            'S' => Some(Day::Saturday),
            'U' => Some(Day::Sunday),
            _ => None,
        })
        .collect();

    // If parsing failed or empty, default to all days or handle error.
    // For now, let's assume valid input or fallback to default logic if empty?
    // Actually, let's just use what we parsed. If empty, pmset might complain or do nothing.

    let schedule = Schedule::new(days_vec, EventType::WakeOrPowerOn, args.time.clone());

    match schedule.apply() {
        Ok(output) => {
            if output.status.success() {
                println!("Successfully scheduled wakeorpoweron");

                // Update workflows.yaml
                let config_path = "workflows.yaml";
                match WorkflowConfig::from_file(config_path) {
                    Ok(mut config) => {
                        config.scheduled_time = Some(args.time.clone());
                        config.scheduled_days = Some(args.days.clone());
                        if let Err(e) = config.save(config_path) {
                            eprintln!("Failed to update workflows.yaml: {}", e);
                        } else {
                            println!(
                                "Updated workflows.yaml with scheduled time: {} and days: {}",
                                args.time, args.days
                            );
                        }
                    }
                    Err(e) => {
                        eprintln!(
                            "Warning: Could not load workflows.yaml to update time: {}",
                            e
                        );
                    }
                }

                // Check if sleepwatcher is installed
                println!();
                check_installation_status();
            } else {
                eprintln!(
                    "Failed to schedule: {}",
                    String::from_utf8_lossy(&output.stderr)
                );
            }
        }
        Err(e) => {
            eprintln!("Failed to execute command: {}", e);
        }
    }
}

fn check_installation_status() {
    let home_dir = std::env::var("HOME").unwrap_or_else(|_| String::from("~"));
    let plist_path = format!(
        "{}/Library/LaunchAgents/com.alarm.sleepwatcher.plist",
        home_dir
    );

    if std::path::Path::new(&plist_path).exists() {
        println!("✓ Sleepwatcher is already installed and will use the updated schedule.");
        println!("  The workflows will run automatically when your Mac wakes up.");
    } else {
        println!("⚠️  Sleepwatcher is not installed yet.");
        println!();
        println!("To complete the setup and enable automatic workflow execution:");
        println!("  1. Install sleepwatcher: brew install sleepwatcher");
        println!("  2. Run the installation script: ./install.sh");
        println!();
        println!("After installation, workflows will run automatically when your Mac wakes up.");
    }
}
