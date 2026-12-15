use alloc::{boxed::Box, rc::Rc, string::String, sync::Arc};

use crate::{
    flatten::FlatHtml,
    text::{Buffer, Text},
};

/// A value that can be rendered as HTML.
///
/// Rendering consumes the value, allowing captured data to move directly into
/// the output pipeline without an intermediate tree. ASX templates return
/// values implementing this trait and evaluate their dynamic content when
/// [`write`](Self::write) is called.
///
/// Strings and characters escape `&`, `<`, `>`, `"`, and `'`. The supported
/// string types are `&str`, [`String`], `Box<str>`, `Rc<str>`, and `Arc<str>`.
/// Integers and floats render as numbers, and booleans as `true` or `false`.
/// `()` and `None` render nothing; `Some(value)` renders its inner value.
/// [`Raw`] bypasses escaping for supported string types.
///
/// Ordinary attributes additionally interpret booleans as flags: false omits
/// the attribute and true repeats its name as the value. Class and style values
/// retain ordinary text rendering.
///
/// # Implementing `Html`
///
/// Most callers use ASX templates or the provided value implementations. A
/// custom value can use the layout of [`String`] for fully dynamic output and
/// implement `write_dynamic`:
///
/// ```
/// use avosetta::Html;
///
/// struct Greeting<'a>(&'a str);
///
/// impl Html for Greeting<'_> {
///     type Layout = <String as Html>::Layout;
///
///     fn write_dynamic(self, output: &mut String) {
///         output.push_str("Hello, ");
///         self.0.write(output);
///     }
/// }
///
/// let mut output = String::new();
/// Greeting("<world>").write(&mut output);
/// assert_eq!(output, "Hello, &lt;world&gt;");
/// ```
pub trait Html: Sized {
    /// Renders this value at the end of an existing string.
    ///
    /// Existing contents are preserved. Static markup may be copied before
    /// dynamic code executes; the order of static writes relative to side
    /// effects is unspecified.
    ///
    /// ```
    /// use avosetta::Html;
    ///
    /// let mut output = String::from("Greeting: ");
    /// "<world>".write(&mut output);
    /// assert_eq!(output, "Greeting: &lt;world&gt;");
    /// ```
    #[inline(always)]
    fn write(self, s: &mut String) {
        match FlatHtml::<Self::Layout>::EXTENTS {
            Extents::Static(text) => text.copy_to_string(s),

            Extents::StaticWithEffects(text) => {
                text.copy_to_string(s);
                self.write_dynamic(s);
            }

            Extents::Dynamic { prefix, suffix } => {
                prefix.copy_to_string(s);
                self.write_dynamic(s);
                suffix.copy_to_string(s);
            }
        }
    }

    /// Value-independent metadata describing the static and dynamic output.
    ///
    /// This type is `'static` even when the rendered value contains borrows.
    #[doc(hidden)]
    type Layout: Layout;

    /// Writes only the dynamic portion of this value and performs its effects.
    ///
    /// Do not repeat static text described by the layout: the caller writes
    /// that text. A fully dynamic implementation writes its complete output
    /// here. The default is suitable for values with no dynamic work.
    #[inline(always)]
    #[doc(hidden)]
    fn write_dynamic(self, s: &mut String) {
        let _ = s;
    }

    /// Reports presence when the layout's presence is conditional.
    ///
    /// Presence is independent of text length or boolean truth. A present empty
    /// string and `false` are both present; `()` and absent options are not.
    #[inline(always)]
    #[doc(hidden)]
    fn is_some(&self) -> bool {
        true
    }

    /// Reports truth for layouts marked as boolean attribute values.
    #[inline(always)]
    #[doc(hidden)]
    fn is_true(&self) -> bool {
        false
    }
}

/// The static text and dynamic work associated with a rendering layout.
#[derive(Debug, Clone, Copy)]
pub enum Extents<'a> {
    /// Complete output known in advance, with no dynamic rendering work.
    Static(Text<'a>),

    /// Complete output known in advance, with dynamic effects that must run.
    StaticWithEffects(Text<'a>),

    /// Static text surrounding a dynamically rendered middle region.
    Dynamic {
        /// Text written before the dynamic region.
        prefix: Text<'a>,
        /// Text written after the dynamic region.
        suffix: Text<'a>,
    },
}

/// Whether a value can be absent, independently of its text or boolean truth.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Presence {
    /// The value is always absent, as with `()`.
    Never,
    /// The value is always present, including empty strings and booleans.
    Always,
    /// Presence depends on the value and must be checked at runtime.
    Maybe,
}

