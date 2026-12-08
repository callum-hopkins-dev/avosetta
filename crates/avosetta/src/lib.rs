//! Rust-native HTML templates with compile-time optimization.
//!
//! Avosetta turns ASX markup into ordinary Rust values that implement
//! [`Html`]. Static markup is joined at compile time, while dynamic expressions
//! and control flow write directly into a single output buffer.
//!
//! Text and attribute values are escaped by default. Use [`Raw`] only when the
//! input is already trusted HTML.
//!
//! # Quick start
//!
//! ```
//! # #[cfg(feature = "macros")] {
//! use avosetta::{Html, asx};
//!
//! let name = "<world>";
//! let html = asx! {
//!     p[class: "greeting&friends"] {
//!         @("Hello, ")
//!         @{name}
//!     }
//! };
//!
//! let mut output = String::new();
//! html.write(&mut output);
//!
//! assert_eq!(
//!     output,
//!     "<p class=\"greeting&amp;friends\">Hello, &lt;world&gt;</p>"
//! );
//! # }
//! ```
//!
//! See the `asx!` macro for the complete syntax guide.
//!
//! # Features
//!
//! The `macros` feature enables `asx!` and is enabled by default. Disable default
//! features to use the rendering traits without the procedural macro dependency.
//! The library is `no_std` and requires `alloc`; rendering appends to an
//! allocation-backed string supplied by the caller.

#![no_std]
#![deny(unsafe_code)]

extern crate alloc;

mod attr;
mod html;
mod text;

mod component;
mod flatten;

pub use crate::{
    attr::Attributes,
    component::{Attrs, Child, Component, Context, Props},
    html::{Html, Raw},
};

#[cfg(test)]
mod tests;

