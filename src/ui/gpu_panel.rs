use crate::hardware::gpu::GpuInfo;
use crate::ui::localization::Language;
use eframe::egui;
fn bytes(value: u64) -> String {
    if value < 1024 {
        return format!("{value} B");
    }
    if value < 1048576 {
        return format!("{:.2} KiB", value as f64 / 1024.0);
    }
    if value >= 1073741824 {
        format!("{:.2} GiB", value as f64 / 1073741824.0)
    } else {
        format!("{:.2} MiB", value as f64 / 1048576.0)
    }
}
fn property(ui: &mut egui::Ui, name: &str, value: impl std::fmt::Display) {
    ui.horizontal_wrapped(|ui| {
        ui.label(name);
        ui.strong(value.to_string());
    });
}
pub fn show(
    ui: &mut egui::Ui,
    gpu: &GpuInfo,
    selected: &mut usize,
    tab: &mut usize,
    lang: Language,
) {
    let orange = egui::Color32::from_rgb(255, 157, 56);
    ui.heading(egui::RichText::new(&gpu.name).color(orange).size(24.0));
    ui.label(if gpu.software_adapter {
        lang.tr("Software adapter", "Adattatore software")
    } else {
        lang.tr("Hardware adapter", "Adattatore hardware")
    });
    ui.horizontal_wrapped(|ui| {
        for (i, name) in [
            lang.tr("Overview", "Panoramica"),
            lang.tr("Architecture", "Architettura"),
            lang.tr("Memory", "Memoria"),
            lang.tr("Graphics APIs", "API grafiche"),
            "Driver",
        ]
        .iter()
        .enumerate()
        {
            ui.selectable_value(tab, i, *name);
        }
    });
    ui.separator();
    match *tab {
        0 => overview(ui, gpu, lang),
        1 => crate::ui::gpu_map::show(ui, gpu, selected, lang),
        2 => memory(ui, gpu, lang),
        3 => apis(ui, gpu, lang),
        4 => driver(ui, gpu, lang),
        _ => {
            *tab = 0;
        }
    }
}
fn hardware_details(ui: &mut egui::Ui, gpu: &GpuInfo, lang: Language) {
    ui.group(|ui| {
        property(ui, "Vendor ID", format!("{:04X}", gpu.vendor_id));
        property(ui, "Device ID", format!("{:04X}", gpu.device_id));
        property(ui, "Subsystem ID", format!("{:08X}", gpu.subsystem_id));
        property(
            ui,
            lang.tr("Revision", "Revisione"),
            format!("{:02X}", gpu.revision),
        );
    });
    if let Some(cl) = &gpu.opencl {
        ui.group(|ui| {
            if let Some(cu) = cl.compute_units {
                property(ui, lang.tr("Compute units", "Unita di calcolo"), cu);
            }
            if let Some(mhz) = cl.max_clock_mhz {
                property(
                    ui,
                    lang.tr("Reported maximum clock", "Frequenza massima dichiarata"),
                    format!("{mhz} MHz"),
                );
            }
        });
    }
    if let Some(n) = gpu.direct3d12.as_ref().and_then(|d| d.architecture.first()) {
        property(ui, "UMA", if n.uma { "Yes" } else { "No" });
    }
}
fn dxgi_memory_details(ui: &mut egui::Ui, gpu: &GpuInfo, lang: Language) {
    ui.group(|ui| {
        property(
            ui,
            lang.tr("Dedicated video memory", "Memoria video dedicata"),
            bytes(gpu.dedicated_video_memory),
        );
        property(
            ui,
            lang.tr("Shared system memory", "Memoria di sistema condivisa"),
            bytes(gpu.shared_system_memory),
        );
        property(
            ui,
            lang.tr("Dedicated system memory", "Memoria di sistema dedicata"),
            bytes(gpu.dedicated_system_memory),
        );
    });
    if let Some(s) = &gpu.memory_segments {
        for (name, budget) in [("Local", &s.local), ("Non-local", &s.non_local)] {
            if let Some(b) = budget {
                ui.group(|ui| {
                    ui.heading(name);
                    property(ui, "Budget", bytes(b.budget_bytes));
                    property(
                        ui,
                        lang.tr("Process usage", "Utilizzo del processo"),
                        bytes(b.current_usage_bytes),
                    );
                    if b.budget_bytes > 0 {
                        ui.add(
                            egui::ProgressBar::new(
                                (b.current_usage_bytes as f64 / b.budget_bytes as f64)
                                    .clamp(0.0, 1.0) as f32,
                            )
                            .show_percentage(),
                        );
                    }
                });
            }
        }
    }
    ui.small(lang.tr(
        "Memory budget and usage are detection-time snapshots.",
        "Budget e utilizzo della memoria rilevati al momento della scansione.",
    ));
}
fn api_summary(ui: &mut egui::Ui, gpu: &GpuInfo, lang: Language) {
    let na = lang.tr("Not detected", "Non rilevato");
    ui.group(|ui| {
        property(
            ui,
            "Direct3D 11",
            gpu.direct3d11
                .as_ref()
                .map(|d| d.feature_level.as_str())
                .unwrap_or(na),
        );
        property(
            ui,
            "Direct3D 12",
            gpu.direct3d12
                .as_ref()
                .and_then(|d| d.feature_level.as_deref())
                .unwrap_or(na),
        );
        property(
            ui,
            "Shader Model",
            gpu.direct3d12
                .as_ref()
                .and_then(|d| d.shader_model.as_deref())
                .unwrap_or(na),
        );
        property(
            ui,
            "Vulkan",
            gpu.vulkan
                .as_ref()
                .map(|d| d.api_version.as_str())
                .unwrap_or(na),
        );
        property(
            ui,
            "OpenCL",
            gpu.opencl
                .as_ref()
                .map(|d| d.version.as_str())
                .unwrap_or(na),
        );
    });
}
fn driver_details(ui: &mut egui::Ui, gpu: &GpuInfo, lang: Language) {
    let Some(d) = &gpu.driver else {
        ui.label(lang.tr(
            "Driver identity not matched",
            "Identita del driver non associata",
        ));
        return;
    };
    ui.group(|ui| {
        for (name, value) in [
            ("Manufacturer", &d.manufacturer),
            (lang.tr("Provider", "Fornitore"), &d.provider),
            (lang.tr("Version", "Versione"), &d.version),
            (lang.tr("Date", "Data"), &d.date),
        ] {
            property(ui, name, value.as_deref().unwrap_or("N/A"));
        }
    });
    egui::CollapsingHeader::new(lang.tr("PCI Hardware IDs", "Identificativi hardware PCI")).show(
        ui,
        |ui| {
            for id in &d.hardware_ids {
                ui.monospace(id);
            }
        },
    );
}
use crate::ui::components::{metric, panel, section};

