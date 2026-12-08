use syn::{
    Expr, ExprBlock, Ident, LitStr, Pat, Stmt, Token, braced, bracketed,
    ext::IdentExt,
    parenthesized,
    parse::Parse,
    token::{Brace, Bracket, Paren},
};

use super::ast::*;

impl Parse for Group {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let mut nodes = Vec::new();

        while !input.is_empty() {
            nodes.push(input.parse()?);
        }

        Ok(Self(nodes))
    }
}

impl Parse for Node {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let lookahead = input.lookahead1();

        if lookahead.peek(LitStr) {
            if input.peek2(Bracket) || input.peek2(Brace) || input.peek2(Token![;]) {
                Ok(Self::Element(input.parse()?))
            } else {
                Ok(Self::Literal(input.parse()?))
            }
        } else if lookahead.peek(Token![@]) {
            Ok(Self::Interp(input.parse()?))
        } else if lookahead.peek(Ident::peek_any) {
            Ok(Self::Element(input.parse()?))
        } else {
            Err(lookahead.error())
        }
    }
}

impl Parse for Element {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let name = input.parse()?;

        let attrs = if input.peek(Bracket) {
            input.parse()?
        } else {
            Default::default()
        };

        let lookahead = input.lookahead1();

        if lookahead.peek(Token![;]) {
            let _: Token![;] = input.parse()?;

            Ok(Self {
                name,
                attrs,
                body: None,
            })
        } else {
            let inner;
            braced!(inner in input);

            Ok(Self {
                name,
                attrs,
                body: Some(inner.parse()?),
            })
        }
    }
}

impl Parse for Attrs {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let inner;
        bracketed!(inner in input);

        let mut class = None;
        let mut style = None;
        let mut other = Vec::new();

        while !inner.is_empty() {
            if inner.peek(Token![..]) {
                let _: Token![..] = inner.parse()?;
                let spread = inner.parse()?;

                if inner.peek(Token![,]) {
                    let _: Token![,] = inner.parse()?;
                }

                return Ok(Self {
                    class,
                    style,
                    other,
                    spread: Some(spread),
                });
            } else {
                let name: Name = inner.parse()?;
                let _: Token![:] = inner.parse()?;
                let expr: Expr = inner.parse()?;

                match name {
                    Name::Ident(x) if x == "class" => {
                        if class.replace(expr).is_some() {
                            return Err(syn::Error::new(x.span(), "duplicate class attribute"));
                        }
                    }
                    Name::Ident(x) if x == "style" => {
                        if style.replace(expr).is_some() {
                            return Err(syn::Error::new(x.span(), "duplicate style attribute"));
                        }
                    }

                    name => {
                        other.push(Attr { name, expr });
                    }
                }
            }

            if !inner.is_empty() {
                let _: Token![,] = inner.parse()?;
            }
        }

        Ok(Self {
            class,
            style,
            other,
            spread: None,
        })
    }
}

impl Parse for Name {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let lookahead = input.lookahead1();

        if lookahead.peek(Ident::peek_any) {
            Ok(Self::Ident(input.call(Ident::parse_any)?.unraw()))
        } else if lookahead.peek(LitStr) {
            let name: LitStr = input.parse()?;

            match name.value().as_str() {
                "class" | "style" => Ok(Self::Ident(Ident::new(&name.value(), name.span()))),
                _ => Ok(Self::Literal(name)),
            }
        } else {
            Err(lookahead.error())
        }
    }
}

impl Parse for Interp {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let _: Token![@] = input.parse()?;

        if input.peek(Brace) {
            let expr: ExprBlock = input.parse()?;

            let has_tail = match expr.block.stmts.last() {
                Some(Stmt::Expr(_, None)) => true,
                Some(Stmt::Macro(stmt)) => stmt.semi_token.is_none(),
                _ => false,
            };

            if has_tail {
                Ok(Self::Expr(Expr::Block(expr)))
            } else {
                Ok(Self::Stmt(Stmt::Expr(Expr::Block(expr), None)))
            }
        } else if input.peek(Paren) {
            let inner;
            parenthesized!(inner in input);

            Ok(Self::Expr(inner.parse()?))
        } else if input.peek(Token![match]) {
            Ok(Self::Match(input.parse()?))
        } else if input.peek(Token![if]) {
            Ok(Self::If(input.parse()?))
        } else if input.peek(Token![for]) {
            Ok(Self::For(input.parse()?))
        } else if input.peek(Token![while]) {
            Ok(Self::While(input.parse()?))
        } else if input.peek(Token![loop]) {
            Ok(Self::Loop(input.parse()?))
        } else if input.peek(Token![let])
            || input.peek(Token![use])
            || input.peek(Token![const])
            || input.peek(Token![static])
        {
            Ok(Self::Stmt(input.parse()?))
        } else {
            Ok(Self::Component(input.parse()?))
        }
    }
}

