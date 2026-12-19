// AI-generated:
#![cfg(any(feature = "with-jiff-0_2", feature = "with-jiff-1"))]

use bytes::BytesMut;
use postgres_types::{IsNull, ToSql, Type};
use sea_query::Value;
use sea_query_postgres::PostgresValue;

fn encode(value: Value, ty: &Type) -> Vec<u8> {
    let mut buf = BytesMut::new();
    let is_null = PostgresValue(value).to_sql(ty, &mut buf).unwrap();
    assert!(matches!(is_null, IsNull::No));
    buf.to_vec()
}

// Postgres counts days and microseconds from 2000-01-01.
macro_rules! check_jiff {
    ($jiff:path) => {{
        use $jiff as jiff;
        let date = jiff::civil::date(2000, 1, 2);
        assert_eq!(encode(date.into(), &Type::DATE), 1i32.to_be_bytes());
        assert_eq!(
            encode(jiff::civil::time(0, 0, 1, 0).into(), &Type::TIME),
            1_000_000i64.to_be_bytes()
        );
        assert_eq!(
            encode(date.at(0, 0, 0, 0).into(), &Type::TIMESTAMP),
            86_400_000_000i64.to_be_bytes()
        );
        let ts: jiff::Timestamp = "2000-01-02T00:00:00Z".parse().unwrap();
        assert_eq!(
            encode(ts.into(), &Type::TIMESTAMPTZ),
            86_400_000_000i64.to_be_bytes()
        );
    }};
}

#[cfg(feature = "with-jiff-0_2")]
#[test]
fn encodes_jiff_0_2_values() {
    check_jiff!(sea_query::prelude::jiff);
}

#[cfg(feature = "with-jiff-1")]
#[test]
fn encodes_jiff_1_values() {
    check_jiff!(sea_query::prelude::jiff_1);
}

#[cfg(all(feature = "with-jiff-1", feature = "postgres-array"))]
#[test]
fn encodes_jiff_1_arrays() {
    use sea_query::ArrayType;

    let date = sea_query::prelude::jiff_1::civil::date(2000, 1, 2);
    let value = Value::Array(ArrayType::Jiff1Date, Some(Box::new(vec![date.into()])));
    assert!(!encode(value, &Type::DATE_ARRAY).is_empty());
}
