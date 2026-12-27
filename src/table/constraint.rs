use crate::{DynIden, Expr};

#[derive(Debug, Clone)]
pub struct Check {
    pub(crate) name: Option<DynIden>,
    pub(crate) expr: Expr,
}

impl Check {
    pub fn named<N, E>(name: N, expr: E) -> Self
    where
        N: Into<DynIden>,
        E: Into<Expr>,
    {
        Self {
            name: Some(name.into()),
            expr: expr.into(),
        }
    }

    pub fn unnamed<E>(expr: E) -> Self
    where
        E: Into<Expr>,
    {
        Self {
            name: None,
            expr: expr.into(),
        }
    }

    /// Return the check constraint name, if set.
    pub fn name(&self) -> Option<&DynIden> {
        self.name.as_ref()
    }

    /// Return the check constraint expression.
    pub fn expr(&self) -> &Expr {
        &self.expr
    }
}

impl<E> From<E> for Check
where
    E: Into<Expr>,
{
    fn from(expr: E) -> Self {
        Self::unnamed(expr)
    }
}

impl<I, E> From<(I, E)> for Check
where
    I: Into<DynIden>,
    E: Into<Expr>,
{
    fn from((name, expr): (I, E)) -> Self {
        Self::named(name, expr)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Alias;

    #[test]
    fn exposes_check_state() {
        let expr = Expr::col(Alias::new("id"));
        let named = Check::named(Alias::new("chk_items_id"), expr.clone());

        assert_eq!(
            named.name().map(ToString::to_string),
            Some("chk_items_id".to_string())
        );
        assert_eq!(named.expr(), &expr);

        let unnamed = Check::unnamed(expr.clone());
        assert!(unnamed.name().is_none());
        assert_eq!(unnamed.expr(), &expr);
    }
}
