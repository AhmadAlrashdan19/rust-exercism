use std::fmt::Display;

#[derive(Debug, PartialEq, Eq)]
pub struct Clock {
    pub hours: i32,
    pub minutes: i32,
}

impl Clock {
    pub fn new(hours: i32, minutes: i32) -> Self {
        // todo!("Construct a new Clock from {hours} hours and {minutes} minutes");
        let mut time_in_minutes = (hours * 60) + minutes;
        if time_in_minutes < 0 {
            time_in_minutes += (1 - time_in_minutes / (24 * 60)) * 60 * 24;
        }
        
        Self {
            hours: (time_in_minutes / 60) % 24,
            minutes: time_in_minutes % 60
        }
    }

    pub fn add_minutes(&self, minutes: i32) -> Self {
        // todo!("Add {minutes} minutes to existing Clock time");
        Self {
            hours: self.hours,
            minutes: self.minutes + minutes
        }
    }
}

impl Display for Clock {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:02}:{:02}", self.hours, self.minutes)
    }
}
