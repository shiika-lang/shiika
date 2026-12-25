//! Rust implementation of `IO::Stdout` and `IO::Stderr`.
use shiika_ffi::core_class::{SkObject, SkResult, SkString, SkVoid};
use shiika_ffi_macro::shiika_method;
use std::io::{stderr, stdout, Write};

// Note: Rust's `Stdout` is line-buffered (and `Stderr` is not buffered).

#[shiika_method("IO::Stdout#_write")]
pub extern "C" fn stdout_write(_receiver: SkObject, s: SkString) -> SkResult<SkVoid> {
    stdout().lock().write_all(s.value()).into()
}

#[shiika_method("IO::Stdout#_flush")]
pub extern "C" fn stdout_flush(_receiver: SkObject) -> SkResult<SkVoid> {
    stdout().lock().flush().into()
}

#[shiika_method("IO::Stderr#_write")]
pub extern "C" fn stderr_write(_receiver: SkObject, s: SkString) -> SkResult<SkVoid> {
    stderr().lock().write_all(s.value()).into()
}

#[shiika_method("IO::Stderr#_flush")]
pub extern "C" fn stderr_flush(_receiver: SkObject) -> SkResult<SkVoid> {
    stderr().lock().flush().into()
}
