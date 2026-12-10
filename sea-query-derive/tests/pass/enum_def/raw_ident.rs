use sea_query::IdenStatic;
use sea_query_derive::enum_def;

#[enum_def]
pub struct Hello {
    pub r#type: String,
}

fn main() {
    assert_eq!("type", HelloIden::Type.as_str());
}
