#![forbid(unsafe_code)]

#[cfg(feature = "with-bigdecimal")]
mod numeric;

use std::error::Error;

use bytes::{BufMut, BytesMut};
#[cfg(feature = "postgres-array")]
use postgres_protocol::types::{self, ArrayDimension};
use postgres_types::{IsNull, Kind, ToSql, Type, WrongType, to_sql_checked};

use sea_query::{ArrayType, OptionEnum, QueryBuilder, Value, query::*};

#[derive(Clone, Debug, PartialEq)]
pub struct PostgresValue(pub Value);
#[derive(Clone, Debug, PartialEq)]
pub struct PostgresValues(pub Vec<PostgresValue>);

impl PostgresValues {
    pub fn as_params(&self) -> Vec<&(dyn ToSql + Sync)> {
        self.0
            .iter()
            .map(|x| {
                let y: &(dyn ToSql + Sync) = x;
                y
            })
            .collect()
    }

    pub fn as_types(&self) -> Vec<Type> {
        self.0
            .iter()
            .map(|x| &x.0)
            .map(value_to_postgres_type)
            .collect()
    }
}

pub trait PostgresBinder {
    fn build_postgres<T: QueryBuilder>(&self, query_builder: T) -> (String, PostgresValues);
}

macro_rules! impl_postgres_binder {
    ($l:ident) => {
        impl PostgresBinder for $l {
            fn build_postgres<T: QueryBuilder>(
                &self,
                query_builder: T,
            ) -> (String, PostgresValues) {
                let (query, values) = self.build(query_builder);
                (
                    query,
                    PostgresValues(values.into_iter().map(PostgresValue).collect()),
                )
            }
        }
    };
}

impl_postgres_binder!(SelectStatement);
impl_postgres_binder!(UpdateStatement);
impl_postgres_binder!(InsertStatement);
impl_postgres_binder!(DeleteStatement);
impl_postgres_binder!(WithQuery);

impl ToSql for PostgresValue {
    fn to_sql(
        &self,
        ty: &Type,
        out: &mut BytesMut,
    ) -> Result<IsNull, Box<dyn Error + Sync + Send>> {
        value_to_sql(&self.0, ty, out)
    }

    fn accepts(_ty: &Type) -> bool {
        true
    }

    to_sql_checked!();
}

