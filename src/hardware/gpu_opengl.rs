use serde::Serialize;
use windows::{
    Win32::{
        Foundation::*,
        Graphics::{Gdi::*, OpenGL::*},
        UI::WindowsAndMessaging::*,
    },
    core::*,
};
#[derive(Debug, Clone, Serialize)]
pub struct OpenGlInfo {
    pub profile: Option<String>,
    pub compute: Option<OpenGlCompute>,
    pub vendor: String,
    pub renderer: String,
    pub version: String,
    pub glsl_version: Option<String>,
    pub extensions: Vec<String>,
    pub limits: OpenGlLimits,
}
#[derive(Debug, Clone, Serialize)]
pub struct OpenGlLimits {
    pub max_texture_size: Option<i32>,
    pub max_3d_texture_size: Option<i32>,
    pub max_cube_map_size: Option<i32>,
    pub max_texture_units: Option<i32>,
    pub max_vertex_attributes: Option<i32>,
}
struct WglContext {
    hwnd: HWND,
    hdc: HDC,
    context: HGLRC,
    _thread_bound: std::marker::PhantomData<std::rc::Rc<()>>,
}
impl Drop for WglContext {
    fn drop(&mut self) {
        unsafe {
            if !self.context.0.is_null() {
                if wglGetCurrentContext() == self.context {
                    let _ = wglMakeCurrent(HDC::default(), HGLRC::default());
                }
                let _ = wglDeleteContext(self.context);
            }
            if !self.hdc.0.is_null() {
                let _ = ReleaseDC(Some(self.hwnd), self.hdc);
            }
            if !self.hwnd.0.is_null() {
                let _ = DestroyWindow(self.hwnd);
            }
        }
    }
}
impl WglContext {
    fn create() -> std::result::Result<Self, String> {
        unsafe {
            if !wglGetCurrentContext().0.is_null() {
                return Err("Thread already owns an OpenGL context".into());
            }
            let hwnd = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("STATIC"),
                w!("BellaTech OpenGL Probe"),
                WS_POPUP,
                0,
                0,
                1,
                1,
                None,
                None,
                None,
                None,
            )
            .map_err(|e| e.to_string())?;
            let mut ctx = Self {
                hwnd,
                hdc: HDC::default(),
                context: HGLRC::default(),
                _thread_bound: std::marker::PhantomData,
            };
            ctx.hdc = GetDC(Some(hwnd));
            if ctx.hdc.0.is_null() {
                return Err("GetDC failed".into());
            }
            let pfd = PIXELFORMATDESCRIPTOR {
                nSize: std::mem::size_of::<PIXELFORMATDESCRIPTOR>() as u16,
                nVersion: 1,
                dwFlags: PFD_DRAW_TO_WINDOW | PFD_SUPPORT_OPENGL | PFD_DOUBLEBUFFER,
                iPixelType: PFD_TYPE_RGBA,
                cColorBits: 32,
                cDepthBits: 24,
                cStencilBits: 8,
                iLayerType: 0,
                ..Default::default()
            };
            let format = ChoosePixelFormat(ctx.hdc, &pfd);
            if format == 0 {
                return Err("ChoosePixelFormat failed".into());
            }
            SetPixelFormat(ctx.hdc, format, &pfd).map_err(|e| e.to_string())?;
            ctx.context = wglCreateContext(ctx.hdc).map_err(|e| e.to_string())?;
            wglMakeCurrent(ctx.hdc, ctx.context).map_err(|e| e.to_string())?;
            Ok(ctx)
        }
    }
}
fn read_string(name: u32) -> Option<String> {
    let ptr = unsafe { glGetString(name) };
    if ptr.is_null() {
        return None;
    }
    Some(
        unsafe { std::ffi::CStr::from_ptr(ptr.cast()) }
            .to_string_lossy()
            .into_owned(),
    )
}
pub fn probe() -> std::result::Result<[String; 3], String> {
    let _ctx = WglContext::create()?;
    Ok([
        read_string(GL_VENDOR).ok_or("Missing GL_VENDOR")?,
        read_string(GL_RENDERER).ok_or("Missing GL_RENDERER")?,
        read_string(GL_VERSION).ok_or("Missing GL_VERSION")?,
    ])
}

