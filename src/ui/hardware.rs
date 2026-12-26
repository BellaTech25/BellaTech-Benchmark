use crate::hardware::{cache, cpu::CpuInfo, cpu_details::CpuDetails, ram, topology};
use crate::ui::localization::Language;
use eframe::egui;
pub struct HardwareInspector {
    gpu: crate::ui::gpu_inspector::GpuInspector,
    details: CpuDetails,
    cores: Result<Vec<topology::CoreInfo>, String>,
    caches: Result<Vec<cache::CacheInstance>, String>,
    tab: usize,
    selected_core: Option<usize>,
    memory: Result<ram::MemoryInfo, String>,
    selected_memory: Option<u16>,
}
impl Default for HardwareInspector {
    fn default() -> Self {
        Self {
            gpu: crate::ui::gpu_inspector::GpuInspector::default(),
            details: CpuDetails::detect(),
            cores: topology::detect(),
            caches: cache::detect(),
            tab: 0,
            selected_core: None,
            memory: ram::detect(),
            selected_memory: None,
        }
    }
}
impl HardwareInspector {
    pub fn gpu_busy(&self) -> bool {
        self.gpu.is_busy()
    }
    pub fn poll_gpu(&mut self) {
        self.gpu.poll()
    }
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        cpu: &CpuInfo,
        lang: Language,
        benchmark_active: bool,
    ) {
        ui.heading(
            egui::RichText::new("BellaTech Hardware Inspector")
                .color(egui::Color32::from_rgb(255, 157, 56))
                .size(26.0),
        );
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            for (i, name) in [
                "CPU",
                "RAM",
                "GPU",
                lang.tr("Mainboard", "Scheda madre"),
                lang.tr("Storage", "Archiviazione"),
                lang.tr("System", "Sistema"),
            ]
            .iter()
            .enumerate()
            {
                ui.selectable_value(&mut self.tab, i, *name);
            }
        });
        ui.separator();
        if self.tab == 0 {
            self.cpu_panel(ui, cpu, lang);
        } else if self.tab == 1 {
            match &self.memory {
                Ok(info) => crate::ui::ram_map::show(ui, info, &mut self.selected_memory, lang),
                Err(e) => {
                    ui.label(e);
                }
            }
        } else if self.tab == 2 {
            self.gpu.show(ui, lang, benchmark_active);
        } else {
            ui.label(lang.tr("Module under development", "Modulo in sviluppo"));
        }
    }
    fn cpu_panel(&mut self, ui: &mut egui::Ui, cpu: &CpuInfo, lang: Language) {
        let orange = egui::Color32::from_rgb(255, 157, 56);
        ui.group(|ui| {
            ui.heading(egui::RichText::new(&cpu.brand).color(orange).size(22.0));
            ui.label(format!("{} | {}", cpu.vendor, cpu.architecture));
            ui.add_space(8.0);
            ui.label(format!(
                "{}: {}",
                lang.tr("Physical cores", "Core fisici"),
                self.cores
                    .as_ref()
                    .map(|v| v.len().to_string())
                    .unwrap_or_else(|_| "N/A".into())
            ));
            ui.label(format!(
                "{}: {}",
                lang.tr("Logical processors", "Processori logici"),
                cpu.logical_processors
            ));
            ui.label(format!(
                "Family: {} | Model: {} | Stepping: {}",
                hex_id(self.details.family),
                hex_id(self.details.model),
                hex_id(self.details.stepping)
            ));
        });
        ui.add_space(12.0);
        ui.heading(lang.tr("Core topology", "Topologia dei core"));
        match &self.cores {
            Ok(cores) => crate::ui::cpu_map::show(
                ui,
                cores,
                self.caches.as_deref().unwrap_or(&[]),
                &mut self.selected_core,
                lang,
            ),
            Err(e) => {
                ui.label(e);
            }
        }
        ui.add_space(12.0);
        self.cache_panel(ui, lang);
        ui.add_space(12.0);
        ui.heading(lang.tr("Instruction sets", "Set di istruzioni"));
        ui.horizontal_wrapped(|ui| {
            for (name, supported) in [
                ("SSE2", cpu.sse2),
                ("SSE3", cpu.sse3),
                ("SSSE3", cpu.ssse3),
                ("SSE4.1", cpu.sse41),
                ("SSE4.2", cpu.sse42),
                ("AVX", cpu.avx),
                ("AVX2", cpu.avx2),
                ("AVX-512F", cpu.avx512f),
                ("AES", cpu.aes),
                ("FMA", cpu.fma),
            ] {
                ui.colored_label(
                    if supported {
                        egui::Color32::from_rgb(110, 220, 150)
                    } else {
                        egui::Color32::from_rgb(230, 110, 110)
                    },
                    format!("{} {}", name, if supported { "OK" } else { "N/A" }),
                );
            }
        });
    }
    fn cache_panel(&self, ui: &mut egui::Ui, lang: Language) {
        ui.heading(lang.tr("Cache hierarchy", "Gerarchia cache"));
        match &self.caches {
            Ok(caches) => {
                let summaries = cache::summarize(caches);
                let max = summaries
                    .iter()
                    .map(|s| s.total_bytes)
                    .max()
                    .unwrap_or(1)
                    .max(1);
                for summary in summaries {
                    ui.group(|ui| {
                        ui.label(format!(
                            "L{} {} | {} | {} {}",
                            summary.level,
                            summary.cache_type,
                            format_bytes(summary.total_bytes),
                            summary.instances,
                            lang.tr("instances", "istanze")
                        ));
                        ui.add(
                            egui::ProgressBar::new(summary.total_bytes as f32 / max as f32)
                                .fill(egui::Color32::from_rgb(255, 157, 56)),
                        );
                    });
                }
                egui::CollapsingHeader::new(
                    lang.tr("Individual cache instances", "Singole istanze cache"),
                )
                .show(ui, |ui| {
                    for c in caches {
                        ui.group(|ui| {
                            ui.label(format!(
                                "L{} {} | {} | {}-way | {} B",
                                c.level,
                                c.cache_type,
                                format_bytes(u64::from(c.size_bytes)),
                                c.associativity,
                                c.line_size
                            ));
                            let threads = c
                                .logical_processors
                                .iter()
                                .map(|(g, t)| format!("G{}:T{}", g, t))
                                .collect::<Vec<_>>()
                                .join(", ");
                            ui.small(threads);
                        });
                    }
                });
            }
            Err(e) => {
                ui.label(e);
            }
        }
    }
}
fn hex_id(value: Option<u8>) -> String {
    value
        .map(|v| format!("{:02X}h", v))
        .unwrap_or_else(|| "N/A".into())
}
fn format_bytes(bytes: u64) -> String {
    if bytes >= 1048576 {
        format!("{:.2} MiB", bytes as f64 / 1048576.0)
    } else {
        format!("{:.0} KiB", bytes as f64 / 1024.0)
    }
}