fn value_to_sql(
    value: &Value,
    ty: &Type,
    out: &mut BytesMut,
) -> Result<IsNull, Box<dyn Error + Sync + Send>> {
    macro_rules! to_sql {
        ( $v: expr, $ty: ty ) => {
            $v.map(|v| v as $ty).as_ref().to_sql(ty, out)
        };
    }
    match value {
        Value::Bool(v) => to_sql!(v, bool),
        Value::TinyInt(v) => to_sql!(v, i8),
        Value::SmallInt(v) => to_sql!(v, i16),
        Value::Int(v) => to_sql!(v, i32),
        Value::BigInt(v) => to_sql!(v, i64),
        Value::TinyUnsigned(v) => unsigned_to_sql(v.map(u64::from), ty, out),
        Value::SmallUnsigned(v) => unsigned_to_sql(v.map(u64::from), ty, out),
        Value::Unsigned(v) => unsigned_to_sql(v.map(u64::from), ty, out),
        Value::BigUnsigned(v) => unsigned_to_sql(*v, ty, out),
        Value::Float(v) => to_sql!(v, f32),
        Value::Double(v) => to_sql!(v, f64),
        Value::String(v) => v.as_deref().to_sql(ty, out),
        Value::Enum(v) => match v {
            OptionEnum::Some(v) => Some(v.value.as_ref()).to_sql(ty, out),
            OptionEnum::None(_) => Option::<&str>::None.to_sql(ty, out),
        },
        Value::Char(v) => v.map(|v| v.to_string()).to_sql(ty, out),
        Value::Bytes(v) => v.as_deref().to_sql(ty, out),
        #[cfg(feature = "with-json")]
        Value::Json(v) => v.as_deref().to_sql(ty, out),
        #[cfg(feature = "with-chrono")]
        Value::ChronoDate(v) => v.to_sql(ty, out),
        #[cfg(feature = "with-chrono")]
        Value::ChronoTime(v) => v.to_sql(ty, out),
        #[cfg(feature = "with-chrono")]
        Value::ChronoDateTime(v) => v.to_sql(ty, out),
        #[cfg(feature = "with-chrono")]
        Value::ChronoDateTimeUtc(v) => v.to_sql(ty, out),
        #[cfg(feature = "with-chrono")]
        Value::ChronoDateTimeLocal(v) => v.to_sql(ty, out),
        #[cfg(feature = "with-chrono")]
        Value::ChronoDateTimeWithTimeZone(v) => v.to_sql(ty, out),
        #[cfg(feature = "with-time")]
        Value::TimeDate(v) => v.to_sql(ty, out),
        #[cfg(feature = "with-time")]
        Value::TimeTime(v) => v.to_sql(ty, out),
        #[cfg(feature = "with-time")]
        Value::TimeDateTime(v) => v.to_sql(ty, out),
        #[cfg(feature = "with-time")]
        Value::TimeDateTimeWithTimeZone(v) => v.to_sql(ty, out),
        #[cfg(feature = "with-jiff-0_2")]
        Value::JiffDate(v) => v.to_sql(ty, out),
        #[cfg(feature = "with-jiff-0_2")]
        Value::JiffTime(v) => v.to_sql(ty, out),
        #[cfg(feature = "with-jiff-0_2")]
        Value::JiffDateTime(v) => v.to_sql(ty, out),
        #[cfg(feature = "with-jiff-0_2")]
        Value::JiffTimestamp(v) => v.to_sql(ty, out),
        #[cfg(feature = "with-jiff-1")]
        Value::Jiff1Date(v) => v.to_sql(ty, out),
        #[cfg(feature = "with-jiff-1")]
        Value::Jiff1Time(v) => v.to_sql(ty, out),
        #[cfg(feature = "with-jiff-1")]
        Value::Jiff1DateTime(v) => v.to_sql(ty, out),
        #[cfg(feature = "with-jiff-1")]
        Value::Jiff1Timestamp(v) => v.to_sql(ty, out),
        #[cfg(feature = "with-rust_decimal")]
        Value::Decimal(v) => v.to_sql(ty, out),
        #[cfg(feature = "with-bigdecimal")]
        Value::BigDecimal(None) => Ok(IsNull::Yes),
        #[cfg(feature = "with-bigdecimal")]
        Value::BigDecimal(Some(v)) if *ty == Type::NUMERIC => {
            numeric::to_sql(v, out)?;
            Ok(IsNull::No)
        }
        #[cfg(feature = "with-bigdecimal")]
        Value::BigDecimal(Some(v)) if *ty == Type::FLOAT8 => {
            use bigdecimal::ToPrimitive;
            v.to_f64()
                .ok_or("BigDecimal cannot be converted to f64")?
                .to_sql(ty, out)
        }
        #[cfg(feature = "with-bigdecimal")]
        Value::BigDecimal(Some(_)) => {
            Err(postgres_types::WrongType::new::<bigdecimal::BigDecimal>(ty.clone()).into())
        }
        #[cfg(feature = "with-uuid")]
        Value::Uuid(v) => v.to_sql(ty, out),
        #[cfg(feature = "postgres-array")]
        Value::Array(_, Some(v)) => array_to_sql(v, ty, out),
        #[cfg(feature = "postgres-array")]
        Value::Array(_, None) => Ok(IsNull::Yes),
        #[cfg(feature = "postgres-vector")]
        Value::Vector(Some(v)) => v.to_sql(ty, out),
        #[cfg(feature = "postgres-vector")]
        Value::Vector(None) => Ok(IsNull::Yes),
        #[cfg(feature = "with-ipnetwork")]
        Value::IpNetwork(v) => {
            use cidr::IpCidr;
            v.map(|v| {
                IpCidr::new(v.network(), v.prefix()).expect("Fail to convert IpNetwork to IpCidr")
            })
            .to_sql(ty, out)
        }
        #[cfg(feature = "with-mac_address")]
        Value::MacAddress(v) => {
            use eui48::MacAddress;
            v.map(|v| MacAddress::new(v.bytes())).to_sql(ty, out)
        }
        #[cfg(feature = "postgres-range")]
        Value::Range(None) => Ok(IsNull::Yes),
        #[cfg(feature = "postgres-range")]
        Value::Range(Some(v)) => v.to_sql(ty, out),
    }
}

