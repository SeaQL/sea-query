#![cfg(feature = "with-jiff-1")]

use rusqlite::ToSql;
use sea_query::{Value, prelude::jiff_1 as jiff};
use sea_query_rusqlite::RusqliteValue;

#[test]
fn binds_jiff_1_values_as_text() {
    let datetime = jiff::civil::date(2024, 2, 29).at(1, 2, 3, 0);
    let outputs: Vec<String> = [
        datetime.date().into(),
        datetime.time().into(),
        datetime.into(),
        jiff::Timestamp::UNIX_EPOCH.into(),
        Value::Jiff1Date(None),
    ]
    .into_iter()
    .map(|v| format!("{:?}", RusqliteValue(v).to_sql().unwrap()))
    .collect();
    insta::assert_snapshot!(outputs.join("\n"), @r#"
    Owned(Text("2024-02-29"))
    Owned(Text("01:02:03"))
    Owned(Text("2024-02-29T01:02:03"))
    Owned(Text("1970-01-01T00:00:00Z"))
    Owned(Null)
    "#);
}
