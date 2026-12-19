// AI-generated:
#![cfg(any(feature = "with-jiff-0_2", feature = "with-jiff-1"))]

use sea_query::Value;
use sea_query_rusqlite::{RusqliteValue, RusqliteValues};

fn select(value: Value) -> Option<String> {
    let conn = rusqlite::Connection::open_in_memory().unwrap();
    let values = RusqliteValues(vec![RusqliteValue(value)]);
    conn.query_row("SELECT ?", &*values.as_params(), |r| r.get(0))
        .unwrap()
}

// Both jiff versions must be stored as the same text.
macro_rules! check_jiff {
    ($jiff:path, $null:expr) => {{
        use $jiff as jiff;
        let date = jiff::civil::date(2024, 2, 29);
        assert_eq!(select(date.into()).as_deref(), Some("2024-02-29"));
        assert_eq!(
            select(date.at(1, 2, 3, 0).time().into()).as_deref(),
            Some("01:02:03")
        );
        assert_eq!(
            select(date.at(1, 2, 3, 0).into()).as_deref(),
            Some("2024-02-29T01:02:03")
        );
        assert_eq!(
            select(jiff::Timestamp::UNIX_EPOCH.into()).as_deref(),
            Some("1970-01-01T00:00:00Z")
        );
        assert_eq!(select($null), None);
    }};
}

#[cfg(feature = "with-jiff-0_2")]
#[test]
fn binds_jiff_0_2_values_as_text() {
    check_jiff!(sea_query::prelude::jiff, Value::JiffDate(None));
}

#[cfg(feature = "with-jiff-1")]
#[test]
fn binds_jiff_1_values_as_text() {
    check_jiff!(sea_query::prelude::jiff_1, Value::Jiff1Date(None));
}