fn parse_version(s: &str) -> Option<(u32, u32)> {
    let mut parts = s.split_whitespace().next()?.split('.');
    Some((parts.next()?.parse().ok()?, parts.next()?.parse().ok()?))
}
fn read_integer(name: u32) -> Option<i32> {
    unsafe {
        let mut value = 0;
        for _ in 0..16 {
            if glGetError() == 0 {
                break;
            }
        }
        glGetIntegerv(name, &mut value);
        if glGetError() == 0 { Some(value) } else { None }
    }
}
fn decode_limits(v: (u32, u32)) -> OpenGlLimits {
    OpenGlLimits {
        max_texture_size: read_integer(0x0D33),
        max_3d_texture_size: if v >= (1, 2) {
            read_integer(0x8073)
        } else {
            None
        },
        max_cube_map_size: if v >= (1, 3) {
            read_integer(0x851C)
        } else {
            None
        },
        max_texture_units: if v >= (2, 0) {
            read_integer(0x8B4D)
        } else {
            None
        },
        max_vertex_attributes: if v >= (2, 0) {
            read_integer(0x8869)
        } else {
            None
        },
    }
}
pub fn detect() -> std::result::Result<OpenGlInfo, String> {
    let _ctx = WglContext::create()?;
    let version = read_string(GL_VERSION).ok_or("Missing GL_VERSION")?;
    let v = parse_version(&version).ok_or("Invalid OpenGL version")?;
    let glsl_version = if v >= (2, 0) {
        read_string(0x8B8C)
    } else {
        None
    };
    let extensions = decode_extensions(v);
    Ok(OpenGlInfo {
        vendor: read_string(GL_VENDOR).ok_or("Missing GL_VENDOR")?,
        renderer: read_string(GL_RENDERER).ok_or("Missing GL_RENDERER")?,
        version,
        glsl_version,
        extensions,
        limits: decode_limits(v),
        compute: decode_compute(v),
        profile: decode_profile(v),
    })
}
#[derive(Debug, Clone, Serialize)]
pub struct OpenGlCompute {
    pub max_work_group_invocations: Option<i32>,
    pub max_shared_memory_bytes: Option<i32>,
    pub max_storage_buffer_bindings: Option<i32>,
    pub max_compute_storage_blocks: Option<i32>,
    pub max_work_group_count: Option<[i32; 3]>,
    pub max_work_group_size: Option<[i32; 3]>,
}
fn read_indexed(name: u32) -> Option<[i32; 3]> {
    let proc = unsafe { wglGetProcAddress(s!("glGetIntegeri_v")) }?;
    let addr = proc as usize;
    if addr <= 3 || addr == usize::MAX {
        return None;
    }
    let f: unsafe extern "system" fn(u32, u32, *mut i32) = unsafe { std::mem::transmute(proc) };
    let mut values = [0i32; 3];
    for (i, value) in values.iter_mut().enumerate() {
        unsafe {
            for _ in 0..16 {
                if glGetError() == 0 {
                    break;
                }
            }
            f(name, i as u32, value);
            if glGetError() != 0 {
                return None;
            }
        }
    }
    Some(values)
}
fn decode_compute(v: (u32, u32)) -> Option<OpenGlCompute> {
    if v < (4, 3) {
        return None;
    }
    Some(OpenGlCompute {
        max_work_group_invocations: read_integer(0x90EB),
        max_shared_memory_bytes: read_integer(0x8262),
        max_storage_buffer_bindings: read_integer(0x90DD),
        max_compute_storage_blocks: read_integer(0x90DB),
        max_work_group_count: read_indexed(0x91BE),
        max_work_group_size: read_indexed(0x91BF),
    })
}
fn indexed_extensions() -> Option<Vec<String>> {
    let proc = unsafe { wglGetProcAddress(s!("glGetStringi")) }?;
    let addr = proc as usize;
    if addr <= 3 || addr == usize::MAX {
        return None;
    }
    let f: unsafe extern "system" fn(u32, u32) -> *const u8 = unsafe { std::mem::transmute(proc) };
    let count = read_integer(0x821D)?;
    if !(0..=16384).contains(&count) {
        return None;
    }
    let mut result = Vec::with_capacity(count as usize);
    for i in 0..count {
        let ptr = unsafe { f(GL_EXTENSIONS, i as u32) };
        if ptr.is_null() {
            return None;
        }
        result.push(
            unsafe { std::ffi::CStr::from_ptr(ptr.cast()) }
                .to_string_lossy()
                .into_owned(),
        );
    }
    Some(result)
}
fn decode_extensions(v: (u32, u32)) -> Vec<String> {
    let mut result = if v >= (3, 0) {
        indexed_extensions()
    } else {
        None
    }
    .unwrap_or_else(|| {
        read_string(GL_EXTENSIONS)
            .unwrap_or_default()
            .split_whitespace()
            .map(str::to_owned)
            .collect()
    });
    result.sort();
    result.dedup();
    result
}

fn decode_profile(v: (u32, u32)) -> Option<String> {
    if v < (3, 2) {
        return None;
    }
    match read_integer(0x9126)? {
        1 => Some("Core".into()),
        2 => Some("Compatibility".into()),
        _ => None,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_intel_version() {
        assert_eq!(parse_version("4.6.0 - Build 32.0.101.7088"), Some((4, 6)));
    }
    #[test]
    fn parses_legacy_version() {
        assert_eq!(parse_version("1.1.0"), Some((1, 1)));
    }
    #[test]
    fn parses_standard_version() {
        assert_eq!(parse_version("4.5"), Some((4, 5)));
    }
    #[test]
    fn rejects_invalid_version() {
        for v in ["", "unknown", "4", "4.x", "OpenGL ES 3.2"] {
            assert_eq!(parse_version(v), None);
        }
    }
}
