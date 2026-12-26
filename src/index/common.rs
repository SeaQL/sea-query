use crate::expr::Expr;
use crate::{FunctionCall, types::*};

/// Specification of a table index
#[derive(Default, Debug, Clone)]
pub struct TableIndex {
    pub(crate) name: Option<String>,
    pub(crate) columns: Vec<IndexColumn>,
}

#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum IndexColumn {
    TableColumn(IndexColumnTableColumn),
    Expr(IndexColumnExpr),
}

#[derive(Debug, Clone)]
pub struct IndexColumnTableColumn {
    pub(crate) name: DynIden,
    pub(crate) prefix: Option<u32>,
    pub(crate) order: Option<IndexOrder>,
    pub(crate) operator_class: Option<DynIden>,
    pub(crate) nulls: Option<NullOrdering>,
}

#[derive(Debug, Clone)]
pub struct IndexColumnExpr {
    pub(crate) expr: Expr,
    pub(crate) order: Option<IndexOrder>,
    pub(crate) operator_class: Option<DynIden>,
    pub(crate) nulls: Option<NullOrdering>,
}

impl IndexColumn {
    /// Get column name for this index component if it's a `TableColumn`, `None` otherwise.
    pub fn get_col_name(&self) -> Option<&DynIden> {
        match self {
            IndexColumn::TableColumn(IndexColumnTableColumn { name, .. }) => Some(name),
            IndexColumn::Expr(_) => None,
        }
    }

    /// Set index operator class. Only available on Postgres.
    pub fn with_operator_class<I: IntoIden>(mut self, operator_class: I) -> Self {
        match self {
            IndexColumn::TableColumn(ref mut index_column_table_column) => {
                index_column_table_column.operator_class = Some(operator_class.into_iden());
            }
            IndexColumn::Expr(ref mut index_column_expr) => {
                index_column_expr.operator_class = Some(operator_class.into_iden())
            }
        };
        self
    }

    /// Sort NULLs before non-NULLs in the index (`NULLS FIRST`).
    /// Only available on Postgres; other backends ignore it.
    ///
    /// # Examples
    ///
    /// ```
    /// use sea_query::{tests_cfg::*, *};
    ///
    /// let index = Index::create()
    ///     .name("idx-glyph-aspect")
    ///     .table(Glyph::Table)
    ///     .col(Glyph::Aspect.into_index_column().nulls_first())
    ///     .to_owned();
    ///
    /// assert_eq!(
    ///     index.to_string(PostgresQueryBuilder),
    ///     r#"CREATE INDEX "idx-glyph-aspect" ON "glyph" ("aspect" NULLS FIRST)"#
    /// );
    /// ```
    pub fn nulls_first(self) -> Self {
        self.with_nulls(NullOrdering::First)
    }

    /// Sort NULLs after non-NULLs in the index (`NULLS LAST`).
    /// Only available on Postgres; other backends ignore it.
    ///
    /// # Examples
    ///
    /// ```
    /// use sea_query::{tests_cfg::*, *};
    ///
    /// let index = Index::create()
    ///     .name("idx-glyph-aspect")
    ///     .table(Glyph::Table)
    ///     .col(IndexColumn::from((Glyph::Aspect, IndexOrder::Desc)).nulls_last())
    ///     .to_owned();
    ///
    /// assert_eq!(
    ///     index.to_string(PostgresQueryBuilder),
    ///     r#"CREATE INDEX "idx-glyph-aspect" ON "glyph" ("aspect" DESC NULLS LAST)"#
    /// );
    /// assert_eq!(
    ///     index.to_string(SqliteQueryBuilder),
    ///     r#"CREATE INDEX "idx-glyph-aspect" ON "glyph" ("aspect" DESC)"#
    /// );
    /// ```
    pub fn nulls_last(self) -> Self {
        self.with_nulls(NullOrdering::Last)
    }

    fn with_nulls(mut self, nulls: NullOrdering) -> Self {
        match self {
            IndexColumn::TableColumn(ref mut column) => column.nulls = Some(nulls),
            IndexColumn::Expr(ref mut column) => column.nulls = Some(nulls),
        };
        self
    }
}

#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum IndexOrder {
    Asc,
    Desc,
}

impl IndexColumnTableColumn {
    /// Return the column name.
    pub fn get_name(&self) -> &DynIden {
        &self.name
    }

    /// Return the column prefix length, if set.
    pub fn get_prefix(&self) -> Option<u32> {
        self.prefix
    }

    /// Return the sort order, if set.
    pub fn get_order(&self) -> Option<&IndexOrder> {
        self.order.as_ref()
    }

    /// Return the operator class, if set.
    pub fn get_operator_class(&self) -> Option<&DynIden> {
        self.operator_class.as_ref()
    }

    /// Return the NULL ordering, if set.
    pub fn get_nulls(&self) -> Option<NullOrdering> {
        self.nulls
    }
}

impl IndexColumnExpr {
    /// Return the index expression.
    pub fn get_expr(&self) -> &Expr {
        &self.expr
    }

    /// Return the sort order, if set.
    pub fn get_order(&self) -> Option<&IndexOrder> {
        self.order.as_ref()
    }

    /// Return the operator class, if set.
    pub fn get_operator_class(&self) -> Option<&DynIden> {
        self.operator_class.as_ref()
    }

