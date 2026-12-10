use sea_query::Iden;

#[derive(Iden)]
pub enum Col {
    Table,
    r#type,
    r#match(String),
}

#[derive(Iden)]
pub struct r#type;

fn main() {
    assert_eq!(Col::r#type.to_string(), "type");
    assert_eq!(Col::r#match("x".into()).to_string(), "match");
    assert_eq!(r#type.to_string(), "type");
}
