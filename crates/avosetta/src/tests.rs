use alloc::{
    boxed::Box,
    format,
    rc::Rc,
    string::{String, ToString},
    sync::Arc,
};

use crate::__private::{Buffer, Extents, Layout, Plan, Text};
use crate::{Html, Raw};

fn render(html: impl Html) -> String {
    let mut output = String::new();
    html.write(&mut output);
    output
}

crate::__define_join! { struct Join<4> { 0: A, 1: B, 2: C, 3: D } }

#[test]
fn strings_and_characters_escape_html() {
    const INPUT: &str = "<&>\"' café 🦆";
    const EXPECTED: &str = "&lt;&amp;&gt;&quot;&#39; café 🦆";

    assert_eq!(render(INPUT), EXPECTED);
    assert_eq!(render(String::from(INPUT)), EXPECTED);
    assert_eq!(render(Box::<str>::from(INPUT)), EXPECTED);
    assert_eq!(render(Rc::<str>::from(INPUT)), EXPECTED);
    assert_eq!(render(Arc::<str>::from(INPUT)), EXPECTED);

    for (value, expected) in [
        ('&', "&amp;"),
        ('<', "&lt;"),
        ('>', "&gt;"),
        ('\"', "&quot;"),
        ('\'', "&#39;"),
        ('🦆', "🦆"),
        ('\n', "\n"),
    ] {
        assert_eq!(render(value), expected);
    }
    assert_eq!(render("&amp;"), "&amp;amp;");
    assert_eq!(render(""), "");
}

#[test]
fn raw_strings_preserve_markup() {
    const INPUT: &str = "<em title=\"'&\">🦆</em>";

    assert_eq!(render(Raw(INPUT)), INPUT);
    assert_eq!(render(Raw(String::from(INPUT))), INPUT);
    assert_eq!(render(Raw(Box::<str>::from(INPUT))), INPUT);
    assert_eq!(render(Raw(Rc::<str>::from(INPUT))), INPUT);
    assert_eq!(render(Raw(Arc::<str>::from(INPUT))), INPUT);
}

#[test]
fn numbers_and_booleans() {
    assert_eq!(render(i8::MIN), "-128");
    assert_eq!(render(u8::MAX), "255");
    assert_eq!(render(i16::MIN), "-32768");
    assert_eq!(render(u16::MAX), "65535");
    assert_eq!(render(i32::MIN), "-2147483648");
    assert_eq!(render(u32::MAX), "4294967295");
    assert_eq!(render(i64::MIN), "-9223372036854775808");
    assert_eq!(render(u64::MAX), "18446744073709551615");
    assert_eq!(
        render(i128::MIN),
        "-170141183460469231731687303715884105728"
    );
    assert_eq!(render(u128::MAX), "340282366920938463463374607431768211455");
    assert_eq!(render(isize::MIN), isize::MIN.to_string());
    assert_eq!(render(usize::MAX), usize::MAX.to_string());
    assert_eq!(render(0u8), "0");
    assert_eq!(render(1.25f32), "1.25");
    assert_eq!(render(-3.5f64), "-3.5");
    assert_eq!(render(-0.0f64), "-0.0");
    assert_eq!(render(f64::INFINITY), "inf");
    assert_eq!(render(f64::NEG_INFINITY), "-inf");
    assert_eq!(render(f64::NAN), "NaN");
    assert_eq!(render(true), "true");
    assert_eq!(render(false), "false");
}

#[test]
fn absent_and_nested_optional_values() {
    assert_eq!(render(()), "");
    assert_eq!(render(None::<&str>), "");
    assert_eq!(render(Some(())), "");
    assert_eq!(render(Some(None::<&str>)), "");
    assert_eq!(render(Some(Some("<&"))), "&lt;&amp;");
    assert_eq!(render(Some(Some(false))), "false");
    assert_eq!(render(Some(Raw("<b>raw</b>"))), "<b>raw</b>");

    assert!(!Html::is_some(&()));
    assert!(!Html::is_some(&Some(())));
    assert!(!Html::is_some(&Some(None::<&str>)));
    assert!(Html::is_some(&Some("")));
    assert!(Html::is_some(&false));
    assert!(!Some(false).is_true());
    assert!(Some(true).is_true());
}

#[test]
fn rendering_appends_to_existing_output() {
    let mut output = String::from("prefix:");
    "<&".write(&mut output);
    ().write(&mut output);
    None::<&str>.write(&mut output);
    Raw("<br>").write(&mut output);
    42u8.write(&mut output);
    assert_eq!(output, "prefix:&lt;&amp;<br>42");
}

#[test]
fn define_literal_escapes_html() {
    const INPUT: &str = "prefix <&>\"' café 🦆 suffix";

    const fn message() -> &'static str {
        INPUT
    }

    crate::define_literal! { struct Empty(""); }
    crate::define_literal! { pub(crate) struct Plain("café 🦆"); }
    crate::define_literal! {
        #[derive(Debug, Default, PartialEq, Eq)]
        struct Escaped(message());
    }
    crate::define_literal! { struct Adjacent("&&<<>>\"\"''"); }
    crate::define_literal! { struct Entities("&amp; &#39;"); }
    crate::define_literal! { struct Leading("<🦆"); }
    crate::define_literal! { struct Trailing("🦆>"); }

    assert_eq!(render(Empty), "");
    assert_eq!(render(Plain), "café 🦆");
    assert_eq!(Escaped, Escaped::default());
    assert_eq!(
        render(Escaped),
        "prefix &lt;&amp;&gt;&quot;&#39; café 🦆 suffix"
    );
    assert_eq!(
        render(Adjacent),
        "&amp;&amp;&lt;&lt;&gt;&gt;&quot;&quot;&#39;&#39;"
    );
    assert_eq!(render(Entities), "&amp;amp; &amp;#39;");
    assert_eq!(render(Leading), "&lt;🦆");
    assert_eq!(render(Trailing), "🦆&gt;");
}

