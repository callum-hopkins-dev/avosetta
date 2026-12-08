#![allow(unsafe_code)]

use ::core::mem::MaybeUninit;
use core::fmt::Write;

use alloc::string::String;

/// Borrowed UTF-8 text represented as a string or a tree of concatenations.
///
/// Concatenation stores references and a cached byte length without allocating.
/// Copying traverses the complete text in order.
#[derive(Clone, Copy)]
pub struct Text<'a> {
    len: usize,
    ptr: Rope<'a>,
}

impl<'a> ::core::fmt::Debug for Text<'a> {
    #[inline(always)]
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        ::core::fmt::Debug::fmt(&self.ptr, f)
    }
}

impl<'a> ::core::fmt::Display for Text<'a> {
    #[inline(always)]
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        ::core::fmt::Display::fmt(&self.ptr, f)
    }
}

impl<'a> Text<'a> {
    /// Borrows a string without copying its bytes.
    #[inline(always)]
    pub const fn new(s: &'a str) -> Self {
        Self {
            ptr: Rope::Str(s),
            len: s.len(),
        }
    }

    /// Joins two borrowed text values without copying their bytes.
    #[inline(always)]
    pub const fn concat(lhs: &'a Self, rhs: &'a Self) -> Self {
        Self {
            ptr: Rope::Concat { lhs, rhs },
            len: lhs.len() + rhs.len(),
        }
    }

    /// Joins a borrowed slice of text values in order without copying their bytes.
    #[inline(always)]
    pub const fn concat_slice(text: &'a [Self]) -> Self {
        let mut len = 0;
        let mut i = 0;

        while i < text.len() {
            len += text[i].len();
            i += 1;
        }

        Self {
            ptr: Rope::Slice(text),
            len,
        }
    }

    /// Returns the total length in bytes, not characters.
    #[inline(always)]
    pub const fn len(&self) -> usize {
        self.len
    }

    /// Returns whether the total byte length is zero.
    #[inline(always)]
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Appends the complete text to a string, reserving space for its byte length.
    #[inline(always)]
    pub fn copy_to_string(&self, buf: &mut String) {
        if !self.is_empty() {
            buf.reserve(self.len());
            self.ptr.copy_to_string(buf);
        }
    }

    /// Appends the complete text to a fixed-capacity buffer.
    ///
    /// # Panics
    ///
    /// Panics if the buffer does not have enough remaining capacity.
    #[inline(always)]
    pub const fn copy_to_buffer<const N: usize>(&self, buf: &mut Buffer<N>) {
        self.ptr.copy_to_buffer(buf);
    }
}

#[derive(Clone, Copy)]
enum Rope<'a> {
    Slice(&'a [Text<'a>]),

    Str(&'a str),

    Concat {
        lhs: &'a Text<'a>,
        rhs: &'a Text<'a>,
    },
}

impl<'a> ::core::fmt::Debug for Rope<'a> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_char('\"')?;

        match self {
            Self::Slice(text) => {
                for text in *text {
                    ::core::fmt::Debug::fmt(&text.ptr, f)?;
                }
            }

            Self::Str(s) => {
                for ch in s.chars() {
                    if ch == '\'' {
                        f.write_char(ch)?;
                    } else {
                        ::core::fmt::Display::fmt(&ch.escape_debug(), f)?;
                    }
                }
            }

            Self::Concat { lhs, rhs } => {
                ::core::fmt::Debug::fmt(&lhs.ptr, f)?;
                ::core::fmt::Debug::fmt(&rhs.ptr, f)?;
            }
        }

        f.write_char('\"')?;
        Ok(())
    }
}

impl<'a> ::core::fmt::Display for Rope<'a> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Slice(text) => {
                for text in *text {
                    ::core::fmt::Display::fmt(&text.ptr, f)?;
                }

                Ok(())
            }

            Self::Str(s) => ::core::fmt::Display::fmt(s, f),

            Self::Concat { lhs, rhs } => {
                ::core::fmt::Display::fmt(&lhs.ptr, f)?;
                ::core::fmt::Display::fmt(&rhs.ptr, f)?;

                Ok(())
            }
        }
    }
}

