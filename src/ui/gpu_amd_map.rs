use crate::hardware::gpu::GpuInfo;
use crate::ui::{
    components::{metric, panel, section},
    localization::Language,
};
use eframe::egui::{self, Align2, Color32, FontId, Sense, Stroke, StrokeKind, Vec2};
const RED: Color32 = Color32::from_rgb(220, 69, 69);
const ORANGE: Color32 = Color32::from_rgb(255, 157, 56);
const PANEL: Color32 = Color32::from_rgb(25, 35, 46);
fn number(v: Option<u32>) -> String {
    v.map(|n| n.to_string()).unwrap_or_else(|| "N/A".into())
}
fn draw_cu(ui: &mut egui::Ui, index: usize, selected: &mut usize, simd: Option<u32>) {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(108.0, 94.0), Sense::click());
    if response.clicked() {
        *selected = index;
    }
    let active = *selected == index;
    let color = if active { ORANGE } else { RED };
    let p = ui.painter();
    p.rect_filled(rect, 6.0, PANEL);
    p.rect_stroke(
        rect,
        6.0,
        Stroke::new(if active { 2.0 } else { 1.0 }, color),
        StrokeKind::Inside,
    );
    p.text(
        rect.center_top() + Vec2::new(0.0, 12.0),
        Align2::CENTER_CENTER,
        format!("CU {index}"),
        FontId::monospace(11.0),
        color,
    );
    if let Some(n) = simd.filter(|v| (1..=16).contains(v)) {
        for i in 0..n {
            let pos =
                rect.min + Vec2::new(10.0 + (i % 4) as f32 * 22.0, 28.0 + (i / 4) as f32 * 14.0);
            p.rect_filled(
                egui::Rect::from_min_size(pos, Vec2::new(18.0, 10.0)),
                2.0,
                RED,
            );
        }
    }
    response.on_hover_text(format!("Compute Unit {index}"));
}
pub fn show(ui: &mut egui::Ui, gpu: &GpuInfo, selected: &mut usize, lang: Language) {
    section(
        ui,
        lang.tr("AMD Compute Architecture", "Architettura di calcolo AMD"),
    );
    let Some(info) = gpu.amd_info() else {
        ui.label(lang.tr(
            "Detailed AMD topology unavailable",
            "Topologia AMD dettagliata non disponibile",
        ));
        return;
    };
    ui.horizontal_wrapped(|ui| {
        metric(
            ui,
            lang.tr("Architecture", "Architettura"),
            info.architecture
                .as_ref()
                .map(|a| a.generation)
                .unwrap_or("N/A"),
            "GFX IP",
        );
        metric(
            ui,
            "Active Compute Units",
            &number(info.active_compute_units),
            "Vulkan",
        );
        metric(
            ui,
            "Compute Units",
            &number(info.opencl_compute_units),
            "OpenCL",
        );
        metric(
            ui,
            lang.tr("Topology capacity", "Capacita topologica"),
            &number(info.topology_capacity),
            "Vulkan derived",
        );
    });
    core_summary(ui, &info, lang);
    let topology = gpu
        .vulkan
        .as_ref()
        .and_then(|v| v.amd_attributes.as_ref())
        .and_then(|a| a.topology.as_ref());
    let simd = topology.map(|t| t.simd_per_cu).filter(|v| *v > 0);
    if let Some(t) = topology {
        ui.horizontal_wrapped(|ui| {
            metric(
                ui,
                "Shader Engines",
                &t.shader_engines.to_string(),
                "Vulkan",
            );
            metric(
                ui,
                "Shader Arrays / Engine",
                &t.shader_arrays_per_engine.to_string(),
                "Vulkan",
            );
            metric(ui, "SIMD / CU", &number(simd), "Vulkan");
            metric(
                ui,
                "Wavefront Size",
                &t.wavefront_size.to_string(),
                "Vulkan",
            );
        });
    }
    if let Some(cu) = info.active_compute_units.filter(|v| (1..=512).contains(v)) {
        *selected = (*selected).min(cu as usize - 1);
        ui.horizontal_wrapped(|ui| {
            for i in 0..cu as usize {
                draw_cu(ui, i, selected, simd);
            }
        });
        ui.separator();
        ui.strong(format!("Compute Unit {}", *selected));
        ui.label(format!("SIMD / CU: {}", number(simd)));
    } else {
        ui.label(lang.tr(
            "Active CU topology unavailable or exceeds visualization limits",
            "Topologia CU attive non disponibile o oltre i limiti grafici",
        ));
    }
    panel().show(ui, |ui| {
        ui.set_min_width((ui.available_width() - 2.0).max(0.0));
        ui.vertical_centered(|ui| {
            ui.colored_label(
                RED,
                format!(
                    "DXGI VRAM | {:.2} GiB",
                    gpu.dedicated_video_memory as f64 / 1073741824.0
                ),
            );
            ui.label(format!(
                "Shared memory | {:.2} GiB",
                gpu.shared_system_memory as f64 / 1073741824.0
            ));
        });
    });
    ui.small(lang.tr(
        "Logical schematic of active compute units, not a physical die layout.",
        "Schema logico delle unita di calcolo attive, non disposizione fisica del chip.",
    ));
}

fn core_summary(
    ui: &mut egui::Ui,
    info: &crate::hardware::gpu_amd_fusion::AmdUnifiedInfo,
    lang: Language,
) {
    let c = info.core_counts.as_ref();
    let derived = lang.tr("Architecture derived", "Derivato dall architettura");
    ui.horizontal_wrapped(|ui| {
        metric(
            ui,
            "Stream Processors",
            &number(c.and_then(|v| v.stream_processors)),
            derived,
        );
        metric(
            ui,
            "Ray Accelerators",
            &number(c.and_then(|v| v.ray_accelerators)),
            derived,
        );
        metric(
            ui,
            "Work Group Processors",
            &number(c.and_then(|v| v.work_group_processors)),
            derived,
        );
        metric(
            ui,
            "AI Accelerators",
            &number(c.and_then(|v| v.ai_accelerators)),
            derived,
        );
    });
    if info.compute_unit_agreement == Some(false) {
        ui.colored_label(
            ORANGE,
            lang.tr(
                "OpenCL and Vulkan CU counts differ. Derived counts unavailable.",
                "Conteggi CU OpenCL e Vulkan differenti. Conteggi derivati non disponibili.",
            ),
        );
    }
}
