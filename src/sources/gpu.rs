use std::{
    collections::HashMap,
    ffi::{CStr, c_char},
    ptr::null,
};

use super::ffi::*;

/// First `IOAccelerator` service: with several GPUs (Intel + dedicated) only one is measured.
#[derive(Clone, Copy)]
pub struct Gpu(u32);

impl Gpu {
    pub fn new() -> Self {
        Self(unsafe {
            IOServiceGetMatchingService(0, IOServiceMatching(c"IOAccelerator".as_ptr()))
        })
    }

    /// Busy %, from `PerformanceStatistics` (same data `ioreg` shows).
    pub fn usage(self) -> Option<f32> {
        unsafe {
            let [stats_key, util_key] =
                [c"PerformanceStatistics", c"Device Utilization %"].map(|k| cf_str(k));
            let stats = IORegistryEntryCreateCFProperty(self.0, stats_key, null(), 0);
            let out = (!stats.is_null()).then(|| cf_i64(CFDictionaryGetValue(stats, util_key)));
            release([stats, stats_key, util_key]);
            out.flatten().map(|v| v as f32)
        }
    }

    /// Accumulated GPU ns per process ("pid N, name"), summed over the accelerator's user clients.
    pub fn times(self) -> HashMap<String, u64> {
        let mut out = HashMap::new();
        unsafe {
            let keys =
                [c"IOUserClientCreator", c"AppUsage", c"accumulatedGPUTime"].map(|k| cf_str(k));
            let mut iter = 0;
            IORegistryEntryGetChildIterator(self.0, c"IOService".as_ptr(), &mut iter);
            loop {
                let child = IOIteratorNext(iter);
                if child == 0 {
                    break;
                }
                let creator = IORegistryEntryCreateCFProperty(child, keys[0], null(), 0);
                let usage = IORegistryEntryCreateCFProperty(child, keys[1], null(), 0);
                let mut buf = [0 as c_char; 256];
                if !usage.is_null()
                    && !creator.is_null()
                    && CFStringGetCString(creator, buf.as_mut_ptr(), buf.len() as isize, UTF8)
                {
                    let app = |i| CFDictionaryGetValue(CFArrayGetValueAtIndex(usage, i), keys[2]);
                    let ns: i64 = (0..CFArrayGetCount(usage))
                        .filter_map(|i| cf_i64(app(i)))
                        .sum();
                    let who = CStr::from_ptr(buf.as_ptr()).to_string_lossy().into_owned();
                    *out.entry(who).or_default() += ns as u64;
                }
                release([creator, usage]);
                IOObjectRelease(child);
            }
            IOObjectRelease(iter);
            release(keys);
        }
        out
    }
}