/// Value-independent rendering metadata used for static collapsing.
///
/// An [`Html`] implementation describes its output with a separate layout type
/// so the metadata does not carry the value's captures or borrowing lifetimes.
pub trait Layout: Sized + 'static {
    /// Static output and the placement of dynamic rendering work.
    const EXTENTS: Extents<'static>;

    /// Whether ordinary attributes should interpret this value as a flag.
    const IS_BOOLEAN: bool = false;

    /// Whether this value is absent, present, or requires a runtime check.
    const PRESENCE: Presence = Presence::Always;
}

/// A rendering plan for `N` joined fragments.
pub trait Join<const N: usize> {
    /// The combined static prefix, suffix, or complete output.
    const EXTENTS: Extents<'static>;

    /// Static text written immediately before each dynamic fragment.
    ///
    /// Entries for static fragments, and text already included in the combined
    /// prefix, are empty.
    const ISLANDS: [Text<'static>; N];
}

/// A plan that collapses static text forward around dynamic fragments.
///
/// Fragment indices are preserved. Static text becomes the combined prefix,
/// suffix, or an island preceding a dynamic fragment. Static fragments with
/// effects can be collapsed while retaining the requirement to execute them.
#[derive(Debug, Clone, Copy)]
pub struct Plan<'a, const N: usize> {
    buf: [[Text<'a>; 2]; N],

    is_static: bool,
    has_effects: bool,

    prefix: Range,
    suffix: Range,

    islands: [Range; N],
}

impl<'a, const N: usize> Plan<'a, N> {
    /// Plans the concatenation of `N` fragment layouts without allocating.
    pub const fn new(extents: [Extents<'a>; N]) -> Self {
        let mut plan = Self {
            buf: [[Text::new(""); 2]; N],
            is_static: true,
            has_effects: false,
            prefix: Range { start: 0, end: 0 },
            suffix: Range { start: 0, end: 0 },
            islands: [Range { start: 0, end: 0 }; N],
        };

        let buf = plan.buf.as_flattened_mut();

        let mut start = 0;
        let mut i = 0;
        let mut len = 0;

        while i < N {
            match extents[i] {
                Extents::Static(text) => {
                    buf[len] = text;
                    len += 1;
                }

                Extents::StaticWithEffects(text) => {
                    plan.has_effects = true;

                    buf[len] = text;
                    len += 1;
                }

                Extents::Dynamic { prefix, suffix } => {
                    plan.is_static = false;

                    buf[len] = prefix;
                    len += 1;

                    if start == 0 {
                        plan.prefix = Range { start, end: len };
                    } else {
                        plan.islands[i] = Range { start, end: len };
                    }

                    start = len;

                    buf[len] = suffix;
                    len += 1;
                }
            }

            i += 1;
        }

        plan.suffix = Range { start, end: len };
        plan
    }

    /// Returns the combined static output or the static prefix and suffix.
    #[inline(always)]
    pub const fn extents(&self) -> Extents<'_> {
        if self.is_static {
            if self.has_effects {
                Extents::StaticWithEffects(self.text(self.suffix))
            } else {
                Extents::Static(self.text(self.suffix))
            }
        } else {
            Extents::Dynamic {
                prefix: self.text(self.prefix),
                suffix: self.text(self.suffix),
            }
        }
    }

    /// Returns the static text assigned before each dynamic fragment.
    ///
    /// These slices borrow the plan's backing text references.
    #[inline(always)]
    pub const fn islands(&self) -> [Text<'_>; N] {
        let mut x = [Text::new(""); N];
        let mut i = 0;

        while i < N {
            x[i] = self.text(self.islands[i]);
            i += 1;
        }

        x
    }

    #[inline(always)]
    const fn text(&self, range: Range) -> Text<'_> {
        Text::concat_slice(
            self.buf
                .as_flattened()
                .split_at(range.start)
                .1
                .split_at(range.end - range.start)
                .0,
        )
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Range {
    start: usize,
    end: usize,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Dynamic;

impl Layout for Dynamic {
    const EXTENTS: Extents<'static> = Extents::Dynamic {
        prefix: Text::new(""),
        suffix: Text::new(""),
    };
}

impl Layout for () {
    const EXTENTS: Extents<'static> = Extents::Static(Text::new(""));

    const PRESENCE: Presence = Presence::Never;
}

impl Html for () {
    type Layout = Self;

    #[inline(always)]
    fn is_some(&self) -> bool {
        false
    }
}

macro_rules! __impl_integer {
    ($ty:ty) => {
        impl Html for $ty {
            type Layout = Dynamic;

            #[inline(always)]
            fn write_dynamic(self, s: &mut String) {
                s.push_str(::itoa::Buffer::new().format(self));
            }
        }
    };
}

__impl_integer!(isize);
__impl_integer!(usize);

__impl_integer!(i8);
__impl_integer!(u8);

__impl_integer!(i16);
__impl_integer!(u16);

__impl_integer!(i32);
__impl_integer!(u32);

__impl_integer!(i64);
__impl_integer!(u64);

__impl_integer!(i128);
__impl_integer!(u128);

macro_rules! __impl_float {
    ($ty:ty) => {
        impl Html for $ty {
            type Layout = Dynamic;

            #[inline(always)]
            fn write_dynamic(self, s: &mut String) {
                s.push_str(::ryu::Buffer::new().format(self));
            }
        }
    };
}

__impl_float!(f32);
__impl_float!(f64);

impl Layout for bool {
    const EXTENTS: Extents<'static> = Extents::Dynamic {
        prefix: Text::new(""),
        suffix: Text::new(""),
    };

    const PRESENCE: Presence = Presence::Always;

    const IS_BOOLEAN: bool = true;
}

impl Html for bool {
    type Layout = Self;

    #[inline(always)]
    fn write_dynamic(self, s: &mut String) {
        if self {
            s.push_str("true");
        } else {
            s.push_str("false");
        }
    }

    #[inline(always)]
    fn is_true(&self) -> bool {
        *self
    }
}

impl<T> Layout for Option<T>
where
    T: Layout,
{
    const EXTENTS: Extents<'static> = Extents::Dynamic {
        prefix: Text::new(""),
        suffix: Text::new(""),
    };

    const PRESENCE: Presence = Presence::Maybe;

    const IS_BOOLEAN: bool = T::IS_BOOLEAN;
}

impl<T> Html for Option<T>
where
    T: Html,
{
    type Layout = Option<T::Layout>;

    #[inline(always)]
    fn write_dynamic(self, s: &mut String) {
        if let Some(x) = self {
            x.write(s);
        }
    }

    #[inline(always)]
    fn is_some(&self) -> bool {
        self.as_ref().is_some_and(|x| x.is_some())
    }

    #[inline(always)]
    fn is_true(&self) -> bool {
        self.as_ref().is_some_and(|x| x.is_true())
    }
}

/// Trusted HTML that is rendered without escaping.
///
/// `Raw` implements [`Html`] for `&str`, [`String`], `Box<str>`, `Rc<str>`, and
/// `Arc<str>`. It also bypasses escaping when used as an attribute value.
/// Only wrap content that is already escaped or trusted HTML.
///
/// ```
/// use avosetta::{Html, Raw};
///
/// let mut output = String::new();
/// Raw("<strong>Trusted</strong>").write(&mut output);
/// assert_eq!(output, "<strong>Trusted</strong>");
/// ```
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Raw<T>(
    /// Text to render without escaping.
    pub T,
);

macro_rules! __impl_raw {
    ($ty:ty) => {
        impl Html for Raw<$ty> {
            type Layout = Dynamic;

            #[inline(always)]
            fn write_dynamic(self, s: &mut String) {
                s.push_str(&*self.0)
            }
        }
    };
}

__impl_raw!(String);
__impl_raw!(&str);
__impl_raw!(Box<str>);
__impl_raw!(Rc<str>);
__impl_raw!(Arc<str>);

macro_rules! __impl_str {
    ($ty:ty) => {
        impl Html for $ty {
            type Layout = Dynamic;

            #[inline(always)]
            fn write_dynamic(self, s: &mut String) {
                s.reserve((&*self).len());

                for ch in (&*self).chars() {
                    match ch {
                        '&' => s.push_str("&amp;"),
                        '<' => s.push_str("&lt;"),
                        '>' => s.push_str("&gt;"),
                        '"' => s.push_str("&quot;"),
                        '\'' => s.push_str("&#39;"),

                        ch => s.push(ch),
                    }
                }
            }
        }
    };
}

__impl_str!(String);
__impl_str!(&str);
__impl_str!(Box<str>);
__impl_str!(Rc<str>);
__impl_str!(Arc<str>);

impl Html for char {
    type Layout = Dynamic;

