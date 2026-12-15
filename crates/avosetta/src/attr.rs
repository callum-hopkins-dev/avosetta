use crate::{
    html::{Extents, Html, Layout, Presence},
    text::Text,
};

/// HTML attributes that can be projected into an element or component.
///
/// ASX uses this trait for `..attrs` projection and [`crate::Attrs`] receivers.
/// An attribute set separates its class value, style value, and complete ordinary
/// attributes so projection can merge classes and styles without duplicating
/// their attribute names. The set's [`Html`] implementation renders the complete
/// attributes, including their leading spaces and quoted values.
///
/// `()` is an empty attribute set. A component receiving
/// `Attrs<impl Attributes>` can forward its unwrapped value with `..attrs`.
pub trait Attributes: Html {
    /// The class value, without `class="` or its closing quote.
    type Class: Html;

    /// The style value, without `style="` or its closing quote.
    type Style: Html;

    /// Complete ordinary attributes, including leading spaces and quoted values.
    type Other: Html;

    /// Consumes this set and returns its class, style, and ordinary attributes.
    ///
    /// Projected class values are joined with spaces, and style values with
    /// semicolons, when both sides are present. Ordinary attributes are joined
    /// without deduplication. Use `()` for an absent part.
    fn into_parts(self) -> (Self::Class, Self::Style, Self::Other);
}

impl Attributes for () {
    type Class = ();

    type Style = ();

    type Other = ();

    #[inline(always)]
    fn into_parts(self) -> (Self::Class, Self::Style, Self::Other) {
        ((), (), ())
    }
}

/// An attribute set split into class, style, and ordinary attributes.
///
/// This is the generated representation of an attribute list, distinct from the
/// public [`crate::Attrs`] component-parameter wrapper.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Attrs<C, S, O> {
    /// The class value, without the surrounding attribute syntax.
    pub class: C,
    /// The style value, without the surrounding attribute syntax.
    pub style: S,
    /// Complete ordinary attributes.
    pub other: O,
}

impl<C, S, O> Layout for Attrs<C, S, O>
where
    C: Layout,
    S: Layout,
    O: Layout,
{
    const EXTENTS: Extents<'static> = Join3::<Class<C>, Style<S>, O>::EXTENTS;
}

impl<C, S, O> Html for Attrs<C, S, O>
where
    C: Html,
    S: Html,
    O: Html,
{
    type Layout = Attrs<C::Layout, S::Layout, O::Layout>;

    #[inline(always)]
    fn write_dynamic(self, s: &mut alloc::string::String) {
        Join3(Class(self.class), Style(self.style), self.other).write_dynamic(s);
    }
}

impl<C, S, O> Attributes for Attrs<C, S, O>
where
    C: Html,
    S: Html,
    O: Html,
{
    type Class = C;

    type Style = S;

    type Other = O;

    #[inline(always)]
    fn into_parts(self) -> (Self::Class, Self::Style, Self::Other) {
        (self.class, self.style, self.other)
    }
}

/// An HTML attribute name and value pair.
///
/// Absent values omit the complete attribute. Boolean values repeat the name
/// when true and omit the attribute when false. Other values render as quoted
/// HTML, using their ordinary escaping behavior.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Attr<K, V>(pub K, pub V);

impl<K, V> Layout for Attr<K, V>
where
    K: Layout,
    V: Layout,
{
    const EXTENTS: Extents<'static> = match (V::PRESENCE, V::IS_BOOLEAN) {
        (Presence::Never, _) => Extents::Static(Text::new("")),

        (Presence::Always, true) => Extents::Dynamic {
            prefix: Text::new(""),
            suffix: Text::new(""),
        },

        (Presence::Always, false) => Join5::<Space, K, EqQuote, V, Quote>::EXTENTS,

        (Presence::Maybe, _) => Extents::Dynamic {
            prefix: Text::new(""),
            suffix: Text::new(""),
        },
    };

    const PRESENCE: Presence = V::PRESENCE;
}

impl<K, V> Html for Attr<K, V>
where
    K: Html + Clone,
    V: Html,
{
    type Layout = Attr<K::Layout, V::Layout>;

    fn write_dynamic(self, s: &mut alloc::string::String) {
        match (V::Layout::PRESENCE, V::Layout::IS_BOOLEAN) {
            (Presence::Always, true) if self.1.is_true() => {
                Join5(Space, self.0.clone(), EqQuote, self.0, Quote).write(s)
            }

            (Presence::Always, false) => {
                Join5(Space, self.0, EqQuote, self.1, Quote).write_dynamic(s)
            }

            (Presence::Maybe, true) if self.1.is_some() && self.1.is_true() => {
                Join5(Space, self.0.clone(), EqQuote, self.0, Quote).write(s)
            }

            (Presence::Maybe, false) if self.1.is_some() => {
                Join5(Space, self.0, EqQuote, self.1, Quote).write(s)
            }

            _ => {}
        }
    }
}

