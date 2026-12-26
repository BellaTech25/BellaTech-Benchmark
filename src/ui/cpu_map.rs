use crate::hardware::{cache::CacheInstance, topology::CoreInfo};
use crate::ui::localization::Language;
use eframe::egui;
fn size(bytes: u32) -> String {
    if bytes >= 1048576 {
        format!("{:.2} MiB", bytes as f64 / 1048576.0)
    } else {
        format!("{} KiB", bytes / 1024)
    }
}
fn belongs(core: &CoreInfo, cache: &CacheInstance) -> bool {
    core.logical_processors.iter().any(|t| {
        cache
            .logical_processors
            .contains(&(core.processor_group, *t))
    })
}
fn core_card(ui: &mut egui::Ui, core: &CoreInfo, selected: &mut Option<usize>, min: u8, max: u8) {
    let performance = min != max && core.efficiency_class == max;
    let efficiency = min != max && core.efficiency_class == min;
    let color = if performance {
        egui::Color32::from_rgb(255, 157, 56)
    } else {
        egui::Color32::from_rgb(135, 190, 240)
    };
    let name = if performance {
        "P-Core"
    } else if efficiency {
        "E-Core"
    } else {
        "Core"
    };
    let (rect, response) = ui.allocate_exact_size(egui::vec2(136.0, 108.0), egui::Sense::click());
    if response.clicked() {
        *selected = Some(core.physical_id);
    }
    let active = *selected == Some(core.physical_id);
    let painter = ui.painter();
    let fill = if active || response.hovered() {
        color.gamma_multiply(0.30)
    } else {
        egui::Color32::from_rgb(28, 36, 48)
    };
    painter.rect_filled(rect, 8.0, fill);
    painter.rect_stroke(
        rect,
        8.0,
        egui::Stroke::new(if active { 2.0 } else { 1.0 }, color),
        egui::StrokeKind::Inside,
    );
    painter.text(
        egui::pos2(rect.center().x, rect.top() + 17.0),
        egui::Align2::CENTER_CENTER,
        format!("{} {}", name, core.physical_id),
        egui::FontId::proportional(15.0),
        color,
    );
    let count = core.logical_processors.len().max(1);
    let width = (rect.width() - 20.0) / count as f32;
    for (i, t) in core.logical_processors.iter().enumerate() {
        let r = egui::Rect::from_min_size(
            egui::pos2(rect.left() + 10.0 + i as f32 * width, rect.top() + 35.0),
            egui::vec2((width - 4.0).max(1.0), 39.0),
        );
        painter.rect_filled(r, 5.0, color.gamma_multiply(0.35));
        painter.text(
            r.center(),
            egui::Align2::CENTER_CENTER,
            format!("T{}", t),
            egui::FontId::proportional(14.0),
            egui::Color32::WHITE,
        );
    }
    painter.text(
        egui::pos2(rect.center().x, rect.bottom() - 15.0),
        egui::Align2::CENTER_CENTER,
        format!(
            "G{} | Class {}",
            core.processor_group, core.efficiency_class
        ),
        egui::FontId::proportional(11.0),
        egui::Color32::LIGHT_GRAY,
    );
    response.on_hover_text(format!("Core {} | SMT: {}", core.physical_id, core.smt));
}
pub fn show(
    ui: &mut egui::Ui,
    cores: &[CoreInfo],
    caches: &[CacheInstance],
    selected: &mut Option<usize>,
    lang: Language,
) {
    if cores.is_empty() {
        ui.label("N/A");
        return;
    }
    if selected.is_none() {
        *selected = Some(cores[0].physical_id);
    }
    let min = cores.iter().map(|c| c.efficiency_class).min().unwrap_or(0);
    let max = cores.iter().map(|c| c.efficiency_class).max().unwrap_or(0);
    ui.label(lang.tr(
        "Select a core to inspect its architecture",
        "Seleziona un core per esplorarne la struttura",
    ));
    let mut displayed = std::collections::BTreeSet::new();
    let mut classes: Vec<u8> = cores.iter().map(|c| c.efficiency_class).collect();
    classes.sort_unstable();
    classes.dedup();
    classes.reverse();
    for class in classes {
        let members: Vec<_> = cores
            .iter()
            .filter(|c| c.efficiency_class == class)
            .collect();
        let threads: usize = members.iter().map(|c| c.logical_processors.len()).sum();
        let performance = min != max && class == max;
        let name = if min == max {
            lang.tr("Processor Cores", "Core del processore")
        } else if performance {
            lang.tr("Performance Cores", "Core ad alte prestazioni")
        } else if class == min {
            lang.tr("Efficiency Cores", "Core ad alta efficienza")
        } else {
            lang.tr("Other Cores", "Altri core")
        };
        let color = if performance {
            egui::Color32::from_rgb(255, 157, 56)
        } else {
            egui::Color32::from_rgb(135, 190, 240)
        };
        ui.add_space(12.0);
        ui.heading(
            egui::RichText::new(format!(
                "{} | {} core | {} thread",
                name,
                members.len(),
                threads
            ))
            .color(color),
        );
        ui.horizontal_wrapped(|ui| {
            for l2 in caches.iter().filter(|c| c.level == 2) {
                let cluster: Vec<_> = members
                    .iter()
                    .copied()
                    .filter(|c| belongs(c, l2) && !displayed.contains(&c.physical_id))
                    .collect();
                if cluster.is_empty() {
                    continue;
                }
                let width =
                    (cluster.len() as f32 * 144.0 + 12.0).min(ui.available_width().max(156.0));
                ui.group(|ui| {
                    ui.vertical(|ui| {
                        ui.set_width(width);
                        ui.horizontal_wrapped(|ui| {
                            for core in &cluster {
                                core_card(ui, core, selected, min, max);
                                displayed.insert(core.physical_id);
                            }
                        });
                        ui.add_space(4.0);
                        ui.separator();
                        ui.colored_label(color, format!("L2 | {}", size(l2.size_bytes)));
                        ui.small(format!(
                            "{}-way | {} thread",
                            l2.associativity,
                            l2.logical_processors.len()
                        ));
                    });
                });
            }
            for core in members
                .iter()
                .filter(|c| !displayed.contains(&c.physical_id))
            {
                core_card(ui, core, selected, min, max);
            }
        });
        ui.add_space(8.0);
    }

    for l3 in caches.iter().filter(|c| c.level == 3) {
        ui.group(|ui| {
            ui.set_min_width((ui.available_width() - 12.0).max(0.0));
            ui.heading(
                egui::RichText::new(format!("L3 CACHE | {}", size(l3.size_bytes)))
                    .color(egui::Color32::from_rgb(255, 157, 56)),
            );
            ui.label(format!(
                "{} {} | {}-way | {} B",
                l3.logical_processors.len(),
                lang.tr("logical processors", "processori logici"),
                l3.associativity,
                l3.line_size
            ));
        });
    }
    ui.add_space(12.0);
    if let Some(core) = cores.iter().find(|c| Some(c.physical_id) == *selected) {
        ui.group(|ui| {
            ui.set_min_width((ui.available_width() - 12.0).max(0.0));
            ui.heading(format!(
                "{} {}",
                lang.tr("Selected core", "Core selezionato"),
                core.physical_id
            ));
            ui.label(format!(
                "{}: {}",
                lang.tr("Efficiency class", "Classe di efficienza"),
                core.efficiency_class
            ));
            ui.label(format!(
                "SMT: {}",
                if core.smt {
                    lang.tr("Enabled", "Attivo")
                } else {
                    lang.tr("Not present", "Non presente")
                }
            ));
            ui.label(format!(
                "{}: {:?}",
                lang.tr("Logical processors", "Processori logici"),
                core.logical_processors
            ));
            ui.label(format!("Processor group: {}", core.processor_group));
            ui.separator();
            for cache in caches.iter().filter(|c| belongs(core, c)) {
                ui.label(format!(
                    "L{} {} | {} | {}-way | {} B | {} {}",
                    cache.level,
                    cache.cache_type,
                    size(cache.size_bytes),
                    cache.associativity,
                    cache.line_size,
                    cache.logical_processors.len(),
                    lang.tr("threads", "thread")
                ));
            }
        });
    }
}
