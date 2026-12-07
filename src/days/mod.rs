mod day01;
mod day02;
mod day03;
mod day04;

pub type DayEntryPoint = fn(&str);

pub fn get(day: &str) -> Option<DayEntryPoint> {
    match day {
        "1" => Some(day01::run),
        "2" => Some(day02::run),
        "3" => Some(day03::run),
        "4" => Some(day04::run),
        _ => None,
    }
}