    #[inline(always)]
    fn write_dynamic(self, s: &mut String) {
        match self {
            '&' => s.push_str("&amp;"),
            '<' => s.push_str("&lt;"),
            '>' => s.push_str("&gt;"),
            '"' => s.push_str("&quot;"),
            '\'' => s.push_str("&#39;"),

            ch => s.push(ch),
        }
    }
}

/// An empty dynamic fragment that prevents static text crossing a boundary.
///
/// Codegen uses sentinels around control flow so text belonging to a branch or
/// loop iteration is written only when that region executes.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Sentinel;

impl Html for Sentinel {
    type Layout = Dynamic;
}

/// Defines a tuple fragment that joins indexed fields using a shared layout plan.
///
/// Field indices must be consecutive tuple indices in rendering order. Static
/// text is described by the layout, while dynamic fields and static effects
/// are rendered by the generated implementation.
#[macro_export]
#[doc(hidden)]
macro_rules! __define_join {
    (
        $struct_vis:vis struct $struct_ident:ident<$n:literal> {
            $($field_index:tt: $field_ty:ident),+ $(,)?
        }
    ) => {
        $struct_vis struct $struct_ident<$($field_ty),+>($(pub $field_ty),+);

        impl<$($field_ty),+> $struct_ident<$($field_ty),+>
        where
            $($field_ty: $crate::__private::Layout),+
        {
            const PLAN: $crate::__private::Plan<'static, $n> =
                $crate::__private::Plan::new([
                    $(<$field_ty as $crate::__private::Layout>::EXTENTS),*
                ]);
        }

        impl<$($field_ty),+> $crate::__private::Join<$n> for $struct_ident<$($field_ty),+>
        where
            $($field_ty: $crate::__private::Layout),+
        {
            const EXTENTS: $crate::__private::Extents<'static> = Self::PLAN.extents();

            const ISLANDS: [$crate::__private::Text<'static>; $n] = Self::PLAN.islands();
        }

        impl<$($field_ty),+> $crate::__private::Layout for $struct_ident<$($field_ty),+>
        where
            $($field_ty: $crate::__private::Layout),+
        {
            const EXTENTS: $crate::__private::Extents<'static> = Self::PLAN.extents();

            const PRESENCE: $crate::__private::Presence = {
                let mut x = $crate::__private::Presence::Never;

                $(
                    match ($field_ty::PRESENCE, x) {
                        ($crate::__private::Presence::Always, _) => {
                            x = $crate::__private::Presence::Always;
                        }

                        (
                            $crate::__private::Presence::Maybe,
                            $crate::__private::Presence::Never,
                        ) => {
                            x = $crate::__private::Presence::Maybe;
                        }

                        _ => {}
                    }
                )+

                x
            };
        }

        impl<$($field_ty),+> $crate::__private::Html for $struct_ident<$($field_ty),+>
        where
            $($field_ty: $crate::__private::Html),+
        {
            type Layout = $struct_ident<$(<$field_ty as $crate::__private::Html>::Layout),+>;

            #[inline(always)]
            fn write_dynamic(self, s: &mut $crate::__private::String) {
                let __islands = $crate::__private::FlatJoin::<Self::Layout, $n>::ISLANDS;

                $(
                    match <<$field_ty as $crate::__private::Html>::Layout as
                        $crate::__private::Layout>::EXTENTS
                    {
                        $crate::__private::Extents::Static(_) => {}

                        $crate::__private::Extents::StaticWithEffects(_) => {
                            $crate::__private::Html::write_dynamic(self.$field_index, s);
                        }

                        $crate::__private::Extents::Dynamic { .. } => {
                            __islands[$field_index].copy_to_string(s);
                            $crate::__private::Html::write_dynamic(self.$field_index, s);
                        }
                    }
                )+
            }

            #[inline(always)]
            fn is_some(&self) -> bool {
                $($crate::__private::Html::is_some(&self.$field_index))||+
            }
        }
    };
}

pub const fn escape_str_len(s: &str) -> usize {
    let mut x = 0;
    let mut i = 0;

    while i < s.len() {
        x += match s.as_bytes()[i] {
            b'&' => 5,
            b'<' => 4,
            b'>' => 4,
            b'"' => 6,
            b'\'' => 5,

            _ => 1,
        };

        i += 1;
    }

    x
}

pub const fn escape_str<const N: usize>(mut s: &str, buf: &mut Buffer<N>) {
    let mut i = 0;

    while i < s.len() {
        let escape = match s.as_bytes()[i] {
            b'&' => Some("&amp;"),
            b'<' => Some("&lt;"),
            b'>' => Some("&gt;"),
            b'"' => Some("&quot;"),
            b'\'' => Some("&#39;"),

            _ => None,
        };

        match escape {
            Some(escape) => {
                buf.push_str(s.split_at(i).0);
                buf.push_str(escape);

                s = s.split_at(i + 1).1;
                i = 0;
            }

            None => i += 1,
        }
    }

    buf.push_str(s);
}

/// Creates a static fragment from a constant string expression.
///
/// Defines a literal type without derives in its own block and returns it as
/// `impl Html`.
/// The fragment's text can be collapsed with adjacent static fragments.
/// Use `#[raw]` to mark content as raw HTML.
///
/// ```
/// use avosetta::{Html, literal};
///
/// const MESSAGE: &str = "Hello!";
///
/// let mut output = String::new();
/// literal!(MESSAGE).write(&mut output);
/// literal!(#[raw] concat!("<strong>", "Hello!", "</strong>")).write(&mut output);
///
/// assert_eq!(output, "Hello!<strong>Hello!</strong>");
/// ```
#[macro_export]
macro_rules! literal {
    ($($tt:tt)*) => {{
        $crate::define_literal! {
            struct __Literal($($tt)*);
        }

        #[inline(always)]
        const fn __coerce() -> impl $crate::Html {
            __Literal
        }

        __coerce()
    }};
}

/// Defines a named static fragment from a constant string expression.
///
/// The declaration produces a unit struct implementing [`Html`]. Use its name
/// directly as a fragment value. Add `#[derive(...)]` attributes before the
/// struct to implement additional traits; no traits are derived automatically.
/// The struct accepts the usual Rust visibility modifiers, such as `pub` and
/// `pub(crate)`.
///
/// The expression must evaluate to `&'static str` in a constant context. String
/// literals, constants, and constant function calls are supported. The text is
/// stored in the fragment's static layout and can be collapsed with adjacent
/// static fragments without allocating an intermediate string.
///
/// Use `#[raw]` before the expression to mark it as raw HTML.
///
/// ```
/// use avosetta::{Html, define_literal};
///
/// const MESSAGE: &str = "Hello & welcome!";
///
/// define_literal! {
///     #[derive(Clone, Copy)]
///     pub struct Greeting(MESSAGE);
/// }
///
/// define_literal! {
///     struct Divider(#[raw] "<hr>");
/// }
///
/// let mut output = String::new();
/// Greeting.write(&mut output);
/// Divider.write(&mut output);
///
/// assert_eq!(output, "Hello &amp; welcome!<hr>");
/// ```
///
/// Use [`literal!`](crate::literal) to create an unnamed fragment expression
/// instead of declaring a reusable type.
#[macro_export]
macro_rules! define_literal {
    (
        $(#[derive($($derive:path),* $(,)?)])*
        $struct_vis:vis struct $struct_ident:ident(#[raw] $expr:expr);
    ) => {
        $(#[derive($($derive),*)])*
        $struct_vis struct $struct_ident;

        impl $struct_ident {
            #[doc(hidden)]
            const __EXPR: &'static str = $expr;
        }

        impl $crate::__private::Layout for $struct_ident {
            const EXTENTS: $crate::__private::Extents<'static> =
                $crate::__private::Extents::Static($crate::__private::Text::new(Self::__EXPR));
        }

        impl $crate::__private::Html for $struct_ident {
            type Layout = Self;
        }
    };

    (
        $(#[derive($($derive:path),* $(,)?)])*
        $struct_vis:vis struct $struct_ident:ident($expr:expr);
    ) => {
        $(#[derive($($derive),*)])*
        $struct_vis struct $struct_ident;

        impl $struct_ident {
            #[doc(hidden)]
            const __EXPR: &'static str = $expr;

            #[doc(hidden)]
            const __BUFFER: $crate::__private::Buffer<{
                $crate::__private::escape_str_len(Self::__EXPR)
            }> = {
                let mut buf = $crate::__private::Buffer::new();
                $crate::__private::escape_str(Self::__EXPR, &mut buf);
                buf
            };
        }

        impl $crate::__private::Layout for $struct_ident {
            const EXTENTS: $crate::__private::Extents<'static> =
                $crate::__private::Extents::Static($crate::__private::Text::new(
                    Self::__BUFFER.as_str(),
                ));
        }

        impl $crate::__private::Html for $struct_ident {
            type Layout = Self;
        }
    };
}
