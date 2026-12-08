use crate::{Attributes, Html};

/// A unit of markup that can be called from ASX templates.
///
/// Functions and closures returning [`Html`] implement this trait automatically
/// when their parameters use [`Props`], [`Attrs`], and [`Child`]. Each receiver
/// can appear at most once, in any order, and all receivers are optional.
/// The function is called once when its containing template is rendered.
///
/// `K` distinguishes the function implementations. It is normally inferred;
/// manually implemented components can choose their own marker, such as `()`.
///
/// ```
/// # #[cfg(feature = "macros")] {
/// use avosetta::{Child, Html, Props, asx};
///
/// #[derive(Default)]
/// struct HeadingProps {
///     title: &'static str,
/// }
///
/// fn heading(Props(props): Props<HeadingProps>, Child(child): Child<impl Html>) -> impl Html {
///     asx! { h1 { @(props.title) @(child) } }
/// }
///
/// let html = asx! { @heading[.title: "Hello"] { " world" } };
/// let mut output = String::new();
/// html.write(&mut output);
/// assert_eq!(output, "<h1>Hello world</h1>");
/// # }
/// ```
pub trait Component<K>: Sized {
    /// User-defined properties accepted by this component.
    ///
    /// ASX creates this value with `Default::default()` before assigning
    /// dot-prefixed properties. A function without a [`Props`] receiver uses `()`.
    type Props: Default;

    /// HTML attributes accepted by this component.
    ///
    /// ASX passes `()` when no attributes are supplied. A function without an
    /// [`Attrs`] receiver uses `()`, rejecting nonempty attribute sets.
    type Attrs: Attributes;

    /// Child markup accepted by this component.
    ///
    /// ASX passes `()` when the body is omitted with a semicolon. A function
    /// without a [`Child`] receiver uses `()`, rejecting supplied bodies.
    type Child: Html;

    /// Calls this component with its inputs and returns renderable HTML.
    ///
    /// Consuming `self` allows function components to be `FnOnce` closures.
    fn html(self, cx: Context<Self, K>) -> impl Html;
}

/// The complete set of inputs passed to a [`Component`].
///
/// ASX constructs this context automatically. It can also be constructed when
/// calling [`Component::html`] directly:
///
/// ```
/// use avosetta::{Component, Context, Html, Props};
///
/// #[derive(Default)]
/// struct GreetingProps {
///     name: &'static str,
/// }
///
/// fn greeting(Props(props): Props<GreetingProps>) -> impl Html {
///     props.name
/// }
///
/// let html = greeting.html(Context {
///     attrs: (),
///     props: GreetingProps { name: "Avosetta" },
///     child: (),
/// });
/// let mut output = String::new();
/// html.write(&mut output);
/// assert_eq!(output, "Avosetta");
/// ```
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Context<C, K>
where
    C: Component<K>,
{
    /// HTML attributes supplied by the caller.
    pub attrs: C::Attrs,

    /// Properties after defaults and caller assignments have been applied.
    pub props: C::Props,

    /// Child markup, or `()` when the body is omitted and the type accepts it.
    pub child: C::Child,
}

/// Marks a component function parameter as user-defined properties.
///
/// The inner value must implement [`Default`]. ASX starts with that default and
/// assigns dot-prefixed fields in source order. Destructure the wrapper before
/// using the properties; the wrapper itself does not implement [`Html`].
pub struct Props<P>(
    /// The component's property value.
    pub P,
);

/// Marks a component function parameter as HTML attributes.
///
/// The inner value must implement [`Attributes`]. Destructure the wrapper before
/// projecting it into another element with `..attrs`. A generic receiver also
/// accepts `()` when the caller omits attributes.
///
/// ```
/// # #[cfg(feature = "macros")] {
/// use avosetta::{Attributes, Attrs, Html, asx};
///
/// fn input(Attrs(attrs): Attrs<impl Attributes>) -> impl Html {
///     asx! { input[..attrs]; }
/// }
///
/// let html = asx! { @input[disabled: true]; };
/// let mut output = String::new();
/// html.write(&mut output);
/// assert_eq!(output, "<input disabled=\"disabled\">");
/// # }
/// ```
pub struct Attrs<A>(
    /// The unwrapped attribute set.
    pub A,
);

/// Marks a component function parameter as child markup.
///
/// The inner value must implement [`Html`]. Destructure the wrapper before
/// rendering it. A generic receiver also accepts `()` when the body is omitted.
///
/// ```
/// # #[cfg(feature = "macros")] {
/// use avosetta::{Child, Html, asx};
///
/// fn section(Child(child): Child<impl Html>) -> impl Html {
///     asx! { section { @(child) } }
/// }
///
/// let html = asx! { @section { "Content" } };
/// let mut output = String::new();
/// html.write(&mut output);
/// assert_eq!(output, "<section>Content</section>");
/// # }
/// ```
pub struct Child<C>(
    /// The unwrapped child markup.
    pub C,
);

