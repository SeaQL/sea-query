// AI-generated:
#![cfg(any(feature = "with-jiff-0_2", feature = "with-jiff-1"))]

use sea_query::{Value, prelude::jiff};
use sea_query_rusqlite::{RusqliteValue, RusqliteValues};

#[test]
fn binds_jiff_values_as_text() {
    let conn = rusqlite::Connection::open_in_memory().unwrap();
    let date = jiff::civil::date(2024, 2, 29);
    let cases: Vec<(Value, Option<&str>)> = vec![
        (date.into(), Some("2024-02-29")),
        (date.at(1, 2, 3, 0).time().into(), Some("01:02:03")),
        (date.at(1, 2, 3, 0).into(), Some("2024-02-29T01:02:03")),
        (
            jiff::Timestamp::UNIX_EPOCH.into(),
            Some("1970-01-01T00:00:00Z"),
        ),
        (Value::JiffDate(None), None),
    ];
    for (value, expected) in cases {
        let values = RusqliteValues(vec![RusqliteValue(value)]);
        let got: Option<String> = conn
            .query_row("SELECT ?", &*values.as_params(), |r| r.get(0))
            .unwrap();
        assert_eq!(got.as_deref(), expected);
    }
}
