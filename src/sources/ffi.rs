//! Raw IOKit/CoreFoundation bindings: only what `gpu.rs` uses.

use std::{
    ffi::{CStr, c_char, c_void},
    ptr::null,
};

#[link(name = "IOKit", kind = "framework")]
unsafe extern "C" {
    pub fn IOServiceMatching(name: *const c_char) -> *mut c_void;
    pub fn IOServiceGetMatchingService(main_port: u32, matching: *mut c_void) -> u32;
    pub fn IORegistryEntryCreateCFProperty(
        entry: u32,
        key: *const c_void,
        alloc: *const c_void,
        options: u32,
    ) -> *const c_void;
    pub fn IORegistryEntryGetChildIterator(entry: u32, plane: *const c_char, iter: *mut u32)
    -> i32;
    pub fn IOIteratorNext(iter: u32) -> u32;
    pub fn IOObjectRelease(object: u32) -> i32;
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFStringCreateWithCString(
        alloc: *const c_void,
        s: *const c_char,
        encoding: u32,
    ) -> *const c_void;
    pub fn CFDictionaryGetValue(dict: *const c_void, key: *const c_void) -> *const c_void;
    fn CFNumberGetValue(number: *const c_void, kind: isize, out: *mut c_void) -> bool;
    pub fn CFStringGetCString(
        s: *const c_void,
        buf: *mut c_char,
        size: isize,
        encoding: u32,
    ) -> bool;
    pub fn CFArrayGetCount(array: *const c_void) -> isize;
    pub fn CFArrayGetValueAtIndex(array: *const c_void, index: isize) -> *const c_void;
    fn CFRelease(cf: *const c_void);
}

pub const UTF8: u32 = 0x0800_0100; // kCFStringEncodingUTF8

/// Caller must `release` it.
pub unsafe fn cf_str(s: &CStr) -> *const c_void {
    unsafe { CFStringCreateWithCString(null(), s.as_ptr(), UTF8) }
}

/// `None` if `n` is null or not a number.
pub unsafe fn cf_i64(n: *const c_void) -> Option<i64> {
    let mut v = 0i64;
    let ok = !n.is_null() && unsafe { CFNumberGetValue(n, 4, (&raw mut v).cast()) }; // kCFNumberSInt64Type
    ok.then_some(v)
}

/// `CFRelease` each non-null pointer.
pub unsafe fn release<const N: usize>(cfs: [*const c_void; N]) {
    cfs.into_iter()
        .filter(|p| !p.is_null())
        .for_each(|p| unsafe { CFRelease(p) });
}