impl<'a> Rope<'a> {
    #[inline(always)]
    const fn copy_to_buffer<const N: usize>(&self, buf: &mut Buffer<N>) {
        match self {
            Self::Slice(text) => {
                let mut i = 0;

                while i < text.len() {
                    text[i].ptr.copy_to_buffer(buf);
                    i += 1;
                }
            }

            Self::Str(x) => buf.push_str(x),

            Self::Concat { lhs, rhs } => {
                lhs.ptr.copy_to_buffer(buf);
                rhs.ptr.copy_to_buffer(buf);
            }
        }
    }

    #[inline(always)]
    fn copy_to_string(&self, buf: &mut String) {
        match self {
            Self::Slice(text) => {
                for text in *text {
                    text.ptr.copy_to_string(buf);
                }
            }

            Self::Str(x) => buf.push_str(x),

            Self::Concat { lhs, rhs } => {
                lhs.ptr.copy_to_string(buf);
                rhs.ptr.copy_to_string(buf);
            }
        }
    }
}

/// A fixed-capacity UTF-8 buffer usable during constant evaluation.
///
/// Only the prefix up to [`len`](Self::len) is initialized. Strings and characters
/// can be appended while preserving UTF-8 validity; exceeding capacity panics.
#[derive(Clone, Copy)]
pub struct Buffer<const N: usize> {
    len: usize,
    buf: [MaybeUninit<u8>; N],
}

impl<const N: usize> ::core::fmt::Debug for Buffer<N> {
    #[inline(always)]
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        ::core::fmt::Debug::fmt(self.as_str(), f)
    }
}

impl<const N: usize> ::core::fmt::Display for Buffer<N> {
    #[inline(always)]
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        ::core::fmt::Display::fmt(self.as_str(), f)
    }
}

impl<const N: usize> Default for Buffer<N> {
    #[inline(always)]
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> Buffer<N> {
    /// Creates an empty buffer with capacity `N` bytes.
    #[inline(always)]
    pub const fn new() -> Self {
        Self {
            len: 0,
            buf: [MaybeUninit::uninit(); N],
        }
    }

    /// Appends a character encoded as UTF-8.
    ///
    /// # Panics
    ///
    /// Panics if the encoded character exceeds the remaining byte capacity.
    #[inline(always)]
    pub const fn push(&mut self, ch: char) {
        self.push_str(ch.encode_utf8(&mut [0u8; 4]));
    }

    /// Appends a string.
    ///
    /// # Panics
    ///
    /// Panics if the string exceeds the remaining byte capacity.
    #[inline(always)]
    pub const fn push_str(&mut self, s: &str) {
        assert!(s.len() <= N - self.len);

        unsafe {
            ::core::ptr::copy_nonoverlapping(
                s.as_ptr(),
                self.as_mut_ptr().add(self.len()),
                s.len(),
            );
        }

        self.len += s.len();
    }

    /// Returns the initialized length in bytes.
    #[inline(always)]
    pub const fn len(&self) -> usize {
        self.len
    }

    /// Returns a pointer to the storage; bytes beyond `len()` are uninitialized.
    #[inline(always)]
    pub const fn as_ptr(&self) -> *const u8 {
        self.buf.as_ptr().cast()
    }

    /// Returns a mutable pointer to the storage without changing its length.
    ///
    /// Bytes beyond `len()` are uninitialized. Raw writes must preserve the
    /// validity of the initialized UTF-8 prefix.
    #[inline(always)]
    pub const fn as_mut_ptr(&mut self) -> *mut u8 {
        self.buf.as_mut_ptr().cast()
    }

    /// Borrows the initialized UTF-8 bytes.
    #[inline(always)]
    pub const fn as_bytes(&self) -> &[u8] {
        unsafe { ::core::slice::from_raw_parts(self.as_ptr(), self.len()) }
    }

    /// Borrows the initialized contents as a UTF-8 string.
    #[inline(always)]
    pub const fn as_str(&self) -> &str {
        unsafe { ::core::str::from_utf8_unchecked(self.as_bytes()) }
    }
}