/// Builds a lazy [`Html`] value from ASX markup.
///
/// ASX combines HTML-like element syntax with ordinary Rust expressions and
/// control flow. The resulting value is not rendered until it is written with
/// [`Html::write`]. This macro requires the `macros` feature, enabled by default.
///
/// # Quick start
///
/// Use braces for children and square brackets for attributes:
///
/// ```
/// use avosetta::{Html, asx};
///
/// let html = asx! {
///     article[id: "welcome", class: "card"] {
///         h1 { "Hello" }
///         p { "Welcome to Avosetta." }
///     }
/// };
///
/// let mut output = String::new();
/// html.write(&mut output);
/// assert_eq!(output, "<article class=\"card\" id=\"welcome\"><h1>Hello</h1><p>Welcome to Avosetta.</p></article>");
/// ```
///
/// Unprefixed names are literal element names. Prefix a component path with `@`
/// to call a function or another value implementing [`Component`]. Rust bindings
/// with the same name do not change the meaning of an unprefixed element.
///
/// # Elements
///
/// Elements support four basic forms:
///
/// ```
/// # use avosetta::{Html, asx};
/// let html = asx! {
///     div { "children" }
///     div[id: "content"] { "children and attributes" }
///     br;
///     input[r#type: "email"];
/// };
/// # let mut output = String::new();
/// # html.write(&mut output);
/// # assert_eq!(output, "<div>children</div><div id=\"content\">children and attributes</div><br><input type=\"email\">");
/// ```
///
/// Braces emit both opening and closing tags. A semicolon emits only an opening
/// tag. Avosetta does not validate element names or whether an element is void;
/// use `br;` for `<br>` and `div {}` for `<div></div>`.
///
/// Use string literals for names that are not Rust identifiers:
///
/// ```
/// # use avosetta::{Html, asx};
/// let html = asx! {
///     "user-card"[theme: "dark"] { "Custom element body" }
///     "custom-void";
/// };
/// # let mut output = String::new();
/// # html.write(&mut output);
/// # assert_eq!(output, "<user-card theme=\"dark\">Custom element body</user-card><custom-void>");
/// ```
///
/// A string literal followed by `{`, `[`, or `;` is an element name. In other
/// child positions, it is text. Element and attribute names are emitted as
/// written; use valid names appropriate to the markup you are generating.
///
/// # Text and expressions
///
/// Bare string literals become escaped static text. Use `@(...)` to interpolate
/// another Rust expression implementing [`Html`], including numbers and booleans:
///
/// ```
/// # use avosetta::{Html, asx};
/// let name = "<world>";
/// let html = asx! { "Hello, " @(name) "! Count: " @(3u8) };
/// let mut output = String::new();
/// html.write(&mut output);
/// assert_eq!(output, "Hello, &lt;world&gt;! Count: 3");
/// ```
///
/// Use `@{...}` for a Rust block. A tail expression is rendered; a block without
/// a tail expression executes its statements without producing HTML:
///
/// ```
/// # use avosetta::{Html, asx};
/// let html = asx! {
///     @{
///         let count = 3;
///         format!("You have {count} messages.")
///     }
///     @{ let _ = "a statement-only block"; }
/// };
/// # let mut output = String::new();
/// # html.write(&mut output);
/// # assert_eq!(output, "You have 3 messages.");
/// ```
///
/// Expressions and statements remain lazy and execute when the template is
/// rendered. Templates capture their surrounding values by move; capture a
/// reference instead when the caller needs to keep ownership of a value.
///
/// # Attributes
///
/// Each attribute uses `name: value`. There is no shorthand for a valueless
/// attribute: write `required: true`. Values are ordinary Rust expressions and
/// do not need extra delimiters. Use quoted names for punctuation, or raw
/// identifiers for Rust keywords:
///
/// ```
/// # use avosetta::{Html, asx};
/// let html = asx! {
///     input[
///         r#type: "email",
///         "aria-label": "Email address",
///         required: true,
///         tabindex: 2_i32
///     ];
/// };
/// # let mut output = String::new();
/// # html.write(&mut output);
/// # assert_eq!(output, "<input type=\"email\" aria-label=\"Email address\" required=\"required\" tabindex=\"2\">");
/// ```
///
/// Names are static. Dynamic name expressions are not supported:
///
/// ```compile_fail
/// use avosetta::asx;
/// let name = "data-ready";
/// let _ = asx! { input[{name}: true]; };
/// ```
///
/// `None`, `()`, and a false boolean omit an ordinary attribute. A true boolean
/// repeats the name as its value. Strings, including empty strings, are present:
///
/// ```
/// # use avosetta::{Html, asx};
/// let html = asx! {
///     input[
///         value: Some("present"),
///         title: None::<&str>,
///         checked: true,
///         disabled: false,
///         "data-empty": ""
///     ];
/// };
/// let mut output = String::new();
/// html.write(&mut output);
/// assert_eq!(output, "<input value=\"present\" checked=\"checked\" data-empty=\"\">");
/// ```
///
/// Attribute ordering, including the evaluation order of attribute expressions,
/// is not guaranteed. Ordinary attributes are not deduplicated; avoid relying
/// on duplicate names to override one another.
///
/// ## Class and style
///
/// Supply at most one local `class` and one local `style` per attribute list.
/// Both use ordinary [`Html`] rendering: `true` and `false` become text rather
/// than boolean attribute flags. `None` and `()` omit the complete attribute.
/// Empty strings produce an empty attribute.
///
/// ```
/// # use avosetta::{Html, asx};
/// let html = asx! { div[class: false, style: None::<&str>] {} };
/// let mut output = String::new();
/// html.write(&mut output);
/// assert_eq!(output, "<div class=\"false\"></div>");
/// ```
///
/// Duplicate local classes and styles are rejected, including a mixture of
/// quoted and unquoted names:
///
/// ```compile_fail
/// use avosetta::asx;
/// let _ = asx! { div[class: "first", "class": "second"] {} };
/// ```
///
/// ## Attribute projection
///
/// Use `..attrs` to project any value implementing [`Attributes`] into an element
/// or component. The projection must be the final entry. When forwarding an
/// [`Attrs`] component parameter, unwrap it before projection:
///
/// ```
/// use avosetta::{Attributes, Attrs, Child, Html, asx};
///
/// fn panel(Attrs(attrs): Attrs<impl Attributes>, Child(child): Child<impl Html>) -> impl Html {
///     asx! { section[class: "panel", style: "padding:1rem", ..attrs] { @(child) } }
/// }
///
/// let html = asx! { @panel[class: "large", style: "color:red"] { "Body" } };
/// let mut output = String::new();
/// html.write(&mut output);
/// assert_eq!(output, "<section class=\"panel large\" style=\"padding:1rem;color:red\">Body</section>");
/// ```
///
/// Local classes and projected classes are joined with a space when both are
/// present. Styles are joined with a semicolon under the same condition; no
/// trailing semicolon is added automatically. Presence does not test whether a
/// string is empty, so an empty string can still contribute a separator.
/// Projected ordinary attributes are appended without deduplication or implicit
/// precedence.
///
/// # Components
///
/// An `@`-prefixed path calls a [`Component`]. Functions and closures returning
/// [`Html`] implement this trait when their parameters use any combination and
/// order of [`Props`], [`Attrs`], and [`Child`], with each receiver used at most
/// once. Functions without parameters are also supported.
///
/// Dot-prefixed entries assign fields on the value inside `Props`. That value
/// starts at [`Default::default`], and property assignments occur in source order.
/// Property values are not emitted as HTML attributes:
///
/// ```
/// use avosetta::{Child, Html, Props, asx};
///
/// #[derive(Default)]
/// struct ButtonProps {
///     label: &'static str,
/// }
///
/// fn button(Props(props): Props<ButtonProps>, Child(child): Child<impl Html>) -> impl Html {
///     asx! { button { @(props.label) @(child) } }
/// }
///
/// let html = asx! { @button[.label: "Save"] { " changes" } };
/// let mut output = String::new();
/// html.write(&mut output);
/// assert_eq!(output, "<button>Save changes</button>");
/// ```
///
/// Component names are paths, not arbitrary expressions. Module paths, closure
/// bindings, and explicit generic arguments such as `@ui::card::<u8>;` are valid.
/// Bind a factory result to a local variable before using it as a component.
/// Omitted properties retain their defaults. Omitted attributes and children
/// are passed as `()`.
///
/// Omitting an `Attrs` receiver rejects HTML attributes. Omitting a `Child`
/// receiver rejects a body. An empty body `{}` is still supplied markup; use a
/// semicolon to omit it:
///
/// ```compile_fail
/// use avosetta::{Html, asx};
/// fn label() -> impl Html { "Label" }
/// let _ = asx! { @label[id: "label"]; };
/// ```
///
/// ```compile_fail
/// use avosetta::{Html, asx};
/// fn label() -> impl Html { "Label" }
/// let _ = asx! { @label {} };
/// ```
///
/// # Escaping and raw HTML
///
/// Static text, strings, characters, and attribute values escape `&`, `<`, `>`,
/// `"`, and `'`. Wrap trusted content in [`Raw`] to bypass escaping, including in
/// attribute values. Never wrap untrusted input:
///
/// ```
/// use avosetta::{Html, Raw, asx};
///
/// let source = "<b>bold</b>";
/// let html = asx! { @(source) @(Raw(source)) };
/// let mut output = String::new();
/// html.write(&mut output);
/// assert_eq!(output, "&lt;b&gt;bold&lt;/b&gt;<b>bold</b>");
/// ```
///
/// # Control flow
///
/// ASX control-flow forms begin with `@` and contain ASX markup in their bodies.
/// Rust blocks inside `@{...}` contain Rust rather than ASX markup.
///
/// ## Conditions
///
/// `@if` accepts `else if` and `else` branches. Rust patterns and let-chains can
/// be used in the condition:
///
/// ```
/// # use avosetta::{Html, asx};
/// let admin = true;
/// let html = asx! {
///     @if admin { strong { "Administrator" } }
///     else if false { "Guest" }
///     else { "Member" }
/// };
/// # let mut output = String::new();
/// # html.write(&mut output);
/// # assert_eq!(output, "<strong>Administrator</strong>");
/// ```
///
/// ## Loops
///
/// `@for`, `@while`, and `@loop` follow their Rust counterparts. Use statement
/// blocks for `break`, `continue`, or other Rust statements:
///
/// ```
/// # use avosetta::{Html, asx};
/// let html = asx! {
///     ul { @for item in ["one", "two"] { li { @(item) } } }
///     @let mut count = 0;
///     @while count < 2 {
///         @(count)
///         @{ count += 1; }
///     }
///     @loop {
///         @{
///             if count == 2 { break; }
///             count += 1;
///         }
///     }
/// };
/// # let mut output = String::new();
/// # html.write(&mut output);
/// # assert_eq!(output, "<ul><li>one</li><li>two</li></ul>01");
/// ```
///
/// ## Local statements
///
/// `@let` creates a binding available to following markup in the same lexical
/// body. `@use`, `@const`, and `@static` also accept ordinary Rust statements.
/// Put other statements or items inside `@{...}`; bindings introduced inside
/// such a block remain local to that block:
///
/// ```
/// # use avosetta::{Html, asx};
/// let html = asx! {
///     @use core::option::Option as Maybe;
///     @const TITLE: &str = "Inbox";
///     @let count = Maybe::Some(3u8);
///     h1 { @(TITLE) }
///     @(count)
/// };
/// # let mut output = String::new();
/// # html.write(&mut output);
/// # assert_eq!(output, "<h1>Inbox</h1>3");
/// ```
///
/// ## Pattern matching
///
/// `@match` accepts Rust patterns and optional guards. Every arm contains an ASX
/// block, and commas between arms are optional:
///
/// ```
/// # use avosetta::{Html, asx};
/// let status = Some(3u8);
/// let html = asx! {
///     @match status {
///         Some(count) if count > 0 => { "Messages: " @(count) },
///         _ => { "Empty" }
///     }
/// };
/// # let mut output = String::new();
/// # html.write(&mut output);
/// # assert_eq!(output, "Messages: 3");
/// ```
///
/// ## Early exits and static output
///
/// `@{ return; }` exits the current template's rendering closure. `break` and
/// `continue` act on the surrounding generated Rust loop. Use a semicolon inside
/// the block to make these statement-only interpolations.
///
/// Expressions and statements execute in their normal control flow. Static
/// text may be copied to the output before those expressions run, so the order
/// of static buffer writes relative to side effects is unspecified. An early
/// exit can therefore leave static text from later in the template in the
/// output. Attribute evaluation order is also unspecified.
#[cfg(feature = "macros")]
#[macro_export]
macro_rules! asx {
    ($($tt:tt)*) => {
        $crate::__private::asx!($crate, $($tt)*)
    };
}

#[doc(hidden)]
pub mod __private {
    pub type Identity<T> = T;

    pub use ::alloc::string::String;

    #[cfg(feature = "macros")]
    pub use ::avosetta_macros::asx;

    pub use crate::{
        attr::{Attr, Attrs, Class, Merge, Style},
        component::{Component, Context},
        flatten::FlatJoin,
        html::{Extents, Html, Join, Layout, Plan, Presence, Sentinel},
        text::{Buffer, Text},
    };
}