#[cfg(feature = "postgres-array")]
fn array_to_sql(
    values: &[Value],
    ty: &Type,
    out: &mut BytesMut,
) -> Result<IsNull, Box<dyn Error + Sync + Send>> {
    let Kind::Array(member) = ty.kind() else {
        return Err(WrongType::new::<Vec<Value>>(ty.clone()).into());
    };
    let dimension = ArrayDimension {
        len: values.len().try_into()?,
        // Postgres requires these two to be zero-indexed.
        lower_bound: match *ty {
            Type::OID_VECTOR | Type::INT2_VECTOR => 0,
            _ => 1,
        },
    };
    types::array_to_sql(
        Some(dimension),
        member.oid(),
        values,
        |value, out| {
            Ok(match value_to_sql(value, member, out)? {
                IsNull::Yes => postgres_protocol::IsNull::Yes,
                IsNull::No => postgres_protocol::IsNull::No,
            })
        },
        out,
    )?;
    Ok(IsNull::No)
}

/// Postgres has no unsigned integers, so the width has to follow the parameter type.
fn unsigned_to_sql(
    v: Option<u64>,
    ty: &Type,
    out: &mut BytesMut,
) -> Result<IsNull, Box<dyn Error + Sync + Send>> {
    let Some(v) = v else {
        return Ok(IsNull::Yes);
    };
    match *ty {
        Type::INT2 => i16::try_from(v)?.to_sql(ty, out),
        Type::INT4 => i32::try_from(v)?.to_sql(ty, out),
        Type::INT8 => i64::try_from(v)?.to_sql(ty, out),
        Type::XID8 => {
            out.put_u64(v);
            Ok(IsNull::No)
        }
        Type::NUMERIC => {
            u64_to_numeric(v, out);
            Ok(IsNull::No)
        }
        Type::OID
        | Type::REGCLASS
        | Type::REGCOLLATION
        | Type::REGCONFIG
        | Type::REGDICTIONARY
        | Type::REGNAMESPACE
        | Type::REGOPER
        | Type::REGOPERATOR
        | Type::REGPROC
        | Type::REGPROCEDURE
        | Type::REGROLE
        | Type::REGTYPE
        | Type::XID
        | Type::CID => u32::try_from(v)?.to_sql(ty, out),
        _ => match ty.kind() {
            Kind::Domain(base) => unsigned_to_sql(Some(v), base, out),
            _ => Err(Box::new(WrongType::new::<u64>(ty.clone()))),
        },
    }
}

/// Encode a `u64` in PostgreSQL's binary `numeric` format.
fn u64_to_numeric(mut v: u64, out: &mut BytesMut) {
    // Least significant first. `u64::MAX` has five base-10000 digits.
    let mut digits = [0i16; 5];
    let mut len = 0;
    while v > 0 {
        digits[len] = (v % 10_000) as i16;
        v /= 10_000;
        len += 1;
    }
    let trailing_zeros = digits[..len].iter().take_while(|d| **d == 0).count();
    let digits = &digits[trailing_zeros..len];

    out.put_u16(digits.len() as u16);
    out.put_i16(len.saturating_sub(1) as i16); // weight of the first digit
    out.put_u16(0); // positive
    out.put_u16(0); // display scale
    for digit in digits.iter().rev() {
        out.put_i16(*digit);
    }
}

