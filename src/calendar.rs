//! Day labels and their position in time.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Calendar {
    Julian,
    Gregorian,
}

/// The first day of the year in a style of dating. The year is named after the
/// 1 January that falls into it or, if it begins after January, that precedes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewYear {
    pub month: u8,
    pub day: u8,
}

/// A year, month and day as written.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Date {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

impl NewYear {
    pub const JANUARY: Self = Self { month: 1, day: 1 };

    /// Christmas and September styles begin before the 1 January they are named
    /// after, Annunciation (25 March) and Easter-like styles after it.
    fn begins_early(self) -> bool {
        self.month >= 9
    }

    /// The year that contains the day when years begin on 1 January.
    fn modern_year(self, date: Date) -> i32 {
        let before = (date.month, date.day) < (self.month, self.day);
        match (self.begins_early(), before) {
            (true, false) => date.year - 1,
            (false, true) => date.year + 1,
            _ => date.year,
        }
    }
}

impl Date {
    pub fn new(year: i32, month: u8, day: u8) -> Self {
        Self { year, month, day }
    }
}

impl Calendar {
    fn is_leap(self, year: i32) -> bool {
        match self {
            Self::Julian => year % 4 == 0,
            Self::Gregorian => (year % 4 == 0 && year % 100 != 0) || year % 400 == 0,
        }
    }

    pub fn days_in_month(self, year: i32, month: u8) -> u8 {
        match month {
            2 if self.is_leap(year) => 29,
            2 => 28,
            4 | 6 | 9 | 11 => 30,
            _ => 31,
        }
    }

    /// The Julian day number, which is the same for one day in every calendar.
    /// Years 1 to 9999 are supported.
    pub fn day_number(self, date: Date, new_year: NewYear) -> Option<i64> {
        if !(1..=9999).contains(&date.year) || !(1..=12).contains(&date.month) {
            return None;
        }
        let year = new_year.modern_year(date);
        if !(1..=self.days_in_month(year, date.month)).contains(&date.day) {
            return None;
        }
        // Counting years from March puts the leap day at the end of the year.
        let shift = i64::from(date.month <= 2);
        let year = i64::from(year) + 4800 - shift;
        let month = i64::from(date.month) + 12 * shift - 3;
        let days = i64::from(date.day) + (153 * month + 2) / 5 + 365 * year + year / 4;
        Some(match self {
            Self::Julian => days - 32083,
            Self::Gregorian => days - year / 100 + year / 400 - 32045,
        })
    }

    /// The label of a day when years begin on 1 January.
    pub fn date(self, day_number: i64) -> Date {
        let (century, rest) = match self {
            Self::Julian => (0, day_number + 32082),
            Self::Gregorian => {
                let shifted = day_number + 32044;
                let century = (4 * shifted + 3).div_euclid(146_097);
                (century, shifted - (146_097 * century).div_euclid(4))
            }
        };
        let year = (4 * rest + 3).div_euclid(1461);
        let day = rest - (1461 * year).div_euclid(4);
        let month = (5 * day + 2) / 153;
        Date {
            year: (100 * century + year - 4800 + month / 10) as i32,
            month: (month + 3 - 12 * (month / 10)) as u8,
            day: (day - (153 * month + 2) / 5 + 1) as u8,
        }
    }

    /// The same day a number of years later. 29 February becomes the 28th where
    /// the other year has none.
    pub fn shift_years(self, day_number: i64, years: i64) -> Option<i64> {
        let mut date = self.date(day_number);
        date.year = i32::try_from(i64::from(date.year).checked_add(years)?).ok()?;
        date.day = date.day.min(self.days_in_month(date.year, date.month));
        self.day_number(date, NewYear::JANUARY)
    }
}

/// The first and the last day that have a date in both calendars between the years
/// 1 and 9999.
pub const FIRST_DAY: i64 = 1_721_426;
pub const LAST_DAY: i64 = 5_373_484;

impl NewYear {
    /// Reads a month and day such as `03-25`.
    pub fn parse(text: &str) -> Option<Self> {
        let (month, day) = text.split_once('-')?;
        let new_year = Self {
            month: month.parse().ok()?,
            day: day.parse().ok()?,
        };
        let fits = (1..=12).contains(&new_year.month)
            && (1..=Calendar::Gregorian.days_in_month(1, new_year.month)).contains(&new_year.day);
        fits.then_some(new_year)
    }
}

impl Calendar {
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "julian" => Some(Self::Julian),
            "gregorian" => Some(Self::Gregorian),
            _ => None,
        }
    }
}
