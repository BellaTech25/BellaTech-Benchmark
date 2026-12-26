use std::{ffi::c_void, ptr::null_mut};
type Handle = *mut c_void;
#[repr(C)]
struct CounterValue {
    status: u32,
    value: f64,
}
#[link(name = "pdh")]
unsafe extern "system" {
    fn PdhOpenQueryW(source: *const u16, user: usize, query: *mut Handle) -> i32;
    fn PdhAddEnglishCounterW(
        query: Handle,
        path: *const u16,
        user: usize,
        counter: *mut Handle,
    ) -> i32;
    fn PdhCollectQueryData(query: Handle) -> i32;
    fn PdhGetFormattedCounterValue(
        counter: Handle,
        format: u32,
        kind: *mut u32,
        value: *mut CounterValue,
    ) -> i32;
    fn PdhCloseQuery(query: Handle) -> i32;
}
fn check(status: i32) -> Result<(), String> {
    if status == 0 {
        Ok(())
    } else {
        Err(format!("PDH error: 0x{:08X}", status as u32))
    }
}
pub(crate) struct Query {
    raw: Handle,
    counters: Vec<Handle>,
}
impl Drop for Query {
    fn drop(&mut self) {
        unsafe {
            PdhCloseQuery(self.raw);
        }
    }
}
impl Query {
    pub(crate) fn new() -> Result<Self, String> {
        let mut raw = null_mut();
        check(unsafe { PdhOpenQueryW(std::ptr::null(), 0, &mut raw) })?;
        Ok(Self {
            raw,
            counters: Vec::new(),
        })
    }
    pub(crate) fn add(&mut self, path: &str) -> Result<usize, String> {
        let wide: Vec<u16> = path.encode_utf16().chain(Some(0)).collect();
        let mut counter = null_mut();
        check(unsafe { PdhAddEnglishCounterW(self.raw, wide.as_ptr(), 0, &mut counter) })?;
        let index = self.counters.len();
        self.counters.push(counter);
        Ok(index)
    }
    pub(crate) fn collect(&mut self) -> Result<(), String> {
        check(unsafe { PdhCollectQueryData(self.raw) })
    }
    pub(crate) fn value(&self, index: usize) -> Option<f64> {
        let counter = *self.counters.get(index)?;
        let mut v = CounterValue {
            status: 0,
            value: 0.0,
        };
        let status = unsafe { PdhGetFormattedCounterValue(counter, 0x8200, null_mut(), &mut v) };
        if status == 0 && v.status <= 1 && v.value.is_finite() {
            Some(v.value)
        } else {
            None
        }
    }
}
