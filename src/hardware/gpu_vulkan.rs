use ash::{Entry, Instance, vk};
use serde::Serialize;
#[derive(Debug, Clone, Serialize, Default)]
pub struct VulkanDevice {
    pub amd_attributes: Option<super::gpu_amd_vulkan::AmdVulkanAttributes>,
    pub name: String,
    pub vendor_id: u32,
    pub device_id: u32,
    pub device_type: String,
    pub api_version: String,
    pub driver_version_raw: u32,
    pub extensions: Vec<String>,
    pub memory: VulkanMemoryInfo,
    pub queues: Vec<VulkanQueueFamily>,
    pub limits: VulkanLimits,
    pub identity: Option<VulkanIdentity>,
    pub memory_budget: Option<Vec<VulkanHeapBudget>>,
}
#[derive(Debug, Clone, Serialize, Default)]
pub struct VulkanInfo {
    pub loader_version: String,
    pub devices: Vec<VulkanDevice>,
}
fn version(v: u32) -> String {
    format!(
        "{}.{}.{}",
        vk::api_version_major(v),
        vk::api_version_minor(v),
        vk::api_version_patch(v)
    )
}
fn device_type(t: vk::PhysicalDeviceType) -> String {
    match t {
        vk::PhysicalDeviceType::INTEGRATED_GPU => "Integrated GPU",
        vk::PhysicalDeviceType::DISCRETE_GPU => "Discrete GPU",
        vk::PhysicalDeviceType::VIRTUAL_GPU => "Virtual GPU",
        vk::PhysicalDeviceType::CPU => "CPU",
        _ => "Other",
    }
    .into()
}
struct VulkanContext {
    instance: Instance,
    _entry: Entry,
}
impl Drop for VulkanContext {
    fn drop(&mut self) {
        unsafe {
            self.instance.destroy_instance(None);
        }
    }
}
pub fn detect() -> Result<VulkanInfo, String> {
    let entry = unsafe { Entry::load() }.map_err(|e| e.to_string())?;
    let loader = unsafe { entry.try_enumerate_instance_version() }
        .map_err(|e| format!("{e:?}"))?
        .unwrap_or(vk::API_VERSION_1_0);
    let app = vk::ApplicationInfo::default()
        .application_name(c"BellaTech Benchmark")
        .engine_name(c"BellaTech Vulkan Engine")
        .api_version(loader.min(vk::API_VERSION_1_3));
    let create = vk::InstanceCreateInfo::default().application_info(&app);
    let instance = unsafe { entry.create_instance(&create, None) }.map_err(|e| format!("{e:?}"))?;
    let context = VulkanContext {
        instance,
        _entry: entry,
    };
    let physical =
        unsafe { context.instance.enumerate_physical_devices() }.map_err(|e| format!("{e:?}"))?;
    let mut devices = Vec::new();
    for device in physical {
        let p = unsafe { context.instance.get_physical_device_properties(device) };
        let ext = unsafe {
            context
                .instance
                .enumerate_device_extension_properties(device)
        }
        .map_err(|e| format!("{e:?}"))?;
        let mut extensions: Vec<String> = ext
            .iter()
            .filter_map(|e| e.extension_name_as_c_str().ok())
            .map(|s| s.to_string_lossy().into_owned())
            .collect();
        extensions.sort();
        devices.push(VulkanDevice {
            amd_attributes: super::gpu_amd_vulkan::detect(
                &context.instance,
                device,
                p.vendor_id,
                loader.min(vk::API_VERSION_1_3).min(p.api_version),
                &extensions,
            ),
            identity: detect_identity(
                &context.instance,
                device,
                loader.min(vk::API_VERSION_1_3).min(p.api_version),
            ),
            memory_budget: detect_budget(
                &context.instance,
                device,
                extensions.iter().any(|e| e == "VK_EXT_memory_budget"),
                loader.min(vk::API_VERSION_1_3),
            ),
            limits: decode_limits(&p.limits),
            queues: detect_queues(&context.instance, device),
            memory: detect_memory(&context.instance, device),
            name: p
                .device_name_as_c_str()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default(),
            vendor_id: p.vendor_id,
            device_id: p.device_id,
            device_type: device_type(p.device_type),
            api_version: version(p.api_version),
            driver_version_raw: p.driver_version,
            extensions,
        });
    }
    Ok(VulkanInfo {
        loader_version: version(loader),
        devices,
    })
}
#[derive(Debug, Clone, Serialize, Default)]
pub struct VulkanMemoryHeap {
    pub index: u32,
    pub size_bytes: u64,
    pub device_local: bool,
    pub multi_instance: bool,
}
#[derive(Debug, Clone, Serialize, Default)]
pub struct VulkanMemoryType {
    pub index: u32,
    pub heap_index: u32,
    pub device_local: bool,
    pub host_visible: bool,
    pub host_coherent: bool,
    pub host_cached: bool,
    pub lazily_allocated: bool,
}
#[derive(Debug, Clone, Serialize, Default)]
pub struct VulkanMemoryInfo {
    pub heaps: Vec<VulkanMemoryHeap>,
    pub types: Vec<VulkanMemoryType>,
}
fn detect_memory(instance: &Instance, device: vk::PhysicalDevice) -> VulkanMemoryInfo {
    let m = unsafe { instance.get_physical_device_memory_properties(device) };
    let mut heaps = Vec::new();
    let mut types = Vec::new();
    for (index, h) in m
        .memory_heaps
        .iter()
        .take(m.memory_heap_count as usize)
        .enumerate()
    {
        heaps.push(VulkanMemoryHeap {
            index: index as u32,
            size_bytes: h.size,
            device_local: h.flags.contains(vk::MemoryHeapFlags::DEVICE_LOCAL),
            multi_instance: h.flags.contains(vk::MemoryHeapFlags::MULTI_INSTANCE),
        });
    }
    for (index, t) in m
        .memory_types
        .iter()
        .take(m.memory_type_count as usize)
        .enumerate()
    {
        let f = t.property_flags;
        use vk::MemoryPropertyFlags as F;
        types.push(VulkanMemoryType {
            index: index as u32,
            heap_index: t.heap_index,
            device_local: f.contains(F::DEVICE_LOCAL),
            host_visible: f.contains(F::HOST_VISIBLE),
            host_coherent: f.contains(F::HOST_COHERENT),
            host_cached: f.contains(F::HOST_CACHED),
            lazily_allocated: f.contains(F::LAZILY_ALLOCATED),
        });
    }
    VulkanMemoryInfo { heaps, types }
}
#[derive(Debug, Clone, Serialize, Default)]
pub struct VulkanQueueFamily {
    pub index: u32,
    pub queue_count: u32,
    pub graphics: bool,
    pub compute: bool,
    pub transfer: bool,
    pub sparse_binding: bool,
    pub protected: bool,
    pub video_decode: bool,
    pub video_encode: bool,
    pub timestamp_valid_bits: u32,
    pub flags_raw: u32,
}
fn detect_queues(instance: &Instance, device: vk::PhysicalDevice) -> Vec<VulkanQueueFamily> {
    let queues = unsafe { instance.get_physical_device_queue_family_properties(device) };
    queues
        .iter()
        .enumerate()
        .map(|(index, q)| {
            let f = q.queue_flags;
            use vk::QueueFlags as F;
            VulkanQueueFamily {
                index: index as u32,
                queue_count: q.queue_count,
                graphics: f.contains(F::GRAPHICS),
                compute: f.contains(F::COMPUTE),
                transfer: f.contains(F::TRANSFER),
                sparse_binding: f.contains(F::SPARSE_BINDING),
                protected: f.contains(F::PROTECTED),
                video_decode: f.contains(F::VIDEO_DECODE_KHR),
                video_encode: f.contains(F::VIDEO_ENCODE_KHR),
                timestamp_valid_bits: q.timestamp_valid_bits,
                flags_raw: f.as_raw(),
            }
        })
        .collect()
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct VulkanLimits {
    pub max_image_2d: u32,
    pub max_image_3d: u32,
    pub max_image_cube: u32,
    pub max_image_array_layers: u32,
    pub max_bound_descriptor_sets: u32,
    pub max_push_constants_size: u32,
    pub max_compute_shared_memory: u32,
    pub max_compute_work_group_count: [u32; 3],
    pub max_compute_work_group_invocations: u32,
    pub max_compute_work_group_size: [u32; 3],
    pub max_storage_buffer_range: u32,
    pub max_uniform_buffer_range: u32,
    pub timestamp_period_ns: f32,
}
fn decode_limits(l: &vk::PhysicalDeviceLimits) -> VulkanLimits {
    VulkanLimits {
        max_image_2d: l.max_image_dimension2_d,
        max_image_3d: l.max_image_dimension3_d,
        max_image_cube: l.max_image_dimension_cube,
        max_image_array_layers: l.max_image_array_layers,
        max_bound_descriptor_sets: l.max_bound_descriptor_sets,
        max_push_constants_size: l.max_push_constants_size,
        max_compute_shared_memory: l.max_compute_shared_memory_size,
        max_compute_work_group_count: l.max_compute_work_group_count,
        max_compute_work_group_invocations: l.max_compute_work_group_invocations,
        max_compute_work_group_size: l.max_compute_work_group_size,
        max_storage_buffer_range: l.max_storage_buffer_range,
        max_uniform_buffer_range: l.max_uniform_buffer_range,
        timestamp_period_ns: l.timestamp_period,
    }
}
#[derive(Debug, Clone, Serialize, Default)]
pub struct VulkanHeapBudget {
    pub heap_index: u32,
    pub budget_bytes: u64,
    pub usage_bytes: u64,
}
fn detect_budget(
    instance: &Instance,
    device: vk::PhysicalDevice,
    supported: bool,
    instance_version: u32,
) -> Option<Vec<VulkanHeapBudget>> {
    if !supported || instance_version < vk::API_VERSION_1_1 {
        return None;
    }
    let mut budget = vk::PhysicalDeviceMemoryBudgetPropertiesEXT::default();
    let mut props = vk::PhysicalDeviceMemoryProperties2::default().push_next(&mut budget);
    unsafe {
        instance.get_physical_device_memory_properties2(device, &mut props);
    }
    let count = props.memory_properties.memory_heap_count as usize;
    Some(
        (0..count.min(budget.heap_budget.len()))
            .map(|i| VulkanHeapBudget {
                heap_index: i as u32,
                budget_bytes: budget.heap_budget[i],
                usage_bytes: budget.heap_usage[i],
            })
            .collect(),
    )
}
#[derive(Debug, Clone, Serialize, Default)]
pub struct VulkanIdentity {
    pub device_uuid: String,
    pub driver_uuid: String,
    pub luid_low: Option<u32>,
    pub luid_high: Option<i32>,
    pub node_mask: Option<u32>,
}
fn uuid_hex(bytes: &[u8]) -> String {
    hex::encode(bytes)
}
fn detect_identity(
    instance: &Instance,
    device: vk::PhysicalDevice,
    api: u32,
) -> Option<VulkanIdentity> {
    if api < vk::API_VERSION_1_1 {
        return None;
    }
    let mut id = vk::PhysicalDeviceIDProperties::default();
    let mut props = vk::PhysicalDeviceProperties2::default().push_next(&mut id);
    unsafe {
        instance.get_physical_device_properties2(device, &mut props);
    }
    let valid = id.device_luid_valid == vk::TRUE;
    let low = u32::from_le_bytes(id.device_luid[..4].try_into().ok()?);
    let high = i32::from_le_bytes(id.device_luid[4..8].try_into().ok()?);
    Some(VulkanIdentity {
        device_uuid: uuid_hex(&id.device_uuid),
        driver_uuid: uuid_hex(&id.driver_uuid),
        luid_low: valid.then_some(low),
        luid_high: valid.then_some(high),
        node_mask: valid.then_some(id.device_node_mask),
    })
}
pub fn match_luid(info: &VulkanInfo, low: u32, high: i32) -> Option<VulkanDevice> {
    let mut matches = info.devices.iter().filter(|d| {
        d.identity
            .as_ref()
            .is_some_and(|id| id.luid_low == Some(low) && id.luid_high == Some(high))
    });
    let first = matches.next()?;
    if matches.next().is_some() {
        return None;
    }
    Some(first.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample(low: u32, high: i32) -> VulkanDevice {
        VulkanDevice {
            name: "Test GPU".into(),
            identity: Some(VulkanIdentity {
                luid_low: Some(low),
                luid_high: Some(high),
                ..Default::default()
            }),
            ..Default::default()
        }
    }
    fn inventory(devices: Vec<VulkanDevice>) -> VulkanInfo {
        VulkanInfo {
            devices,
            ..Default::default()
        }
    }
    #[test]
    fn matches_exact_luid() {
        assert!(match_luid(&inventory(vec![sample(42, -1)]), 42, -1).is_some());
    }
    #[test]
    fn rejects_wrong_luid() {
        let info = inventory(vec![sample(42, -1)]);
        assert!(match_luid(&info, 43, -1).is_none());
        assert!(match_luid(&info, 42, 0).is_none());
    }
    #[test]
    fn rejects_duplicate_luid() {
        assert!(match_luid(&inventory(vec![sample(42, 0), sample(42, 0)]), 42, 0).is_none());
    }
    #[test]
    fn rejects_missing_identity() {
        assert!(match_luid(&inventory(vec![VulkanDevice::default()]), 0, 0).is_none());
    }
}
