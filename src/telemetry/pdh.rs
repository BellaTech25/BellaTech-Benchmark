use serde::Serialize;
use std::{ffi::c_void, ptr::null_mut, thread, time::Duration};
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
struct Query(Handle);
impl Drop for Query {
    fn drop(&mut self) {
        unsafe {
            PdhCloseQuery(self.0);
        }
    }
}
fn check(status: i32) -> Result<(), String> {
    if status == 0 {
        Ok(())
    } else {
        Err(format!("PDH error: 0x{:08X}", status as u32))
    }
}
#[derive(Debug, Serialize)]
pub struct Sample {
    pub counter: String,
    pub value: f64,
}
pub fn sample(group: u16, cpu: u16) -> Result<Vec<Sample>, String> {
    unsafe {
        let mut raw = null_mut();
        check(PdhOpenQueryW(std::ptr::null(), 0, &mut raw))?;
        let query = Query(raw);
        let names = [
            "Processor Frequency",
            "% Processor Performance",
            "% Processor Utility",
            "% Processor Time",
            "% Performance Limit",
            "Processor Effective Frequency",
            "Effective Frequency",
        ];
        let mut counters = Vec::new();
        for name in names {
            let path = format!("\\Processor Information({group},{cpu})\\{name}");
            let wide: Vec<u16> = path.encode_utf16().chain(Some(0)).collect();
            let mut counter = null_mut();
            let status = PdhAddEnglishCounterW(query.0, wide.as_ptr(), 0, &mut counter);
            if status == 0 {
                counters.push((name, counter));
            } else {
                eprintln!("Unavailable: {name} (0x{:08X})", status as u32);
            }
        }
        if counters.is_empty() {
            return Err("No available counters".into());
        }
        check(PdhCollectQueryData(query.0))?;
        thread::sleep(Duration::from_millis(500));
        check(PdhCollectQueryData(query.0))?;
        let mut samples = Vec::new();
        for (name, counter) in counters {
            let mut value = CounterValue {
                status: 0,
                value: 0.0,
            };
            let result = PdhGetFormattedCounterValue(counter, 0x00008200, null_mut(), &mut value);
            if result == 0 && value.status <= 1 && value.value.is_finite() {
                samples.push(Sample {
                    counter: name.into(),
                    value: value.value,
                });
            } else {
                eprintln!("Invalid sample: {name}");
            }
        }
        Ok(samples)
    }
}
