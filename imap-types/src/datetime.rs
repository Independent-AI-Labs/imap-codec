//! Date and time-related types.

use core::fmt::{Debug, Formatter};

use bounded_static::{IntoBoundedStatic, ToBoundedStatic};

use crate::datetime::error::{DateTimeError, NaiveDateError};

/// A date and time with an offset from UTC, as IMAP's `date-time` carries it.
///
/// Two values are equal when all their fields are equal. Use
/// [`DateTime::timestamp`] to compare the instants they name.
#[derive(Clone, Eq, PartialEq, Hash)]
pub struct DateTime {
    date: NaiveDate,
    hour: u8,
    minute: u8,
    second: u8,
    offset_minutes: i16,
}

impl DateTime {
    /// Validates the time and the offset (in minutes east of UTC).
    pub fn validate(
        hour: u8,
        minute: u8,
        second: u8,
        offset_minutes: i16,
    ) -> Result<(), DateTimeError> {
        if hour > 23 {
            return Err(DateTimeError::HourOutOfRange { got: hour });
        }

        if minute > 59 {
            return Err(DateTimeError::MinuteOutOfRange { got: minute });
        }

        if second > 59 {
            return Err(DateTimeError::SecondOutOfRange { got: second });
        }

        if !(-MAX_OFFSET_MINUTES..=MAX_OFFSET_MINUTES).contains(&offset_minutes) {
            return Err(DateTimeError::OffsetOutOfRange {
                got: offset_minutes,
            });
        }

        Ok(())
    }

    /// Constructs a date time without validation.
    ///
    /// # Warning: IMAP conformance
    ///
    /// The caller must ensure that the values are valid according to [`Self::validate`]. Failing to
    /// do so may create invalid/unparsable IMAP messages, or even produce unintended protocol flows.
    /// Do not call this constructor with untrusted data.
    ///
    /// Note: This method will `panic!` on wrong input in debug builds.
    pub fn unvalidated(
        date: NaiveDate,
        hour: u8,
        minute: u8,
        second: u8,
        offset_minutes: i16,
    ) -> Self {
        #[cfg(debug_assertions)]
        Self::validate(hour, minute, second, offset_minutes).unwrap();

        Self {
            date,
            hour,
            minute,
            second,
            offset_minutes,
        }
    }

    /// Constructs a date time, validating that it fits into IMAP.
    ///
    /// `offset_minutes` is the offset east of UTC, in minutes, e.g., `-480`
    /// for `-0800`.
    pub fn new(
        date: NaiveDate,
        hour: u8,
        minute: u8,
        second: u8,
        offset_minutes: i16,
    ) -> Result<Self, DateTimeError> {
        Self::validate(hour, minute, second, offset_minutes)?;

        Ok(Self {
            date,
            hour,
            minute,
            second,
            offset_minutes,
        })
    }

    /// Local date.
    pub fn date(&self) -> NaiveDate {
        self.date.clone()
    }

    /// Local hour, in `0..=23`.
    pub fn hour(&self) -> u8 {
        self.hour
    }

    /// Local minute, in `0..=59`.
    pub fn minute(&self) -> u8 {
        self.minute
    }

    /// Local second, in `0..=59`.
    pub fn second(&self) -> u8 {
        self.second
    }

    /// Offset east of UTC, in minutes, in `-1439..=1439`.
    pub fn offset_minutes(&self) -> i16 {
        self.offset_minutes
    }

    /// Seconds since 1970-01-01T00:00:00Z, negative before it.
    pub fn timestamp(&self) -> i64 {
        let minutes = i64::from(self.hour) * 60 + i64::from(self.minute);
        let utc_minutes = minutes - i64::from(self.offset_minutes);

        self.date.days_since_epoch() * 86_400 + utc_minutes * 60 + i64::from(self.second)
    }

    /// Writes the date and time without the offset, as RFC 3339 does.
    fn write_local(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "{:?}T{:02}:{:02}:{:02}",
            self.date, self.hour, self.minute, self.second
        )
    }

    /// Writes the offset as `+hh:mm` or `-hh:mm`.
    fn write_offset(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        let sign = if self.offset_minutes < 0 { '-' } else { '+' };
        let offset = self.offset_minutes.unsigned_abs();

        write!(f, "{sign}{:02}:{:02}", offset / 60, offset % 60)
    }
}

