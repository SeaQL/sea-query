/// Provides an interface for utilizing the `OFFSET` clause on a query.
pub trait OffsetableStatement {
    /// Offset the number of affected or returned rows based on
    /// some quantity.
    fn offset(&mut self, offset: u64) -> &mut Self;

    /// Reset the offset from `Some` quantity to `None`.
    fn reset_offset(&mut self) -> &mut Self;
}
