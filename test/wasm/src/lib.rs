//! A `no_std`, `no-alloc` crate which uses every derive macro of `amplify_derive`.
//!
//! Generated code which names `std` or `alloc` does not compile here, so the
//! crate shows that the macros need only `core` (plus `amplify` where wrapper
//! traits are derived). Its tests run natively and, through `wasm-bindgen-test`,
//! on `wasm32-unknown-unknown`.

#![no_std]

use amplify::io::IoError;
use amplify::str::{AsciiStr, astr};
use amplify_derive::{Display, Error, From, Getters, Wrapper, WrapperMut};
#[cfg(target_arch = "wasm32")]
use wasm_bindgen as _;

/// An error which is displayed through its doc comments.
#[derive(Clone, PartialEq, Eq, Debug, Display, Error, From)]
#[display(doc_comments)]
pub enum Failure {
    /// value {0} is out of range
    #[from]
    OutOfRange(u8),

    /// {reason} at {position}
    Parse {
        /// Where the input is wrong.
        position: usize,
        /// What is wrong with it.
        #[from]
        reason: AsciiStr<'static>,
    },

    /// I/O error: {0}
    #[from]
    Io(IoError),

    /// unknown failure
    #[from(())]
    Unknown,
}

/// A structure with getters.
#[derive(Clone, PartialEq, Eq, Default, Debug, Display, From, Getters)]
#[display("({x}, {y})", alt = "{x}:{y}")]
#[getter(as_copy)]
pub struct Point {
    #[from]
    x: i32,
    #[getter(as_mut)]
    y: i32,
}

/// A wrapper around a number.
#[derive(Wrapper, WrapperMut, Clone, Copy, PartialEq, Eq, Debug, Display, From)]
#[display(inner)]
#[wrapper(FromStr, LowerHex, Add, Not)]
#[wrapper_mut(AddAssign)]
pub struct Number(u32);

/// A wrapper around a fixed-size byte array.
#[derive(Wrapper, WrapperMut, Clone, Copy, PartialEq, Eq, Debug, From)]
#[wrapper(FromHex, AsSlice, BorrowSlice, Deref, Index, RangeOps)]
#[wrapper_mut(AsSliceMut, BorrowSliceMut, DerefMut, IndexMut, RangeMut)]
pub struct Bytes([u8; 4]);

/// A wrapper around a generic fixed-size array.
#[derive(Wrapper, WrapperMut, Clone, PartialEq, Eq, Debug, Display, From)]
#[display("{0:?}")]
#[wrapper(Deref, Index, RangeOps)]
#[wrapper_mut(DerefMut, IndexMut)]
pub struct List<T, const N: usize>([T; N]);

/// A structure with a joined field.
#[derive(Clone, PartialEq, Eq, Debug, Display, From)]
#[display("{name}: {items}")]
pub struct Named {
    name: AsciiStr<'static>,
    #[from]
    #[display(separator = ", ")]
    items: [AsciiStr<'static>; 2],
}

impl Default for Named {
    fn default() -> Self {
        Self {
            name: astr!("items"),
            items: [AsciiStr::EMPTY; 2],
        }
    }
}

#[cfg(all(target_os = "none", not(test)))]
#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

#[cfg(test)]
mod tests {
    use core::str::FromStr;

    use amplify::hex::FromHex;
    use amplify::io::traits::Write as _;
    use amplify::io::{Cursor, ErrorKind, StaticIoError};
    use amplify::{Wrapper, WrapperMut};
    #[cfg(target_arch = "wasm32")]
    use wasm_bindgen_test::wasm_bindgen_test;

    use super::*;

    macro_rules! assert_fmt {
        ($expected:expr, $($arg:tt)+) => {{
            let mut cursor = Cursor::new([0u8; 128]);
            write!(cursor, $($arg)+).expect("fits in stack buffer");
            let len = usize::try_from(cursor.position()).expect("valid length");
            let rendered = core::str::from_utf8(&cursor.get_ref()[..len]).expect("valid UTF-8");
            assert_eq!(rendered, $expected);
        }};
    }

    #[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]
    #[cfg_attr(not(target_arch = "wasm32"), test)]
    fn errors_are_displayed_and_converted() {
        static EOF: StaticIoError = StaticIoError::new(ErrorKind::UnexpectedEof, "premature end");

        assert_fmt!("value 7 is out of range", "{}", Failure::from(7));
        assert_fmt!("no digit at 0", "{}", Failure::from(astr!("no digit")));
        assert_fmt!("I/O error: premature end", "{}", Failure::from(IoError::from_static(&EOF)));
        assert_fmt!("unknown failure", "{}", Failure::from(()));
        let err: &dyn core::error::Error = &Failure::Unknown;
        assert!(err.source().is_none());
    }

    #[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]
    #[cfg_attr(not(target_arch = "wasm32"), test)]
    fn structures_get_display_getters_and_conversions() {
        let mut point = Point::from(1);
        *point.y_mut() = 2;
        assert_eq!((point.x(), point.y()), (1, 2));
        assert_fmt!("(1, 2) 1:2", "{point} {point:#}");
        assert_fmt!("items: a, b", "{}", Named::from([astr!("a"), astr!("b")]));
    }

    #[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]
    #[cfg_attr(not(target_arch = "wasm32"), test)]
    fn wrappers_pass_traits_through() {
        let mut number = Number::from_str("254").expect("a number");
        number += Number::from(1);
        assert_fmt!("255 ff", "{number} {number:x}");
        assert_eq!((!number + Number::from(1)).into_inner(), u32::MAX - 254);
        *number.as_inner_mut() = 0;
        assert_eq!(number.as_inner(), &0);

        let mut bytes = Bytes::from_hex("010203ff").expect("four hex bytes");
        bytes[1..3].copy_from_slice(&[0xaa, 0xbb]);
        assert_eq!(core::convert::AsRef::<[u8]>::as_ref(&bytes), &[0x01, 0xaa, 0xbb, 0xff]);

        let mut list = List::from(["a", "b", "c", "e"]);
        list[0] = "d";
        assert_eq!(list[1..3], ["b", "c"]);
        assert_fmt!(r#"["d", "b", "c", "e"]"#, "{list}");
    }
}
