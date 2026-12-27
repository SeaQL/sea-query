use crate::{SchemaStatementBuilder, backend::SchemaBuilder, types::*};

/// Drop a table
///
/// # Examples
///
/// ```
/// use sea_query::{tests_cfg::*, *};
///
/// let table = Table::drop()
///     .table(Glyph::Table)
///     .table(Char::Table)
///     .to_owned();
///
/// assert_eq!(
///     table.to_string(MysqlQueryBuilder),
///     r#"DROP TABLE `glyph`, `character`"#
/// );
/// assert_eq!(
///     table.to_string(PostgresQueryBuilder),
///     r#"DROP TABLE "glyph", "character""#
/// );
/// assert_eq!(
///     table.to_string(SqliteQueryBuilder),
///     r#"DROP TABLE "glyph", "character""#
/// );
/// ```
#[derive(Default, Debug, Clone)]
pub struct TableDropStatement {
    pub(crate) tables: Vec<TableRef>,
    pub(crate) options: Vec<TableDropOpt>,
    pub(crate) if_exists: bool,
}

/// All available table drop options
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum TableDropOpt {
    Restrict,
    Cascade,
}

impl TableDropStatement {
    /// Construct drop table statement
    pub fn new() -> Self {
        Self::default()
    }

    /// Set table name
    pub fn table<T>(&mut self, table: T) -> &mut Self
    where
        T: IntoTableRef,
    {
        self.tables.push(table.into_table_ref());
        self
    }

    /// Drop table if exists
    pub fn if_exists(&mut self) -> &mut Self {
        self.if_exists = true;
        self
    }

    /// Drop option restrict
    pub fn restrict(&mut self) -> &mut Self {
        self.options.push(TableDropOpt::Restrict);
        self
    }

    /// Drop option cacade
    pub fn cascade(&mut self) -> &mut Self {
        self.options.push(TableDropOpt::Cascade);
        self
    }

    /// Return the tables to drop.
    pub fn get_tables(&self) -> &[TableRef] {
        &self.tables
    }

    /// Return whether `IF EXISTS` was requested.
    pub fn is_if_exists(&self) -> bool {
        self.if_exists
    }

    /// Return the drop options.
    pub fn get_options(&self) -> &[TableDropOpt] {
        &self.options
    }

    pub fn take(&mut self) -> Self {
        Self {
            tables: std::mem::take(&mut self.tables),
            options: std::mem::take(&mut self.options),
            if_exists: self.if_exists,
        }
    }
}

impl SchemaStatementBuilder for TableDropStatement {
    fn build<T: SchemaBuilder>(&self, schema_builder: T) -> String {
        let mut sql = String::with_capacity(256);
        schema_builder.prepare_table_drop_statement(self, &mut sql);
        sql
    }
}

impl TableDropStatement {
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
    fn exposes_table_drop_state() {
        let statement = Table::drop()
            .table(Alias::new("items"))
            .table(Alias::new("legacy_items"))
            .if_exists()
            .cascade()
            .restrict()
            .to_owned();

        assert_eq!(
            statement.get_tables(),
            [
                Alias::new("items").into_table_ref(),
                Alias::new("legacy_items").into_table_ref(),
            ]
        );
        assert!(statement.is_if_exists());
        assert_eq!(statement.get_options().len(), 2);
        assert!(matches!(statement.get_options()[0], TableDropOpt::Cascade));
        assert!(matches!(statement.get_options()[1], TableDropOpt::Restrict));
    }
}