fn overview(ui: &mut egui::Ui, gpu: &GpuInfo, lang: Language) {
    section(ui, lang.tr("Graphics profile", "Profilo grafico"));
    let na = lang.tr("Unavailable", "Non disponibile");
    let cl = gpu.opencl.as_ref();
    let units = cl
        .and_then(|d| d.compute_units)
        .map(|v| v.to_string())
        .unwrap_or_else(|| na.into());
    let clock = cl
        .and_then(|d| d.max_clock_mhz)
        .map(|v| format!("{:.2} GHz", v as f64 / 1000.0))
        .unwrap_or_else(|| na.into());
    ui.horizontal_wrapped(|ui| {
        metric(
            ui,
            lang.tr("Compute units", "Unita di calcolo"),
            &units,
            "OpenCL",
        );
        metric(
            ui,
            lang.tr("Maximum clock", "Clock massimo"),
            &clock,
            lang.tr("Driver reported", "Dichiarato dal driver"),
        );
        metric(
            ui,
            lang.tr("Dedicated memory", "Memoria dedicata"),
            &bytes(gpu.dedicated_video_memory),
            "DXGI",
        );
        metric(
            ui,
            lang.tr("Shared memory", "Memoria condivisa"),
            &bytes(gpu.shared_system_memory),
            "DXGI",
        );
    });
    section(
        ui,
        lang.tr("Graphics capabilities", "Funzionalita grafiche"),
    );
    ui.horizontal_wrapped(|ui| {
        if let Some(d) = &gpu.direct3d12 {
            metric(
                ui,
                "Direct3D 12",
                d.feature_level.as_deref().unwrap_or(na),
                "Feature Level",
            );
            metric(
                ui,
                "Shader Model",
                d.shader_model.as_deref().unwrap_or(na),
                "Direct3D 12",
            );
        }
        if let Some(v) = &gpu.vulkan {
            metric(ui, "Vulkan", &v.api_version, "Khronos API");
        }
        if let Some(c) = cl {
            metric(ui, "OpenCL", &c.version, "Compute API");
        }
    });
    section(
        ui,
        lang.tr("Hardware identification", "Identificazione hardware"),
    );
    panel().show(ui, |ui| {
        egui::CollapsingHeader::new(lang.tr("Technical specifications", "Specifiche tecniche"))
            .show(ui, |ui| hardware_details(ui, gpu, lang));
    });
}

