mod day01;

pub type DayEntryPoint = fn(&str);

pub fn get(day: &str) -> Option<DayEntryPoint> {
    match day {
        "1" => Some(day01::run),
        _ => None,
    }
}