#[test]
fn literal_escapes_html() {
    const INPUT: &str = "prefix <&>\"' café 🦆 suffix";

    assert_eq!(render(crate::literal!("")), "");
    assert_eq!(render(crate::literal!("café 🦆")), "café 🦆");
    assert_eq!(
        render(crate::literal!(INPUT)),
        "prefix &lt;&amp;&gt;&quot;&#39; café 🦆 suffix"
    );
    assert_eq!(
        render(crate::literal!(concat!("&&<<>>", "\"\"''"))),
        "&amp;&amp;&lt;&lt;&gt;&gt;&quot;&quot;&#39;&#39;"
    );
    assert_eq!(
        render(crate::literal!("&amp; &#39;")),
        "&amp;amp; &amp;#39;"
    );
    assert_eq!(render(crate::literal!("<🦆")), "&lt;🦆");
    assert_eq!(render(crate::literal!("🦆>")), "🦆&gt;");
}

#[test]
fn raw_literals_preserve_html() {
    const INPUT: &str = "<em title=\"'&\">café 🦆</em>&amp;";

    crate::define_literal! { struct Empty(#[raw] ""); }
    crate::define_literal! { struct Markup(#[raw] INPUT); }

    assert_eq!(render(Empty), "");
    assert_eq!(render(Markup), INPUT);
    assert_eq!(
        render(crate::literal!(
            #[raw]
            ""
        )),
        ""
    );
    assert_eq!(
        render(crate::literal!(
            #[raw]
            INPUT
        )),
        INPUT
    );
}

#[test]
fn literals_have_static_layouts() {
    crate::define_literal! { struct Escaped("<&🦆"); }
    crate::define_literal! { struct Markup(#[raw] "<hr>"); }

    fn check<T: Html>(fragment: T, expected: &str) {
        match T::Layout::EXTENTS {
            Extents::Static(text) => assert_eq!(text.to_string(), expected),
            _ => panic!("expected a static literal"),
        }

        assert_eq!(render(fragment), expected);
    }

    check(Escaped, "&lt;&amp;🦆");
    check(Markup, "<hr>");
    check(crate::literal!("<&🦆"), "&lt;&amp;🦆");
    check(
        crate::literal!(
            #[raw]
            "<hr>"
        ),
        "<hr>",
    );
    check(
        Join(Escaped, Markup, crate::literal!("&tail"), ()),
        "&lt;&amp;🦆<hr>&amp;tail",
    );
}

#[test]
fn literal_and_join_helpers() {
    crate::define_literal! {
        #[derive(Clone, Copy)]
        #[derive(Debug, PartialEq, Eq)]
        struct Literal(#[raw] "<strong>🦆</strong>");
    }

    fn assert_copy<T: Clone + Copy>(_: T) {}
    assert_copy(Literal);
    assert_eq!(Literal, Literal);
    assert_eq!(render(Literal), "<strong>🦆</strong>");
    assert_eq!(
        render(Join(Literal, "<&", (), Some(Literal))),
        "<strong>🦆</strong>&lt;&amp;<strong>🦆</strong>"
    );
    assert_eq!(render(Join((), None::<&str>, (), ())), "");
    assert_eq!(render(Join("a", "b", "c", "d")), "abcd");
    assert_eq!(
        render(Join(
            Join(Literal, (), Literal, ()),
            Raw("<hr>"),
            (),
            Literal
        )),
        "<strong>🦆</strong><strong>🦆</strong><hr><strong>🦆</strong>"
    );
}

struct Framed<'a>(&'a str);
struct FrameLayout;

impl Layout for FrameLayout {
    const EXTENTS: Extents<'static> = Extents::Dynamic {
        prefix: Text::new("<b>"),
        suffix: Text::new("</b>"),
    };
}

impl Html for Framed<'_> {
    type Layout = FrameLayout;

    fn write_dynamic(self, output: &mut String) {
        self.0.write(output);
    }
}

#[test]
fn dynamic_prefixes_and_suffixes_are_written_once() {
    crate::define_literal! { struct Separator(#[raw] "<hr>"); }

    assert_eq!(render(Framed("<&")), "<b>&lt;&amp;</b>");
    assert_eq!(render(Some(Framed("<&"))), "<b>&lt;&amp;</b>");
    assert_eq!(
        render(Join(Framed("a"), Separator, Framed("b"), Separator)),
        "<b>a</b><hr><b>b</b><hr>"
    );
    assert_eq!(
        render(Join(Separator, Framed("a"), Separator, Framed("b"))),
        "<hr><b>a</b><hr><b>b</b>"
    );
}

struct Literal<const N: usize>;

impl<const N: usize> Literal<N> {
    const BYTES: [u8; N] = [b'x'; N];
}

impl<const N: usize> Layout for Literal<N> {
    const EXTENTS: Extents<'static> = match core::str::from_utf8(&Self::BYTES) {
        Ok(text) => Extents::Static(Text::new(text)),
        Err(_) => panic!("the literal must be valid UTF-8"),
    };
}

impl<const N: usize> Html for Literal<N> {
    type Layout = Self;
}

fn check_bucket<const N: usize>() {
    let expected = "x".repeat(N);
    assert_eq!(render(Literal::<N>), expected);
    assert_eq!(
        render(Join(Literal::<N>, Raw("🦆"), Literal::<N>, Raw("!"))),
        format!("{expected}🦆{expected}!")
    );
    assert_eq!(render(Some(Literal::<N>)), expected);
}

#[test]
fn flattening_bucket_boundaries() {
    check_bucket::<0>();
    check_bucket::<1>();
    check_bucket::<2>();
    check_bucket::<3>();
    check_bucket::<4>();
    check_bucket::<7>();
    check_bucket::<8>();
    check_bucket::<9>();
    check_bucket::<15>();
    check_bucket::<16>();
    check_bucket::<17>();
    check_bucket::<31>();
    check_bucket::<32>();
    check_bucket::<33>();
    check_bucket::<63>();
    check_bucket::<64>();
    check_bucket::<65>();
    check_bucket::<127>();
    check_bucket::<128>();
    check_bucket::<129>();
    check_bucket::<255>();
    check_bucket::<256>();
    check_bucket::<257>();
    check_bucket::<511>();
    check_bucket::<512>();
    check_bucket::<513>();
    check_bucket::<1023>();
    check_bucket::<1024>();
    check_bucket::<1025>();
    check_bucket::<4095>();
    check_bucket::<4096>();
    check_bucket::<4097>();
}

#[test]
fn empty_and_effectful_plans() {
    let plan = Plan::new([]);
    let Extents::Static(text) = plan.extents() else {
        panic!("an empty plan must be static");
    };
    assert!(text.is_empty());
    assert!(plan.islands().is_empty());

    let plan = Plan::new([
        Extents::Static(Text::new("a")),
        Extents::StaticWithEffects(Text::new("b")),
        Extents::Static(Text::new("c")),
    ]);
    let Extents::StaticWithEffects(text) = plan.extents() else {
        panic!("static effects must be preserved");
    };
    assert_eq!(text.to_string(), "abc");
    assert!(plan.islands().iter().all(Text::is_empty));
}

#[test]
fn fixed_buffer_uses_byte_capacity() {
    let mut buffer = Buffer::<7>::new();
    buffer.push('🦆');
    buffer.push_str("é!");
    assert_eq!(buffer.as_str(), "🦆é!");
    assert_eq!(buffer.as_bytes(), "🦆é!".as_bytes());
    assert_eq!(buffer.as_ptr(), buffer.as_bytes().as_ptr());

    let mut empty = Buffer::<0>::new();
    empty.push_str("");
    assert_eq!(empty.as_str(), "");
}

#[test]
#[should_panic]
fn fixed_buffer_rejects_overflow() {
    Buffer::<3>::new().push('🦆');
}

#[test]
fn plan_matches_uncollapsed_rendering() {
    const N: usize = 6;

    for mut combination in 0..4usize.pow(N as u32) {
        let extents: [_; N] = core::array::from_fn(|_| {
            let kind = combination % 4;
            combination /= 4;

            match kind {
                0 => Extents::Static(Text::new("s🦆")),
                1 => Extents::StaticWithEffects(Text::new("e")),
                2 => Extents::Dynamic {
                    prefix: Text::new("<"),
                    suffix: Text::new(">"),
                },
                _ => Extents::Dynamic {
                    prefix: Text::new(""),
                    suffix: Text::new(""),
                },
            }
        });
        let mut expected = String::new();
        for (i, extent) in extents.iter().enumerate() {
            match extent {
                Extents::Static(text) | Extents::StaticWithEffects(text) => {
                    text.copy_to_string(&mut expected)
                }
                Extents::Dynamic { prefix, suffix } => {
                    prefix.copy_to_string(&mut expected);
                    expected.push_str(&i.to_string());
                    suffix.copy_to_string(&mut expected);
                }
            }
        }
        let plan = Plan::new(extents);
        let mut actual = String::new();
        match plan.extents() {
            Extents::Static(text) | Extents::StaticWithEffects(text) => {
                text.copy_to_string(&mut actual)
            }
            Extents::Dynamic { prefix, suffix } => {
                prefix.copy_to_string(&mut actual);
                let islands = plan.islands();
                for (i, extent) in extents.iter().enumerate() {
                    if matches!(extent, Extents::Dynamic { .. }) {
                        islands[i].copy_to_string(&mut actual);
                        actual.push_str(&i.to_string());
                    }
                }
                suffix.copy_to_string(&mut actual);
            }
        }
        assert_eq!(actual, expected);
    }
}

#[test]
fn text_and_buffer() {
    const A: Text<'static> = Text::new("a🦆");
    const B: Text<'static> = Text::new("<&");
    const JOIN: Text<'static> = Text::concat(&A, &B);
    const SLICE: Text<'static> = Text::concat_slice(&[A, Text::new(""), B]);
    assert_eq!(JOIN.to_string(), "a🦆<&");
    assert_eq!(SLICE.to_string(), "a🦆<&");
    let mut buf = Buffer::<16>::new();
    JOIN.copy_to_buffer(&mut buf);
    buf.push('é');
    assert_eq!(buf.as_str(), "a🦆<&é");
}

#[cfg(feature = "macros")]
mod templates {
    use super::*;
    use crate::{Attributes, Attrs, Child, Component, Context, Props, asx};
    use core::cell::Cell;

    fn assert_static<H: Html>(_: &H) {
        assert!(matches!(
            H::Layout::EXTENTS,
            Extents::Static(_) | Extents::StaticWithEffects(_)
        ));
    }

    #[test]
    fn primitives_and_escaping() {
        assert_eq!(render(asx! {}), "");
        let dynamic = String::from("<&>\"'🦆");
        assert_eq!(
            render(asx! { "<&>\"'🦆" @(dynamic) @('&') @(true) @(false) }),
            "&lt;&amp;&gt;&quot;&#39;🦆&lt;&amp;&gt;&quot;&#39;🦆&amp;truefalse"
        );
        assert_eq!(
            render(asx! { @(Raw("<b>raw</b>")) @(42i128) @(3.5f64) }),
            "<b>raw</b>423.5"
        );
        assert_eq!(render(Some(Some(7u8))), "7");
        assert_eq!(render(Some(None::<u8>)), "");
    }

    #[test]
    fn direct_attributes() {
        assert_eq!(
            render(
                asx! { div[class: false, style: true, hidden: true, disabled: false, empty: (), title: "<&\"'"]; }
            ),
            "<div class=\"false\" style=\"true\" hidden=\"hidden\" title=\"&lt;&amp;&quot;&#39;\">"
        );
        for truth in [false, true] {
            let name = if truth { " hidden=\"hidden\"" } else { "" };
            assert_eq!(
                render(asx! { div[class: truth, style: truth, hidden: truth]; }),
                format!("<div class=\"{truth}\" style=\"{truth}\"{name}>")
            );
            assert_eq!(
                render(asx! { input[disabled: Some(truth)]; }),
                format!(
                    "<input{}>",
                    if truth { " disabled=\"disabled\"" } else { "" }
                )
            );
        }
        assert_eq!(
            render(asx! { div[class: None::<&str>, style: Some(()), title: Some(None::<&str>)]; }),
            "<div>"
        );
        assert_eq!(
            render(asx! { div[class: Some(""), title: Some("")]; }),
            "<div class=\"\" title=\"\">"
        );
    }

    #[test]
    fn attribute_spreads() {
        let attrs = crate::__private::Attrs {
            class: "b",
            style: "b:2",
            other: (),
        };
        assert_eq!(
            render(asx! { div[class: "a", style: "a:1", ..attrs]; }),
            "<div class=\"a b\" style=\"a:1;b:2\">"
        );
        for left in [None, Some("a")] {
            for right in [None, Some("b")] {
                let attrs = crate::__private::Attrs {
                    class: right,
                    style: right,
                    other: (),
                };
                let expected = match (left, right) {
                    (None, None) => String::from("<div>"),
                    (Some(a), None) | (None, Some(a)) => {
                        format!("<div class=\"{a}\" style=\"{a}\">")
                    }
                    (Some(a), Some(b)) => format!("<div class=\"{a} {b}\" style=\"{a};{b}\">"),
                };
                assert_eq!(
                    render(asx! { div[class: left, style: left, ..attrs]; }),
                    expected
                );
            }
        }
        let attrs = ();
        assert_eq!(
            render(asx! { div[class: (), style: (), ..attrs]; }),
            "<div>"
        );
        let attrs = crate::__private::Attrs {
            class: false,
            style: true,
            other: crate::__private::Attr(Raw("id"), "&"),
        };
        assert_eq!(
            render(asx! { div[..attrs]; }),
            "<div class=\"false\" style=\"true\" id=\"&amp;\">"
        );
    }

    fn heading() -> impl Html {
        asx! { h1 { "Heading" } }
    }

    #[derive(Default)]
    struct Settings<T = &'static str> {
        title: T,
        count: usize,
    }

    fn props<T: Html + Default>(Props(props): Props<Settings<T>>) -> impl Html {
        asx! { @(props.title) @(props.count) }
    }

    fn panel(Attrs(attrs): Attrs<impl Attributes>, Child(child): Child<impl Html>) -> impl Html {
        asx! { section[..attrs] { @(child) } }
    }

    fn child_only(Child(child): Child<impl Html>) -> impl Html {
        child
    }

    fn attrs_only(Attrs(attrs): Attrs<impl Attributes>) -> impl Html {
        asx! { input[..attrs]; }
    }

    fn __props() -> impl Html {
        asx! { "helper" }
    }

    #[test]
    fn components() {
        let page = asx! { div { @heading; @panel[class: "card"] { @heading; "body" } } };
        let static_page = asx! { div { @heading; @child_only { @heading; } } };
        assert_static(&static_page);
        assert_eq!(
            render(static_page),
            "<div><h1>Heading</h1><h1>Heading</h1></div>"
        );
        assert_eq!(
            render(page),
            "<div><h1>Heading</h1><section class=\"card\"><h1>Heading</h1>body</section></div>"
        );
        assert_eq!(render(asx! { @props[.title: 42u8, .count: 3]; }), "423");
        assert_eq!(
            render(asx! { @props::<&'static str>[.title: "text"]; }),
            "text0"
        );
        assert_eq!(
            render(asx! { @child_only { "child" } @child_only; }),
            "child"
        );
        assert_eq!(
            render(asx! { @attrs_only[disabled: true]; @attrs_only; }),
            "<input disabled=\"disabled\"><input>"
        );
        assert_eq!(render(asx! { @__props; }), "helper");
        let owned = String::from("owned");
        let closure = move || owned;
        assert_eq!(render(asx! { @closure; }), "owned");
    }

    struct Manual;

    impl Component<()> for Manual {
        type Props = Settings;
        type Attrs = ();
        type Child = ();

        fn html(self, cx: Context<Self, ()>) -> impl Html {
            cx.props.title
        }
    }

    #[test]
    fn manual_and_borrowed_components() {
        assert_eq!(render(asx! { @Manual[.title: "manual"]; }), "manual");
        let owned = String::from("borrowed");
        let borrowed = owned.as_str();
        assert_eq!(render(asx! { @props[.title: borrowed]; }), "borrowed0");
    }

    #[test]
    fn conditionals() {
        for a in [false, true] {
            for b in [false, true] {
                let html = asx! { "pre" @if a { "A" } else if b { "B" } else { "C" } "post" };
                assert_eq!(
                    render(html),
                    format!(
                        "pre{}post",
                        if a {
                            "A"
                        } else if b {
                            "B"
                        } else {
                            "C"
                        }
                    )
                );
                assert_eq!(
                    render(asx! { "x" @if a { "A" } "y" @if b { "B" } "z" }),
                    format!(
                        "x{}y{}z",
                        if a { "A" } else { "" },
                        if b { "B" } else { "" }
                    )
                );
            }
        }
    }

    #[test]
    #[allow(unreachable_code)]
    fn loops_and_match() {
        for count in 0..4 {
            assert_eq!(
                render(asx! { "pre" @for i in 0..count { "<" @(i) ">" } "post" }),
                format!(
                    "pre{}post",
                    (0..count)
                        .map(|i| format!("&lt;{i}&gt;"))
                        .collect::<String>()
                )
            );
            assert_eq!(
                render(asx! { @let mut i = 0; @while i < count { "w" @(i) @{i += 1;} } }),
                (0..count).map(|i| format!("w{i}")).collect::<String>()
            );
        }
        assert_eq!(
            render(asx! { @let mut i = 0; @loop { @{i += 1;} @if i == 3 { @{break;} } @(i) } }),
            "12"
        );
        for n in 0..4 {
            assert_eq!(
                render(
                    asx! { "p" @match n { 0 => { "a" } 1 | 2 if n < 2 => { "b" } _ => { "c" } } "s" }
                ),
                format!(
                    "p{}s",
                    match n {
                        0 => "a",
                        1 => "b",
                        _ => "c",
                    }
                )
            );
        }
        let mut iter = [1u8, 2, 3].into_iter();
        assert_eq!(
            render(asx! { @while let Some(value) = iter.next() { @(value) } }),
            "123"
        );
        assert_eq!(
            render(asx! { @for i in 0..4 { @if i == 1 { @{continue;} } @(i) } }),
            "023"
        );
    }

    struct Effect<'a>(&'a Cell<usize>);
    struct EffectLayout;

    impl Layout for EffectLayout {
        const EXTENTS: Extents<'static> = Extents::StaticWithEffects(Text::new("E"));
    }

    impl Html for Effect<'_> {
        type Layout = EffectLayout;

        fn write_dynamic(self, _: &mut String) {
            self.0.set(self.0.get() + 1);
        }
    }

    #[test]
    #[allow(unreachable_code)]
    fn effects() {
        let count = Cell::new(0);
        let borrowed = &count;
        let html = asx! { "start" @(Effect(borrowed)) "end" };
        assert_static(&html);
        assert_eq!(render(html), "startEend");
        assert_eq!(count.get(), 1);
        assert_eq!(
            render(Join(Effect(&count), Raw("D"), (), Effect(&count))),
            "EDE"
        );
        assert_eq!(count.get(), 3);
        assert_eq!(render(Some(Effect(&count))), "E");
        assert_eq!(count.get(), 4);
        assert_eq!(
            render(asx! { div[class: Effect(borrowed), title: Effect(borrowed)]; }),
            "<div class=\"E\" title=\"E\">"
        );
        assert_eq!(count.get(), 6);
        let html = asx! { @{borrowed.set(borrowed.get()+1);} "static" };
        assert_static(&html);
        assert_eq!(render(html), "static");
        assert_eq!(count.get(), 7);
        let html = asx! { @{borrowed.set(borrowed.get()+1);} @{return;} @{borrowed.set(999);} };
        assert_eq!(render(html), "");
        assert_eq!(count.get(), 8);
    }

    #[test]
    fn let_chains_and_patterns() {
        assert_eq!(
            render(asx! { @if let Some(n) = Some(2) && n > 1 { @(n) } else { "bad" } }),
            "2"
        );
        assert_eq!(
            render(asx! { @for (i,n) in [3,4].into_iter().enumerate() { @(i) @(n) } }),
            "0314"
        );
        assert_eq!(
            render(asx! { @match Some(3) { Some(n) if n > 2 => { @(n) } _ => { "bad" } } }),
            "3"
        );
    }

    #[test]
    #[allow(unused_braces)]
    fn statement_and_expression_blocks() {
        macro_rules! html {
            () => {
                "macro"
            };
        }
        let name = "outer";
        let html = asx! {
            @{}
            @{let name = "inner"; let _ = name;}
            @{fn helper() {} helper();}
            @{"tail"}
            @{html!()}
            @{html!{}}
            @{html!();}
            @{html!{};}
            @(name)
        };
        assert_eq!(render(html), "tailmacromacroouter");
    }

    #[test]
    fn direct_declarations() {
        let html = asx! {
            @use core::option::Option as Maybe;
            @const PREFIX: &str = "prefix";
            @static SUFFIX: &str = "suffix";
            @let value = Maybe::Some("value");
            @(PREFIX) @(value) @(SUFFIX)
        };
        assert_eq!(render(html), "prefixvaluesuffix");
    }

    #[test]
    fn empty_elements_and_quoted_names() {
        assert_eq!(
            render(asx! { div {} br; input[]; span[] {} }),
            "<div></div><br><input><span></span>"
        );
        assert_eq!(
            render(asx! {
                "custom-element"["data-value": "<&", "aria-label": "hello", r#type: "button"] {
                    "svg:path";
                }
            }),
            "<custom-element data-value=\"&lt;&amp;\" aria-label=\"hello\" type=\"button\"><svg:path></custom-element>"
        );
    }

    #[test]
    fn whitespace_and_unicode_are_preserved() {
        let value = "東京 🦆\n\t<&";
        assert_eq!(
            render(asx! {
                p { "  hello\n" "\t" @(value) "  " }
            }),
            "<p>  hello\n\t東京 🦆\n\t&lt;&amp;  </p>"
        );
    }

    #[test]
    fn adjacent_static_and_dynamic_fragments() {
        let left = String::from("<left>");
        let right = String::from("&right");
        assert_eq!(
            render(asx! {
            "a" @(left) "b" @(()) "c" @(None::<&str>) "d"
                @(right) "e" @(Some("!")) "f"
            }),
            "a&lt;left&gt;bcd&amp;righte!f"
        );
        assert_eq!(
            render(asx! {
                @(asx! { b { "nested" } })
                @(asx! { @if true { i { "conditional" } } })
            }),
            "<b>nested</b><i>conditional</i>"
        );
        assert_eq!(
            render(asx! {
                "before" @(Framed("<&")) "between" @(Framed("🦆")) "after"
            }),
            "before<b>&lt;&amp;</b>between<b>🦆</b>after"
        );
    }

    #[test]
    fn optional_attributes_and_boolean_presence() {
        for value in [None, Some(None), Some(Some(false)), Some(Some(true))] {
            let expected = if value == Some(Some(true)) {
                "<input checked=\"checked\">"
            } else {
                "<input>"
            };
            assert_eq!(render(asx! { input[checked: value]; }), expected);
        }
        assert_eq!(
            render(asx! {
                div[class: Some(false), style: Some(true), title: "", "data-count": 0u8];
            }),
            "<div class=\"false\" style=\"true\" title=\"\" data-count=\"0\">"
        );
        assert_eq!(
            render(asx! {
                div[class: Some(None::<&str>), style: Some(()), title: Some(())];
            }),
            "<div>"
        );
    }

    #[test]
    fn class_and_style_merge_present_empty_values() {
        for (left, right, class, style) in [
            (Some(""), Some(""), " ", ";"),
            (Some(""), Some("b"), " b", ";b"),
            (Some("a"), Some(""), "a ", "a;"),
        ] {
            let attrs = crate::__private::Attrs {
                class: right,
                style: right,
                other: (),
            };
            assert_eq!(
                render(asx! { div[class: left, style: left, ..attrs]; }),
                format!("<div class=\"{class}\" style=\"{style}\">")
            );
        }
        let attrs = crate::__private::Attrs {
            class: false,
            style: true,
            other: (),
        };
        assert_eq!(
            render(asx! { div[class: true, style: false, ..attrs]; }),
            "<div class=\"true false\" style=\"false;true\">"
        );
    }

    #[test]
    fn attributes_project_through_multiple_components() {
        fn outer(
            Attrs(attrs): Attrs<impl Attributes>,
            Child(child): Child<impl Html>,
        ) -> impl Html {
            asx! { @panel[class: "middle", style: "color:red", ..attrs] { @(child) } }
        }

        assert_eq!(
            render(asx! {
                @outer[class: "outer", style: "display:block", id: "<&", hidden: true] {
                    strong { "child" }
                }
            }),
            "<section class=\"middle outer\" style=\"color:red;display:block\" id=\"&lt;&amp;\" hidden=\"hidden\"><strong>child</strong></section>"
        );
        assert_eq!(
            render(asx! { @outer; }),
            "<section class=\"middle\" style=\"color:red\"></section>"
        );
    }

    #[test]
    fn component_with_props_attributes_and_dynamic_children() {
        fn card(
            Props(props): Props<Settings<String>>,
            Attrs(attrs): Attrs<impl Attributes>,
            Child(child): Child<impl Html>,
        ) -> impl Html {
            asx! {
                article[class: "card", ..attrs] {
                    h2 { @(props.title) }
                    @(child)
                    footer { @(props.count) " items" }
                }
            }
        }

        let title = String::from("Saved <&>");
        assert_eq!(
            render(asx! {
                @card[.title: title, .count: 3, class: "selected", id: "saved"] {
                    ul {
                        @for i in 0..3 { li { @(i) } }
                    }
                }
            }),
            "<article class=\"card selected\" id=\"saved\"><h2>Saved &lt;&amp;&gt;</h2><ul><li>0</li><li>1</li><li>2</li></ul><footer>3 items</footer></article>"
        );
    }

    #[test]
    fn omitted_attribute_values_still_evaluate_once() {
        let count = Cell::new(0);
        let borrowed = &count;
        let html = asx! {
            input[
                class: { borrowed.set(borrowed.get() + 1); () },
                style: { borrowed.set(borrowed.get() + 1); None::<&str> },
                title: { borrowed.set(borrowed.get() + 1); () },
                disabled: { borrowed.set(borrowed.get() + 1); false },
                required: { borrowed.set(borrowed.get() + 1); true },
                value: { borrowed.set(borrowed.get() + 1); "<&" },
            ];
        };

        assert_eq!(count.get(), 0);
        assert_eq!(
            render(html),
            "<input required=\"required\" value=\"&lt;&amp;\">"
        );
        assert_eq!(count.get(), 6);
    }

    #[test]
    fn component_defaults_and_property_assignment_order() {
        struct Defaults {
            title: &'static str,
            count: usize,
        }

        impl Default for Defaults {
            fn default() -> Self {
                Self {
                    title: "default",
                    count: 7,
                }
            }
        }

        fn component(Props(props): Props<Defaults>) -> impl Html {
            asx! { @(props.title) ":" @(props.count) }
        }

        assert_eq!(render(asx! { @component; }), "default:7");
        assert_eq!(render(asx! { @component[.title: "set"]; }), "set:7");

        let count = Cell::new(0);
        let borrowed = &count;
        assert_eq!(
            render(asx! {
                @component[
                    .count: { borrowed.set(borrowed.get() + 1); borrowed.get() },
                    .count: { borrowed.set(borrowed.get() + 1); borrowed.get() },
                ];
            }),
            "default:2"
        );
        assert_eq!(count.get(), 2);
    }

    #[test]
    fn component_receivers_in_every_order() {
        fn call<C: Component<K>, K>(
            component: C,
            props: C::Props,
            attrs: C::Attrs,
            child: C::Child,
        ) -> String {
            render(component.html(Context {
                props,
                attrs,
                child,
            }))
        }

        assert_eq!(call(|| 0u8, (), (), ()), "0");
        assert_eq!(call(|Props(p): Props<u8>| p, 1, (), ()), "1");
        assert_eq!(call(|Attrs(()): Attrs<()>| 0u8, (), (), ()), "0");
        assert_eq!(call(|Child(c): Child<u8>| c, (), (), 2), "2");

        assert_eq!(
            call(|Props(p): Props<u8>, Attrs(()): Attrs<()>| p, 1, (), ()),
            "1"
        );
        assert_eq!(
            call(|Attrs(()): Attrs<()>, Props(p): Props<u8>| p, 1, (), ()),
            "1"
        );
        assert_eq!(
            call(
                |Props(p): Props<u8>, Child(c): Child<u8>| p * 10 + c,
                1,
                (),
                2
            ),
            "12"
        );
        assert_eq!(
            call(
                |Child(c): Child<u8>, Props(p): Props<u8>| p * 10 + c,
                1,
                (),
                2
            ),
            "12"
        );
        assert_eq!(
            call(|Attrs(()): Attrs<()>, Child(c): Child<u8>| c, (), (), 2),
            "2"
        );
        assert_eq!(
            call(|Child(c): Child<u8>, Attrs(()): Attrs<()>| c, (), (), 2),
            "2"
        );

        assert_eq!(
            call(
                |Props(p): Props<u8>, Attrs(()): Attrs<()>, Child(c): Child<u8>| p * 10 + c,
                1,
                (),
                2
            ),
            "12"
        );
        assert_eq!(
            call(
                |Props(p): Props<u8>, Child(c): Child<u8>, Attrs(()): Attrs<()>| p * 10 + c,
                1,
                (),
                2
            ),
            "12"
        );
        assert_eq!(
            call(
                |Attrs(()): Attrs<()>, Props(p): Props<u8>, Child(c): Child<u8>| p * 10 + c,
                1,
                (),
                2
            ),
            "12"
        );
        assert_eq!(
            call(
                |Attrs(()): Attrs<()>, Child(c): Child<u8>, Props(p): Props<u8>| p * 10 + c,
                1,
                (),
                2
            ),
            "12"
        );
        assert_eq!(
            call(
                |Child(c): Child<u8>, Props(p): Props<u8>, Attrs(()): Attrs<()>| p * 10 + c,
                1,
                (),
                2
            ),
            "12"
        );
        assert_eq!(
            call(
                |Child(c): Child<u8>, Attrs(()): Attrs<()>, Props(p): Props<u8>| p * 10 + c,
                1,
                (),
                2
            ),
            "12"
        );
    }

    #[test]
    fn nested_conditionals_and_loops() {
        for count in 0..5 {
            let html = asx! {
                ul {
                    @for i in 0..count {
                        li {
                            @if i % 2 == 0 { b { @(i) } } else { i { @(i) } }
                            @for j in 0..i { span { @(j) } }
                            @match i {
                                0 => { "first" }
                                1 | 2 => { "middle" }
                                _ => { "last" }
                            }
                        }
                    }
                }
            };
            let mut expected = String::from("<ul>");
            for i in 0..count {
                expected.push_str(&if i % 2 == 0 {
                    format!("<li><b>{i}</b>")
                } else {
                    format!("<li><i>{i}</i>")
                });
                for j in 0..i {
                    expected.push_str(&format!("<span>{j}</span>"));
                }
                expected.push_str(match i {
                    0 => "first",
                    1 | 2 => "middle",
                    _ => "last",
                });
                expected.push_str("</li>");
            }
            expected.push_str("</ul>");
            assert_eq!(render(html), expected);
        }
    }

    #[test]
    fn branch_local_values_and_empty_branches() {
        for value in [None, Some("<&")] {
            assert_eq!(
                render(asx! {
                    "before"
                    @if let Some(value) = value {
                        @let owned = String::from(value);
                        b { @(owned) }
                    } else {}
                    "after"
                }),
                if value.is_some() {
                    "before<b>&lt;&amp;</b>after"
                } else {
                    "beforeafter"
                }
            );
        }
        assert_eq!(
            render(asx! {
                "a" @if false { "unused" } "b"
                @for _ in 0..0 { "unused" }
                @while false { "unused" }
                @match None::<u8> { Some(_) => { "unused" } None => {} }
                "c"
            }),
            "abc"
        );
    }

    #[test]
    fn effects_are_lazy_and_follow_control_flow() {
        use alloc::vec;
        use core::cell::RefCell;

        let events = RefCell::new(alloc::vec::Vec::new());
        let borrowed = &events;
        let component = || {
            borrowed.borrow_mut().push(3);
            asx! { "component" }
        };
        let html = asx! {
            @{borrowed.borrow_mut().push(1);}
            @({borrowed.borrow_mut().push(2); "value"})
            @component;
            @if false { @{borrowed.borrow_mut().push(99);} }
            @for i in 4..7 { @{borrowed.borrow_mut().push(i);} }
            @{borrowed.borrow_mut().push(7);}
        };
        assert!(events.borrow().is_empty());
        assert_eq!(render(html), "valuecomponent");
        assert_eq!(*events.borrow(), vec![1, 2, 3, 4, 5, 6, 7]);
    }

    #[test]
    #[allow(unreachable_code)]
    fn early_return_and_loop_exits_skip_later_dynamic_work() {
        let count = Cell::new(0);
        let borrowed = &count;
        let html = asx! {
            @for i in 0..6 {
                @if i == 1 { @{continue;} }
                @if i == 4 { @{break;} }
                @(i)
            }
            @{borrowed.set(1);}
            @{return;}
            @({borrowed.set(2); 99u8})
        };
        assert_eq!(render(html), "023");
        assert_eq!(count.get(), 1);
    }

    #[test]
    fn borrowed_and_owned_values_in_control_flow() {
        let values = [String::from("<one>"), String::from("two & three")];
        let borrowed = &values;
        assert_eq!(
            render(asx! {
                @for value in borrowed { p { @(value.as_str()) } }
            }),
            "<p>&lt;one&gt;</p><p>two &amp; three</p>"
        );
        assert_eq!(values[0], "<one>");
        assert_eq!(
            render(asx! {
                @for value in values { p { @(value) } }
            }),
            "<p>&lt;one&gt;</p><p>two &amp; three</p>"
        );
    }

    fn static_card() -> impl Html {
        asx! {
            article[class: "card"] {
                header { h2 { "A static card" } p[class: "subtitle"] { "Read & explore" } }
                p { "This card contains entirely static markup, including Unicode: café 🦆." }
                ul { li { "First item" } li { "Second item" } li { "Third item" } }
                footer { a[href: "/read?from=card&lang=en"] { "Read more" } }
            }
        }
    }

    #[test]
    fn large_static_document_collapses_across_functions() {
        let html = asx! {
            "!DOCTYPE html";
            html[lang: "en"] {
                head {
                    meta[charset: "UTF-8"];
                    meta[name: "viewport", content: "width=device-width, initial-scale=1"];
                    title { "Static & complete" }
                    link[rel: "stylesheet", href: "/site.css"];
                }
                body {
                    header { h1 { "Static document" } nav { a[href: "/"] { "Home" } a[href: "/about"] { "About" } } }
                    main {
                        section[class: "cards"] {
                            @static_card; @static_card; @static_card; @static_card;
                            @static_card; @static_card; @static_card; @static_card;
                            @static_card; @static_card; @static_card; @static_card;
                            @static_card; @static_card; @static_card; @static_card;
                            @(static_card()) @(static_card()) @(static_card()) @(static_card())
                            @(static_card()) @(static_card()) @(static_card()) @(static_card())
                            @(static_card()) @(static_card()) @(static_card()) @(static_card())
                            @(static_card()) @(static_card()) @(static_card()) @(static_card())
                        }
                    }
                    footer { p { "Copyright © Avosetta" } }
                }
            }
        };
        let card = concat!(
            "<article class=\"card\"><header><h2>A static card</h2>",
            "<p class=\"subtitle\">Read &amp; explore</p></header>",
            "<p>This card contains entirely static markup, including Unicode: café 🦆.</p>",
            "<ul><li>First item</li><li>Second item</li><li>Third item</li></ul>",
            "<footer><a href=\"/read?from=card&amp;lang=en\">Read more</a></footer></article>",
        );
        let expected = format!(
            "{}{}{}",
            concat!(
                "<!DOCTYPE html><html lang=\"en\"><head><meta charset=\"UTF-8\">",
                "<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">",
                "<title>Static &amp; complete</title><link rel=\"stylesheet\" href=\"/site.css\"></head>",
                "<body><header><h1>Static document</h1><nav><a href=\"/\">Home</a>",
                "<a href=\"/about\">About</a></nav></header><main><section class=\"cards\">",
            ),
            card.repeat(32),
            "</section></main><footer><p>Copyright © Avosetta</p></footer></body></html>",
        );

        assert_static(&html);
        assert!(expected.len() > 10_000);
        assert_eq!(render(html), expected);
    }

    #[test]
    fn deeply_nested_static_elements() {
        let html = asx! {
            div { div { div { div { div { div { div { div {
                div { div { div { div { div { div { div { div {
                    "deep <&> 🦆"
                } } } } } } } }
            } } } } } } } }
        };
        assert_static(&html);
        assert_eq!(
            render(html),
            format!(
                "{}deep &lt;&amp;&gt; 🦆{}",
                "<div>".repeat(16),
                "</div>".repeat(16)
            )
        );
    }

    #[test]
    fn large_dynamic_table() {
        let html = asx! {
            table[class: "results"] {
                thead { tr { th { "ID" } th { "Name" } th { "Score" } } }
                tbody {
                    @for id in 0..128u16 {
                        @let name = format!("Row {id} <&>");
                        @let score = if id % 3 == 0 { None } else { Some(id * 2) };
                        tr[class: if id % 2 == 0 { Some("even") } else { None }, "data-id": id] {
                            td { @(id) }
                            td { @(name) }
                            td { @if let Some(score) = score { @(score) } else { "—" } }
                        }
                    }
                }
            }
        };
        let mut expected = String::from(
            "<table class=\"results\"><thead><tr><th>ID</th><th>Name</th><th>Score</th></tr></thead><tbody>",
        );
        for id in 0..128u16 {
            let class = if id % 2 == 0 { " class=\"even\"" } else { "" };
            let score = if id % 3 == 0 {
                String::from("—")
            } else {
                (id * 2).to_string()
            };
            expected.push_str(&format!("<tr{class} data-id=\"{id}\"><td>{id}</td><td>Row {id} &lt;&amp;&gt;</td><td>{score}</td></tr>"));
        }
        expected.push_str("</tbody></table>");
        assert!(expected.len() > 10_000);
        assert_eq!(render(html), expected);
    }

    #[test]
    fn form_with_dynamic_fields_and_flags() {
        for enabled in [false, true] {
            let value = String::from("\"<&'");
            let html = asx! {
                form[action: "/search?a=1&b=2", method: "get"] {
                    label[r#for: "query"] { "Search" }
                    input[id: "query", name: "q", value: value, disabled: !enabled, required: enabled];
                    select[name: "category"] {
                        @for (id, label) in [(0, "All"), (1, "Books & notes"), (2, "Other")] {
                            option[value: id, selected: id == 1] { @(label) }
                        }
                    }
                    button[r#type: "submit", disabled: !enabled] { "Submit" }
                }
            };
            let flags = if enabled {
                " required=\"required\""
            } else {
                " disabled=\"disabled\""
            };
            let disabled = if enabled {
                ""
            } else {
                " disabled=\"disabled\""
            };
            assert_eq!(
                render(html),
                format!(
                    concat!(
                        "<form action=\"/search?a=1&amp;b=2\" method=\"get\"><label for=\"query\">Search</label>",
                        "<input id=\"query\" name=\"q\" value=\"&quot;&lt;&amp;&#39;\"{}>",
                        "<select name=\"category\"><option value=\"0\">All</option>",
                        "<option value=\"1\" selected=\"selected\">Books &amp; notes</option>",
                        "<option value=\"2\">Other</option></select><button type=\"submit\"{}>Submit</button></form>",
                    ),
                    flags, disabled
                )
            );
        }
    }
}
