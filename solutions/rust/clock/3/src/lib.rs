use std::fmt::Display;

#[derive(Debug, PartialEq, Eq)]
pub struct Clock {
    pub hours: i32,
    pub minutes: i32,
}

impl Clock {
    pub fn new(hours: i32, minutes: i32) -> Self {
        // todo!("Construct a new Clock from {hours} hours and {minutes} minutes");
        let mut total_minutes = hours * 60 + minutes;

        if total_minutes < 0 {
            total_minutes += (1 - total_minutes / (24 * 60)) * 24 * 60
        }

       Self {
           hours: (total_minutes / 60) % 24,
           minutes: total_minutes % 60
       }
    }

    pub fn add_minutes(&self, minutes: i32) -> Self {
        // todo!("Add {minutes} minutes to existing Clock time");
        Clock::new(self.hours, self.minutes + minutes)
    }
}

impl Display for Clock {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:02}:{:02}", self.hours, self.minutes)
    }
}