impl Debug for DateTime {
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        self.write_local(f)?;
        self.write_offset(f)
    }
}

impl IntoBoundedStatic for DateTime {
    type Static = Self;

    fn into_static(self) -> Self::Static {
        self
    }
}

impl ToBoundedStatic for DateTime {
    type Static = Self;

    fn to_static(&self) -> Self::Static {
        self.clone()
    }
}

/// A calendar date without a time, as IMAP's `date` carries it.
#[derive(Clone, Eq, PartialEq, Hash)]
pub struct NaiveDate {
    year: u16,
    month: u8,
    day: u8,
}

impl NaiveDate {
    /// Validates that the date exists and that its year has four digits.
    pub fn validate(year: u16, month: u8, day: u8) -> Result<(), NaiveDateError> {
        if year > 9999 {
            return Err(NaiveDateError::YearOutOfRange { got: year.into() });
        }

        if !(1..=12).contains(&month) {
            return Err(NaiveDateError::MonthOutOfRange { got: month });
        }

        let max = days_in_month(year, month);

        if !(1..=max).contains(&day) {
            return Err(NaiveDateError::DayOutOfRange { got: day, max });
        }

        Ok(())
    }

    /// Constructs a naive date without validation.
    ///
    /// # Warning: IMAP conformance
    ///
    /// The caller must ensure that the values are valid according to [`Self::validate`]. Failing to
    /// do so may create invalid/unparsable IMAP messages, or even produce unintended protocol flows.
    /// Do not call this constructor with untrusted data.
    ///
    /// Note: This method will `panic!` on wrong input in debug builds.
    pub fn unvalidated(year: u16, month: u8, day: u8) -> Self {
        #[cfg(debug_assertions)]
        Self::validate(year, month, day).unwrap();

        Self { year, month, day }
    }

    /// Constructs a date, validating that it exists and fits into IMAP.
    pub fn new(year: u16, month: u8, day: u8) -> Result<Self, NaiveDateError> {
        Self::validate(year, month, day)?;

        Ok(Self { year, month, day })
    }

    /// Year, in `0..=9999`.
    pub fn year(&self) -> u16 {
        self.year
    }

    /// Month, in `1..=12`.
    pub fn month(&self) -> u8 {
        self.month
    }

    /// Day of month, in `1..=31`.
    pub fn day(&self) -> u8 {
        self.day
    }

    /// Days since 1970-01-01 in the proleptic Gregorian calendar.
    ///
    /// The year is taken to start in March, so that a leap day is its last day. 719468 is the
    /// number of days from 0000-03-01 to 1970-01-01.
    fn days_since_epoch(&self) -> i64 {
        let (month, day) = (i64::from(self.month), i64::from(self.day));
        let year = i64::from(self.year) - i64::from(month <= 2);
        let day_of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
        let leap_days = year.div_euclid(4) - year.div_euclid(100) + year.div_euclid(400);

        year * 365 + leap_days + day_of_year - 719_468
    }
}

impl Debug for NaiveDate {
    fn fmt(&self, f: &mut Formatter) -> core::fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

impl IntoBoundedStatic for NaiveDate {
    type Static = Self;

    fn into_static(self) -> Self::Static {
        self
    }
}

impl ToBoundedStatic for NaiveDate {
    type Static = Self;

    fn to_static(&self) -> Self::Static {
        self.clone()
    }
}

/// Largest UTC offset (in minutes) representable in IMAP's `zone`.
///
/// IMAP encodes the zone as `("+" / "-") hhmm`. Hours are limited to `23`
/// and minutes to `59`, i.e., the offset is strictly less than one day.
const MAX_OFFSET_MINUTES: i16 = 23 * 60 + 59;

fn is_leap_year(year: u16) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn days_in_month(year: u16, month: u8) -> u8 {
    match month {
        2 if is_leap_year(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Serializes a [`DateTime`] as an RFC 3339 string and a [`NaiveDate`] as its
/// date part.
#[cfg(feature = "serde")]
mod serde_impl {
    use alloc::string::String;
    use core::fmt::{Display, Formatter};

    use serde::{
        Deserialize, Deserializer, Serialize, Serializer,
        de::{Error, Unexpected},
    };

    use super::{
        DateTime, NaiveDate,
        error::{DateTimeError, NaiveDateError},
    };

    /// Displays a date time as RFC 3339, `Z` standing for a zero offset.
    struct Rfc3339<'a>(&'a DateTime);

    impl Display for Rfc3339<'_> {
        fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
            self.0.write_local(f)?;

            match self.0.offset_minutes {
                0 => f.write_str("Z"),
                _ => self.0.write_offset(f),
            }
        }
    }

    impl Serialize for DateTime {
        fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            serializer.collect_str(&Rfc3339(self))
        }
    }

