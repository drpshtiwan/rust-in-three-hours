use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
pub enum GoalError {
    MissingComma(String),
    BadMinute(ParseIntError),
    TooLate(u8),
}

impl fmt::Display for GoalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GoalError::MissingComma(line) => write!(f, "no comma in {line:?}"),
            GoalError::BadMinute(error) => write!(f, "bad minute: {error}"),
            GoalError::TooLate(minute) => write!(f, "minute {minute} is after 120"),
        }
    }
}

impl std::error::Error for GoalError {}

impl From<ParseIntError> for GoalError {
    fn from(error: ParseIntError) -> Self {
        GoalError::BadMinute(error)
    }
}

/// Reads one line such as `Ali, 23`.
pub fn parse_goal(line: &str) -> Result<(String, u8), GoalError> {
    let (player, minute) = line
        .split_once(',')
        .ok_or_else(|| GoalError::MissingComma(line.to_string()))?;
    let minute: u8 = minute.trim().parse()?;
    if minute > 120 {
        return Err(GoalError::TooLate(minute));
    }
    Ok((player.trim().to_string(), minute))
}

pub fn total_minutes(lines: &[&str]) -> Result<u32, GoalError> {
    let mut total = 0;
    for line in lines {
        let (_, minute) = parse_goal(line)?;
        total += u32::from(minute);
    }
    Ok(total)
}

pub fn show() {
    for line in ["Ali, 23", "Karwan 51", "Hemin, abc", "Rebin, 130"] {
        match parse_goal(line) {
            Ok((player, minute)) => println!("ok: {player} at {minute}"),
            Err(error) => println!("error: {error}"),
        }
    }
    println!("{:?}", total_minutes(&["Ali, 23", "Karwan, 51"]));
    println!("{:?}", total_minutes(&["Ali, 23", "oops"]));
}

/// Reads a file with one minute per line and returns the latest minute.
pub fn latest_minute(path: &str) -> Result<u8, Box<dyn std::error::Error>> {
    let text = std::fs::read_to_string(path)?;
    let mut latest = 0;
    for line in text.lines() {
        let minute: u8 = line.trim().parse()?;
        latest = latest.max(minute);
    }
    Ok(latest)
}

pub fn show_files() {
    for path in ["minutes.txt", "bad-minutes.txt", "missing.txt"] {
        match latest_minute(path) {
            Ok(minute) => println!("{path}: latest minute {minute}"),
            Err(error) => println!("{path}: error: {error}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_good_line() {
        let (player, minute) = parse_goal("Ali, 23").unwrap();
        assert_eq!(player, "Ali");
        assert_eq!(minute, 23);
    }

    #[test]
    fn refuses_a_minute_after_120() {
        let result = parse_goal("Ali, 130");
        assert!(matches!(result, Err(GoalError::TooLate(130))));
    }
}