/// An attribute set formed by projecting the right-hand set into the left.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Merge<A, B>(pub A, pub B);

impl<A, B> Html for Merge<A, B>
where
    A: Attributes,
    B: Attributes,
{
    type Layout = <Attrs<
        <Self as Attributes>::Class,
        <Self as Attributes>::Style,
        <Self as Attributes>::Other,
    > as Html>::Layout;

    #[inline(always)]
    fn write_dynamic(self, s: &mut alloc::string::String) {
        let (class, style, other) = self.into_parts();

        Attrs {
            class,
            style,
            other,
        }
        .write_dynamic(s);
    }
}

impl<A, B> Attributes for Merge<A, B>
where
    A: Attributes,
    B: Attributes,
{
    type Class = MergeClass<A::Class, B::Class>;

    type Style = MergeStyle<A::Style, B::Style>;

    type Other = MergeOther<A::Other, B::Other>;

    #[inline(always)]
    fn into_parts(self) -> (Self::Class, Self::Style, Self::Other) {
        let (class0, style0, other0) = self.0.into_parts();
        let (class1, style1, other1) = self.1.into_parts();

        (
            MergeClass(class0, class1),
            MergeStyle(style0, style1),
            MergeOther(other0, other1),
        )
    }
}

/// A class value rendered with its surrounding attribute syntax.
///
/// Absent values omit the attribute. Booleans render as `true` or `false`, and
/// present empty strings render an empty class attribute.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Class<T>(pub T);

impl<T> Layout for Class<T>
where
    T: Layout,
{
    const EXTENTS: Extents<'static> = match T::PRESENCE {
        Presence::Never => Extents::Static(Text::new("")),

        Presence::Always => Join3::<ClassStart, T, Quote>::EXTENTS,

        Presence::Maybe => Extents::Dynamic {
            prefix: Text::new(""),
            suffix: Text::new(""),
        },
    };

    const PRESENCE: Presence = T::PRESENCE;
}

impl<T> Html for Class<T>
where
    T: Html,
{
    type Layout = Class<T::Layout>;

    fn write_dynamic(self, s: &mut alloc::string::String) {
        match T::Layout::PRESENCE {
            Presence::Never => {}

            Presence::Always => Join3(ClassStart, self.0, Quote).write_dynamic(s),

            Presence::Maybe => {
                if self.0.is_some() {
                    s.push_str(" class=\"");
                    self.0.write(s);
                    s.push('\"');
                }
            }
        }
    }

    #[inline(always)]
    fn is_some(&self) -> bool {
        self.0.is_some()
    }
}

/// A style value rendered with its surrounding attribute syntax.
///
/// Absent values omit the attribute. Booleans render as `true` or `false`, and
/// present empty strings render an empty style attribute.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Style<T>(pub T);

impl<T> Layout for Style<T>
where
    T: Layout,
{
    const EXTENTS: Extents<'static> = match T::PRESENCE {
        Presence::Never => Extents::Static(Text::new("")),

        Presence::Always => Join3::<StyleStart, T, Quote>::EXTENTS,

        Presence::Maybe => Extents::Dynamic {
            prefix: Text::new(""),
            suffix: Text::new(""),
        },
    };

    const PRESENCE: Presence = T::PRESENCE;
}

impl<T> Html for Style<T>
where
    T: Html,
{
    type Layout = Style<T::Layout>;

    fn write_dynamic(self, s: &mut alloc::string::String) {
        match T::Layout::PRESENCE {
            Presence::Never => {}

            Presence::Always => Join3(StyleStart, self.0, Quote).write_dynamic(s),

            Presence::Maybe => {
                if self.0.is_some() {
                    s.push_str(" style=\"");
                    self.0.write(s);
                    s.push('\"');
                }
            }
        }
    }

    #[inline(always)]
    fn is_some(&self) -> bool {
        self.0.is_some()
    }
}

/// Two class values joined with a space when both are present.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MergeClass<A, B>(pub A, pub B);

