use crate::hardware::ram::{MemoryDevice, MemoryInfo, form_factor_name, memory_type_name};
use crate::ui::localization::Language;
use eframe::egui;
fn capacity(value: Option<u64>) -> String {
    match value {
        Some(v) if v >= 1073741824 => format!("{:.2} GiB", v as f64 / 1073741824.0),
        Some(v) => format!("{:.2} MiB", v as f64 / 1048576.0),
        None => "N/A".into(),
    }
}
fn device_card(ui: &mut egui::Ui, d: &MemoryDevice, selected: &mut Option<u16>, lang: Language) {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(260.0, 170.0), egui::Sense::click());
    if response.clicked() {
        *selected = Some(d.handle);
    }
    let active = *selected == Some(d.handle);
    let color = if active {
        egui::Color32::from_rgb(255, 157, 56)
    } else {
        egui::Color32::from_rgb(135, 190, 240)
    };
    let p = ui.painter();
    p.rect_filled(rect, 8.0, egui::Color32::from_rgb(28, 36, 48));
    p.rect_stroke(
        rect,
        8.0,
        egui::Stroke::new(
            if active || response.hovered() {
                2.0
            } else {
                1.0
            },
            color,
        ),
        egui::StrokeKind::Inside,
    );
    let pcb = egui::Rect::from_min_size(rect.min + egui::vec2(15.0, 34.0), egui::vec2(230.0, 65.0));
    p.rect_filled(pcb, 4.0, egui::Color32::from_rgb(33, 68, 54));
    p.rect_stroke(
        pcb,
        4.0,
        egui::Stroke::new(1.0, egui::Color32::from_rgb(82, 131, 109)),
        egui::StrokeKind::Inside,
    );
    if d.installed == Some(true) {
        for i in 0..8 {
            let chip = egui::Rect::from_min_size(
                pcb.min + egui::vec2(9.0 + i as f32 * 27.0, 10.0),
                egui::vec2(22.0, 43.0),
            );
            p.rect_filled(chip, 2.0, egui::Color32::from_rgb(15, 20, 25));
            p.rect_stroke(
                chip,
                2.0,
                egui::Stroke::new(1.0, egui::Color32::DARK_GRAY),
                egui::StrokeKind::Inside,
            );
        }
    }
    for i in 0..44 {
        if i == 21 || i == 22 {
            continue;
        }
        let pin = egui::Rect::from_min_size(
            egui::pos2(pcb.left() + 6.0 + i as f32 * 5.0, pcb.bottom()),
            egui::vec2(3.0, 8.0),
        );
        p.rect_filled(pin, 0.0, egui::Color32::from_rgb(198, 164, 92));
    }
    p.text(
        egui::pos2(rect.center().x, rect.top() + 17.0),
        egui::Align2::CENTER_CENTER,
        d.locator.as_deref().unwrap_or("Memory device"),
        egui::FontId::proportional(13.0),
        color,
    );
    let name = match d.installed {
        Some(true) => format!(
            "{} | {}",
            capacity(d.capacity_bytes),
            memory_type_name(d.memory_type)
        ),
        Some(false) => lang.tr("Empty slot", "Slot vuoto").into(),
        None => lang.tr("Unknown status", "Stato sconosciuto").into(),
    };
    p.text(
        egui::pos2(rect.center().x, rect.top() + 125.0),
        egui::Align2::CENTER_CENTER,
        name,
        egui::FontId::proportional(17.0),
        egui::Color32::WHITE,
    );
    let speed = d
        .configured_speed_mts
        .map(|v| format!("{} MT/s", v))
        .unwrap_or_else(|| "N/A".into());
    p.text(
        egui::pos2(rect.center().x, rect.top() + 149.0),
        egui::Align2::CENTER_CENTER,
        format!("{} | {}", d.manufacturer.as_deref().unwrap_or("N/A"), speed),
        egui::FontId::proportional(12.0),
        egui::Color32::LIGHT_GRAY,
    );
}
pub fn show(ui: &mut egui::Ui, info: &MemoryInfo, selected: &mut Option<u16>, lang: Language) {
    ui.heading(
        egui::RichText::new(lang.tr(
            "Physical Memory Architecture",
            "Architettura della memoria fisica",
        ))
        .color(egui::Color32::from_rgb(255, 157, 56)),
    );
    if selected.is_none() {
        *selected = info
            .devices
            .iter()
            .find(|d| d.installed == Some(true))
            .or_else(|| info.devices.first())
            .map(|d| d.handle);
    }
    let installed = info
        .devices
        .iter()
        .try_fold(0u64, |sum, d| sum.checked_add(d.capacity_bytes?));
    let maximum = if info.arrays.is_empty() {
        None
    } else {
        info.arrays
            .iter()
            .try_fold(0u64, |sum, a| sum.checked_add(a.maximum_capacity_bytes?))
    };
    let occupied = info
        .devices
        .iter()
        .filter(|d| d.installed == Some(true))
        .count();
    let slots = if info.arrays.is_empty() {
        None
    } else {
        info.arrays
            .iter()
            .try_fold(0usize, |sum, a| sum.checked_add(usize::from(a.slots?)))
    };
    ui.horizontal_wrapped(|ui| {
        for (label, value) in [
            (lang.tr("Installed", "Installata"), capacity(installed)),
            (
                lang.tr("Firmware maximum", "Massimo firmware"),
                capacity(maximum),
            ),
            (
                lang.tr("Occupied slots", "Slot occupati"),
                format!(
                    "{} / {}",
                    occupied,
                    slots.map(|v| v.to_string()).unwrap_or_else(|| "N/A".into())
                ),
            ),
        ] {
            ui.group(|ui| {
                ui.vertical(|ui| {
                    ui.set_min_width(150.0);
                    ui.label(label);
                    ui.heading(value);
                });
            });
        }
    });
    if let (Some(i), Some(m)) = (installed, maximum)
        && m > 0
    {
        ui.add(
            egui::ProgressBar::new((i as f64 / m as f64).clamp(0.0, 1.0) as f32).text(format!(
                "{} / {}",
                capacity(Some(i)),
                capacity(Some(m))
            )),
        );
    }
    for array in &info.arrays {
        ui.add_space(12.0);
        ui.heading(format!(
            "{} 0x{:04X}",
            lang.tr("Physical Memory Array", "Array di memoria fisica"),
            array.handle
        ));
        ui.horizontal_wrapped(|ui| {
            for d in info
                .devices
                .iter()
                .filter(|d| d.array_handle == Some(array.handle))
            {
                device_card(ui, d, selected, lang);
            }
        });
    }
    ui.horizontal_wrapped(|ui| {
        for d in info
            .devices
            .iter()
            .filter(|d| !info.arrays.iter().any(|a| Some(a.handle) == d.array_handle))
        {
            device_card(ui, d, selected, lang);
        }
    });
    ui.add_space(12.0);
    if let Some(d) = info.devices.iter().find(|d| Some(d.handle) == *selected) {
        device_details(ui, d, lang);
    }
}
fn value<T: std::fmt::Display>(v: Option<T>, unit: &str) -> String {
    v.map(|n| format!("{}{}", n, unit))
        .unwrap_or_else(|| "N/A".into())
}
fn device_details(ui: &mut egui::Ui, d: &MemoryDevice, lang: Language) {
    ui.group(|ui| {
        ui.set_min_width((ui.available_width() - 12.0).max(0.0));
        ui.heading(
            egui::RichText::new(lang.tr("Selected memory device", "Modulo di memoria selezionato"))
                .color(egui::Color32::from_rgb(255, 157, 56)),
        );
        egui::Grid::new("memory_device_details")
            .num_columns(2)
            .striped(true)
            .show(ui, |ui| {
                let fields = [
                    (
                        lang.tr("Manufacturer", "Produttore"),
                        value(d.manufacturer.as_deref(), ""),
                    ),
                    (
                        lang.tr("Part Number", "Codice prodotto"),
                        value(d.part_number.as_deref(), ""),
                    ),
                    (lang.tr("Capacity", "Capacita"), capacity(d.capacity_bytes)),
                    (
                        lang.tr("Memory type", "Tipo di memoria"),
                        memory_type_name(d.memory_type).into(),
                    ),
                    (
                        lang.tr("Form factor", "Formato"),
                        form_factor_name(d.form_factor).into(),
                    ),
                    (
                        lang.tr("Rated speed", "Velocita nominale"),
                        value(d.speed_mts, " MT/s"),
                    ),
                    (
                        lang.tr("Configured speed", "Velocita configurata"),
                        value(d.configured_speed_mts, " MT/s"),
                    ),
                    (lang.tr("Voltage", "Tensione"), value(d.voltage_mv, " mV")),
                    ("Ranks", value(d.ranks, "")),
                    (
                        lang.tr("Data width", "Larghezza dati"),
                        value(d.data_width, " bit"),
                    ),
                    (
                        lang.tr("Total width", "Larghezza totale"),
                        value(d.total_width, " bit"),
                    ),
                    (
                        lang.tr("Device locator", "Posizione"),
                        value(d.locator.as_deref(), ""),
                    ),
                    ("Bank", value(d.bank.as_deref(), "")),
                ];
                for (label, val) in fields {
                    ui.label(label);
                    ui.label(val);
                    ui.end_row();
                }
            });
    });
}
