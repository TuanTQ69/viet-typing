//! Gọi Objective-C runtime trực tiếp (không cần crate ngoài).
//!
//! `msg!(obj, "selector:", arg => Type, ...)` tương đương `[obj selector:arg]`.
//! Mọi lời gọi đều trả về `Id`; với method trả `void` thì bỏ qua giá trị đó.

use std::ffi::{c_char, c_void, CString};

pub type Id = *mut c_void;
pub type Sel = *mut c_void;

#[link(name = "objc")]
extern "C" {
    pub fn objc_getClass(name: *const c_char) -> Id;
    pub fn sel_registerName(name: *const c_char) -> Sel;
    pub fn objc_msgSend();
    pub fn objc_allocateClassPair(superclass: Id, name: *const c_char, extra: usize) -> Id;
    pub fn objc_registerClassPair(cls: Id);
    pub fn class_addMethod(cls: Id, sel: Sel, imp: *const c_void, types: *const c_char) -> bool;
}

// Nạp AppKit (NSApplication, NSStatusBar, NSMenu…) và Foundation (NSString).
#[link(name = "AppKit", kind = "framework")]
extern "C" {}
#[link(name = "Foundation", kind = "framework")]
extern "C" {}

macro_rules! sel {
    ($name:literal) => {
        $crate::macos::objc::sel_registerName(concat!($name, "\0").as_ptr() as *const std::ffi::c_char)
    };
}

macro_rules! class {
    ($name:literal) => {
        $crate::macos::objc::objc_getClass(concat!($name, "\0").as_ptr() as *const std::ffi::c_char)
    };
}

macro_rules! msg {
    ($obj:expr, $sel:literal $(, $arg:expr => $ty:ty)* $(,)?) => {{
        let f: unsafe extern "C" fn($crate::macos::objc::Id, $crate::macos::objc::Sel $(, $ty)*)
            -> $crate::macos::objc::Id =
            std::mem::transmute($crate::macos::objc::objc_msgSend as *const ());
        f($obj, sel!($sel) $(, $arg)*)
    }};
}

pub(crate) use {class, msg, sel};

/// Tạo NSString (autorelease) từ chuỗi Rust.
pub unsafe fn nsstring(s: &str) -> Id {
    let c = CString::new(s).unwrap_or_default();
    msg!(class!("NSString"), "stringWithUTF8String:", c.as_ptr() => *const c_char)
}
