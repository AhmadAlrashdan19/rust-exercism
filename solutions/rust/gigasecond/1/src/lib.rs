use std::time::Duration;
use time::PlainDateTime as DateTime;

// Returns a DateTime one billion seconds after start.
pub fn after(start: DateTime) -> DateTime {
    // todo!("What time is a gigasecond later than {start}");
    start + Duration::from_secs(1_000_000_000)
}