fn value_to_postgres_type(value: &Value) -> Type {
    match value {
        Value::Bool(_) => Type::BOOL,
        Value::TinyInt(_) => Type::INT2,
        Value::TinyUnsigned(_) => Type::INT2,
        Value::SmallInt(_) => Type::INT2,
        Value::SmallUnsigned(_) => Type::INT4,
        Value::Int(_) => Type::INT4,
        Value::BigInt(_) => Type::INT8,
        Value::Unsigned(_) => Type::INT8,
        Value::BigUnsigned(_) => Type::INT8,
        Value::Float(_) => Type::FLOAT4,
        Value::Double(_) => Type::FLOAT8,
        Value::String(_) => Type::TEXT,
        Value::Enum(_) => Type::TEXT,
        #[cfg(feature = "postgres-range")]
        Value::Range(_) => Type::INT8_RANGE,
        Value::Char(_) => Type::CHAR,
        Value::Bytes(_) => Type::BYTEA,
        #[cfg(feature = "with-json")]
        Value::Json(_) => Type::JSON,
        #[cfg(feature = "with-chrono")]
        Value::ChronoDate(_) => Type::DATE,
        #[cfg(feature = "with-chrono")]
        Value::ChronoTime(_) => Type::TIME,
        #[cfg(feature = "with-chrono")]
        Value::ChronoDateTime(_) => Type::TIMESTAMP,
        #[cfg(feature = "with-chrono")]
        Value::ChronoDateTimeUtc(_) => Type::TIMESTAMPTZ,
        #[cfg(feature = "with-chrono")]
        Value::ChronoDateTimeLocal(_) => Type::TIMESTAMPTZ,
        #[cfg(feature = "with-chrono")]
        Value::ChronoDateTimeWithTimeZone(_) => Type::TIMESTAMPTZ,
        #[cfg(feature = "with-time")]
        Value::TimeDate(_) => Type::DATE,
        #[cfg(feature = "with-time")]
        Value::TimeTime(_) => Type::TIME,
        #[cfg(feature = "with-time")]
        Value::TimeDateTime(_) => Type::TIMESTAMP,
        #[cfg(feature = "with-time")]
        Value::TimeDateTimeWithTimeZone(_) => Type::TIMESTAMPTZ,
        #[cfg(feature = "with-jiff-0_2")]
        Value::JiffDate(_) => Type::DATE,
        #[cfg(feature = "with-jiff-0_2")]
        Value::JiffTime(_) => Type::TIME,
        #[cfg(feature = "with-jiff-0_2")]
        Value::JiffDateTime(_) => Type::TIMESTAMP,
        #[cfg(feature = "with-jiff-0_2")]
        Value::JiffTimestamp(_) => Type::TIMESTAMPTZ,
        #[cfg(feature = "with-jiff-1")]
        Value::Jiff1Date(_) => Type::DATE,
        #[cfg(feature = "with-jiff-1")]
        Value::Jiff1Time(_) => Type::TIME,
        #[cfg(feature = "with-jiff-1")]
        Value::Jiff1DateTime(_) => Type::TIMESTAMP,
        #[cfg(feature = "with-jiff-1")]
        Value::Jiff1Timestamp(_) => Type::TIMESTAMPTZ,
        #[cfg(feature = "with-uuid")]
        Value::Uuid(_) => Type::UUID,
        #[cfg(feature = "with-rust_decimal")]
        Value::Decimal(_) => Type::NUMERIC,
        #[cfg(feature = "with-bigdecimal")]
        Value::BigDecimal(_) => Type::NUMERIC,
        #[cfg(feature = "postgres-array")]
        Value::Array(ty, _) => array_type_to_pg_type(ty),
        #[cfg(feature = "postgres-vector")]
        Value::Vector(_) => Type::FLOAT4_ARRAY,
        #[cfg(feature = "with-ipnetwork")]
        Value::IpNetwork(_) => Type::INET,
        #[cfg(feature = "with-mac_address")]
        Value::MacAddress(_) => Type::MACADDR,
    }
}