fn memory(ui: &mut egui::Ui, gpu: &GpuInfo, lang: Language) {
    section(
        ui,
        lang.tr("Memory architecture", "Architettura della memoria"),
    );
    ui.horizontal_wrapped(|ui| {
        metric(
            ui,
            lang.tr("Dedicated memory", "Memoria dedicata"),
            &bytes(gpu.dedicated_video_memory),
            "DXGI",
        );
        metric(
            ui,
            lang.tr("Shared memory", "Memoria condivisa"),
            &bytes(gpu.shared_system_memory),
            "DXGI",
        );
        if let Some(cl) = &gpu.opencl {
            if let Some(c) = cl.memory.cache_bytes {
                metric(
                    ui,
                    lang.tr("Global cache", "Cache globale"),
                    &bytes(c),
                    "OpenCL",
                );
            }
            if let Some(l) = cl.local_memory_bytes {
                metric(
                    ui,
                    lang.tr("Local memory", "Memoria locale"),
                    &bytes(l),
                    "OpenCL",
                );
            }
        }
    });
    section(ui, lang.tr("DXGI Memory Budget", "Budget memoria DXGI"));
    panel().show(ui, |ui| {
        dxgi_memory_details(ui, gpu, lang);
    });
    vulkan_memory(ui, gpu, lang);
    opencl_memory(ui, gpu, lang);
}
fn vulkan_memory(ui: &mut egui::Ui, gpu: &GpuInfo, lang: Language) {
    let Some(v) = &gpu.vulkan else {
        return;
    };
    section(ui, lang.tr("Vulkan Memory Heaps", "Heap di memoria Vulkan"));
    ui.horizontal_wrapped(|ui| {
        for h in &v.memory.heaps {
            metric(
                ui,
                &format!("Heap {}", h.index),
                &bytes(h.size_bytes),
                if h.device_local {
                    lang.tr("Device local", "Locale al dispositivo")
                } else {
                    lang.tr("Non-device local", "Non locale al dispositivo")
                },
            );
        }
    });
    panel().show(ui, |ui| {
        egui::CollapsingHeader::new(lang.tr("Vulkan Memory Types", "Tipi di memoria Vulkan")).show(
            ui,
            |ui| {
                for t in &v.memory.types {
                    ui.group(|ui| {
                        ui.strong(format!("Type {} | Heap {}", t.index, t.heap_index));
                        property(
                            ui,
                            lang.tr("Device local", "Locale al dispositivo"),
                            t.device_local,
                        );
                        property(
                            ui,
                            lang.tr("Host visible", "Visibile alla CPU"),
                            t.host_visible,
                        );
                        property(
                            ui,
                            lang.tr("Host coherent", "Coerente con la CPU"),
                            t.host_coherent,
                        );
                        property(ui, lang.tr("Host cached", "Cache lato CPU"), t.host_cached);
                    });
                }
            },
        );
    });
}
fn opencl_memory(ui: &mut egui::Ui, gpu: &GpuInfo, lang: Language) {
    let Some(cl) = &gpu.opencl else {
        return;
    };
    section(
        ui,
        lang.tr("OpenCL Memory Capabilities", "Funzionalità memoria OpenCL"),
    );
    panel().show(ui, |ui| {
        for (name, value) in [
            (
                lang.tr("Global memory", "Memoria globale"),
                cl.global_memory_bytes,
            ),
            (
                lang.tr("Local memory", "Memoria locale"),
                cl.local_memory_bytes,
            ),
            (
                lang.tr("Maximum allocation", "Allocazione massima"),
                cl.memory.max_allocation_bytes,
            ),
            (
                lang.tr("Global cache", "Cache globale"),
                cl.memory.cache_bytes,
            ),
        ] {
            if let Some(v) = value {
                property(ui, name, bytes(v));
            }
        }
        if let Some(v) = cl.memory.cache_line_bytes {
            property(
                ui,
                lang.tr("Cache line", "Linea di cache"),
                format!("{v} B"),
            );
        }
        if let Some(v) = cl.memory.address_bits {
            property(ui, lang.tr("Address bits", "Bit di indirizzamento"), v);
        }
        if let Some(v) = cl.memory.unified_memory {
            property(ui, lang.tr("Unified memory", "Memoria unificata"), v);
        }
    });
}

