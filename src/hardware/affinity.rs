use std::{marker::PhantomData, rc::Rc};
use windows::Win32::System::SystemInformation::GROUP_AFFINITY;
use windows::Win32::System::Threading::{
    GetCurrentProcessorNumberEx, GetCurrentThread, SetThreadGroupAffinity,
};
pub struct AffinityGuard {
    previous: GROUP_AFFINITY,
    _thread_bound: PhantomData<Rc<()>>,
}
impl AffinityGuard {
    pub fn pin(group: u16, logical_cpu: u16) -> Result<Self, String> {
        if logical_cpu >= 64 {
            return Err("Invalid logical CPU index".into());
        }
        unsafe {
            let target = GROUP_AFFINITY {
                Mask: 1usize << logical_cpu,
                Group: group,
                Reserved: [0; 3],
            };
            let mut previous = GROUP_AFFINITY::default();
            if !SetThreadGroupAffinity(GetCurrentThread(), &target, Some(&mut previous)).as_bool() {
                return Err(windows::core::Error::from_thread().to_string());
            }
            Ok(Self {
                previous,
                _thread_bound: PhantomData,
            })
        }
    }
}
impl Drop for AffinityGuard {
    fn drop(&mut self) {
        unsafe {
            let _ = SetThreadGroupAffinity(GetCurrentThread(), &self.previous, None);
        }
    }
}
pub fn current_processor() -> (u16, u8) {
    unsafe {
        let cpu = GetCurrentProcessorNumberEx();
        (cpu.Group, cpu.Number)
    }
}