fn array_type_to_pg_type(ty: &ArrayType) -> Type {
    match ty {
        ArrayType::Bool => Type::BOOL_ARRAY,
        ArrayType::TinyInt => Type::INT2_ARRAY,
        ArrayType::TinyUnsigned => Type::INT2_ARRAY,
        ArrayType::SmallInt => Type::INT2_ARRAY,
        ArrayType::SmallUnsigned => Type::INT4_ARRAY,
        ArrayType::Int => Type::INT4_ARRAY,
        ArrayType::Unsigned => Type::INT8_ARRAY,
        ArrayType::BigInt => Type::INT8_ARRAY,
        ArrayType::BigUnsigned => Type::INT8_ARRAY,
        ArrayType::Float => Type::FLOAT4_ARRAY,
        ArrayType::Double => Type::FLOAT8_ARRAY,
        ArrayType::String => Type::TEXT_ARRAY,
        ArrayType::Char => Type::CHAR_ARRAY,
        ArrayType::Bytes => Type::BYTEA_ARRAY,
        #[cfg(feature = "with-json")]
        ArrayType::Json => Type::JSON_ARRAY,
        #[cfg(feature = "with-chrono")]
        ArrayType::ChronoDate => Type::DATE_ARRAY,
        #[cfg(feature = "with-chrono")]
        ArrayType::ChronoTime => Type::TIME_ARRAY,
        #[cfg(feature = "with-chrono")]
        ArrayType::ChronoDateTime => Type::TIMESTAMP_ARRAY,
        #[cfg(feature = "with-chrono")]
        ArrayType::ChronoDateTimeUtc => Type::TIMESTAMPTZ_ARRAY,
        #[cfg(feature = "with-chrono")]
        ArrayType::ChronoDateTimeLocal => Type::TIMESTAMPTZ_ARRAY,
        #[cfg(feature = "with-chrono")]
        ArrayType::ChronoDateTimeWithTimeZone => Type::TIMESTAMPTZ_ARRAY,
        #[cfg(feature = "with-time")]
        ArrayType::TimeDate => Type::DATE_ARRAY,
        #[cfg(feature = "with-time")]
        ArrayType::TimeTime => Type::TIME_ARRAY,
        #[cfg(feature = "with-time")]
        ArrayType::TimeDateTime => Type::TIMESTAMP_ARRAY,
        #[cfg(feature = "with-time")]
        ArrayType::TimeDateTimeWithTimeZone => Type::TIMESTAMPTZ_ARRAY,
        #[cfg(feature = "with-jiff-0_2")]
        ArrayType::JiffDate => Type::DATE_ARRAY,
        #[cfg(feature = "with-jiff-0_2")]
        ArrayType::JiffTime => Type::TIME_ARRAY,
        #[cfg(feature = "with-jiff-0_2")]
        ArrayType::JiffDateTime => Type::TIMESTAMP_ARRAY,
        #[cfg(feature = "with-jiff-0_2")]
        ArrayType::JiffTimestamp => Type::TIMESTAMPTZ_ARRAY,
        #[cfg(feature = "with-jiff-1")]
        ArrayType::Jiff1Date => Type::DATE_ARRAY,
        #[cfg(feature = "with-jiff-1")]
        ArrayType::Jiff1Time => Type::TIME_ARRAY,
        #[cfg(feature = "with-jiff-1")]
        ArrayType::Jiff1DateTime => Type::TIMESTAMP_ARRAY,
        #[cfg(feature = "with-jiff-1")]
        ArrayType::Jiff1Timestamp => Type::TIMESTAMPTZ_ARRAY,
        #[cfg(feature = "with-uuid")]
        ArrayType::Uuid => Type::UUID_ARRAY,
        #[cfg(feature = "with-rust_decimal")]
        ArrayType::Decimal => Type::NUMERIC_ARRAY,
        #[cfg(feature = "with-bigdecimal")]
        ArrayType::BigDecimal => Type::NUMERIC_ARRAY,
        #[cfg(feature = "with-ipnetwork")]
        ArrayType::IpNetwork => Type::INET_ARRAY,
        #[cfg(feature = "with-mac_address")]
        ArrayType::MacAddress => Type::MACADDR_ARRAY,
        ArrayType::Enum(_) => Type::TEXT_ARRAY,
        #[cfg(feature = "postgres-range")]
        ArrayType::Range => Type::INT8_RANGE_ARRAY,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(feature = "with-chrono")]
    use sea_query::{ValueType, prelude::*};

    fn encode(value: Value, ty: &Type) -> Result<Vec<u8>, Box<dyn Error + Sync + Send>> {
        let mut out = BytesMut::new();
        PostgresValue(value).to_sql(ty, &mut out)?;
        Ok(out.to_vec())
    }

    fn domain(base: Type) -> Type {
        Type::new("d".into(), 0, Kind::Domain(base), "public".into())
    }

    #[cfg(feature = "postgres-array")]
    #[test]
    fn array_matches_postgres_types() {
        let encode = |value: &dyn ToSql, ty: &Type| {
            let mut out = BytesMut::new();
            value.to_sql_checked(ty, &mut out).map(|_| out)
        };

        let strings = vec![Some("a".to_owned()), None, Some(String::new())];
        let array = PostgresValue(Value::Array(
            ArrayType::String,
            Some(Box::new(strings.iter().cloned().map(Value::from).collect())),
        ));
        assert_eq!(
            encode(&array, &Type::TEXT_ARRAY).unwrap(),
            encode(&strings, &Type::TEXT_ARRAY).unwrap()
        );
        assert!(encode(&array, &Type::TEXT).is_err());

        let ints = vec![1i16, 2];
        let array = PostgresValue(ints.clone().into());
        for ty in [Type::INT2_ARRAY, Type::INT2_VECTOR] {
            assert_eq!(encode(&array, &ty).unwrap(), encode(&ints, &ty).unwrap());
        }
    }

    #[test]
    fn unsigned_values_match_the_parameter_width() {
        for (value, ty, expected) in [
            (Value::from(7u8), Type::INT2, &7i16.to_be_bytes()[..]),
            (7u16.into(), Type::INT8, &7i64.to_be_bytes()),
            (7u32.into(), Type::INT8, &7i64.to_be_bytes()),
            (7u64.into(), Type::INT4, &7i32.to_be_bytes()),
            (7u64.into(), Type::OID, &7u32.to_be_bytes()),
            (u64::MAX.into(), Type::XID8, &u64::MAX.to_be_bytes()),
            (7u32.into(), domain(Type::INT8), &7i64.to_be_bytes()),
        ] {
            assert_eq!(encode(value, &ty).unwrap(), expected, "{ty}");
        }
        assert_eq!(value_to_postgres_type(&7u64.into()), Type::INT8);
    }

    #[test]
    fn unsigned_values_out_of_range_are_an_error() {
        assert!(encode(40_000u16.into(), &Type::INT2).is_err());
        assert!(encode(u64::MAX.into(), &Type::INT8).is_err());
        assert!(encode(u64::MAX.into(), &Type::OID).is_err());
    }

    #[test]
    fn numeric_takes_the_full_u64_range() {
        // Digit count, weight, sign, display scale, then the base-10000 digits.
        for (v, expected) in [
            (0u64, &[0i16, 0, 0, 0][..]),
            (10_000, &[1, 1, 0, 0, 1]),
            (1_0000_0002, &[3, 2, 0, 0, 1, 0, 2]),
            (u64::MAX, &[5, 4, 0, 0, 1844, 6744, 737, 955, 1615]),
        ] {
            let expected: Vec<u8> = expected.iter().flat_map(|n| n.to_be_bytes()).collect();
            assert_eq!(encode(v.into(), &Type::NUMERIC).unwrap(), expected, "{v}");
        }
    }

    #[test]
    fn unsigned_values_reject_other_types() {
        for ty in [Type::FLOAT4, domain(Type::FLOAT4)] {
            let err = encode(7u32.into(), &ty).unwrap_err();
            assert!(err.is::<WrongType>(), "{ty}: {err}");
        }
    }

    #[cfg(feature = "with-chrono")]
    #[test]
    fn date_times_with_an_offset_are_timestamptz() {
        fn check<T: ValueType>(value: Value) {
            assert_eq!(value_to_postgres_type(&value), Type::TIMESTAMPTZ);
            #[cfg(feature = "postgres-array")]
            assert_eq!(
                value_to_postgres_type(&Value::Array(T::array_type(), None)),
                Type::TIMESTAMPTZ_ARRAY
            );
        }
        check::<DateTime<Utc>>(Value::ChronoDateTimeUtc(None));
        check::<DateTime<Local>>(Value::ChronoDateTimeLocal(None));
        check::<DateTime<FixedOffset>>(Value::ChronoDateTimeWithTimeZone(None));
    }

    #[cfg(feature = "with-jiff-1")]
    #[test]
    fn jiff_1_values_encode_as_postgres_types() {
        use sea_query::prelude::jiff_1 as jiff;

        // Postgres counts days and microseconds from 2000-01-01.
        let datetime = jiff::civil::date(2000, 1, 2).at(0, 0, 1, 0);
        let timestamp: jiff::Timestamp = "2000-01-02T00:00:01Z".parse().unwrap();
        let encoded: Vec<String> = [
            (Value::from(datetime.date()), Type::DATE),
            (datetime.time().into(), Type::TIME),
            (datetime.into(), Type::TIMESTAMP),
            (timestamp.into(), Type::TIMESTAMPTZ),
        ]
        .into_iter()
        .map(|(value, ty)| format!("{ty}: {:?}", encode(value, &ty).unwrap()))
        .collect();
        insta::assert_snapshot!(encoded.join("\n"), @r"
        date: [0, 0, 0, 1]
        time: [0, 0, 0, 0, 0, 15, 66, 64]
        timestamp: [0, 0, 0, 20, 29, 230, 162, 64]
        timestamptz: [0, 0, 0, 20, 29, 230, 162, 64]
        ");
    }

    #[cfg(all(feature = "with-jiff-1", feature = "postgres-array"))]
    #[test]
    fn jiff_1_arrays_encode_as_postgres_arrays() {
        let date = sea_query::prelude::jiff_1::civil::date(2000, 1, 2);
        let array = Value::Array(ArrayType::Jiff1Date, Some(Box::new(vec![date.into()])));
        insta::assert_snapshot!(
            format!("{:?}", encode(array, &Type::DATE_ARRAY).unwrap()),
            @"[0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 4, 58, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 4, 0, 0, 0, 1]"
        );
    }
}