fn capability(ui: &mut egui::Ui, name: &str, value: Option<bool>, lang: Language) {
    let (color, status) = match value {
        Some(true) => (
            egui::Color32::LIGHT_GREEN,
            lang.tr("Supported", "Supportato"),
        ),
        Some(false) => (
            egui::Color32::LIGHT_RED,
            lang.tr("Unsupported", "Non supportato"),
        ),
        None => (egui::Color32::GRAY, lang.tr("Unknown", "Sconosciuto")),
    };
    ui.horizontal_wrapped(|ui| {
        ui.colored_label(color, "●");
        ui.label(name);
        ui.colored_label(color, status);
    });
}
fn apis(ui: &mut egui::Ui, gpu: &GpuInfo, lang: Language) {
    section(
        ui,
        lang.tr("Graphics API capabilities", "Funzionalita API grafiche"),
    );
    panel().show(ui, |ui| api_summary(ui, gpu, lang));
    direct3d_features(ui, gpu, lang);
    vulkan_features(ui, gpu, lang);
    opencl_features(ui, gpu, lang);
}
fn direct3d_features(ui: &mut egui::Ui, gpu: &GpuInfo, lang: Language) {
    let Some(d) = &gpu.direct3d12 else {
        return;
    };
    let a = &d.advanced;
    section(
        ui,
        lang.tr(
            "Direct3D 12 Advanced Features",
            "Funzionalità avanzate Direct3D 12",
        ),
    );
    panel().show(ui, |ui| {
        for (name, value) in [
            (lang.tr("Wave Operations", "Operazioni Wave"), a.wave_ops),
            (
                lang.tr("Native 16-bit Operations", "Operazioni native a 16 bit"),
                a.native_16bit,
            ),
            ("FP64", a.fp64),
            ("INT64", a.int64),
        ] {
            capability(ui, name, value, lang);
        }
        ui.separator();
        for (name, value) in [
            ("Ray Tracing Tier", &a.raytracing_tier),
            ("Mesh Shader Tier", &a.mesh_shader_tier),
            ("Sampler Feedback Tier", &a.sampler_feedback_tier),
        ] {
            property(ui, name, value.as_deref().unwrap_or("N/A"));
        }

        for (name, value) in [
            ("Variable Rate Shading Tier", a.vrs_tier),
            ("Resource Binding Tier", a.resource_binding_tier),
            ("Resource Heap Tier", a.resource_heap_tier),
            ("Tiled Resources Tier", a.tiled_resources_tier),
            (
                "Conservative Rasterization Tier",
                a.conservative_rasterization_tier,
            ),
        ] {
            if let Some(v) = value {
                property(ui, name, v);
            }
        }
        ui.separator();
        for (name, value) in [
            ("Minimum Wave Lane Count", a.wave_lane_min),
            ("Maximum Wave Lane Count", a.wave_lane_max),
            ("Total Wave Lanes", a.total_lanes),
        ] {
            if let Some(v) = value {
                property(ui, name, v);
            }
        }
    });
}
fn vulkan_features(ui: &mut egui::Ui, gpu: &GpuInfo, lang: Language) {
    let Some(v) = &gpu.vulkan else {
        return;
    };
    let l = &v.limits;
    section(
        ui,
        lang.tr(
            "Vulkan Compute Capabilities",
            "Funzionalità di calcolo Vulkan",
        ),
    );
    ui.horizontal_wrapped(|ui| {
        metric(
            ui,
            lang.tr("Workgroup invocations", "Invocazioni per gruppo"),
            &l.max_compute_work_group_invocations.to_string(),
            "Vulkan",
        );
        metric(
            ui,
            "Shared memory",
            &bytes(u64::from(l.max_compute_shared_memory)),
            "Compute",
        );
        metric(
            ui,
            "Push constants",
            &bytes(u64::from(l.max_push_constants_size)),
            "Vulkan",
        );
        metric(
            ui,
            lang.tr("Device extensions", "Estensioni dispositivo"),
            &v.extensions.len().to_string(),
            lang.tr("Advertised extensions", "Estensioni dichiarate"),
        );
    });
    panel().show(ui, |ui| {
        egui::CollapsingHeader::new(lang.tr("Vulkan Queue Families", "Famiglie di code Vulkan"))
            .show(ui, |ui| {
                for q in &v.queues {
                    ui.group(|ui| {
                        ui.strong(format!(
                            "Queue family {} | {} queues",
                            q.index, q.queue_count
                        ));
                        for (name, value) in [
                            ("Graphics", q.graphics),
                            ("Compute", q.compute),
                            ("Transfer", q.transfer),
                            ("Sparse binding", q.sparse_binding),
                            ("Video decode", q.video_decode),
                            ("Video encode", q.video_encode),
                        ] {
                            property(ui, name, value);
                        }
                    });
                }
            });
    });
    panel().show(ui, |ui| {
        egui::CollapsingHeader::new(format!("Vulkan Extensions ({})", v.extensions.len())).show(
            ui,
            |ui| {
                for e in &v.extensions {
                    ui.monospace(e);
                }
            },
        );
    });
}
fn opencl_features(ui: &mut egui::Ui, gpu: &GpuInfo, lang: Language) {
    let Some(c) = &gpu.opencl else {
        return;
    };
    let f = &c.floating_point;
    section(
        ui,
        lang.tr(
            "OpenCL Compute Capabilities",
            "Funzionalità di calcolo OpenCL",
        ),
    );
    panel().show(ui, |ui| {
        for (name, value) in [
            ("FP16", f.fp16_flags),
            ("FP32", f.fp32_flags),
            ("FP64", f.fp64_flags),
        ] {
            capability(ui, name, value.map(|v| v != 0), lang);
        }
        ui.separator();
        for (name, value) in [
            (
                lang.tr(
                    "Native FP16 Vector Width",
                    "Larghezza vettoriale nativa FP16",
                ),
                f.native_fp16_width,
            ),
            (
                lang.tr(
                    "Native FP32 Vector Width",
                    "Larghezza vettoriale nativa FP32",
                ),
                f.native_fp32_width,
            ),
            (
                lang.tr(
                    "Native FP64 Vector Width",
                    "Larghezza vettoriale nativa FP64",
                ),
                f.native_fp64_width,
            ),
        ] {
            if let Some(v) = value {
                property(ui, name, v);
            }
        }
        if let Some(v) = c.max_work_group_size {
            property(
                ui,
                lang.tr(
                    "Maximum Workgroup Size",
                    "Dimensione massima gruppo di lavoro",
                ),
                v,
            );
        }
        property(
            ui,
            "OpenCL C",
            c.opencl_c_version.as_deref().unwrap_or("N/A"),
        );
    });
    panel().show(ui, |ui| {
        egui::CollapsingHeader::new(format!("OpenCL Extensions ({})", c.extensions.len())).show(
            ui,
            |ui| {
                for e in &c.extensions {
                    ui.monospace(e);
                }
            },
        );
    });
}

