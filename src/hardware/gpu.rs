use serde::Serialize;
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE, DXGI_ERROR_NOT_FOUND, IDXGIFactory1,
};
#[derive(Debug, Clone, Serialize)]
pub struct GpuInfo {
    pub nvidia: Option<super::gpu_nvidia::NvidiaDevice>,
    pub opencl: Option<super::gpu_opencl::OpenClDevice>,
    pub vulkan: Option<super::gpu_vulkan::VulkanDevice>,
    pub index: u32,
    pub name: String,
    pub vendor_id: u32,
    pub device_id: u32,
    pub subsystem_id: u32,
    pub revision: u32,
    pub dedicated_video_memory: u64,
    pub dedicated_system_memory: u64,
    pub shared_system_memory: u64,
    pub software_adapter: bool,
    pub direct3d12: Option<Direct3D12Info>,
    pub direct3d11: Option<Direct3D11Info>,
    pub driver: Option<super::gpu_driver::GpuDriverInfo>,
    pub memory_segments: Option<GpuMemorySegments>,
    pub luid_low: u32,
    pub luid_high: i32,
}
pub fn vendor_name(id: u32) -> &'static str {
    match id {
        0x8086 => "Intel",
        0x10DE => "NVIDIA",
        0x1002 => "AMD",
        0x1414 => "Microsoft",
        0x5143 => "Qualcomm",
        0x13B5 => "ARM",
        0x1010 => "Imagination Technologies",
        0x1AF4 => "Virtio",
        0x15AD => "VMware",
        _ => "Unknown",
    }
}
pub fn detect() -> Result<Vec<GpuInfo>, String> {
    Ok(detect_inventory()?.adapters)
}
pub fn detect_inventory() -> Result<GpuInventory, String> {
    let factory: IDXGIFactory1 = unsafe { CreateDXGIFactory1() }
        .map_err(|e| format!("DXGI initialization failed: {}", e))?;
    let mut devices = Vec::new();
    let driver_result = super::gpu_driver::detect();
    let vulkan_result = super::gpu_vulkan::detect();
    let opencl_result = super::gpu_opencl::detect();
    let nvidia_present = has_nvidia_adapter(&factory)?;
    let nvidia_result = nvidia_present.then(super::gpu_nvidia::detect);
    let diagnostics = GpuDiagnostics {
        nvidia_present,
        nvidia_error: nvidia_result
            .as_ref()
            .and_then(|r| r.as_ref().err().cloned()),
        driver_error: driver_result.as_ref().err().cloned(),
        vulkan_error: vulkan_result.as_ref().err().cloned(),
        opencl_error: opencl_result.as_ref().err().cloned(),
    };
    let drivers = driver_result.unwrap_or_default();
    let vulkan_info = vulkan_result.ok();
    let opencl_info = opencl_result.ok();
    let nvidia_info = nvidia_result.and_then(Result::ok);
    for index in 0..256u32 {
        let adapter = match unsafe { factory.EnumAdapters1(index) } {
            Ok(a) => a,
            Err(e) if e.code() == DXGI_ERROR_NOT_FOUND => {
                return Ok(GpuInventory {
                    adapters: devices,
                    diagnostics,
                });
            }
            Err(e) => return Err(format!("DXGI enumeration failed: {}", e)),
        };
        let d = unsafe { adapter.GetDesc1() }
            .map_err(|e| format!("DXGI adapter description failed: {}", e))?;
        let end = d
            .Description
            .iter()
            .position(|v| *v == 0)
            .unwrap_or(d.Description.len());
        let name = String::from_utf16_lossy(&d.Description[..end]);
        devices.push(GpuInfo {
            nvidia: if d.VendorId == 0x10DE && d.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 == 0 {
                nvidia_info.as_ref().and_then(|v| {
                    super::gpu_nvidia::match_luid(v, d.AdapterLuid.LowPart, d.AdapterLuid.HighPart)
                })
            } else {
                None
            },
            opencl: opencl_info.as_ref().and_then(|v| {
                super::gpu_opencl::match_luid(v, d.AdapterLuid.LowPart, d.AdapterLuid.HighPart)
            }),
            vulkan: vulkan_info.as_ref().and_then(|v| {
                super::gpu_vulkan::match_luid(v, d.AdapterLuid.LowPart, d.AdapterLuid.HighPart)
            }),
            direct3d12: detect_d3d12(&adapter),
            direct3d11: detect_d3d11(&adapter),
            driver: if d.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 == 0 {
                super::gpu_driver::match_pci(
                    &drivers, d.VendorId, d.DeviceId, d.SubSysId, d.Revision,
                )
            } else {
                None
            },
            memory_segments: memory_segments(&adapter),
            index,
            name,
            vendor_id: d.VendorId,
            device_id: d.DeviceId,
            subsystem_id: d.SubSysId,
            revision: d.Revision,
            dedicated_video_memory: d.DedicatedVideoMemory as u64,
            dedicated_system_memory: d.DedicatedSystemMemory as u64,
            shared_system_memory: d.SharedSystemMemory as u64,
            software_adapter: (d.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32) != 0,
            luid_low: d.AdapterLuid.LowPart,
            luid_high: d.AdapterLuid.HighPart,
        });
    }
    Err("DXGI adapter enumeration limit reached".into())
}
use windows::Win32::Graphics::Dxgi::{
    DXGI_MEMORY_SEGMENT_GROUP, DXGI_MEMORY_SEGMENT_GROUP_LOCAL,
    DXGI_MEMORY_SEGMENT_GROUP_NON_LOCAL, DXGI_QUERY_VIDEO_MEMORY_INFO, IDXGIAdapter1,
    IDXGIAdapter3,
};
use windows::core::Interface;
#[derive(Debug, Clone, Serialize)]
pub struct MemoryBudget {
    pub budget_bytes: u64,
    pub current_usage_bytes: u64,
    pub available_for_reservation_bytes: u64,
    pub current_reservation_bytes: u64,
}
#[derive(Debug, Clone, Serialize)]
pub struct GpuMemorySegments {
    pub local: Option<MemoryBudget>,
    pub non_local: Option<MemoryBudget>,
}
fn query_budget(
    adapter: &IDXGIAdapter3,
    segment: DXGI_MEMORY_SEGMENT_GROUP,
) -> Option<MemoryBudget> {
    let mut info = DXGI_QUERY_VIDEO_MEMORY_INFO::default();
    unsafe { adapter.QueryVideoMemoryInfo(0, segment, &mut info) }.ok()?;
    Some(MemoryBudget {
        budget_bytes: info.Budget,
        current_usage_bytes: info.CurrentUsage,
        available_for_reservation_bytes: info.AvailableForReservation,
        current_reservation_bytes: info.CurrentReservation,
    })
}
fn memory_segments(adapter: &IDXGIAdapter1) -> Option<GpuMemorySegments> {
    let a: IDXGIAdapter3 = adapter.cast().ok()?;
    Some(GpuMemorySegments {
        local: query_budget(&a, DXGI_MEMORY_SEGMENT_GROUP_LOCAL),
        non_local: query_budget(&a, DXGI_MEMORY_SEGMENT_GROUP_NON_LOCAL),
    })
}
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D12::*;
#[derive(Debug, Clone, Serialize)]
pub struct GpuNodeArchitecture {
    pub node_index: u32,
    pub uma: bool,
    pub cache_coherent_uma: bool,
    pub tile_based_renderer: bool,
    pub isolated_mmu: bool,
}
#[derive(Debug, Clone, Serialize)]
pub struct Direct3D12Info {
    pub node_count: u32,
    pub architecture: Vec<GpuNodeArchitecture>,
    pub feature_level: Option<String>,
    pub shader_model: Option<String>,
    pub advanced: AdvancedGraphics,
}
fn check_feature<T: Feature12>(device: &ID3D12Device, data: &mut T) -> bool {
    unsafe {
        device.CheckFeatureSupport(
            T::FEATURE,
            (data as *mut T).cast(),
            std::mem::size_of::<T>() as u32,
        )
    }
    .is_ok()
}
fn detect_d3d12(adapter: &IDXGIAdapter1) -> Option<Direct3D12Info> {
    let mut device: Option<ID3D12Device> = None;
    unsafe { D3D12CreateDevice(adapter, D3D_FEATURE_LEVEL_11_0, &mut device) }.ok()?;
    let device = device?;
    let node_count = unsafe { device.GetNodeCount() };
    let mut architecture = Vec::new();
    for node_index in 0..node_count {
        let mut a = D3D12_FEATURE_DATA_ARCHITECTURE1 {
            NodeIndex: node_index,
            ..Default::default()
        };
        if check_feature(&device, &mut a) {
            architecture.push(GpuNodeArchitecture {
                node_index,
                uma: a.UMA.as_bool(),
                cache_coherent_uma: a.CacheCoherentUMA.as_bool(),
                tile_based_renderer: a.TileBasedRenderer.as_bool(),
                isolated_mmu: a.IsolatedMMU.as_bool(),
            });
        }
    }
    Some(Direct3D12Info {
        node_count,
        architecture,
        feature_level: detect_feature_level(&device),
        shader_model: detect_shader_model(&device),
        advanced: detect_advanced(&device),
    })
}
fn detect_feature_level(device: &ID3D12Device) -> Option<String> {
    let levels = [
        D3D_FEATURE_LEVEL_12_2,
        D3D_FEATURE_LEVEL_12_1,
        D3D_FEATURE_LEVEL_12_0,
        D3D_FEATURE_LEVEL_11_1,
        D3D_FEATURE_LEVEL_11_0,
    ];
    for start in 0..levels.len() {
        let requested = &levels[start..];
        let mut data = D3D12_FEATURE_DATA_FEATURE_LEVELS {
            NumFeatureLevels: requested.len() as u32,
            pFeatureLevelsRequested: requested.as_ptr(),
            MaxSupportedFeatureLevel: D3D_FEATURE_LEVEL_11_0,
        };
        if check_feature(device, &mut data) {
            let v = data.MaxSupportedFeatureLevel.0;
            return Some(format!("{}_{}", (v >> 12) & 15, (v >> 8) & 15));
        }
    }
    None
}
fn detect_shader_model(device: &ID3D12Device) -> Option<String> {
    let models = [
        D3D_SHADER_MODEL_6_9,
        D3D_SHADER_MODEL_6_8,
        D3D_SHADER_MODEL_6_7,
        D3D_SHADER_MODEL_6_6,
        D3D_SHADER_MODEL_6_5,
        D3D_SHADER_MODEL_6_4,
        D3D_SHADER_MODEL_6_3,
        D3D_SHADER_MODEL_6_2,
        D3D_SHADER_MODEL_6_1,
        D3D_SHADER_MODEL_6_0,
        D3D_SHADER_MODEL_5_1,
    ];
    for model in models {
        let mut data = D3D12_FEATURE_DATA_SHADER_MODEL {
            HighestShaderModel: model,
        };
        if check_feature(device, &mut data) {
            let v = data.HighestShaderModel.0;
            if v > 0 {
                return Some(format!("{}.{}", (v >> 4) & 15, v & 15));
            }
        }
    }
    None
}
#[derive(Debug, Clone, Default, Serialize)]
pub struct AdvancedGraphics {
    pub raytracing_tier: Option<String>,
    pub mesh_shader_tier: Option<String>,
    pub sampler_feedback_tier: Option<String>,
    pub vrs_tier: Option<i32>,
    pub resource_binding_tier: Option<i32>,
    pub resource_heap_tier: Option<i32>,
    pub tiled_resources_tier: Option<i32>,
    pub conservative_rasterization_tier: Option<i32>,
    pub wave_ops: Option<bool>,
    pub wave_lane_min: Option<u32>,
    pub wave_lane_max: Option<u32>,
    pub total_lanes: Option<u32>,
    pub native_16bit: Option<bool>,
    pub fp64: Option<bool>,
    pub int64: Option<bool>,
    pub vrs_tile_size: Option<u32>,
}
fn detect_advanced(device: &ID3D12Device) -> AdvancedGraphics {
    let mut result = AdvancedGraphics::default();
    let mut o = D3D12_FEATURE_DATA_D3D12_OPTIONS::default();
    if check_feature(device, &mut o) {
        result.resource_binding_tier = Some(o.ResourceBindingTier.0);
        result.resource_heap_tier = Some(o.ResourceHeapTier.0);
        result.tiled_resources_tier = Some(o.TiledResourcesTier.0);
        result.conservative_rasterization_tier = Some(o.ConservativeRasterizationTier.0);
        result.fp64 = Some(o.DoublePrecisionFloatShaderOps.as_bool());
    }
    let mut o = D3D12_FEATURE_DATA_D3D12_OPTIONS1::default();
    if check_feature(device, &mut o) {
        result.wave_ops = Some(o.WaveOps.as_bool());
        result.int64 = Some(o.Int64ShaderOps.as_bool());
        if o.WaveOps.as_bool() {
            result.wave_lane_min = Some(o.WaveLaneCountMin);
            result.wave_lane_max = Some(o.WaveLaneCountMax);
            result.total_lanes = Some(o.TotalLaneCount);
        }
    }
    let mut o = D3D12_FEATURE_DATA_D3D12_OPTIONS4::default();
    if check_feature(device, &mut o) {
        result.native_16bit = Some(o.Native16BitShaderOpsSupported.as_bool());
    }
    let mut o = D3D12_FEATURE_DATA_D3D12_OPTIONS5::default();
    if check_feature(device, &mut o) {
        result.raytracing_tier = Some(match o.RaytracingTier.0 {
            0 => "0".into(),
            10 => "1.0".into(),
            11 => "1.1".into(),
            v => format!("Unknown ({v})"),
        });
    }
    let mut o = D3D12_FEATURE_DATA_D3D12_OPTIONS6::default();
    if check_feature(device, &mut o) {
        result.vrs_tier = Some(o.VariableShadingRateTier.0);
        if o.VariableShadingRateTier.0 >= 2 {
            result.vrs_tile_size = Some(o.ShadingRateImageTileSize);
        }
    }
    let mut o = D3D12_FEATURE_DATA_D3D12_OPTIONS7::default();
    if check_feature(device, &mut o) {
        result.mesh_shader_tier = Some(match o.MeshShaderTier.0 {
            0 => "0".into(),
            10 => "1.0".into(),
            v => format!("Unknown ({v})"),
        });
        result.sampler_feedback_tier = Some(match o.SamplerFeedbackTier.0 {
            0 => "0".into(),
            90 => "0.9".into(),
            100 => "1.0".into(),
            v => format!("Unknown ({v})"),
        });
    }
    result
}
use windows::Win32::Foundation::HMODULE;
use windows::Win32::Graphics::Direct3D11::*;
#[derive(Debug, Clone, Serialize)]
pub struct Direct3D11Info {
    pub feature_level: String,
    pub fp64: Option<bool>,
    pub concurrent_creates: Option<bool>,
    pub command_lists: Option<bool>,
    pub extended_doubles: Option<bool>,
    pub extended_resource_sharing: Option<bool>,
    pub output_merger_logic_op: Option<bool>,
}
fn check_feature11<T: Feature11>(device: &ID3D11Device, data: &mut T) -> bool {
    unsafe {
        device.CheckFeatureSupport(
            T::FEATURE,
            (data as *mut T).cast(),
            std::mem::size_of::<T>() as u32,
        )
    }
    .is_ok()
}
fn detect_d3d11(adapter: &IDXGIAdapter1) -> Option<Direct3D11Info> {
    let levels = [
        D3D_FEATURE_LEVEL_12_1,
        D3D_FEATURE_LEVEL_12_0,
        D3D_FEATURE_LEVEL_11_1,
        D3D_FEATURE_LEVEL_11_0,
        D3D_FEATURE_LEVEL_10_1,
        D3D_FEATURE_LEVEL_10_0,
        D3D_FEATURE_LEVEL_9_3,
        D3D_FEATURE_LEVEL_9_2,
        D3D_FEATURE_LEVEL_9_1,
    ];
    for start in 0..levels.len() {
        let mut device: Option<ID3D11Device> = None;
        let created = unsafe {
            D3D11CreateDevice(
                adapter,
                D3D_DRIVER_TYPE_UNKNOWN,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_FLAG(0),
                Some(&levels[start..]),
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                None,
            )
        };
        if created.is_err() {
            continue;
        }
        let Some(device) = device else {
            continue;
        };
        let v = unsafe { device.GetFeatureLevel() }.0;
        let feature_level = format!("{}_{}", (v >> 12) & 15, (v >> 8) & 15);
        let mut d = D3D11_FEATURE_DATA_DOUBLES::default();
        let fp64 =
            check_feature11(&device, &mut d).then(|| d.DoublePrecisionFloatShaderOps.as_bool());
        let mut t = D3D11_FEATURE_DATA_THREADING::default();
        let threading = check_feature11(&device, &mut t);
        let mut o = D3D11_FEATURE_DATA_D3D11_OPTIONS::default();
        let options = check_feature11(&device, &mut o);
        return Some(Direct3D11Info {
            feature_level,
            fp64,
            concurrent_creates: threading.then(|| t.DriverConcurrentCreates.as_bool()),
            command_lists: threading.then(|| t.DriverCommandLists.as_bool()),
            extended_doubles: options.then(|| o.ExtendedDoublesShaderInstructions.as_bool()),
            extended_resource_sharing: options.then(|| o.ExtendedResourceSharing.as_bool()),
            output_merger_logic_op: options.then(|| o.OutputMergerLogicOp.as_bool()),
        });
    }
    None
}
/// # Safety
/// FEATURE must match the native layout and validity requirements of Self.
unsafe trait Feature12 {
    const FEATURE: D3D12_FEATURE;
}
/// # Safety
/// FEATURE must match the native layout and validity requirements of Self.
unsafe trait Feature11 {
    const FEATURE: D3D11_FEATURE;
}
macro_rules! feature12 {
    ($ty:ty,$feature:expr) => {
        unsafe impl Feature12 for $ty {
            const FEATURE: D3D12_FEATURE = $feature;
        }
    };
}
macro_rules! feature11 {
    ($ty:ty,$feature:expr) => {
        unsafe impl Feature11 for $ty {
            const FEATURE: D3D11_FEATURE = $feature;
        }
    };
}
feature12!(
    D3D12_FEATURE_DATA_ARCHITECTURE1,
    D3D12_FEATURE_ARCHITECTURE1
);
feature12!(
    D3D12_FEATURE_DATA_FEATURE_LEVELS,
    D3D12_FEATURE_FEATURE_LEVELS
);
feature12!(D3D12_FEATURE_DATA_SHADER_MODEL, D3D12_FEATURE_SHADER_MODEL);
feature12!(
    D3D12_FEATURE_DATA_D3D12_OPTIONS,
    D3D12_FEATURE_D3D12_OPTIONS
);
feature12!(
    D3D12_FEATURE_DATA_D3D12_OPTIONS1,
    D3D12_FEATURE_D3D12_OPTIONS1
);
feature12!(
    D3D12_FEATURE_DATA_D3D12_OPTIONS4,
    D3D12_FEATURE_D3D12_OPTIONS4
);
feature12!(
    D3D12_FEATURE_DATA_D3D12_OPTIONS5,
    D3D12_FEATURE_D3D12_OPTIONS5
);
feature12!(
    D3D12_FEATURE_DATA_D3D12_OPTIONS6,
    D3D12_FEATURE_D3D12_OPTIONS6
);
feature12!(
    D3D12_FEATURE_DATA_D3D12_OPTIONS7,
    D3D12_FEATURE_D3D12_OPTIONS7
);
feature11!(D3D11_FEATURE_DATA_DOUBLES, D3D11_FEATURE_DOUBLES);
feature11!(D3D11_FEATURE_DATA_THREADING, D3D11_FEATURE_THREADING);
feature11!(
    D3D11_FEATURE_DATA_D3D11_OPTIONS,
    D3D11_FEATURE_D3D11_OPTIONS
);
#[derive(Debug, Clone, Serialize, Default)]
pub struct GpuDiagnostics {
    pub nvidia_present: bool,
    pub nvidia_error: Option<String>,
    pub driver_error: Option<String>,
    pub vulkan_error: Option<String>,
    pub opencl_error: Option<String>,
}
#[derive(Debug, Clone, Serialize)]
pub struct GpuInventory {
    pub adapters: Vec<GpuInfo>,
    pub diagnostics: GpuDiagnostics,
}
fn has_nvidia_adapter(factory: &IDXGIFactory1) -> Result<bool, String> {
    for index in 0..256u32 {
        let adapter = match unsafe { factory.EnumAdapters1(index) } {
            Ok(a) => a,
            Err(e) if e.code() == DXGI_ERROR_NOT_FOUND => return Ok(false),
            Err(e) => return Err(e.to_string()),
        };
        let d = unsafe { adapter.GetDesc1() }.map_err(|e| e.to_string())?;
        if d.VendorId == 0x10DE && d.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 == 0 {
            return Ok(true);
        }
    }
    Err("DXGI adapter enumeration limit reached".into())
}
impl GpuInventory {
    pub fn nvidia_adapter_count(&self) -> usize {
        self.adapters
            .iter()
            .filter(|g| g.vendor_id == 0x10DE && !g.software_adapter)
            .count()
    }
    pub fn nvidia_matched_count(&self) -> usize {
        self.adapters
            .iter()
            .filter(|g| g.vendor_id == 0x10DE && !g.software_adapter && g.nvidia.is_some())
            .count()
    }
}
impl GpuInfo {
    pub fn amd_info(&self) -> Option<super::gpu_amd_fusion::AmdUnifiedInfo> {
        if self.vendor_id != 0x1002 || self.software_adapter {
            return None;
        }
        super::gpu_amd_fusion::resolve(
            self.opencl.as_ref().and_then(|d| d.amd_attributes.as_ref()),
            self.vulkan.as_ref().and_then(|d| d.amd_attributes.as_ref()),
        )
    }
}
