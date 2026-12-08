//! Procedural macro implementation for Avosetta's ASX syntax.
//!
//! Use `avosetta::asx!` from the main library; its wrapper supplies the crate
//! path and carries the public syntax reference.

use proc_macro2::Ident;
use quote::ToTokens;
use syn::{Token, parse::Parse};

mod ast;
mod codegen;
mod fold;
mod parse;

use self::{ast::Group, codegen::State};

/// Expands ASX markup with an explicit leading library identifier and comma.
///
/// This is the implementation entry point for `avosetta::asx!`. Call the
/// main library's wrapper instead of passing these internal arguments directly.
#[proc_macro]
pub fn asx(item: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = syn::parse_macro_input!(item as Input);

    let tokens = match input.group {
        Ok(group) => {
            let mut state = State::new(&input.crate_ident);

            group.codegen(&mut state);
            state.into_tokens()
        }

        Err(err) => err.into_compile_error(),
    };

    tokens.into()
}

struct Input {
    crate_ident: CrateIdent,
    _comma: Token![,],
    group: syn::Result<Group>,
}

impl Parse for Input {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        Ok(Self {
            crate_ident: input.parse()?,
            _comma: input.parse()?,
            group: input.parse(),
        })
    }
}

enum CrateIdent {
    Crate(Token![crate]),
    Ident(Ident),
}

impl Parse for CrateIdent {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        if input.peek(Token![crate]) {
            Ok(Self::Crate(input.parse()?))
        } else {
            Ok(Self::Ident(input.parse()?))
        }
    }
}

impl ToTokens for CrateIdent {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        match self {
            Self::Crate(value) => value.to_tokens(tokens),
            Self::Ident(value) => value.to_tokens(tokens),
        }
    }
}
