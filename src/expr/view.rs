use super::Expr;
use crate::{BinOper, Condition, ConditionType, Value, query::ConditionExpression};

/// A borrowed [`Expr`], or the [`Expr`] that a borrowed [`Condition`] converts to. It has to
/// describe the same tree as `Expr::from(Condition)`.
#[derive(Debug, Clone, Copy)]
pub(crate) enum ExprView<'a> {
    Expr(&'a Expr),
    /// `NOT` over the operands of a negated condition.
    Not(&'a Condition),
    /// A left-associative chain of `AND` / `OR`: the first operand and the others, at least one.
    Logical(&'a ConditionExpression, BinOper, &'a [ConditionExpression]),
}

impl<'a> ExprView<'a> {
    /// The operands of a condition, whether or not it is negated.
    pub(crate) fn operands(condition: &'a Condition) -> Self {
        let (op, empty) = match condition.condition_type {
            ConditionType::Any => (
                BinOper::Or,
                const { &Expr::Constant(Value::Bool(Some(false))) },
            ),
            ConditionType::All => (
                BinOper::And,
                const { &Expr::Constant(Value::Bool(Some(true))) },
            ),
        };
        match condition.conditions.as_slice() {
            [] => Self::Expr(empty),
            [only] => only.into(),
            [first, rest @ ..] => Self::Logical(first, op, rest),
        }
    }

    pub(crate) fn get_bin_oper(&self) -> Option<&BinOper> {
        match self {
            Self::Expr(expr) => expr.get_bin_oper(),
            Self::Not(_) => None,
            Self::Logical(_, op, _) => Some(op),
        }
    }
}

impl<'a> From<&'a Expr> for ExprView<'a> {
    fn from(expr: &'a Expr) -> Self {
        Self::Expr(expr)
    }
}

impl<'a> From<&'a Condition> for ExprView<'a> {
    fn from(condition: &'a Condition) -> Self {
        if condition.negate {
            Self::Not(condition)
        } else {
            Self::operands(condition)
        }
    }
}

impl<'a> From<&'a ConditionExpression> for ExprView<'a> {
    fn from(operand: &'a ConditionExpression) -> Self {
        match operand {
            ConditionExpression::Condition(condition) => condition.into(),
            ConditionExpression::Expr(expr) => expr.into(),
        }
    }
}
