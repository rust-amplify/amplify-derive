#[automatically_derived]
impl ::core::fmt::Display for Point {
    fn fmt(&self, __amplify_f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        let Self { x: __amplify_field_0, y: __amplify_field_1, .. } = self;
        if __amplify_f.alternate() {
            ::core::write!(
                __amplify_f, "{x}:{y}", x = __amplify_field_0, y = __amplify_field_1
            )
        } else {
            ::core::write!(
                __amplify_f, "({x}, {y})", x = __amplify_field_0, y = __amplify_field_1
            )
        }
    }
}
#[automatically_derived]
impl ::core::fmt::Display for Tuple {
    fn fmt(&self, __amplify_f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        let Self { 0: __amplify_field_0, .. } = self;
        if __amplify_f.alternate() {
            ::core::write!(__amplify_f, "{_0:#}", _0 = __amplify_field_0)
        } else {
            ::core::write!(__amplify_f, "{_0}", _0 = __amplify_field_0)
        }
    }
}
#[automatically_derived]
impl<T> ::core::fmt::Display for Debugged<T>
where
    Self: ::core::fmt::Debug,
{
    fn fmt(&self, __amplify_f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        ::core::fmt::Debug::fmt(self, __amplify_f)
    }
}
#[automatically_derived]
impl ::core::fmt::Display for Shout {
    fn fmt(&self, __amplify_f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        ::core::fmt::Display::fmt(&Shout::print(self), __amplify_f)
    }
}
#[automatically_derived]
impl<T, U> ::core::fmt::Display for Generic<T, U>
where
    T: ::core::fmt::Display,
    U: ::core::fmt::Debug,
{
    fn fmt(&self, __amplify_f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        let Self {
            items: __amplify_field_0,
            other: __amplify_field_1,
            width: __amplify_field_2,
            ..
        } = self;
        ::core::write!(
            __amplify_f, "[{_0}] {_1:?} {width:>_2$}", _0 = ::core::fmt::from_fn(|
            __amplify_sep_f : & mut ::core::fmt::Formatter < '_ > | { let mut
            __amplify_iter = __amplify_field_0.iter(); if let
            ::core::option::Option::Some(__amplify_first) =
            ::core::iter::Iterator::next(& mut __amplify_iter) {
            ::core::write!(__amplify_sep_f, "{}", __amplify_first) ?; for __amplify_item
            in __amplify_iter { __amplify_sep_f.write_str(", ") ?;
            ::core::write!(__amplify_sep_f, "{}", __amplify_item) ?; } }
            ::core::result::Result::Ok(()) }), _1 = __amplify_field_1, width =
            __amplify_field_2, _2 = __amplify_field_2
        )
    }
}
#[automatically_derived]
impl ::core::fmt::Display for Documented {
    fn fmt(&self, __amplify_f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        match self {
            Self::A { .. } => ::core::write!(__amplify_f, "Letter A"),
            Self::Letter { 0: __amplify_field_0, .. } => {
                ::core::write!(__amplify_f, "Letter {_0}", _0 = __amplify_field_0)
            }
            Self::Custom { name: __amplify_field_0, .. } => {
                if __amplify_f.alternate() {
                    ::core::write!(__amplify_f, "{name}", name = __amplify_field_0)
                } else {
                    ::core::write!(
                        __amplify_f, "custom {name}", name = __amplify_field_0
                    )
                }
            }
            Self::Lower { 0: __amplify_field_0, 1: __amplify_field_1, .. } => {
                ::core::write!(
                    __amplify_f, "lower({_0}, {_1})", _0 = __amplify_field_0, _1 =
                    __amplify_field_1
                )
            }
            Self::Inner { 0: __amplify_field_0, .. } => {
                if __amplify_f.alternate() {
                    ::core::write!(__amplify_f, "{_0:#}", _0 = __amplify_field_0)
                } else {
                    ::core::write!(__amplify_f, "{_0}", _0 = __amplify_field_0)
                }
            }
        }
    }
}
#[automatically_derived]
impl ::core::fmt::Display for Plain {
    fn fmt(&self, __amplify_f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        match self {
            Self::Unit { .. } => ::core::write!(__amplify_f, "Unit"),
            Self::Tuple { .. } => ::core::write!(__amplify_f, "Tuple(..)"),
            Self::Named { .. } => ::core::write!(__amplify_f, "Named {{ .. }}"),
        }
    }
}
#[automatically_derived]
impl ::core::fmt::Display for Never {
    fn fmt(&self, __amplify_f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        match *self {}
    }
}
#[automatically_derived]
impl ::core::fmt::Display for Bits {
    fn fmt(&self, __amplify_f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        ::core::write!(__amplify_f, "BITS")
    }
}
