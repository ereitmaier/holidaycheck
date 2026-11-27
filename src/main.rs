use chrono::{Datelike, Duration, Local, NaiveDate, Weekday};
use std::collections::HashMap;
use std::env;
use std::process;

type HolidayMap = HashMap<NaiveDate, Vec<&'static str>>;

fn calculate_easter(year: i32) -> NaiveDate {
    let a = year % 19;
    let b = year / 100;
    let c = year % 100;
    let d = b / 4;
    let e = b % 4;
    let g = (8 * b + 13) / 25;
    let h = (19 * a + b - d - g + 15) % 30;
    let i = c / 4;
    let k = c % 4;
    let l = (32 + 2 * e + 2 * i - h - k) % 7;
    let m = (a + 11 * h + 19 * l) / 433;
    let month = (h + l - 7 * m + 90) / 25;
    let day = (h + l - 7 * m + 33 * month + 19) % 32;

    NaiveDate::from_ymd_opt(year, month as u32, day as u32)
        .expect("Ongeldige Paasdatum berekend")
}

fn is_weekend(date: NaiveDate) -> bool {
    matches!(date.weekday(), Weekday::Sat | Weekday::Sun)
}

fn get_holidays(year: i32) -> HolidayMap {
    let pasen = calculate_easter(year);
    let ymd = |m, d| NaiveDate::from_ymd_opt(year, m, d).unwrap();

    // Koningsdag wordt op 26 april gevierd als 27 april op een zondag valt
    let mut koningsdag = ymd(4, 27);
    if koningsdag.weekday() == Weekday::Sun {
        koningsdag -= Duration::days(1);
    }

    let entries = [
        (ymd(1, 1), "Nieuwjaarsdag"),
        (pasen - Duration::days(2), "Goede Vrijdag"),
        (pasen, "Eerste Paasdag"),
        (pasen + Duration::days(1), "Tweede Paasdag"),
        (koningsdag, "Koningsdag"),
        (ymd(5, 5), "Bevrijdingsdag"),
        (pasen + Duration::days(39), "Hemelvaartsdag"),
        (pasen + Duration::days(49), "Eerste Pinksterdag"),
        (pasen + Duration::days(50), "Tweede Pinksterdag"),
        (ymd(12, 25), "Eerste Kerstdag"),
        (ymd(12, 26), "Tweede Kerstdag"),
    ];

    let mut holidays: HolidayMap = HashMap::with_capacity(entries.len());
    for (date, name) in entries {
        holidays.entry(date).or_default().push(name);
    }
    holidays
}

fn print_day(holidays: &HolidayMap, date: NaiveDate) {
    print!("{date}");

    if let Some(names) = holidays.get(&date) {
        print!(" | {}", names.join(", "));
    }
    if is_weekend(date) {
        print!(" | Weekend");
    }
    println!();
}

fn print_calendar(holidays: &HolidayMap, year: i32) {
    println!("Year Overview ({year})");
    let start = NaiveDate::from_ymd_opt(year, 1, 1).unwrap();

    for date in start.iter_days().take_while(|d| d.year() == year) {
        print_day(holidays, date);
    }
}

fn parse_year_arg(args: &[String], default_year: i32) -> Result<i32, String> {
    match args.get(1) {
        Some(arg) => arg
            .parse::<i32>()
            .map_err(|_| format!("Ongeldig jaartal '{arg}'. Gebruik bijv.: {} 2027", args[0])),
        None => Ok(default_year),
    }
}

fn main() {
    let curdate = Local::now().naive_local().date();
    let args: Vec<String> = env::args().collect();

    let year = match parse_year_arg(&args, curdate.year()) {
        Ok(y) => y,
        Err(msg) => {
            eprintln!("Fout: {msg}");
            process::exit(1);
        }
    };

    // Voor 'Today Overview' gebruiken we de feestdagen van het huidige jaar,
    // ook als je een ander jaar opvraagt voor het jaaroverzicht.
    let today_holidays = if year == curdate.year() {
        None
    } else {
        Some(get_holidays(curdate.year()))
    };
    let year_holidays = get_holidays(year);

    println!("Today Overview");
    print_day(today_holidays.as_ref().unwrap_or(&year_holidays), curdate);
    println!();
    print_calendar(&year_holidays, year);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate_easter() {
        assert_eq!(calculate_easter(2024), NaiveDate::from_ymd_opt(2024, 3, 31).unwrap());
        assert_eq!(calculate_easter(2025), NaiveDate::from_ymd_opt(2025, 4, 20).unwrap());
        assert_eq!(calculate_easter(2026), NaiveDate::from_ymd_opt(2026, 4, 5).unwrap());
        assert_eq!(calculate_easter(2035), NaiveDate::from_ymd_opt(2035, 3, 25).unwrap());
    }

    #[test]
    fn test_shifted_koningsdag_2025() {
        let holidays = get_holidays(2025);
        let april_26 = NaiveDate::from_ymd_opt(2025, 4, 26).unwrap();
        let april_27 = NaiveDate::from_ymd_opt(2025, 4, 27).unwrap();

        assert_eq!(holidays.get(&april_26), Some(&vec!["Koningsdag"]));
        assert_eq!(holidays.get(&april_27), None);
    }

    #[test]
    fn test_regular_koningsdag_2026() {
        let holidays = get_holidays(2026);
        let april_27 = NaiveDate::from_ymd_opt(2026, 4, 27).unwrap();

        assert_eq!(holidays.get(&april_27), Some(&vec!["Koningsdag"]));
    }

    #[test]
    fn test_overlapping_holidays_2016() {
        let holidays = get_holidays(2016);
        let may_5 = NaiveDate::from_ymd_opt(2016, 5, 5).unwrap();

        assert_eq!(calculate_easter(2016), NaiveDate::from_ymd_opt(2016, 3, 27).unwrap());
        assert_eq!(
            holidays.get(&may_5),
            Some(&vec!["Bevrijdingsdag", "Hemelvaartsdag"])
        );
    }

    #[test]
    fn test_parse_year_arg() {
        let no_args = vec!["holidaycheck".to_string()];
        assert_eq!(parse_year_arg(&no_args, 2026), Ok(2026));

        let valid_arg = vec!["holidaycheck".to_string(), "2030".to_string()];
        assert_eq!(parse_year_arg(&valid_arg, 2026), Ok(2030));

        let invalid_arg = vec!["holidaycheck".to_string(), "geen_jaar".to_string()];
        assert!(parse_year_arg(&invalid_arg, 2026).is_err());
    }
}
