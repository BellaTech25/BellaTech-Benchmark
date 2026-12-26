use windows::Win32::{Foundation::FILETIME, System::Threading::GetSystemTimes};
#[derive(Debug, Clone, Copy)]
struct CpuTimes {
    idle: u64,
    kernel: u64,
    user: u64,
}
pub struct SystemCpuMonitor {
    previous: CpuTimes,
}
fn ticks(t: FILETIME) -> u64 {
    ((t.dwHighDateTime as u64) << 32) | t.dwLowDateTime as u64
}
fn read() -> Result<CpuTimes, String> {
    let mut idle = FILETIME::default();
    let mut kernel = FILETIME::default();
    let mut user = FILETIME::default();
    unsafe { GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)) }
        .map_err(|e| e.to_string())?;
    Ok(CpuTimes {
        idle: ticks(idle),
        kernel: ticks(kernel),
        user: ticks(user),
    })
}
fn calculate(a: CpuTimes, b: CpuTimes) -> Option<f64> {
    let idle = b.idle.checked_sub(a.idle)?;
    let kernel = b.kernel.checked_sub(a.kernel)?;
    let user = b.user.checked_sub(a.user)?;
    let total = kernel.checked_add(user)?;
    if total == 0 || idle > total {
        return None;
    }
    Some((total - idle) as f64 / total as f64 * 100.0)
}
impl SystemCpuMonitor {
    pub fn new() -> Result<Self, String> {
        Ok(Self { previous: read()? })
    }
    pub fn sample(&mut self) -> Result<Option<f64>, String> {
        let current = read()?;
        let result = calculate(self.previous, current);
        self.previous = current;
        Ok(result)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn t(idle: u64, kernel: u64, user: u64) -> CpuTimes {
        CpuTimes { idle, kernel, user }
    }
    #[test]
    fn idle() {
        assert_eq!(calculate(t(0, 0, 0), t(100, 100, 0)), Some(0.0));
    }
    #[test]
    fn full_load() {
        assert_eq!(calculate(t(0, 0, 0), t(0, 50, 50)), Some(100.0));
    }
    #[test]
    fn half_load() {
        assert_eq!(calculate(t(0, 0, 0), t(50, 75, 25)), Some(50.0));
    }
    #[test]
    fn invalid_delta() {
        assert_eq!(calculate(t(100, 100, 100), t(0, 0, 0)), None);
    }
    #[test]
    fn zero_interval() {
        assert_eq!(calculate(t(0, 0, 0), t(0, 0, 0)), None);
    }
    #[test]
    fn invalid_idle() {
        assert_eq!(calculate(t(0, 0, 0), t(200, 100, 0)), None);
    }
}
