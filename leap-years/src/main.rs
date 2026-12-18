/// Gregorian rules plus the 4000-year extension. Order matters: from the most
/// specific rule to the most general, the first match wins.
fn is_leap_year(year: u32) -> bool {
    match year {
        y if y % 4000 == 0 => false,
        y if y % 400 == 0 => true,
        y if y % 100 == 0 => false,
        y if y % 4 == 0 => true,
        _ => false,
    }
}

fn next_leap_years(start: u32, count: usize) -> Vec<u32> {
    let mut years = Vec::with_capacity(count);
    let mut y = start;
    while years.len() < count {
        if is_leap_year(y) {
            years.push(y);
        }
        y += 1;
    }
    years
}

fn main() {
    let start = 2026;
    println!("Next 10 leap years from {start}:");
    for y in next_leap_years(start, 10) {
        println!("  {y}");
    }
}

#[cfg(test)]
mod tests {
    use super::{is_leap_year, next_leap_years};

    #[test]
    fn next_leap_years_zero_count_is_empty() {
        assert_eq!(next_leap_years(2026, 0), Vec::<u32>::new());
    }

    #[test]
    fn next_leap_years_includes_leap_start() {
        assert_eq!(next_leap_years(2024, 1), [2024]);
    }

    #[test]
    fn next_leap_years_skips_non_leap_start() {
        assert_eq!(next_leap_years(2025, 1), [2028]);
    }

    #[test]
    fn next_leap_years_returns_consecutive_leap_years() {
        assert_eq!(next_leap_years(2026, 5), [2028, 2032, 2036, 2040, 2044]);
        assert_eq!(next_leap_years(2026, 50).len(), 50);
    }

    #[test]
    fn next_leap_years_skips_century_rules() {
        assert_eq!(next_leap_years(1896, 3), [1896, 1904, 1908]); // 1900
        assert_eq!(next_leap_years(2096, 2), [2096, 2104]); // 2100
        assert_eq!(next_leap_years(3996, 3), [3996, 4004, 4008]); // 4000
    }

    #[test]
    fn divisible_by_4000_is_not_leap() {
        for y in [4000, 8000, 12000] {
            assert!(!is_leap_year(y), "{y}");
        }
    }

    #[test]
    fn divisible_by_400_is_leap() {
        for y in [1600, 2000, 2400, 3600, 4400] {
            assert!(is_leap_year(y), "{y}");
        }
    }

    #[test]
    fn divisible_by_100_not_400_is_not_leap() {
        for y in [1700, 1800, 1900, 2100] {
            assert!(!is_leap_year(y), "{y}");
        }
    }

    #[test]
    fn divisible_by_4_not_100_is_leap() {
        for y in [2008, 2012, 2016] {
            assert!(is_leap_year(y), "{y}");
        }
    }

    #[test]
    fn not_divisible_by_4_is_not_leap() {
        for y in [2017, 2018, 2019] {
            assert!(!is_leap_year(y), "{y}");
        }
    }

    #[test]
    fn next_10_from_2025() {
        let expected = [2028, 2032, 2036, 2040, 2044, 2048, 2052, 2056, 2060, 2064];
        assert_eq!(super::next_leap_years(2025, 10), expected);
    }
}