    impl Serialize for NaiveDate {
        fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            serializer.collect_str(&format_args!("{self:?}"))
        }
    }

    impl<'de> Deserialize<'de> for DateTime {
        fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
            let text = String::deserialize(deserializer)?;
            let mut reader = Reader(text.as_bytes());

            match reader.date_time() {
                Some(value) if reader.0.is_empty() => value.map_err(D::Error::custom),
                _ => Err(D::Error::invalid_value(
                    Unexpected::Str(&text),
                    &"an RFC 3339 date and time",
                )),
            }
        }
    }

    impl<'de> Deserialize<'de> for NaiveDate {
        fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
            let text = String::deserialize(deserializer)?;
            let mut reader = Reader(text.as_bytes());

            match reader.date() {
                Some(value) if reader.0.is_empty() => value.map_err(D::Error::custom),
                _ => Err(D::Error::invalid_value(
                    Unexpected::Str(&text),
                    &"a date written `YYYY-MM-DD`",
                )),
            }
        }
    }

    /// Reads fields off the front of a text.
    ///
    /// `None` means the text does not follow the grammar. An inner error means it does, but names a
    /// value that IMAP cannot carry.
    struct Reader<'a>(&'a [u8]);

    impl Reader<'_> {
        /// Reads one byte of `allowed`.
        fn one_of(&mut self, allowed: &[u8]) -> Option<u8> {
            let (first, rest) = self.0.split_first()?;

            allowed.contains(first).then(|| {
                self.0 = rest;
                *first
            })
        }

        /// Reads one digit.
        fn digit(&mut self) -> Option<u32> {
            self.one_of(b"0123456789")
                .map(|digit| u32::from(digit - b'0'))
        }

        /// Reads a number of exactly two digits.
        fn two_digits(&mut self) -> Option<u8> {
            let tens = self.digit()?;
            let ones = self.digit()?;

            u8::try_from(tens * 10 + ones).ok()
        }

        /// Reads a year of four digits, or of four to six digits after a sign.
        fn year(&mut self) -> Option<i32> {
            let sign = self.one_of(b"+-");
            let mut year = 0;

            for _ in 0..4 {
                year = year * 10 + self.digit()?;
            }

            if sign.is_some() {
                for _ in 0..2 {
                    if let Some(digit) = self.digit() {
                        year = year * 10 + digit;
                    }
                }
            }

            let year = i32::try_from(year).ok()?;

            Some(if sign == Some(b'-') { -year } else { year })
        }

        fn date(&mut self) -> Option<Result<NaiveDate, NaiveDateError>> {
            let year = self.year()?;
            self.one_of(b"-")?;
            let month = self.two_digits()?;
            self.one_of(b"-")?;
            let day = self.two_digits()?;

            Some(match u16::try_from(year) {
                Ok(year) => NaiveDate::new(year, month, day),
                Err(_) => Err(NaiveDateError::YearOutOfRange { got: year }),
            })
        }

        /// Reads an optional fraction of a second, in nanoseconds.
        fn nanoseconds(&mut self) -> Option<u32> {
            if self.one_of(b".").is_none() {
                return Some(0);
            }

            let mut nanoseconds = self.digit()? * 100_000_000;
            let mut unit = 10_000_000;

            while let Some(digit) = self.digit() {
                nanoseconds += digit * unit;
                unit /= 10;
            }

            Some(nanoseconds)
        }

        /// Reads an offset from UTC, in minutes.
        fn offset(&mut self) -> Option<i16> {
            let sign = self.one_of(b"Zz+-")?;

            if matches!(sign, b'Z' | b'z') {
                return Some(0);
            }

            let hours = self.two_digits()?;
            self.one_of(b":")?;
            let minutes = self.two_digits().filter(|minutes| *minutes <= 59)?;
            let offset = i16::from(hours) * 60 + i16::from(minutes);

            Some(if sign == b'-' { -offset } else { offset })
        }

        fn date_time(&mut self) -> Option<Result<DateTime, DateTimeError>> {
            let date = self.date()?;
            self.one_of(b"Tt ")?;
            let hour = self.two_digits()?;
            self.one_of(b":")?;
            let minute = self.two_digits()?;
            self.one_of(b":")?;
            let second = self.two_digits()?;
            let nanoseconds = self.nanoseconds()?;
            let offset = self.offset()?;

            Some(match (date, nanoseconds) {
                (Err(error), _) => Err(error.into()),
                (Ok(_), got @ 1..) => Err(DateTimeError::UnalignedNanoSeconds { got }),
                (Ok(date), 0) => DateTime::new(date, hour, minute, second, offset),
            })
        }
    }
}