    /// Return the NULL ordering, if set.
    pub fn get_nulls(&self) -> Option<NullOrdering> {
        self.nulls
    }
}

pub trait IntoIndexColumn: Into<IndexColumn> {
    fn into_index_column(self) -> IndexColumn;
}

impl<T> IntoIndexColumn for T
where
    T: Into<IndexColumn>,
{
    fn into_index_column(self) -> IndexColumn {
        self.into()
    }
}

impl<I> From<I> for IndexColumn
where
    I: IntoIden,
{
    fn from(value: I) -> Self {
        IndexColumn::TableColumn(IndexColumnTableColumn {
            name: value.into_iden(),
            prefix: None,
            order: None,
            operator_class: None,
            nulls: None,
        })
    }
}

impl<I> From<(I, u32)> for IndexColumn
where
    I: IntoIden,
{
    fn from(value: (I, u32)) -> Self {
        IndexColumn::TableColumn(IndexColumnTableColumn {
            name: value.0.into_iden(),
            prefix: Some(value.1),
            order: None,
            operator_class: None,
            nulls: None,
        })
    }
}

impl<I> From<(I, IndexOrder)> for IndexColumn
where
    I: IntoIden,
{
    fn from(value: (I, IndexOrder)) -> Self {
        IndexColumn::TableColumn(IndexColumnTableColumn {
            name: value.0.into_iden(),
            prefix: None,
            order: Some(value.1),
            operator_class: None,
            nulls: None,
        })
    }
}

impl<I> From<(I, u32, IndexOrder)> for IndexColumn
where
    I: IntoIden,
{
    fn from(value: (I, u32, IndexOrder)) -> Self {
        IndexColumn::TableColumn(IndexColumnTableColumn {
            name: value.0.into_iden(),
            prefix: Some(value.1),
            order: Some(value.2),
            operator_class: None,
            nulls: None,
        })
    }
}

impl From<FunctionCall> for IndexColumn {
    fn from(value: FunctionCall) -> Self {
        IndexColumn::Expr(IndexColumnExpr {
            expr: value.into(),
            order: None,
            operator_class: None,
            nulls: None,
        })
    }
}

impl From<(FunctionCall, IndexOrder)> for IndexColumn {
    fn from(value: (FunctionCall, IndexOrder)) -> Self {
        IndexColumn::Expr(IndexColumnExpr {
            expr: value.0.into(),
            order: Some(value.1),
            operator_class: None,
            nulls: None,
        })
    }
}

impl From<Expr> for IndexColumn {
    fn from(value: Expr) -> Self {
        IndexColumn::Expr(IndexColumnExpr {
            expr: value,
            order: None,
            operator_class: None,
            nulls: None,
        })
    }
}

impl From<(Expr, IndexOrder)> for IndexColumn {
    fn from(value: (Expr, IndexOrder)) -> Self {
        IndexColumn::Expr(IndexColumnExpr {
            expr: value.0,
            order: Some(value.1),
            operator_class: None,
            nulls: None,
        })
    }
}

impl TableIndex {
    /// Construct a new table index
    pub fn new() -> Self {
        Self::default()
    }

    /// Set index name
    pub fn name<T>(&mut self, name: T) -> &mut Self
    where
        T: Into<String>,
    {
        self.name = Some(name.into());
        self
    }

    /// Set index column
    pub fn col(&mut self, col: IndexColumn) -> &mut Self {
        self.columns.push(col);
        self
    }

    pub fn get_name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    pub fn get_column_names(&self) -> Vec<String> {
        self.columns
            .iter()
            .filter_map(|col| col.get_col_name().map(|name| name.to_string()))
            .collect()
    }

    /// Return the index columns.
    pub fn get_columns(&self) -> &[IndexColumn] {
        &self.columns
    }

    pub fn take(&mut self) -> Self {
        Self {
            name: self.name.take(),
            columns: std::mem::take(&mut self.columns),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Alias;

    #[test]
    fn exposes_table_index_columns() {
        let mut index = TableIndex::new();
        let table_column = IndexColumn::from((Alias::new("status"), 16_u32, IndexOrder::Desc))
            .nulls_first()
            .with_operator_class(Alias::new("text_pattern_ops"));
        let expr_column =
            IndexColumn::from((Expr::col(Alias::new("name")), IndexOrder::Asc)).nulls_last();
        index.name("idx_items").col(table_column).col(expr_column);

        let columns = index.get_columns();
        assert_eq!(columns.len(), 2);
        match &columns[0] {
            IndexColumn::TableColumn(column) => {
                assert_eq!(column.get_name().to_string(), "status");
                assert_eq!(column.get_prefix(), Some(16));
                assert!(matches!(column.get_order(), Some(IndexOrder::Desc)));
                assert_eq!(
                    column.get_operator_class().map(ToString::to_string),
                    Some("text_pattern_ops".to_string())
                );
                assert!(matches!(column.get_nulls(), Some(NullOrdering::First)));
            }
            column => panic!("unexpected column: {column:?}"),
        }
        match &columns[1] {
            IndexColumn::Expr(column) => {
                assert!(matches!(column.get_expr(), Expr::Column(_)));
                assert!(matches!(column.get_order(), Some(IndexOrder::Asc)));
                assert!(column.get_operator_class().is_none());
                assert!(matches!(column.get_nulls(), Some(NullOrdering::Last)));
            }
            column => panic!("unexpected column: {column:?}"),
        }
    }
}