impl Parse for Component {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let expr = input.parse()?;

        let props = if input.peek(Bracket) {
            input.parse()?
        } else {
            Default::default()
        };

        let lookahead = input.lookahead1();

        if lookahead.peek(Token![;]) {
            let _: Token![;] = input.parse()?;

            Ok(Self {
                expr,
                props,
                body: None,
            })
        } else {
            let inner;
            braced!(inner in input);

            Ok(Self {
                expr,
                props,
                body: Some(inner.parse()?),
            })
        }
    }
}

impl Parse for Props {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let inner;
        bracketed!(inner in input);

        let mut fields = Vec::new();

        let mut class = None;
        let mut style = None;
        let mut other = Vec::new();

        while !inner.is_empty() {
            if inner.peek(Token![..]) {
                let _: Token![..] = inner.parse()?;
                let spread = inner.parse()?;

                if inner.peek(Token![,]) {
                    let _: Token![,] = inner.parse()?;
                }

                return Ok(Self {
                    fields,
                    attrs: Attrs {
                        class,
                        style,
                        other,
                        spread: Some(spread),
                    },
                });
            } else if inner.peek(Token![.]) {
                fields.push(inner.parse()?);
            } else {
                let name: Name = inner.parse()?;
                let _: Token![:] = inner.parse()?;
                let expr: Expr = inner.parse()?;

                match name {
                    Name::Ident(x) if x == "class" => {
                        if class.replace(expr).is_some() {
                            return Err(syn::Error::new(x.span(), "duplicate class attribute"));
                        }
                    }
                    Name::Ident(x) if x == "style" => {
                        if style.replace(expr).is_some() {
                            return Err(syn::Error::new(x.span(), "duplicate style attribute"));
                        }
                    }

                    name => {
                        other.push(Attr { name, expr });
                    }
                }
            }

            if !inner.is_empty() {
                let _: Token![,] = inner.parse()?;
            }
        }

        Ok(Self {
            fields,
            attrs: Attrs {
                class,
                style,
                other,
                spread: None,
            },
        })
    }
}

impl Parse for Field {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let _: Token![.] = input.parse()?;

        let ident = input.parse()?;
        let _: Token![:] = input.parse()?;
        let expr = input.parse()?;

        Ok(Self { ident, expr })
    }
}

impl Parse for If {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let _: Token![if] = input.parse()?;

        let condition = input.call(Expr::parse_without_eager_brace)?;

        let inner;
        braced!(inner in input);

        Ok(Self {
            condition,
            body: inner.parse()?,
            else_branch: if input.peek(Token![else]) {
                Some(input.parse()?)
            } else {
                None
            },
        })
    }
}

impl Parse for Else {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let _: Token![else] = input.parse()?;

        if input.peek(Token![if]) {
            Ok(Self::If(input.parse()?))
        } else {
            let inner;
            braced!(inner in input);
            Ok(Self::Body(inner.parse()?))
        }
    }
}

impl Parse for For {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let _: Token![for] = input.parse()?;

        let pat = Pat::parse_multi_with_leading_vert(input)?;

        input.parse::<Token![in]>()?;

        let iter = Expr::parse_without_eager_brace(input)?;

        let inner;
        syn::braced!(inner in input);

        Ok(Self {
            pat,
            iter,
            body: inner.parse()?,
        })
    }
}

impl Parse for While {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let _: Token![while] = input.parse()?;

        let condition = input.call(Expr::parse_without_eager_brace)?;

        let inner;
        braced!(inner in input);

        Ok(Self {
            condition,
            body: inner.parse()?,
        })
    }
}

impl Parse for Loop {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let _: Token![loop] = input.parse()?;

        let inner;
        braced!(inner in input);

        Ok(Self {
            body: inner.parse()?,
        })
    }
}

impl Parse for Match {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let _: Token![match] = input.parse()?;

        let expr = input.call(Expr::parse_without_eager_brace)?;

        let inner;
        braced!(inner in input);

        let mut arms = Vec::new();

        while !inner.is_empty() {
            arms.push(inner.parse()?);
        }

        Ok(Self { expr, arms })
    }
}

impl Parse for Arm {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let pattern = Pat::parse_multi_with_leading_vert(input)?;

        let guard = if input.peek(Token![if]) {
            let _: Token![if] = input.parse()?;
            Some(input.parse()?)
        } else {
            None
        };

        let _: Token![=>] = input.parse()?;

        let inner;
        braced!(inner in input);

        if input.peek(Token![,]) {
            let _: Token![,] = input.parse()?;
        }

        Ok(Self {
            pattern,
            guard,
            body: inner.parse()?,
        })
    }
}
