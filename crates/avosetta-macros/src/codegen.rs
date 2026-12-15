use proc_macro2::{Ident, Span, TokenStream};
use quote::{ToTokens, quote};
use syn::Index;

use super::{CrateIdent, ast::*, fold};

impl Group {
    pub fn codegen(&self, state: &mut State) {
        for node in &self.0 {
            node.codegen(state);
        }
    }
}

impl Node {
    fn codegen(&self, state: &mut State) {
        match self {
            Self::Element(x) => x.codegen(state),

            Self::Interp(x) => x.codegen(state),

            Self::Literal(x) => state.push_str_escaped(&x.value()),
        }
    }
}

impl Element {
    fn codegen(&self, state: &mut State) {
        let name = self.name.to_string();

        state.push_str("<");
        state.push_str(&name);

        self.attrs.codegen(state);

        state.push_str(">");

        if let Some(body) = &self.body {
            state.scope(|state| body.codegen(state));

            state.push_str("</");
            state.push_str(&name);
            state.push_str(">");
        }
    }
}

impl Attrs {
    fn codegen(&self, state: &mut State) {
        match &self.spread {
            Some(_) => {
                state.push_expr(self.to_expr(state));
            }

            None => {
                self.codegen_class(state);
                self.codegen_style(state);
                self.codegen_other(state);
            }
        }
    }

