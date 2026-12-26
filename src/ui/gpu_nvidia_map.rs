use crate::hardware::gpu_nvidia::NvidiaDevice;
use crate::ui::{
    components::{metric, panel, section},
    localization::Language,
};
use eframe::egui::{self, Align2, Color32, FontId, Sense, Stroke, StrokeKind, Vec2};
const GREEN: Color32 = Color32::from_rgb(118, 185, 0);
const ORANGE: Color32 = Color32::from_rgb(255, 157, 56);
const BLUE: Color32 = Color32::from_rgb(87, 158, 232);
const PANEL: Color32 = Color32::from_rgb(25, 35, 46);
fn number(value: Option<u32>) -> String {
    value.map(|v| v.to_string()).unwrap_or_else(|| "N/A".into())
}
fn summary(ui: &mut egui::Ui, gpu: &NvidiaDevice, lang: Language) {
    let counts = gpu.core_counts.as_ref();
    let derived = lang.tr("Architecture derived", "Derivato dall architettura");
    ui.horizontal_wrapped(|ui| {
        metric(
            ui,
            "CUDA Cores",
            &number(counts.and_then(|c| c.cuda_cores)),
            derived,
        );
        metric(
            ui,
            "RT Cores",
            &number(counts.and_then(|c| c.rt_cores)),
            derived,
        );
        metric(
            ui,
            "Tensor Cores",
            &number(counts.and_then(|c| c.tensor_cores)),
            derived,
        );
        metric(
            ui,
            "Streaming Multiprocessors",
            &number(gpu.multiprocessors),
            "CUDA Driver API",
        );
        metric(
            ui,
            lang.tr("Architecture", "Architettura"),
            gpu.architecture.as_ref().map(|a| a.name).unwrap_or("N/A"),
            derived,
        );
        let cc = gpu
            .compute_major
            .zip(gpu.compute_minor)
            .map(|(a, b)| format!("{a}.{b}"))
            .unwrap_or_else(|| "N/A".into());
        metric(ui, "Compute Capability", &cc, "CUDA");
    });
    ui.add_space(12.0);
}
fn draw_sm(ui: &mut egui::Ui, index: usize, selected: &mut usize, cuda: u32, rt: u32, tensor: u32) {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(108.0, 94.0), Sense::click());
    if response.clicked() {
        *selected = index;
    }
    let active = *selected == index;
    let color = if active { ORANGE } else { GREEN };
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
        format!("SM {index}"),
        FontId::monospace(11.0),
        color,
    );
    let blocks = cuda.div_ceil(16).min(16);
    for i in 0..blocks {
        let pos = rect.min + Vec2::new(10.0 + (i % 8) as f32 * 11.0, 26.0 + (i / 8) as f32 * 13.0);
        p.rect_filled(
            egui::Rect::from_min_size(pos, Vec2::new(9.0, 10.0)),
            2.0,
            GREEN,
        );
    }
    for i in 0..rt.min(4) {
        let pos = rect.min + Vec2::new(10.0 + i as f32 * 10.0, 58.0);
        p.rect_filled(
            egui::Rect::from_min_size(pos, Vec2::new(8.0, 12.0)),
            2.0,
            ORANGE,
        );
    }
    for i in 0..tensor.min(8) {
        let pos = rect.min + Vec2::new(10.0 + i as f32 * 11.0, 76.0);
        p.rect_filled(
            egui::Rect::from_min_size(pos, Vec2::new(9.0, 10.0)),
            2.0,
            BLUE,
        );
    }
    response.on_hover_text(format!("Streaming Multiprocessor {index}"));
}
fn memory_interface(ui: &mut egui::Ui, gpu: &NvidiaDevice, lang: Language) {
    panel().show(ui, |ui| {
        ui.set_min_width((ui.available_width() - 2.0).max(0.0));
        ui.vertical_centered(|ui| {
            if let Some(v) = gpu.l2_cache_bytes {
                ui.colored_label(BLUE, format!("L2 CACHE | {:.2} MiB", v as f64 / 1048576.0));
            }
            ui.separator();
            if let Some(v) = gpu.memory_bus_bits {
                ui.colored_label(
                    ORANGE,
                    format!(
                        "{} | {v}-bit",
                        lang.tr("Memory interface", "Interfaccia memoria")
                    ),
                );
            }
            if let Some(v) = gpu.global_memory_bytes {
                ui.label(format!("CUDA VRAM | {:.2} GiB", v as f64 / 1073741824.0));
            }
        });
    });
}
pub fn show(ui: &mut egui::Ui, gpu: &NvidiaDevice, selected: &mut usize, lang: Language) {
    section(
        ui,
        lang.tr(
            "NVIDIA Compute Architecture",
            "Architettura di calcolo NVIDIA",
        ),
    );
    summary(ui, gpu, lang);
    let Some(sm) = gpu.multiprocessors.filter(|v| (1..=512).contains(v)) else {
        ui.label(lang.tr(
            "Topology unavailable or exceeds visualization limits",
            "Topologia non disponibile o oltre i limiti grafici",
        ));
        memory_interface(ui, gpu, lang);
        return;
    };
    *selected = (*selected).min(sm as usize - 1);
    let cuda = gpu.architecture.as_ref().map(|a| a.cuda_cores_per_sm);
    let counts = gpu.core_counts.as_ref();
    let rt = counts.and_then(|c| c.rt_cores).map(|v| v / sm);
    let tensor = counts.and_then(|c| c.tensor_cores).map(|v| v / sm);
    ui.horizontal_wrapped(|ui| {
        for i in 0..sm as usize {
            draw_sm(
                ui,
                i,
                selected,
                cuda.unwrap_or(0),
                rt.unwrap_or(0),
                tensor.unwrap_or(0),
            );
        }
    });
    ui.separator();
    memory_interface(ui, gpu, lang);
    section(
        ui,
        lang.tr("Selected GPU component", "Componente GPU selezionato"),
    );
    ui.strong(format!("Streaming Multiprocessor {}", *selected));
    ui.label(format!("CUDA Cores / SM: {}", number(cuda)));
    ui.label(format!("RT Cores / SM: {}", number(rt)));
    ui.label(format!("Tensor Cores / SM: {}", number(tensor)));
    ui.label(format!("Warp size: {}", number(gpu.warp_size)));
    ui.label(format!(
        "Max threads / SM: {}",
        number(gpu.max_threads_per_sm)
    ));
    ui.small(lang.tr("Logical schematic. Core counts are architecture-derived; unknown units are not drawn.","Schema logico. Conteggi derivati dall architettura; le unita sconosciute non sono disegnate."));
}