/// Error-related types.
pub mod error {
    use thiserror::Error;

    #[derive(Clone, Debug, Eq, Error, Hash, Ord, PartialEq, PartialOrd)]
    pub enum DateTimeError {
        #[error("expected `nanos == 0`, got {got}")]
        UnalignedNanoSeconds { got: u32 },
        #[error(transparent)]
        Date(#[from] NaiveDateError),
        #[error("expected `hour <= 23`, got {got}")]
        HourOutOfRange { got: u8 },
        #[error("expected `minute <= 59`, got {got}")]
        MinuteOutOfRange { got: u8 },
        #[error("expected `second <= 59`, got {got}")]
        SecondOutOfRange { got: u8 },
        #[error("expected `-1439 <= offset <= 1439` (minutes), got {got}")]
        OffsetOutOfRange { got: i16 },
    }

    #[derive(Clone, Debug, Eq, Error, Hash, Ord, PartialEq, PartialOrd)]
    pub enum NaiveDateError {
        #[error("expected `0 <= year <= 9999`, got {got}")]
        YearOutOfRange { got: i32 },
        #[error("expected `1 <= month <= 12`, got {got}")]
        MonthOutOfRange { got: u8 },
        #[error("expected `1 <= day <= {max}`, got {got}")]
        DayOutOfRange { got: u8, max: u8 },
    }
}

#[cfg(test)]
mod tests {
    use alloc::format;
    #[cfg(feature = "serde")]
    use alloc::string::ToString;
    use std::println;

    use super::*;

    fn date(year: u16, month: u8, day: u8) -> NaiveDate {
        NaiveDate::new(year, month, day).unwrap()
    }

    #[test]
    fn test_new_date_time_failing() {
        let tests = [
            (
                DateTime::new(date(2020, 2, 1), 24, 0, 0, 0),
                DateTimeError::HourOutOfRange { got: 24 },
            ),
            (
                DateTime::new(date(2020, 2, 1), 0, 60, 0, 0),
                DateTimeError::MinuteOutOfRange { got: 60 },
            ),
            (
                DateTime::new(date(2020, 2, 1), 0, 0, 60, 0),
                DateTimeError::SecondOutOfRange { got: 60 },
            ),
            (
                DateTime::new(date(2020, 2, 1), 0, 0, 0, 1440),
                DateTimeError::OffsetOutOfRange { got: 1440 },
            ),
            (
                DateTime::new(date(2020, 2, 1), 0, 0, 0, -1440),
                DateTimeError::OffsetOutOfRange { got: -1440 },
            ),
        ];

        for (got, expected) in tests {
            println!("{}", got.clone().unwrap_err());
            println!("{:?}", got.clone().unwrap_err());
            assert_eq!(expected, got.unwrap_err());
        }

        assert!(DateTime::new(date(2020, 2, 1), 23, 59, 59, 1439).is_ok());
        assert!(DateTime::new(date(2020, 2, 1), 0, 0, 0, -1439).is_ok());
    }

