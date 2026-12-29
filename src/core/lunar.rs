use chrono::{Datelike, Duration, NaiveDate};

/// Easter Sunday in the Gregorian calendar (Anonymous Gregorian algorithm).
pub fn easter_sunday(year: i32) -> NaiveDate {
    let a = year.rem_euclid(19);
    let b = year.div_euclid(100);
    let c = year.rem_euclid(100);
    let d = b.div_euclid(4);
    let e = b.rem_euclid(4);
    let g = (8 * b + 13).div_euclid(25);
    let h = (19 * a + b - d - g + 15).rem_euclid(30);
    let i = c.div_euclid(4);
    let k = c.rem_euclid(4);
    let wd = (32 + 2 * e + 2 * i - h - k).rem_euclid(7);
    let m = (a + 11 * h + 19 * wd).div_euclid(433);
    let month = (h + wd - 7 * m + 90).div_euclid(25) as u32;
    let day = ((h + wd - 7 * m + 33 * (month as i32) + 19).rem_euclid(32)) as u32;
    NaiveDate::from_ymd_opt(year, month, day).expect("valid easter date")
}

/// Verified Vietnamese Lunar New Year (Mùng 1 Tết, UTC+7) and Mid-Autumn Festival (15/8 ÂL)
/// for 2020..=2045: (year, tet_month, tet_day, mid_autumn_month, mid_autumn_day)
const VN_LUNAR_TABLE: &[(i32, u32, u32, u32, u32)] = &[
    (2020, 1, 25, 10, 1),
    (2021, 2, 12, 9, 21),
    (2022, 2, 1, 9, 10),
    (2023, 1, 22, 9, 29),
    (2024, 2, 10, 9, 17),
    (2025, 1, 29, 10, 6),
    (2026, 2, 17, 9, 25),
    (2027, 2, 6, 9, 15),
    (2028, 1, 26, 10, 3),
    (2029, 2, 13, 9, 22),
    (2030, 2, 3, 9, 12),
    (2031, 1, 23, 10, 1),
    (2032, 2, 11, 9, 19),
    (2033, 1, 31, 9, 8),
    (2034, 2, 19, 9, 27),
    (2035, 2, 8, 9, 16),
    (2036, 1, 28, 10, 4),
    (2037, 2, 15, 9, 24),
    (2038, 2, 4, 9, 13),
    (2039, 1, 24, 10, 2),
    (2040, 2, 12, 9, 21),
    (2041, 2, 1, 9, 10),
    (2042, 1, 22, 9, 28),
    (2043, 2, 10, 9, 17),
    (2044, 1, 30, 10, 5),
    (2045, 2, 17, 9, 25),
];

/// Returns Mùng 1 Tết Nguyên Đán (Vietnamese Lunar New Year) for the given Gregorian year.
pub fn vn_tet_day(year: i32) -> Option<NaiveDate> {
    VN_LUNAR_TABLE
        .iter()
        .find(|&&(y, _, _, _, _)| y == year)
        .and_then(|&(_, m, d, _, _)| NaiveDate::from_ymd_opt(year, m, d))
}

/// Returns Rằm tháng Tám (Vietnamese Mid-Autumn Festival, 15/8 Âm lịch) for the given Gregorian year.
pub fn vn_mid_autumn_day(year: i32) -> Option<NaiveDate> {
    VN_LUNAR_TABLE
        .iter()
        .find(|&&(y, _, _, _, _)| y == year)
        .and_then(|&(_, _, _, m, d)| NaiveDate::from_ymd_opt(year, m, d))
}

/// Returns true if `day` falls within Tết Nguyên Đán celebration window (Giao thừa through Mùng 3).
pub fn is_vn_tet(day: NaiveDate) -> bool {
    if let Some(tet) = vn_tet_day(day.year()) {
        let start = tet - Duration::days(1);
        let end = tet + Duration::days(2);
        if day >= start && day <= end {
            return true;
        }
    }
    false
}

/// Returns true if `day` is Vietnamese Mid-Autumn Festival (15/8 Âm lịch).
pub fn is_vn_mid_autumn(day: NaiveDate) -> bool {
    vn_mid_autumn_day(day.year()).is_some_and(|d| d == day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_easter_known_years() {
        assert_eq!(easter_sunday(2024), NaiveDate::from_ymd_opt(2024, 3, 31).unwrap());
        assert_eq!(easter_sunday(2025), NaiveDate::from_ymd_opt(2025, 4, 20).unwrap());
        assert_eq!(easter_sunday(2026), NaiveDate::from_ymd_opt(2026, 4, 5).unwrap());
        assert_eq!(easter_sunday(2027), NaiveDate::from_ymd_opt(2027, 3, 28).unwrap());
    }

    #[test]
    fn test_vn_lunar_known_years() {
        assert!(is_vn_tet(NaiveDate::from_ymd_opt(2025, 1, 28).unwrap())); // Giao thua
        assert!(is_vn_tet(NaiveDate::from_ymd_opt(2025, 1, 29).unwrap())); // Mung 1
        assert!(is_vn_tet(NaiveDate::from_ymd_opt(2025, 1, 31).unwrap())); // Mung 3
        assert!(!is_vn_tet(NaiveDate::from_ymd_opt(2025, 2, 1).unwrap())); // Mung 4
        assert!(is_vn_tet(NaiveDate::from_ymd_opt(2026, 2, 17).unwrap()));
        assert!(is_vn_mid_autumn(NaiveDate::from_ymd_opt(2025, 10, 6).unwrap()));
        assert!(is_vn_mid_autumn(NaiveDate::from_ymd_opt(2026, 9, 25).unwrap()));
        assert!(!is_vn_mid_autumn(NaiveDate::from_ymd_opt(2026, 9, 24).unwrap()));
    }
}
