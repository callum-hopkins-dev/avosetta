#![allow(unused)]

use ::core::marker::PhantomData;

use crate::{
    Html,
    html::{Extents, Join, Layout},
    text::{Buffer, Text},
};

macro_rules! select_html_extents {
    ($ty:ident; $($x:literal),* $(,)?) => {{
        if Self::LEN == 0 {
            <$ty>::EXTENTS
        } else {
            let bucket = usize::BITS - (Self::LEN - 1).leading_zeros();

            match bucket {
                $($x => FlatHtmlBucket::<$ty, { 1usize << $x }>::EXTENTS,)*

                _ => unreachable!(),
            }
        }
    }};
}

pub struct FlatHtml<T>(PhantomData<T>);

impl<T> FlatHtml<T>
where
    T: Layout,
{
    #[cfg(debug_assertions)]
    pub const EXTENTS: Extents<'static> = T::EXTENTS;

    #[cfg(all(target_pointer_width = "16", not(debug_assertions)))]
    pub const EXTENTS: Extents<'static> = select_html_extents!(
        T;
        0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07,
        0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D, 0x0E, 0x0F,
    );

    #[cfg(all(target_pointer_width = "32", not(debug_assertions)))]
    pub const EXTENTS: Extents<'static> = select_html_extents!(
        T;
        0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07,
        0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D, 0x0E, 0x0F,
        0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17,
        0x18, 0x19, 0x1A, 0x1B, 0x1C, 0x1D, 0x1E, 0x1F,
    );

    #[cfg(all(target_pointer_width = "64", not(debug_assertions)))]
    pub const EXTENTS: Extents<'static> = select_html_extents!(
        T;
        0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07,
        0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D, 0x0E, 0x0F,
        0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17,
        0x18, 0x19, 0x1A, 0x1B, 0x1C, 0x1D, 0x1E, 0x1F,
        0x20,
    );

    const LEN: usize = T::EXTENTS.len();
}

struct FlatHtmlBucket<T, const CAP: usize>(PhantomData<T>);

impl<T, const CAP: usize> FlatHtmlBucket<T, CAP>
where
    T: Layout,
{
    const BUFFER: Option<&'static Buffer<CAP>> = {
        if FlatHtml::<T>::LEN > CAP / 2 && FlatHtml::<T>::LEN <= CAP {
            Some(&{
                let mut buf = Buffer::new();

                match T::EXTENTS {
                    Extents::Static(x) | Extents::StaticWithEffects(x) => {
                        x.copy_to_buffer(&mut buf)
                    }

                    Extents::Dynamic { prefix, suffix } => {
                        prefix.copy_to_buffer(&mut buf);
                        suffix.copy_to_buffer(&mut buf);
                    }
                }

                buf
            })
        } else {
            None
        }
    };

    const EXTENTS: Extents<'static> = {
        if FlatHtml::<T>::LEN > CAP / 2 && FlatHtml::<T>::LEN <= CAP {
            let buf = Self::BUFFER.unwrap();

            let s = buf.as_str();

            match T::EXTENTS {
                Extents::Static(_) => Extents::Static(Text::new(s)),

                Extents::StaticWithEffects(_) => Extents::StaticWithEffects(Text::new(s)),

                Extents::Dynamic { prefix, .. } => {
                    let (prefix, suffix) = s.split_at(prefix.len());

                    Extents::Dynamic {
                        prefix: Text::new(prefix),
                        suffix: Text::new(suffix),
                    }
                }
            }
        } else {
            Extents::Static(Text::new(""))
        }
    };
}

macro_rules! select_join_fragments {
    ($ty:ident<$n:ident>; $($x:literal),* $(,)?) => {{
        if Self::LEN == 0 {
            <$ty>::ISLANDS
        } else {
            let bucket = usize::BITS - (Self::LEN - 1).leading_zeros();

            match bucket {
                $($x => FlatJoinBucket::<$ty, $n, { 1usize << $x }>::ISLANDS,)*

                _ => unreachable!(),
            }
        }
    }};
}

/// Static islands for a join, copied into contiguous storage in release builds.
///
/// Debug builds retain the original text references to avoid compile-time
/// flattening work.
pub struct FlatJoin<T, const N: usize>(PhantomData<T>);

impl<T, const N: usize> FlatJoin<T, N>
where
    T: Join<N>,
{
    #[cfg(debug_assertions)]
    /// Static text to write immediately before each dynamic fragment.
    pub const ISLANDS: [Text<'static>; N] = T::ISLANDS;

    #[cfg(all(target_pointer_width = "16", not(debug_assertions)))]
    /// Static text to write immediately before each dynamic fragment.
    pub const ISLANDS: [Text<'static>; N] = select_join_fragments!(
        T<N>;
        0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07,
        0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D, 0x0E, 0x0F,
    );

    #[cfg(all(target_pointer_width = "32", not(debug_assertions)))]
    /// Static text to write immediately before each dynamic fragment.
    pub const ISLANDS: [Text<'static>; N] = select_join_fragments!(
        T<N>;
        0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07,
        0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D, 0x0E, 0x0F,
        0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17,
        0x18, 0x19, 0x1A, 0x1B, 0x1C, 0x1D, 0x1E, 0x1F,
    );

    #[cfg(all(target_pointer_width = "64", not(debug_assertions)))]
    /// Static text to write immediately before each dynamic fragment.
    pub const ISLANDS: [Text<'static>; N] = select_join_fragments!(
        T<N>;
        0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07,
        0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D, 0x0E, 0x0F,
        0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17,
        0x18, 0x19, 0x1A, 0x1B, 0x1C, 0x1D, 0x1E, 0x1F,
        0x20,
    );

    const LEN: usize = {
        let mut x = 0;
        let mut i = 0;

        while i < N {
            x += T::ISLANDS[i].len();
            i += 1;
        }

        x
    };
}

struct FlatJoinBucket<T, const N: usize, const CAP: usize>(PhantomData<T>);

impl<T, const N: usize, const CAP: usize> FlatJoinBucket<T, N, CAP>
where
    T: Join<N>,
{
    const BUFFER: Option<&'static Buffer<CAP>> = {
        if FlatJoin::<T, N>::LEN > CAP / 2 && FlatJoin::<T, N>::LEN <= CAP {
            Some(&{
                let mut buf = Buffer::new();

                let mut i = 0;

                while i < N {
                    T::ISLANDS[i].copy_to_buffer(&mut buf);
                    i += 1;
                }

                buf
            })
        } else {
            None
        }
    };

    const ISLANDS: [Text<'static>; N] = {
        let mut fragments = [Text::new(""); N];

        if FlatJoin::<T, N>::LEN > CAP / 2 && FlatJoin::<T, N>::LEN <= CAP {
            let buf = Self::BUFFER.unwrap();

            let mut s = buf.as_str();
            let mut i = 0;

            while i < N {
                let (x, k) = s.split_at(T::ISLANDS[i].len());

                fragments[i] = Text::new(x);
                s = k;
                i += 1;
            }
        }

        fragments
    };
}

impl<'a> Extents<'a> {
    #[inline(always)]
    const fn len(&self) -> usize {
        match self {
            Extents::Static(x) | Extents::StaticWithEffects(x) => x.len(),
            Extents::Dynamic { prefix, suffix } => prefix.len() + suffix.len(),
        }
    }
}
