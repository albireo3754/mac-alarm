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
        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    } else {
        Err(std::io::Error::other(
            String::from_utf8_lossy(&output.stderr).to_string(),
        ))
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
