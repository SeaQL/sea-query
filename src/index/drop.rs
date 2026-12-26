use crate::{SchemaStatementBuilder, TableIndex, backend::SchemaBuilder, types::*};

/// Drop an index for an existing table
///
/// # Examples
///
/// ```
/// use sea_query::{tests_cfg::*, *};
///
/// let index = Index::drop()
///     .name("idx-glyph-aspect")
///     .table(Glyph::Table)
///     .to_owned();
///
/// assert_eq!(
///     index.to_string(MysqlQueryBuilder),
///     r#"DROP INDEX `idx-glyph-aspect` ON `glyph`"#
/// );
/// assert_eq!(
///     index.to_string(PostgresQueryBuilder),
///     r#"DROP INDEX "idx-glyph-aspect""#
/// );
/// assert_eq!(
///     index.to_string(SqliteQueryBuilder),
///     r#"DROP INDEX "idx-glyph-aspect""#
/// );
/// ```
#[derive(Default, Debug, Clone)]
pub struct IndexDropStatement {
    pub(crate) table: Option<TableRef>,
    pub(crate) index: TableIndex,
    pub(crate) if_exists: bool,
    pub(crate) concurrently: bool,
}

impl IndexDropStatement {
    /// Construct a new [`IndexDropStatement`]
    pub fn new() -> Self {
        Self::default()
    }

    /// Set index name
    pub fn name<T>(&mut self, name: T) -> &mut Self
    where
        T: Into<String>,
    {
        self.index.name(name);
        self
    }

    /// Set target table
    pub fn table<T>(&mut self, table: T) -> &mut Self
    where
        T: IntoTableRef,
    {
        self.table = Some(table.into_table_ref());
        self
    }

    pub fn if_exists(&mut self) -> &mut Self {
        self.if_exists = true;
        self
    }

    /// Set index to be dropped concurrently. Only available on Postgres.
    pub fn concurrently(&mut self) -> &mut Self {
        self.concurrently = true;
        self
    }

    /// Return the target table, if set.
    pub fn get_table(&self) -> Option<&TableRef> {
        self.table.as_ref()
    }

    /// Return the index specification.
    pub fn get_index_spec(&self) -> &TableIndex {
        &self.index
    }

    /// Return whether `IF EXISTS` was requested.
    pub fn is_if_exists(&self) -> bool {
        self.if_exists
    }

    /// Return whether the index is dropped concurrently.
    pub fn is_concurrently(&self) -> bool {
        self.concurrently
    }
}

impl SchemaStatementBuilder for IndexDropStatement {
    fn build<T: SchemaBuilder>(&self, schema_builder: T) -> String {
        let mut sql = String::with_capacity(256);
        schema_builder.prepare_index_drop_statement(self, &mut sql);
        sql
    }
}

impl IndexDropStatement {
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
    use crate::{Alias, Index};

    #[test]
    fn exposes_index_drop_state() {
        let statement = Index::drop()
            .name("idx_items")
            .table(Alias::new("items"))
            .if_exists()
            .concurrently()
            .to_owned();

        assert_eq!(
            statement.get_table(),
            Some(&Alias::new("items").into_table_ref())
        );
        assert_eq!(statement.get_index_spec().get_name(), Some("idx_items"));
        assert!(statement.is_if_exists());
        assert!(statement.is_concurrently());
    }
}
