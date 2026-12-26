use crate::{SchemaStatementBuilder, backend::SchemaBuilder, types::*};

/// Rename a table
///
/// # Examples
///
/// ```
/// use sea_query::{tests_cfg::*, *};
///
/// let table = Table::rename().table(Font::Table, "font_new").to_owned();
///
/// assert_eq!(
///     table.to_string(MysqlQueryBuilder),
///     r#"RENAME TABLE `font` TO `font_new`"#
/// );
/// assert_eq!(
///     table.to_string(PostgresQueryBuilder),
///     r#"ALTER TABLE "font" RENAME TO "font_new""#
/// );
/// assert_eq!(
///     table.to_string(SqliteQueryBuilder),
///     r#"ALTER TABLE "font" RENAME TO "font_new""#
/// );
/// ```
#[derive(Default, Debug, Clone)]
pub struct TableRenameStatement {
    pub(crate) from_name: Option<TableRef>,
    pub(crate) to_name: Option<TableRef>,
}

impl TableRenameStatement {
    /// Construct rename table statement
    pub fn new() -> Self {
        Self::default()
    }

    /// Set old and new table name
    pub fn table<T, R>(&mut self, from_name: T, to_name: R) -> &mut Self
    where
        T: IntoTableRef,
        R: IntoTableRef,
    {
        self.from_name = Some(from_name.into_table_ref());
        self.to_name = Some(to_name.into_table_ref());
        self
    }

    pub fn take(&mut self) -> Self {
        Self {
            from_name: self.from_name.take(),
            to_name: self.to_name.take(),
        }
    }

    /// Return the source table name, if set.
    pub fn get_from_name(&self) -> Option<&TableRef> {
        self.from_name.as_ref()
    }

    /// Return the target table name, if set.
    pub fn get_to_name(&self) -> Option<&TableRef> {
        self.to_name.as_ref()
    }
}

impl SchemaStatementBuilder for TableRenameStatement {
    fn build<T: SchemaBuilder>(&self, schema_builder: T) -> String {
        let mut sql = String::with_capacity(256);
        schema_builder.prepare_table_rename_statement(self, &mut sql);
        sql
    }
}

impl TableRenameStatement {
    pub fn build<T: SchemaBuilder>(&self, schema_builder: T) -> String {
        <Self as SchemaStatementBuilder>::build(self, schema_builder)
    }

    pub fn to_string<T: SchemaBuilder>(&self, schema_builder: T) -> String {
        <Self as SchemaStatementBuilder>::to_string(self, schema_builder)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Alias, Table};

    #[test]
    fn exposes_table_rename_state() {
        let statement = Table::rename()
            .table(Alias::new("old_items"), Alias::new("new_items"))
            .to_owned();

        assert_eq!(
            statement.get_from_name(),
            Some(&Alias::new("old_items").into_table_ref())
        );
        assert_eq!(
            statement.get_to_name(),
            Some(&Alias::new("new_items").into_table_ref())
        );
    }
}
