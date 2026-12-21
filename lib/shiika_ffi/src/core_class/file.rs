use crate::core_class::SkString;
use std::fs::File;
use std::io::{BufReader, BufWriter};

#[repr(C)]
#[derive(Debug)]
pub struct SkFile(pub *mut ShiikaFile);

unsafe impl Send for SkFile {}

impl crate::SkValue for SkFile {
    fn as_raw_u64(self) -> u64 {
        self.0 as u64
    }
}

#[repr(C)]
#[derive(Debug)]
pub struct ShiikaFile {
    pub vtable: *const u8,
    pub class_obj: *const u8,
    pub path: SkString,
    /// Raw pointer to a heap-allocated FileInner.
    /// Stored in the slot of Shiika ivar `@inner: Shiika::Internal::Ptr`.
    pub inner_ptr: *mut FileInner,
}

/// Rust-side state of a `File`.
/// `reader` is set when the file is opened for reading, and `writer` is set
/// when the file is opened for writing.
#[derive(Debug, Default)]
pub struct FileInner {
    pub reader: Option<BufReader<File>>,
    pub writer: Option<BufWriter<File>>,
}

impl SkFile {
    /// Mutable reference to the FileInner stored in `@inner`.
    pub fn inner_mut(&mut self) -> &mut FileInner {
        unsafe { &mut *(*self.0).inner_ptr }
    }

    pub fn set_inner(&mut self, inner: FileInner) {
        unsafe {
            (*self.0).inner_ptr = Box::into_raw(Box::new(inner));
        }
    }

    pub fn inner_raw(&self) -> *mut FileInner {
        unsafe { (*self.0).inner_ptr }
    }
}
