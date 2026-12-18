#![allow(missing_docs)]

use amplify::error::MultiError;
use amplify::io::Cursor;
use amplify::io::traits::Write as _;
use amplify::traits::IntoMultiError;
use amplify_derive::{Display, Error};

mod no_implicit_prelude {
    #![no_implicit_prelude]

    #[derive(::core::fmt::Debug, ::amplify_derive::Error)]
    pub struct ErrorType;

    impl ::core::fmt::Display for ErrorType {
        fn fmt(&self, formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            formatter.write_str("error")
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Display, Error)]
#[display("invalid input")]
struct InputError;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Display, Error)]
#[display("generic failure: {0}")]
struct GenericError<T>(T);

mod hygiene {
    use amplify_derive::{Display, Error};

    #[allow(non_upper_case_globals, dead_code)]
    const err: u8 = 0;

    #[derive(Debug, Display, Error)]
    #[display("hygienic")]
    pub struct HygienicError;
}

#[test]
fn derives_error_behaviors() {
    let error = InputError;
    assert_eq!(error.to_string(), "invalid input");
    let as_core: &dyn core::error::Error = &error;
    assert!(as_core.source().is_none());
    let _: &dyn std::error::Error = &error;
    assert_eq!(error.into_multi_error(), MultiError::A(error));

    let prelude_err: &dyn core::error::Error = &no_implicit_prelude::ErrorType;
    assert_eq!(prelude_err.to_string(), "error");

    let generic = GenericError(404u16);
    let as_trait: &dyn std::error::Error = &generic;
    assert_eq!(as_trait.to_string(), "generic failure: 404");
    assert_eq!(generic.into_multi_error(), MultiError::A(generic));

    let mut cursor = Cursor::new([0u8; 16]);
    write!(cursor, "{}", hygiene::HygienicError).unwrap();
    let len = usize::try_from(cursor.position()).unwrap();
    assert_eq!(&cursor.get_ref()[..len], b"hygienic");
}
