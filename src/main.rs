use alarm::{Day, EventType, Schedule, get_status};
use clap::Parser;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Check the current schedule status
    #[arg(short, long)]
    status: bool,

    /// Time to schedule (format: HH:mm:ss)
    #[arg(short, long, default_value = "08:30:00")]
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

    let schedule = Schedule::new(days_vec, EventType::WakeOrPowerOn, args.time);

    match schedule.apply() {
        Ok(output) => {
            if output.status.success() {
                println!("Successfully scheduled wakeorpoweron");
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
