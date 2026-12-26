use crate::ui::{
    gpu_panel,
    gpu_worker::{GpuSnapshot, GpuWorker},
    localization::Language,
};
use eframe::egui;
#[derive(Default)]
pub struct GpuInspector {
    worker: Option<GpuWorker>,
    snapshot: Option<GpuSnapshot>,
    error: Option<String>,
    adapter: usize,
    component: usize,
    tab: usize,
}
impl GpuInspector {
    pub fn is_busy(&self) -> bool {
        self.worker.is_some()
    }
    fn start(&mut self) {
        if self.is_busy() {
            return;
        }
        self.error = None;
        match GpuWorker::start() {
            Ok(w) => self.worker = Some(w),
            Err(e) => self.error = Some(e),
        }
    }
    pub fn poll(&mut self) {
        if let Some(result) = self.worker.as_ref().and_then(|w| w.poll()) {
            self.worker = None;
            match result {
                Ok(s) => {
                    self.snapshot = Some(s);
                    self.adapter = 0;
                    self.component = 0;
                }
                Err(e) => self.error = Some(e),
            }
        }
    }
    pub fn show(&mut self, ui: &mut egui::Ui, lang: Language, benchmark_active: bool) {
        self.poll();
        if self.snapshot.is_none() && self.error.is_none() && !self.is_busy() && !benchmark_active {
            self.start();
        }
        ui.horizontal(|ui| {
            if ui
                .add_enabled(
                    !self.is_busy() && !benchmark_active,
                    egui::Button::new(lang.tr("Refresh GPU", "Aggiorna GPU")),
                )
                .clicked()
            {
                self.start();
            }
        });
        if self.is_busy() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(lang.tr(
                    "Detecting graphics hardware...",
                    "Rilevamento hardware grafico...",
                ));
            });
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(100));
        }
        if benchmark_active {
            ui.small(lang.tr(
                "GPU scanning disabled during benchmark.",
                "Scansione GPU disabilitata durante il benchmark.",
            ));
        }
        if let Some(e) = &self.error {
            ui.colored_label(egui::Color32::LIGHT_RED, e);
        }
        let Some(snapshot) = &self.snapshot else {
            return;
        };
        match &snapshot.inventory {
            Ok(inventory) => {
                let adapters = &inventory.adapters;
                if adapters.is_empty() {
                    ui.label(lang.tr("No adapters detected", "Nessun adattatore rilevato"));
                } else {
                    self.adapter = self.adapter.min(adapters.len() - 1);
                    let previous = self.adapter;
                    egui::ComboBox::from_id_salt("gpu_adapter_selector")
                        .selected_text(&adapters[self.adapter].name)
                        .show_ui(ui, |ui| {
                            for (i, g) in adapters.iter().enumerate() {
                                let name = if g.software_adapter {
                                    format!("{} [Software]", g.name)
                                } else {
                                    g.name.clone()
                                };
                                ui.selectable_value(&mut self.adapter, i, name);
                            }
                        });
                    if previous != self.adapter {
                        self.component = 0;
                    }
                    ui.separator();
                    gpu_panel::show(
                        ui,
                        &adapters[self.adapter],
                        &mut self.component,
                        &mut self.tab,
                        lang,
                    );
                }
                egui::CollapsingHeader::new(lang.tr("Runtime Diagnostics", "Diagnostica runtime"))
                    .show(ui, |ui| {
                        let d = &inventory.diagnostics;
                        let total = inventory.nvidia_adapter_count();
                        let matched = inventory.nvidia_matched_count();
                        if !d.nvidia_present {
                            ui.label(lang.tr("CUDA: Not applicable", "CUDA: Non applicabile"));
                        } else if let Some(e) = &d.nvidia_error {
                            ui.colored_label(egui::Color32::LIGHT_RED, format!("CUDA: {e}"));
                        } else {
                            if matched < total || total == 0 {
                                ui.colored_label(
                                    egui::Color32::YELLOW,
                                    format!(
                                        "CUDA: {} ({matched}/{total})",
                                        lang.tr(
                                            "Incomplete association",
                                            "Associazione incompleta"
                                        )
                                    ),
                                );
                            } else {
                                ui.colored_label(
                                    egui::Color32::LIGHT_GREEN,
                                    format!("CUDA: OK ({matched}/{total})"),
                                );
                            }
                        }
                        for (name, error) in [
                            ("SetupAPI", &d.driver_error),
                            ("Vulkan", &d.vulkan_error),
                            ("OpenCL", &d.opencl_error),
                        ] {
                            match error {
                                Some(e) => {
                                    ui.colored_label(
                                        egui::Color32::LIGHT_RED,
                                        format!("{name}: {e}"),
                                    );
                                }
                                None => {
                                    ui.colored_label(
                                        egui::Color32::LIGHT_GREEN,
                                        format!("{name}: OK"),
                                    );
                                }
                            }
                        }
                    });
            }
            Err(e) => {
                ui.colored_label(egui::Color32::LIGHT_RED, e);
            }
        }
        egui::CollapsingHeader::new(
            lang.tr("OpenGL - Default Context", "OpenGL - Contesto predefinito"),
        )
        .show(ui, |ui| match &snapshot.opengl {
            Ok(gl) => {
                ui.strong(&gl.renderer);
                ui.label(&gl.vendor);
                ui.label(&gl.version);
                ui.label(format!(
                    "GLSL: {}",
                    gl.glsl_version.as_deref().unwrap_or("N/A")
                ));
                ui.label(format!(
                    "Profile: {}",
                    gl.profile.as_deref().unwrap_or("N/A")
                ));
                ui.label(format!("Extensions: {}", gl.extensions.len()));
            }
            Err(e) => {
                ui.label(e);
            }
        });
    }
}
