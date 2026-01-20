use std::ops::Range;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    UnexpectedChar {
        char: char,
        span: Range<usize>,
    },
    InvalidNumber {
        span: Range<usize>,
        e: std::num::ParseFloatError,
    },
    UnmatchedClose {
        unmatched_close_span: Range<usize>,
    },
    UnmatchedOpen {
        unmatched_open_span: Range<usize>,
    },
    InternalError {
        message: &'static str,
        span: Range<usize>,
    },
}