macro_rules! __impl_component {
    (
        impl$(<$($generics:ident),* $(,)?>)? Component {
            type Attrs = $attrs:ty;

            type Props = $props:ty;

            type Child = $child:ty;

            fn call($($args_wrapper:ident($args_ident:ident): $args_ty:ty),* $(,)?);
        }
    ) => {
        impl<F, H, $($($generics),*)?> Component<(H, $($args_ty),*)> for F
        where
            F: FnOnce($($args_ty),*) -> H,
            H: Html,
            $attrs: Attributes,
            $props: Default,
            $child: crate::Html,
        {
            type Attrs = $attrs;

            type Props = $props;

            type Child = $child;

            #[inline(always)]
            #[allow(unused_variables)]
            fn html(self, cx: Context<Self, (H, $($args_ty),*)>) -> impl Html {
                (self)($($args_wrapper(cx.$args_ident)),*)
            }
        }
    };
}

__impl_component! {
    impl Component {
        type Attrs = ();

        type Props = ();

        type Child = ();

        fn call();
    }
}

__impl_component! {
    impl<P> Component {
        type Attrs = ();

        type Props = P;

        type Child = ();

        fn call(Props(props): Props<P>);
    }
}

__impl_component! {
    impl<A> Component {
        type Attrs = A;

        type Props = ();

        type Child = ();

        fn call(Attrs(attrs): Attrs<A>);
    }
}

__impl_component! {
    impl<C> Component {
        type Attrs = ();

        type Props = ();

        type Child = C;

        fn call(Child(child): Child<C>);
    }
}

__impl_component! {
    impl<P, A> Component {
        type Attrs = A;

        type Props = P;

        type Child = ();

        fn call(Props(props): Props<P>, Attrs(attrs): Attrs<A>);
    }
}

__impl_component! {
    impl<A, P> Component {
        type Attrs = A;

        type Props = P;

        type Child = ();

        fn call(Attrs(attrs): Attrs<A>, Props(props): Props<P>);
    }
}

__impl_component! {
    impl<P, C> Component {
        type Attrs = ();

        type Props = P;

        type Child = C;

        fn call(Props(props): Props<P>, Child(child): Child<C>);
    }
}

__impl_component! {
    impl<C, P> Component {
        type Attrs = ();

        type Props = P;

        type Child = C;

        fn call(Child(child): Child<C>, Props(props): Props<P>);
    }
}

__impl_component! {
    impl<A, C> Component {
        type Attrs = A;

        type Props = ();

        type Child = C;

        fn call(Attrs(attrs): Attrs<A>, Child(child): Child<C>);
    }
}

__impl_component! {
    impl<C, A> Component {
        type Attrs = A;

        type Props = ();

        type Child = C;

        fn call(Child(child): Child<C>, Attrs(attrs): Attrs<A>);
    }
}

__impl_component! {
    impl<P, A, C> Component {
        type Attrs = A;

        type Props = P;

        type Child = C;

        fn call(Props(props): Props<P>, Attrs(attrs): Attrs<A>, Child(child): Child<C>);
    }
}

__impl_component! {
    impl<P, C, A> Component {
        type Attrs = A;

        type Props = P;

        type Child = C;

        fn call(Props(props): Props<P>, Child(child): Child<C>, Attrs(attrs): Attrs<A>);
    }
}

__impl_component! {
    impl<A, P, C> Component {
        type Attrs = A;

        type Props = P;

        type Child = C;

        fn call(Attrs(attrs): Attrs<A>, Props(props): Props<P>, Child(child): Child<C>);
    }
}

__impl_component! {
    impl<A, C, P> Component {
        type Attrs = A;

        type Props = P;

        type Child = C;

        fn call(Attrs(attrs): Attrs<A>, Child(child): Child<C>, Props(props): Props<P>);
    }
}

__impl_component! {
    impl<C, P, A> Component {
        type Attrs = A;

        type Props = P;

        type Child = C;

        fn call(Child(child): Child<C>, Props(props): Props<P>, Attrs(attrs): Attrs<A>);
    }
}

__impl_component! {
    impl<C, A, P> Component {
        type Attrs = A;

        type Props = P;

        type Child = C;

        fn call(Child(child): Child<C>, Attrs(attrs): Attrs<A>, Props(props): Props<P>);
    }
}