impl<A, B> Layout for MergeClass<A, B>
where
    A: Layout,
    B: Layout,
{
    const EXTENTS: Extents<'static> = match (A::PRESENCE, B::PRESENCE) {
        (Presence::Never, Presence::Never) => Extents::Static(Text::new("")),
        (Presence::Always, Presence::Always) => Join3::<A, Space, B>::EXTENTS,

        (Presence::Never, _) => B::EXTENTS,
        (_, Presence::Never) => A::EXTENTS,

        _ => Extents::Dynamic {
            prefix: Text::new(""),
            suffix: Text::new(""),
        },
    };

    const PRESENCE: Presence = match (A::PRESENCE, B::PRESENCE) {
        (Presence::Never, Presence::Never) => Presence::Never,

        (_, Presence::Always) => Presence::Always,
        (Presence::Always, _) => Presence::Always,

        _ => Presence::Maybe,
    };
}

impl<A, B> Html for MergeClass<A, B>
where
    A: Html,
    B: Html,
{
    type Layout = MergeClass<A::Layout, B::Layout>;

    fn write_dynamic(self, s: &mut alloc::string::String) {
        match (A::Layout::PRESENCE, B::Layout::PRESENCE) {
            (Presence::Never, Presence::Never) => {}

            (Presence::Always, Presence::Always) => Join3(self.0, Space, self.1).write_dynamic(s),

            (Presence::Never, _) => self.1.write_dynamic(s),
            (_, Presence::Never) => self.0.write_dynamic(s),

            _ => {
                let both_present = self.0.is_some() && self.1.is_some();

                if self.0.is_some() {
                    self.0.write(s);
                }

                if both_present {
                    s.push(' ');
                }

                if self.1.is_some() {
                    self.1.write(s);
                }
            }
        }
    }

    #[inline(always)]
    fn is_some(&self) -> bool {
        self.0.is_some() || self.1.is_some()
    }
}

/// Two style values joined with a semicolon when both are present.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MergeStyle<A, B>(pub A, pub B);

impl<A, B> Layout for MergeStyle<A, B>
where
    A: Layout,
    B: Layout,
{
    const EXTENTS: Extents<'static> = match (A::PRESENCE, B::PRESENCE) {
        (Presence::Never, Presence::Never) => Extents::Static(Text::new("")),
        (Presence::Always, Presence::Always) => Join3::<A, Semi, B>::EXTENTS,

        (Presence::Never, _) => B::EXTENTS,
        (_, Presence::Never) => A::EXTENTS,

        _ => Extents::Dynamic {
            prefix: Text::new(""),
            suffix: Text::new(""),
        },
    };

    const PRESENCE: Presence = match (A::PRESENCE, B::PRESENCE) {
        (Presence::Never, Presence::Never) => Presence::Never,

        (_, Presence::Always) => Presence::Always,
        (Presence::Always, _) => Presence::Always,

        _ => Presence::Maybe,
    };
}

impl<A, B> Html for MergeStyle<A, B>
where
    A: Html,
    B: Html,
{
    type Layout = MergeStyle<A::Layout, B::Layout>;

    fn write_dynamic(self, s: &mut alloc::string::String) {
        match (A::Layout::PRESENCE, B::Layout::PRESENCE) {
            (Presence::Never, Presence::Never) => {}

            (Presence::Always, Presence::Always) => Join3(self.0, Semi, self.1).write_dynamic(s),

            (Presence::Never, _) => self.1.write_dynamic(s),
            (_, Presence::Never) => self.0.write_dynamic(s),

            _ => {
                let both_present = self.0.is_some() && self.1.is_some();

                if self.0.is_some() {
                    self.0.write(s);
                }

                if both_present {
                    s.push(';');
                }

                if self.1.is_some() {
                    self.1.write(s);
                }
            }
        }
    }

    #[inline(always)]
    fn is_some(&self) -> bool {
        self.0.is_some() || self.1.is_some()
    }
}

crate::__define_join! {
    pub struct MergeOther<2> { 0: T0, 1: T1 }
}

crate::__define_join! {
    struct Join3<3> { 0: T0, 1: T1, 2: T2 }
}

crate::__define_join! {
    struct Join5<5> { 0: T0, 1: T1, 2: T2, 3: T3, 4: T4 }
}

crate::define_literal! {
    struct Space(#[raw] " ");
}

crate::define_literal! {
    struct Semi(#[raw] ";");
}

crate::define_literal! {
    struct Quote(#[raw] "\"");
}

crate::define_literal! {
    struct EqQuote(#[raw] "=\"");
}

crate::define_literal! {
    struct ClassStart(#[raw] " class=\"");
}

crate::define_literal! {
    struct StyleStart(#[raw] " style=\"");
}
