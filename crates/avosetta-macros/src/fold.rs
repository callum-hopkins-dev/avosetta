use syn::{Expr, ExprLit, Lit};

pub enum Evaluate<'a> {
    Expr(&'a Expr),
    Bool(bool),
    Str(String),
}

impl<'a> Evaluate<'a> {
    pub const fn as_str(&self) -> Option<&str> {
        match self {
            Self::Expr(_) => None,
            Self::Bool(true) => Some("true"),
            Self::Bool(false) => Some("false"),
            Self::Str(x) => Some(x.as_str()),
        }
    }
}

pub fn evaluate(expr: &Expr) -> Evaluate<'_> {
    match expr {
        Expr::Lit(ExprLit {
            attrs,
            lit: Lit::Str(lit),
        }) if attrs.is_empty() => Evaluate::Str(lit.value()),

        Expr::Lit(ExprLit {
            attrs,
            lit: Lit::Char(lit),
        }) if attrs.is_empty() => Evaluate::Str(lit.value().to_string()),

        Expr::Lit(ExprLit {
            attrs,
            lit: Lit::Bool(lit),
        }) if attrs.is_empty() => Evaluate::Bool(lit.value()),

        _ => Evaluate::Expr(expr),
    }
}