    fn codegen_class(&self, state: &mut State) {
        if let Some(class) = &self.class {
            match fold::evaluate(class).as_str() {
                Some(class) => {
                    state.push_str(" class=\"");
                    state.push_str_escaped(&class);
                    state.push_str("\"");
                }

                None => {
                    let crate_ident = &state.crate_ident;
                    state.push_expr(quote! { #crate_ident::__private::Class(#class) });
                }
            }
        }
    }

    fn codegen_style(&self, state: &mut State) {
        if let Some(style) = &self.style {
            match fold::evaluate(style).as_str() {
                Some(style) => {
                    state.push_str(" style=\"");
                    state.push_str_escaped(&style);
                    state.push_str("\"");
                }

                None => {
                    let crate_ident = &state.crate_ident;
                    state.push_expr(quote! { #crate_ident::__private::Style(#style) });
                }
            }
        }
    }

    fn codegen_other(&self, state: &mut State) {
        for attr in &self.other {
            attr.codegen(state);
        }
    }

    fn to_expr(&self, state: &State) -> TokenStream {
        let crate_ident = &state.crate_ident;

        if self.class.is_none() && self.style.is_none() && self.other.is_empty() {
            match &self.spread {
                Some(spread) => spread.to_token_stream(),
                None => quote! { () },
            }
        } else {
            let class = match &self.class {
                Some(class) => match fold::evaluate(class).as_str().map(|x| Escape(x)) {
                    Some(class) => quote! { #crate_ident::Raw(#class) },

                    None => quote! { #class },
                },

                None => quote! { () },
            };

            let style = match &self.style {
                Some(style) => match fold::evaluate(style).as_str().map(|x| Escape(x)) {
                    Some(style) => quote! { #crate_ident::Raw(#style) },

                    None => quote! { #style },
                },

                None => quote! { () },
            };

            let other = match self.other.as_slice() {
                [] => quote! { () },

                [other] => other.to_expr(state),

                other => {
                    let len = other.len();

                    let fields = (0..len).map(|i| {
                        let index = Index::from(i);
                        let ty = quote::format_ident!("T{i}");

                        quote! { #index: #ty }
                    });

                    let bindings =
                        (0..len).map(|i| quote::format_ident!("__x{i}", span = Span::mixed_site()));

                    let assignments = bindings.clone();

                    let attrs = other.iter().map(|x| x.to_expr(state));

                    quote! {{
                        #(let #bindings = #attrs;)*

                        {
                            #crate_ident::__define_join! {
                                struct __AsxJoin<#len> { #(#fields),* }
                            }

                            __AsxJoin(#(#assignments),*)
                        }
                    }}
                }
            };

            let attrs = quote! {
                #crate_ident::__private::Attrs { class: #class, style: #style, other: #other }
            };

            match &self.spread {
                Some(spread) => quote! {#crate_ident::__private::Merge(#attrs, #spread) },
                None => attrs,
            }
        }
    }
}

impl Attr {
    fn to_expr(&self, state: &State) -> TokenStream {
        let crate_ident = &state.crate_ident;
        let name = self.name.to_string();

        match fold::evaluate(&self.expr) {
            fold::Evaluate::Bool(true) => quote! {
                #crate_ident::__private::Attr(
                    #crate_ident::Raw(#name),
                    #crate_ident::Raw(#name),
                )
            },

            fold::Evaluate::Bool(false) => quote! { () },

            fold::Evaluate::Str(value) => {
                let value = Escape(&value);

                quote! {
                    #crate_ident::__private::Attr(
                        #crate_ident::Raw(#name),
                        #crate_ident::Raw(#value),
                    )
                }
            }

            fold::Evaluate::Expr(expr) => quote! {
                #crate_ident::__private::Attr(#crate_ident::Raw(#name), #expr)
            },
        }
    }

    fn codegen(&self, state: &mut State) {
        match fold::evaluate(&self.expr) {
            fold::Evaluate::Bool(true) => {
                let name = self.name.to_string();

                state.push_str(" ");
                state.push_str(&name);
                state.push_str("=\"");
                state.push_str(&name);
                state.push_str("\"");
            }

            fold::Evaluate::Bool(false) => {}

            fold::Evaluate::Str(value) => {
                state.push_str(" ");
                state.push_str(&self.name.to_string());
                state.push_str("=\"");
                state.push_str_escaped(&value);
                state.push_str("\"");
            }

            fold::Evaluate::Expr(expr) => {
                let name = self.name.to_string();
                let crate_ident = &state.crate_ident;

                state.push_expr(
                    quote! { #crate_ident::__private::Attr(#crate_ident::Raw(#name), #expr) },
                );
            }
        }
    }
}

impl Interp {
    fn codegen(&self, state: &mut State) {
        match self {
            Self::Component(x) => x.codegen(state),

            Self::Expr(expr) => match fold::evaluate(expr).as_str() {
                Some(s) => state.push_str_escaped(s),
                None => state.push_expr(expr),
            },

            Self::Stmt(stmt) => state.push_tokens(stmt),

            Self::If(x) => x.codegen(state),
            Self::For(x) => x.codegen(state),
            Self::While(x) => x.codegen(state),
            Self::Loop(x) => x.codegen(state),
            Self::Match(x) => x.codegen(state),
        }
    }
}

impl Component {
    fn codegen(&self, state: &mut State) {
        let attrs = self.props.attrs.to_expr(state);

        let Self { expr, body, props } = &self;

        let crate_ident = &state.crate_ident;
        let expr_ident = Ident::new("__c", Span::mixed_site());
        let props_ident = Ident::new("__x", Span::mixed_site());

        let fields = props
            .fields
            .iter()
            .map(|Field { ident, expr }| quote! { #props_ident.#ident = #expr; });

        let child = match body {
            Some(body) => {
                let mut state = State::new(crate_ident);
                body.codegen(&mut state);
                state.into_tokens()
            }

            None => quote! { () },
        };

        state.push_expr(quote! {{
            let #expr_ident = { #expr };

            let mut #props_ident = {
                #[inline(always)]
                fn __props<C, K>(_x: &C) -> C::Props
                where
                    C: #crate_ident::__private::Component<K>,
                {
                    ::core::default::Default::default()
                }

                __props(&#expr_ident)
            };

            { #(#fields)* }

            #crate_ident::__private::Component::<_>::html(
                #expr_ident,
                #crate_ident::__private::Context {
                    attrs: #attrs,
                    props: #props_ident,
                    child: #child,
                },
            )
        }});
    }
}

impl If {
    fn codegen(&self, state: &mut State) {
        state.push_sentinel();

        let mut branch = self;

        loop {
            let condition = &branch.condition;

            state.push_tokens(quote! { if #condition });
            state.scope(|state| {
                branch.body.codegen(state);
                state.push_sentinel();
            });

            match &branch.else_branch {
                Some(Else::If(next)) => {
                    state.push_tokens(quote! { else });
                    branch = next;
                }

                Some(Else::Body(body)) => {
                    state.push_tokens(quote! { else });
                    state.scope(|state| {
                        body.codegen(state);
                        state.push_sentinel();
                    });

                    break;
                }

                None => break,
            }
        }
    }
}

impl For {
    fn codegen(&self, state: &mut State) {
        state.push_sentinel();
        let Self { pat, iter, body } = self;

        state.push_tokens(quote! { for #pat in #iter });
        state.scope(|state| {
            body.codegen(state);
            state.push_sentinel();
        });
    }
}

impl While {
    fn codegen(&self, state: &mut State) {
        state.push_sentinel();
        let condition = &self.condition;

        state.push_tokens(quote! { while #condition });
        state.scope(|state| {
            self.body.codegen(state);
            state.push_sentinel();
        });
    }
}

impl Loop {
    fn codegen(&self, state: &mut State) {
        state.push_sentinel();

        state.push_tokens(quote! { loop });
        state.scope(|state| {
            self.body.codegen(state);
            state.push_sentinel();
        });
    }
}

impl Match {
    fn codegen(&self, state: &mut State) {
        state.push_sentinel();
        let expr = &self.expr;

        state.push_tokens(quote! { match #expr });
        state.scope(|state| {
            for arm in &self.arms {
                let pattern = &arm.pattern;

                state.push_tokens(quote! { #pattern });

                if let Some(guard) = &arm.guard {
                    state.push_tokens(quote! { if #guard });
                }

                state.push_tokens(quote! { => });
                state.scope(|state| {
                    arm.body.codegen(state);
                    state.push_sentinel();
                });
            }
        });
    }
}

pub struct State<'a> {
    crate_ident: &'a CrateIdent,

    write_ident: Ident,
    const_ident: Ident,

    static_text: String,
    tokens: TokenStream,
    fragments: Vec<Ident>,
}

impl<'a> State<'a> {
    pub fn new(crate_ident: &'a CrateIdent) -> Self {
        Self {
            crate_ident,
            write_ident: Ident::new("__s", Span::mixed_site()),
            const_ident: Ident::new("__k", Span::mixed_site()),
            static_text: String::new(),
            tokens: TokenStream::new(),
            fragments: Vec::new(),
        }
    }

    fn push_str(&mut self, s: &str) {
        self.static_text.push_str(s);
    }

    fn push_str_escaped(&mut self, s: &str) {
        for ch in s.chars() {
            match ch {
                '&' => self.static_text.push_str("&amp;"),
                '<' => self.static_text.push_str("&lt;"),
                '>' => self.static_text.push_str("&gt;"),
                '\"' => self.static_text.push_str("&quot;"),
                '\'' => self.static_text.push_str("&#39;"),

                ch => self.static_text.push(ch),
            }
        }
    }

    fn push_expr<E>(&mut self, expr: E)
    where
        E: ToTokens,
    {
        self.flush();
        self.push_fragment(expr);
    }

    fn push_tokens<T>(&mut self, tokens: T)
    where
        T: ToTokens,
    {
        tokens.to_tokens(&mut self.tokens);
    }

    fn scope<F>(&mut self, f: F)
    where
        F: FnOnce(&mut Self),
    {
        let outer_tokens = ::core::mem::take(&mut self.tokens);

        (f)(self);

        let inner_tokens = ::core::mem::replace(&mut self.tokens, outer_tokens);

        quote! { { #inner_tokens } }.to_tokens(&mut self.tokens);
    }

    fn flush(&mut self) {
        if !self.static_text.is_empty() {
            let Self {
                crate_ident,
                static_text,
                ..
            } = &self;

            self.push_fragment(quote! {
                #crate_ident::define_literal! {
                    struct __AsxFragment(#[raw] #static_text);
                }

                __AsxFragment
            });

            self.static_text.clear();
        }
    }

    fn push_sentinel(&mut self) {
        let crate_ident = &self.crate_ident;
        self.push_expr(quote! { #crate_ident::__private::Sentinel });
    }

    fn push_fragment<F>(&mut self, fragment: F)
    where
        F: ToTokens,
    {
        let Self {
            crate_ident,
            write_ident,
            const_ident,

            fragments,
            ..
        } = self;

        let fragment_index = fragments.len();
        let fragment_ident = fragments.push_mut(quote::format_ident!(
            "x{fragment_index}",
            span = Span::mixed_site()
        ));

        quote! {{
            let __x = { #fragment };

            {
                #[inline(always)]
                const fn __infer<T>(_x: &T) -> ::core::marker::PhantomData<<T as #crate_ident::Html>::Layout>
                where
                    T: #crate_ident::Html,
                {
                    ::core::marker::PhantomData
                }

                #[inline(always)]
                const fn __check<T>(_x: &T) -> #crate_ident::__private::Extents<'static>
                where
                    T: #crate_ident::Html,
                {
                    <<T as #crate_ident::Html>::Layout as #crate_ident::__private::Layout>::EXTENTS
                }

                #fragment_ident = __infer(&__x);

                match __check(&__x) {
                    #crate_ident::__private::Extents::Static(_) => {}

                    #crate_ident::__private::Extents::StaticWithEffects(_) => {
                        #crate_ident::Html::write_dynamic(__x, #write_ident);
                    }

                    #crate_ident::__private::Extents::Dynamic { .. } => {
                        #const_ident[#fragment_index].copy_to_string(#write_ident);
                        #crate_ident::Html::write_dynamic(__x, #write_ident);
                    }
                }
            }
        }}
        .to_tokens(&mut self.tokens);
    }

    pub fn into_tokens(mut self) -> TokenStream {
        if self.tokens.is_empty() {
            if self.static_text.is_empty() {
                let crate_ident = &self.crate_ident;

                quote! {{
                    #[inline(always)]
                    const fn __coerce() -> impl #crate_ident::Html { () }

                    __coerce()
                }}
            } else {
                self.into_tokens_static()
            }
        } else {
            self.flush();

            if self.fragments.is_empty() {
                self.push_fragment(quote! { () });
            }

            self.into_tokens_dynamic()
        }
    }

    fn into_tokens_static(self) -> TokenStream {
        let Self {
            crate_ident,
            static_text,
            ..
        } = self;

        quote! {{
            #crate_ident::define_literal! {
                struct __Asx(#[raw] #static_text);
            }

            #[inline(always)]
            const fn __coerce() -> impl #crate_ident::Html { __Asx }

            __coerce()
        }}
    }

    fn into_tokens_dynamic(self) -> TokenStream {
        let Self {
            crate_ident,
            write_ident,
            const_ident,

            tokens,
            fragments,
            ..
        } = self;

        let fragments_len = fragments.len();
        let indices = (0..fragments_len).map(Index::from);
        let witness_ident = Ident::new("__w", Span::mixed_site());

        quote! {{
            let mut #witness_ident = ::core::marker::PhantomData;

            let __x = {
                #[inline(always)]
                move |
                    #write_ident: &mut #crate_ident::__private::String,
                    #const_ident: [#crate_ident::__private::Text<'static>; #fragments_len],
                | -> () {
                    #(let mut #fragments = ::core::marker::PhantomData;)*

                    #tokens

                    {
                        #crate_ident::__define_join! {
                            struct __AsxJoin<#fragments_len> { #(#indices: #fragments),* }
                        }

                        #[inline(always)]
                        const fn __infer<#(#fragments),*>(
                            #(#fragments: ::core::marker::PhantomData<#fragments>),*
                        ) -> ::core::marker::PhantomData<__AsxJoin<#(#fragments),*>> {
                            ::core::marker::PhantomData
                        }

                        #witness_ident = __infer(#(#fragments),*);
                    }
                }
            };

            {
                struct __Asx<F, T>(F, ::core::marker::PhantomData<T>);

                impl<T> #crate_ident::__private::Layout for __Asx<(), T>
                where
                    T: #crate_ident::__private::Layout,
                {
                    const EXTENTS: #crate_ident::__private::Extents<'static> = match T::EXTENTS {
                        #crate_ident::__private::Extents::Static(text) => #crate_ident::__private::Extents::StaticWithEffects(text),
                        extents => extents,
                    };
                }

                impl<F, T> #crate_ident::Html for __Asx<F, T>
                where
                    F: ::core::ops::FnOnce(&mut #crate_ident::__private::String, [#crate_ident::__private::Text<'static>; #fragments_len]),
                    T: #crate_ident::__private::Layout + #crate_ident::__private::Join<#fragments_len>,
                {
                    type Layout = __Asx<(), T>;

                    fn write_dynamic(self, s: &mut #crate_ident::__private::String) {
                        (self.0)(s, #crate_ident::__private::FlatJoin::<T, #fragments_len>::ISLANDS);
                    }
                }

                #[inline(always)]
                const fn __coerce<T>(x: T) -> impl #crate_ident::Html
                where
                    T: #crate_ident::Html
                {
                    x
                }

                __coerce(__Asx(__x, #witness_ident))
            }
        }}
    }
}

struct Escape<'a>(&'a str);

impl<'a> ToTokens for Escape<'a> {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        let mut buf = String::with_capacity(self.0.len());

        for ch in self.0.chars() {
            match ch {
                '&' => buf.push_str("&amp;"),
                '<' => buf.push_str("&lt;"),
                '>' => buf.push_str("&gt;"),
                '\"' => buf.push_str("&quot;"),
                '\'' => buf.push_str("&#39;"),

                ch => buf.push(ch),
            }
        }

        quote! { #buf }.to_tokens(tokens);
    }
}
