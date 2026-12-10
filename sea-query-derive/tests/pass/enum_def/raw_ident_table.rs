use sea_query::IdenStatic;
use sea_query_derive::enum_def;

#[enum_def]
pub struct r#type {
    pub r#match: String,
}

fn main() {
    assert_eq!("type", typeIden::Table.as_str());
    assert_eq!("match", typeIden::Match.as_str());
}