fn driver(ui: &mut egui::Ui, gpu: &GpuInfo, lang: Language) {
    section(ui, lang.tr("Graphics driver", "Driver grafico"));
    let na = lang.tr("Unavailable", "Non disponibile");
    if let Some(d) = &gpu.driver {
        ui.colored_label(
            egui::Color32::LIGHT_GREEN,
            lang.tr("Driver identified", "Driver identificato"),
        );
        ui.horizontal_wrapped(|ui| {
            metric(
                ui,
                lang.tr("Driver version", "Versione driver"),
                d.version.as_deref().unwrap_or(na),
                "SetupAPI",
            );
            metric(
                ui,
                lang.tr("Driver date", "Data driver"),
                d.date.as_deref().unwrap_or(na),
                "Windows",
            );
            metric(
                ui,
                lang.tr("Manufacturer", "Produttore"),
                d.manufacturer.as_deref().unwrap_or(na),
                "Hardware",
            );
            metric(
                ui,
                lang.tr("Provider", "Fornitore"),
                d.provider.as_deref().unwrap_or(na),
                "Driver",
            );
        });
    } else {
        ui.label(lang.tr(
            "Driver association unavailable",
            "Associazione driver non disponibile",
        ));
    }
    section(
        ui,
        lang.tr("Hardware identification", "Identificazione hardware"),
    );
    panel().show(ui, |ui| {
        property(ui, "Vendor ID", format!("{:04X}", gpu.vendor_id));
        property(ui, "Device ID", format!("{:04X}", gpu.device_id));
        property(ui, "Subsystem ID", format!("{:08X}", gpu.subsystem_id));
        property(
            ui,
            lang.tr("Revision", "Revisione"),
            format!("{:02X}", gpu.revision),
        );
    });
    section(
        ui,
        lang.tr(
            "Advanced driver information",
            "Informazioni avanzate driver",
        ),
    );
    panel().show(ui, |ui| {
        egui::CollapsingHeader::new(lang.tr("Native driver details", "Dettagli driver nativi"))
            .show(ui, |ui| driver_details(ui, gpu, lang));
    });
}