    #[test]
    fn test_new_naive_date_failing() {
        let tests = [
            (
                NaiveDate::new(10000, 2, 1),
                NaiveDateError::YearOutOfRange { got: 10000 },
            ),
            (
                NaiveDate::new(2020, 0, 1),
                NaiveDateError::MonthOutOfRange { got: 0 },
            ),
            (
                NaiveDate::new(2020, 13, 1),
                NaiveDateError::MonthOutOfRange { got: 13 },
            ),
            (
                NaiveDate::new(2020, 1, 0),
                NaiveDateError::DayOutOfRange { got: 0, max: 31 },
            ),
            (
                NaiveDate::new(2020, 4, 31),
                NaiveDateError::DayOutOfRange { got: 31, max: 30 },
            ),
            (
                NaiveDate::new(2019, 2, 29),
                NaiveDateError::DayOutOfRange { got: 29, max: 28 },
            ),
            (
                NaiveDate::new(1900, 2, 29),
                NaiveDateError::DayOutOfRange { got: 29, max: 28 },
            ),
        ];

        for (got, expected) in tests {
            println!("{}", got.clone().unwrap_err());
            println!("{:?}", got.clone().unwrap_err());
            assert_eq!(expected, got.unwrap_err());
        }

        for year in [0, 2000, 2020, 9996] {
            assert!(NaiveDate::new(year, 2, 29).is_ok(), "{year}");
        }
    }

    #[test]
    fn test_debug() {
        assert_eq!(format!("{:?}", date(7, 2, 1)), "0007-02-01");
        assert_eq!(
            format!(
                "{:?}",
                DateTime::new(date(1994, 2, 7), 21, 52, 25, -480).unwrap()
            ),
            "1994-02-07T21:52:25-08:00"
        );
        assert_eq!(
            format!(
                "{:?}",
                DateTime::new(date(1994, 2, 7), 21, 52, 25, 0).unwrap()
            ),
            "1994-02-07T21:52:25+00:00"
        );
        assert_eq!(
            format!(
                "{:?}",
                DateTime::new(date(1994, 2, 7), 21, 52, 25, -30).unwrap()
            ),
            "1994-02-07T21:52:25-00:30"
        );
    }

    #[test]
    fn test_timestamp() {
        let tests = [
            (date(1970, 1, 1), 0, 0, 0, 0, 0),
            (date(1969, 12, 31), 23, 59, 59, 0, -1),
            (date(1994, 2, 7), 21, 52, 25, -480, 760_686_745),
            (date(2000, 2, 29), 0, 0, 0, 0, 951_782_400),
            (date(2000, 3, 1), 0, 0, 0, 0, 951_868_800),
            (date(0, 1, 1), 0, 0, 0, 0, -62_167_219_200),
            (date(9999, 12, 31), 23, 59, 59, 0, 253_402_300_799),
        ];

        for (date, hour, minute, second, offset, expected) in tests {
            let got = DateTime::new(date, hour, minute, second, offset).unwrap();
            assert_eq!(got.timestamp(), expected, "{got:?}");
        }
    }

    #[test]
    fn test_days_since_epoch_counts_every_day() {
        let mut expected = date(0, 1, 1).days_since_epoch();

        for year in 0..=9999 {
            for month in 1..=12 {
                for day in 1..=days_in_month(year, month) {
                    let got = date(year, month, day);
                    assert_eq!(got.days_since_epoch(), expected, "{got:?}");
                    expected += 1;
                }
            }
        }
    }

    #[test]
    fn test_equality_compares_fields() {
        let utc = DateTime::new(date(2026, 7, 13), 9, 0, 0, 0).unwrap();
        let cest = DateTime::new(date(2026, 7, 13), 11, 0, 0, 120).unwrap();

        assert_eq!(utc.timestamp(), cest.timestamp());
        assert_ne!(utc, cest);
    }

