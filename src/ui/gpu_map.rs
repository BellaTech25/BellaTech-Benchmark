use crate::hardware::gpu::GpuInfo;
use eframe::egui::{self, Align2, Color32, FontId, Sense, Stroke, StrokeKind, Vec2};
const ORANGE: Color32 = Color32::from_rgb(255, 157, 56);
const BLUE: Color32 = Color32::from_rgb(66, 110, 153);
const PANEL: Color32 = Color32::from_rgb(25, 35, 46);
pub fn show(ui: &mut egui::Ui, gpu: &GpuInfo, selected: &mut usize, lang: Language) {
    if gpu.vendor_id == 0x1002 && !gpu.software_adapter {
        crate::ui::gpu_amd_map::show(ui, gpu, selected, lang);
        return;
    }
    if let Some(nvidia) = &gpu.nvidia {
        crate::ui::gpu_nvidia_map::show(ui, nvidia, selected, lang);
        return;
    }
    section(
        ui,
        lang.tr("GPU Compute Architecture", "Architettura di calcolo GPU"),
    );
    let Some(t) = gpu.opencl.as_ref().and_then(|d| d.intel_topology.as_ref()) else {
        ui.label(lang.tr(
            "Detailed GPU topology unavailable.",
            "Topologia GPU dettagliata non disponibile.",
        ));
        return;
    };
    let (Some(slices), Some(subs), Some(eus)) =
        (t.slices, t.subslices_per_slice, t.eus_per_subslice)
    else {
        ui.label(lang.tr("Incomplete topology.", "Topologia incompleta."));
        return;
    };
    if !(1..=64).contains(&slices)
        || !(1..=128).contains(&subs)
        || !(1..=128).contains(&eus)
        || slices * subs > 512
    {
        ui.label(lang.tr(
            "Topology exceeds visualization limits.",
            "Topologia oltre i limiti di visualizzazione.",
        ));
        return;
    }
    architecture_summary(ui, slices, subs, eus, t.threads_per_eu, lang);
    let total = (slices * subs) as usize;
    *selected = (*selected).min(total - 1);
    for slice in 0..slices {
        ui.group(|ui| {
            ui.colored_label(ORANGE, format!("SLICE {slice}"));
            ui.horizontal_wrapped(|ui| {
                for sub in 0..subs {
                    let index = (slice * subs + sub) as usize;
                    let (rect, response) =
                        ui.allocate_exact_size(Vec2::new(108.0, 94.0), Sense::click());
                    if response.clicked() {
                        *selected = index;
                    }
                    let active = *selected == index;
                    let color = if active { ORANGE } else { BLUE };
                    let painter = ui.painter();
                    painter.rect_filled(rect, 6.0, PANEL);
                    painter.rect_stroke(
                        rect,
                        6.0,
                        Stroke::new(if active { 2.0 } else { 1.0 }, color),
                        StrokeKind::Inside,
                    );
                    painter.text(
                        rect.center_top() + Vec2::new(0.0, 12.0),
                        Align2::CENTER_CENTER,
                        format!("SS {sub}"),
                        FontId::monospace(11.0),
                        color,
                    );
                    let cols = (eus as f32).sqrt().ceil() as u32;
                    let rows = eus.div_ceil(cols);
                    let w = 88.0 / cols as f32;
                    let h = 58.0 / rows as f32;
                    for eu in 0..eus {
                        let pos = rect.min
                            + Vec2::new(
                                10.0 + (eu % cols) as f32 * w,
                                26.0 + (eu / cols) as f32 * h,
                            );
                        let r = egui::Rect::from_min_size(
                            pos,
                            Vec2::new((w - 2.0).max(1.0), (h - 2.0).max(1.0)),
                        );
                        painter.rect_filled(r, 2.0, color);
                    }
                    response.on_hover_text(format!(
                        "Slice {slice} / Subslice {sub}\n{eus} Execution Units"
                    ));
                }
            });
        });
    }
    ui.separator();
    memory_interface(ui, gpu, lang);
    section(
        ui,
        lang.tr("Selected GPU component", "Componente GPU selezionato"),
    );
    ui.label(format!("Slice: {}", *selected / subs as usize));
    ui.label(format!("Subslice: {}", *selected % subs as usize));
    ui.label(format!("Execution Units: {eus}"));
    if let Some(threads) = t.threads_per_eu {
        ui.label(format!("Threads per EU: {threads}"));
        ui.label(format!(
            "Hardware thread slots: {}",
            u64::from(eus) * u64::from(threads)
        ));
    }
    ui.small(lang.tr(
        "Logical topology - not a physical die layout.",
        "Topologia logica - non rappresenta la disposizione fisica del chip.",
    ));
}
use crate::ui::components::{metric, panel, section};

fn architecture_summary(
    ui: &mut egui::Ui,
    slices: u32,
    subs: u32,
    eus: u32,
    threads: Option<u32>,
    lang: Language,
) {
    let units = u64::from(slices) * u64::from(subs) * u64::from(eus);
    ui.horizontal_wrapped(|ui| {
        metric(ui, "Slices", &slices.to_string(), "GPU");
        metric(
            ui,
            "Subslices",
            &(slices * subs).to_string(),
            lang.tr("Compute clusters", "Cluster di calcolo"),
        );
        metric(
            ui,
            lang.tr("Execution Units", "Unità di esecuzione"),
            &units.to_string(),
            lang.tr("Intel architecture", "Architettura Intel"),
        );
        if let Some(t) = threads {
            metric(
                ui,
                lang.tr("Hardware thread slots", "Slot thread hardware"),
                &(units * u64::from(t)).to_string(),
                lang.tr("Theoretical capacity", "Capacità teorica"),
            );
        }
    });
    ui.add_space(12.0);
}

fn memory_interface(ui: &mut egui::Ui, gpu: &GpuInfo, lang: Language) {
    panel().show(ui, |ui| {
        ui.set_min_width((ui.available_width() - 2.0).max(0.0));
        ui.vertical_centered(|ui| {
            if let Some(cache) = gpu.opencl.as_ref().and_then(|d| d.memory.cache_bytes) {
                ui.colored_label(
                    BLUE,
                    format!(
                        "{} | {:.2} MiB",
                        lang.tr("Global memory cache", "Cache memoria globale"),
                        cache as f64 / 1048576.0
                    ),
                );
            }
            ui.separator();
            ui.colored_label(
                ORANGE,
                format!(
                    "{} | {:.2} GiB",
                    lang.tr("Shared system memory", "Memoria di sistema condivisa"),
                    gpu.shared_system_memory as f64 / 1073741824.0
                ),
            );
        });
    });
}
use crate::ui::localization::Language;
