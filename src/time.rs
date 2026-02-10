use std::time::{SystemTime, UNIX_EPOCH};

const SECONDS_DAY: u64 = 86400;
const SECONDS_HOUR: u64 = 3600;
const SECONDS_MINUTE: u64 = 60;

pub fn get_current_time() -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap();

    let seconds = now.as_secs();
    let hours = (seconds % SECONDS_DAY) / SECONDS_HOUR;
    let minutes = (seconds % SECONDS_HOUR) / SECONDS_MINUTE;
    let seconds = seconds % SECONDS_MINUTE;

    format!("{:02}:{:02}:{:02}", hours, minutes, seconds)
}