    #[cfg(feature = "serde")]
    #[test]
    fn test_serialization() {
        let tests = [
            (60, r#""2015-05-15T11:22:33+01:00""#),
            (0, r#""2015-05-15T11:22:33Z""#),
            (-480, r#""2015-05-15T11:22:33-08:00""#),
        ];

        for (offset, expected) in tests {
            let value = DateTime::new(date(2015, 5, 15), 11, 22, 33, offset).unwrap();
            let json = serde_json::to_string(&value).unwrap();
            assert_eq!(json, expected);
            assert_eq!(serde_json::from_str::<DateTime>(&json).unwrap(), value);
        }

        let json = serde_json::to_string(&date(7, 2, 1)).unwrap();
        assert_eq!(json, r#""0007-02-01""#);
        assert_eq!(
            serde_json::from_str::<NaiveDate>(&json).unwrap(),
            date(7, 2, 1)
        );
    }

    #[cfg(feature = "serde")]
    #[test]
    fn test_deserialization_date_time() {
        let valid_input = r#""2015-05-15T11:22:33+01:00""#;
        let invalid_input = r#""+12015-05-15T11:22:33+01:00""#;

        let date_time = serde_json::from_str::<DateTime>(valid_input)
            .expect("valid input should deserialize successfully");
        assert_eq!(
            date_time,
            DateTime::new(date(2015, 5, 15), 11, 22, 33, 60).unwrap(),
        );

        let err = serde_json::from_str::<DateTime>(invalid_input)
            .expect_err("invalid input should not deserialize successfully");
        assert_eq!(err.to_string(), r"expected `0 <= year <= 9999`, got 12015");
    }

    #[cfg(feature = "serde")]
    #[test]
    fn test_deserialization_date_time_out_of_range() {
        let tests = [
            (
                "-0001-02-01T12:34:56+01:00",
                "expected `0 <= year <= 9999`, got -1",
            ),
            (
                "2015-02-29T12:34:56+01:00",
                "expected `1 <= day <= 28`, got 29",
            ),
            ("2015-02-01T24:34:56+01:00", "expected `hour <= 23`, got 24"),
            (
                "2015-02-01T12:34:60+01:00",
                "expected `second <= 59`, got 60",
            ),
            (
                "2015-02-01T12:34:56.000000001Z",
                "expected `nanos == 0`, got 1",
            ),
            (
                "2015-02-01T12:34:56.5Z",
                "expected `nanos == 0`, got 500000000",
            ),
            (
                "2015-02-01T12:34:56+24:00",
                "expected `-1439 <= offset <= 1439` (minutes), got 1440",
            ),
        ];

        for (input, expected) in tests {
            let err = serde_json::from_str::<DateTime>(&format!("\"{input}\"")).unwrap_err();
            assert_eq!(err.to_string(), expected, "{input}");
        }

        let whole = serde_json::from_str::<DateTime>(r#""2015-02-01T12:34:56.000Z""#).unwrap();
        assert_eq!(
            whole,
            DateTime::new(date(2015, 2, 1), 12, 34, 56, 0).unwrap()
        );
    }

    #[cfg(feature = "serde")]
    #[test]
    fn test_deserialization_malformed() {
        for input in [
            "",
            "2015-05-15",
            "2015-05-15T11:22:33",
            "2015-05-15T11:22:33.Z",
            "2015-05-15T11:22:33+0100",
            "2015-05-15T11:22:33+01:60",
            "2015-05-15T11:22:33Z ",
            "2015-5-15T11:22:33Z",
            "12015-05-15T11:22:33Z",
        ] {
            let json = format!("\"{input}\"");
            assert!(serde_json::from_str::<DateTime>(&json).is_err(), "{input}");
        }

        for input in ["", "2015-05", "2015-05-15T", "2015-5-15", "12015-05-15"] {
            let json = format!("\"{input}\"");
            assert!(serde_json::from_str::<NaiveDate>(&json).is_err(), "{input}");
        }
    }

    #[cfg(feature = "serde")]
    #[test]
    fn test_deserialization_naive_date() {
        let valid_input = r#""2015-05-15""#;
        let invalid_input = r#""+12015-05-15""#;

        let naive_date = serde_json::from_str::<NaiveDate>(valid_input)
            .expect("valid input should deserialize successfully");
        assert_eq!(naive_date, date(2015, 5, 15));

        let err = serde_json::from_str::<NaiveDate>(invalid_input)
            .expect_err("invalid input should not deserialize successfully");
        assert_eq!(err.to_string(), r"expected `0 <= year <= 9999`, got 12015");
    }
}
