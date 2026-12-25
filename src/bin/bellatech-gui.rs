#![windows_subsystem = "windows"]
use bellatech_benchmark::cloud::worker::{CloudSnapshot, CloudWorker};
use bellatech_benchmark::engine::{
    config::BenchmarkConfig, controller::Mode, events::BenchmarkEvent, execution,
    worker::BenchmarkWorker,
};
use bellatech_benchmark::engine::{
    ranking::{Category, RankingDatabase},
    scoring::{self, BellaScore},
};
use bellatech_benchmark::hardware::{cpu::CpuInfo, topology};
use bellatech_benchmark::ui::localization::Language;
use bellatech_benchmark::updater::{models::UpdateStatus, worker::UpdateWorker};
use eframe::egui;
struct BellaApp {
    auto_publish: bool,
    delete_worker: Option<bellatech_benchmark::cloud::delete_worker::DeleteWorker>,
    delete_confirmation: Option<bool>,
    delete_status: String,
    publish_worker: Option<bellatech_benchmark::cloud::publish_worker::PublishWorker>,
    publish_status: String,
    auto_update: bool,
    update_worker: Option<UpdateWorker>,
    update_status: Option<UpdateStatus>,
    update_error: Option<String>,
    language: Language,
    cpu: CpuInfo,
    physical: usize,
    passes: usize,
    mode: usize,
    tab: usize,
    logs: Vec<String>,
    worker: Option<BenchmarkWorker>,
    progress: f32,
    status: String,
    report_path: Option<String>,
    score: Option<BellaScore>,
    ranking: RankingDatabase,
    ranking_category: Category,
    group_by_cpu: bool,
    ranking_error: Option<String>,
    cloud_worker: Option<CloudWorker>,
    cloud_snapshot: Option<CloudSnapshot>,
    cloud_error: Option<String>,
    global_ranking: bool,
}
impl Default for BellaApp {
    fn default() -> Self {
        let cpu = CpuInfo::detect();
        let physical = topology::detect().map(|v| v.len()).unwrap_or(0);
        let logs = vec![
            "[INFO] BellaTech Engine initialized".into(),
            format!("[CPU] {}", cpu.brand),
            format!(
                "[CPU] {} physical cores / {} threads",
                physical, cpu.logical_processors
            ),
            "[INFO] Ready for configuration".into(),
        ];
        Self {
            cpu,
            physical,
            passes: 3,
            auto_publish: bellatech_benchmark::ui::preferences::load_auto_publish(),
            publish_worker: None,
            delete_worker: None,
            delete_confirmation: None,
            delete_status: String::new(),
            publish_status: String::new(),
            mode: 0,
            tab: 0,
            logs,
            worker: None,
            progress: 0.0,
            status: "READY".into(),
            report_path: None,
            score: None,
            ranking: RankingDatabase::default(),
            ranking_category: Category::Overall,
            group_by_cpu: true,
            ranking_error: None,
            cloud_worker: None,
            cloud_snapshot: None,
            cloud_error: None,
            global_ranking: bellatech_benchmark::release::CLOUD_ENABLED,
            auto_update: bellatech_benchmark::ui::preferences::load_auto_update(),
            update_worker: None,
            update_status: None,
            update_error: None,
            language: bellatech_benchmark::ui::preferences::load_language(),
        }
    }
}
impl BellaApp {
    fn start_benchmark(&mut self) {
        if self.delete_worker.is_some() || self.delete_confirmation.is_some() {
            return;
        }
        if self.publish_worker.is_some() {
            self.logs
                .push("[INFO] Wait for publication to complete".into());
            return;
        }
        if self.update_worker.is_some() {
            self.logs
                .push("[INFO] Wait for update check to complete".into());
            return;
        }
        if self.cloud_worker.is_some() {
            self.logs
                .push("[INFO] Wait for cloud synchronization before benchmarking".into());
            return;
        }
        if self.worker.is_some() {
            return;
        }
        let mode = [Mode::All, Mode::Cpu, Mode::Multicore, Mode::Memory][self.mode];
        let config = BenchmarkConfig {
            repetitions: self.passes,
        };
        self.logs.clear();
        self.progress = 0.0;
        self.report_path = None;
        self.publish_status.clear();
        self.score = None;
        match BenchmarkWorker::spawn(move |tx, token| execution::execute(mode, config, tx, token)) {
            Ok(worker) => {
                self.worker = Some(worker);
                self.status = "RUNNING".into();
            }
            Err(e) => {
                self.status = "FAILED".into();
                self.logs.push(format!("[ERROR] {e}"));
            }
        }
    }
    fn stop_benchmark(&mut self) {
        if let Some(worker) = &self.worker {
            worker.cancel();
            self.status = "STOPPING".into();
            self.logs.push("[INFO] Cancellation requested".into());
        }
    }
}
impl BellaApp {
    fn poll_worker(&mut self) {
        let mut finished = false;
        if let Some(worker) = &self.worker {
            let mut disconnected = false;
            loop {
                let event = match worker.events.try_recv() {
                    Ok(event) => event,
                    Err(std::sync::mpsc::TryRecvError::Empty) => break,
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        disconnected = true;
                        break;
                    }
                };
                match event {
                    BenchmarkEvent::Started { mode, passes } => {
                        self.logs.push(format!("[START] {mode} | {passes} passes"))
                    }
                    BenchmarkEvent::Log(s) => self.logs.push(s),
                    BenchmarkEvent::Progress { completed, total } => {
                        self.progress = if total > 0 {
                            completed as f32 / total as f32
                        } else {
                            0.0
                        };
                    }
                    BenchmarkEvent::Finished { report_path } => {
                        self.progress = 1.0;
                        self.status = "COMPLETED".into();
                        self.logs
                            .push(format!("[SUCCESS] Report saved: {report_path}"));
                        self.report_path = Some(report_path);
                        finished = true;
                    }
                    BenchmarkEvent::Failed(e) => {
                        self.status = "FAILED".into();
                        self.logs.push(format!("[ERROR] {e}"));
                        finished = true;
                    }
                    BenchmarkEvent::Cancelled => {
                        self.status = "CANCELLED".into();
                        self.logs.push("[INFO] Benchmark cancelled".into());
                        finished = true;
                    }
                }
            }
            if disconnected && !finished {
                self.status = "FAILED".into();
                self.logs
                    .push("[ERROR] Worker exited without completion event".into());
                finished = true;
            }
        }
        if finished
            && let Some(worker) = self.worker.take()
            && let Err(e) = worker.join()
        {
            self.logs.push(e);
            self.status = "FAILED".into();
        }
    }
}
impl BellaApp {
    fn refresh_ranking(&mut self) {
        match RankingDatabase::load(bellatech_benchmark::engine::report::results_directory()) {
            Ok(db) => {
                self.ranking = db;
                self.ranking_error = None;
            }
            Err(e) => {
                self.ranking_error = Some(e);
            }
        }
    }
    fn refresh_score(&mut self) {
        if let Some(path) = &self.report_path {
            match scoring::load(path) {
                Ok(score) => self.score = Some(score),
                Err(e) => {
                    self.score = None;
                    self.logs.push(format!("[SCORING ERROR] {e}"));
                }
            }
        }
        self.refresh_ranking();
    }
    fn load_history(&mut self) {
        self.refresh_ranking();
        if let Some(entry) = self.ranking.entries.iter().max_by_key(|e| {
            std::fs::metadata(&e.report_path)
                .and_then(|m| m.modified())
                .ok()
        }) {
            self.score = Some(entry.score.clone());
            self.report_path = Some(entry.report_path.to_string_lossy().into_owned());
        }
    }
}
impl BellaApp {
    fn score_panel(&mut self, ui: &mut egui::Ui) {
        let orange = egui::Color32::from_rgb(255, 157, 56);
        ui.group(|ui| {
            ui.heading("BELLA SCORE v1");
            if let Some(score) = &self.score.clone() {
                ui.label(&score.cpu);
                ui.label(
                    egui::RichText::new(
                        score
                            .overall
                            .map(|v| format!("{:.2}", v))
                            .unwrap_or_else(|| "N/A".into()),
                    )
                    .size(42.0)
                    .strong()
                    .color(orange),
                );
                ui.small(self.language.tr(
                    "Overall performance score",
                    "Punteggio prestazioni complessivo",
                ));
                ui.add_space(8.0);
                self.publishing_controls(ui);
                ui.separator();
                for category in Category::ALL.into_iter().skip(1) {
                    ui.horizontal(|ui| {
                        ui.label(category_label(self.language, category));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.colored_label(
                                orange,
                                category
                                    .score(score)
                                    .map(|v| format!("{:.2}", v))
                                    .unwrap_or_else(|| "N/A".into()),
                            );
                        });
                    });
                    if let Some(value) = category.score(score) {
                        ui.add(
                            egui::ProgressBar::new((value / 2000.0).clamp(0.0, 1.0) as f32)
                                .fill(orange)
                                .desired_height(5.0),
                        );
                    }
                }
            } else {
                ui.label(self.language.tr(
                    "Run a benchmark to calculate your BellaScore.",
                    "Esegui un benchmark per calcolare il tuo BellaScore.",
                ));
            }
        });
    }
}
impl BellaApp {
    fn ranking_panel(&mut self, ui: &mut egui::Ui) {
        let orange = egui::Color32::from_rgb(255, 157, 56);
        ui.group(|ui| {
            ui.heading(self.language.tr("HARDWARE RANKING", "CLASSIFICA HARDWARE"));
            ui.horizontal(|ui| {
                egui::ComboBox::from_id_salt("ranking_category")
                    .selected_text(category_label(self.language, self.ranking_category))
                    .show_ui(ui, |ui| {
                        for category in Category::ALL {
                            ui.selectable_value(
                                &mut self.ranking_category,
                                category,
                                category_label(self.language, category),
                            );
                        }
                    });
                if ui
                    .add_enabled(
                        self.worker.is_none(),
                        egui::Button::new(self.language.tr("Refresh", "Aggiorna")),
                    )
                    .clicked()
                {
                    self.refresh_ranking();
                }
            });
            ui.checkbox(
                &mut self.group_by_cpu,
                self.language.tr(
                    "Best result per CPU model",
                    "Miglior risultato per modello CPU",
                ),
            );
            ui.small(format!(
                "{} compatible reports | {} skipped",
                self.ranking.entries.len(),
                self.ranking.skipped
            ));
            if let Some(e) = &self.ranking_error {
                ui.colored_label(egui::Color32::LIGHT_RED, e);
            }
            ui.separator();
            let rows = if self.group_by_cpu {
                self.ranking.best_per_cpu(self.ranking_category)
            } else {
                self.ranking.ranked(self.ranking_category)
            };
            let max = rows
                .first()
                .and_then(|r| self.ranking_category.score(&r.score))
                .unwrap_or(1.0);
            if rows.is_empty() {
                ui.label(self.language.tr(
                    "No compatible results in this category.",
                    "Nessun risultato compatibile in questa categoria.",
                ));
            }
            egui::ScrollArea::vertical()
                .id_salt("ranking_scroll")
                .max_height(if self.tab == 3 { f32::INFINITY } else { 240.0 })
                .show(ui, |ui| {
                    for (i, entry) in rows.iter().enumerate() {
                        let value = self.ranking_category.score(&entry.score).unwrap_or(0.0);
                        let color = if entry.score.cpu == self.cpu.brand {
                            orange
                        } else {
                            egui::Color32::from_rgb(100, 120, 145)
                        };
                        ui.horizontal(|ui| {
                            ui.label(format!("#{}", i + 1));
                            ui.label(&entry.score.cpu);
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.colored_label(color, format!("{:.2}", value));
                                },
                            );
                        });
                        ui.add(
                            egui::ProgressBar::new((value / max).clamp(0.0, 1.0) as f32)
                                .fill(color)
                                .desired_height(12.0),
                        );
                        ui.add_space(5.0);
                    }
                });
        });
    }
}
impl eframe::App for BellaApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let was_running = self.worker.is_some();
        self.poll_worker();
        self.poll_cloud();
        self.poll_publish();
        self.poll_delete();
        if self.delete_worker.is_some() {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(250));
        }
        if self.publish_worker.is_some() {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(250));
        }
        self.poll_updates();
        self.update_notification(ui);
        if self.update_worker.is_some() {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(250));
        }
        if self.cloud_worker.is_some() {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(250));
        }
        if was_running && self.worker.is_none() && self.status == "COMPLETED" {
            self.refresh_score();
            if self.auto_publish && self.score.as_ref().and_then(|s| s.overall).is_some() {
                self.start_publish();
            }
        }
        if self.worker.is_some() {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(250));
        }
        let orange = egui::Color32::from_rgb(255, 157, 56);
        egui::Panel::top("header").show(ui, |ui| {
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                ui.heading(egui::RichText::new("BELLATECH").size(28.0).strong());
                ui.heading(
                    egui::RichText::new("BENCHMARK")
                        .size(28.0)
                        .color(orange)
                        .strong(),
                );
            });
            ui.label("Performance & Hardware Analysis Suite | v0.1.0");
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                for (i, name) in [
                    "Benchmark",
                    "Hardware",
                    self.language.tr("Monitor", "Monitoraggio"),
                    self.language.tr("Ranking", "Classifica"),
                    self.language.tr("Settings", "Impostazioni"),
                ]
                .iter()
                .enumerate()
                {
                    ui.selectable_value(&mut self.tab, i, *name);
                }
            });
            ui.add_space(8.0);
        });
        egui::Panel::bottom("footer").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.colored_label(
                    if self.worker.is_some() {
                        orange
                    } else if self.status == "FAILED" {
                        egui::Color32::LIGHT_RED
                    } else {
                        egui::Color32::LIGHT_GREEN
                    },
                    format!(
                        "{} | {}",
                        self.language.tr("LOCAL ENGINE", "MOTORE LOCALE"),
                        status_label(self.language, &self.status)
                    ),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.hyperlink_to("BellaTech Web | 2027", "https://bellatechweb.it")
                        .on_hover_text("Visit the official BellaTech Web website");
                    ui.separator();
                    self.cloud_indicator(ui);
                });
            });
        });
        egui::CentralPanel::default().show(ui, |ui| {
            ui.add_space(12.0);
            egui::ScrollArea::vertical()
                .id_salt("main_dashboard")
                .show(ui, |ui| match self.tab {
                    0 => {
                        ui.columns(2, |cols| {
                            cols[0].group(|ui| {
                                ui.heading(
                                    self.language
                                        .tr("Benchmark Configuration", "Configurazione benchmark"),
                                );
                                ui.add_space(12.0);
                                ui.label(
                                    self.language
                                        .tr("Benchmark mode", "Modalit\u{00E0} benchmark"),
                                );
                                let modes = [
                                    self.language.tr("Full Benchmark", "Benchmark completo"),
                                    self.language.tr("CPU Single Core", "CPU singolo core"),
                                    self.language.tr("CPU Multicore", "CPU multicore"),
                                    self.language.tr("Memory & Cache", "Memoria e cache"),
                                ];
                                egui::ComboBox::from_id_salt("mode")
                                    .selected_text(modes[self.mode])
                                    .show_ui(ui, |ui| {
                                        for (i, m) in modes.iter().enumerate() {
                                            ui.selectable_value(&mut self.mode, i, *m);
                                        }
                                    });
                                ui.add_space(12.0);
                                ui.label(
                                    self.language
                                        .tr("Benchmark passes", "Numero di ripetizioni"),
                                );
                                ui.add(egui::Slider::new(&mut self.passes, 1..=10));
                                ui.add_space(16.0);
                                if self.worker.is_none() {
                                    if ui
                                        .add(
                                            egui::Button::new(
                                                self.language
                                                    .tr("START BENCHMARK", "AVVIA BENCHMARK"),
                                            )
                                            .fill(egui::Color32::from_rgb(180, 100, 30))
                                            .min_size(egui::vec2(220.0, 40.0)),
                                        )
                                        .clicked()
                                    {
                                        self.start_benchmark();
                                    }
                                } else {
                                    if ui
                                        .add_enabled(
                                            self.status != "STOPPING",
                                            egui::Button::new(
                                                self.language
                                                    .tr("STOP BENCHMARK", "INTERROMPI BENCHMARK"),
                                            )
                                            .fill(egui::Color32::from_rgb(150, 45, 45))
                                            .min_size(egui::vec2(220.0, 40.0)),
                                        )
                                        .clicked()
                                    {
                                        self.stop_benchmark();
                                    }
                                }
                                ui.add_space(12.0);
                                ui.add(
                                    egui::ProgressBar::new(self.progress)
                                        .show_percentage()
                                        .fill(orange),
                                );
                                ui.label(format!(
                                    "{}: {}",
                                    self.language.tr("Status", "Stato"),
                                    status_label(self.language, &self.status)
                                ));
                            });
                            self.score_panel(&mut cols[1]);
                            cols[1].add_space(12.0);
                            cols[1]
                                .push_id("dashboard_leaderboard", |ui| self.leaderboard_panel(ui));
                            cols[0].group(|ui| {
                                ui.heading(
                                    self.language.tr("System Overview", "Panoramica sistema"),
                                );
                                ui.add_space(12.0);
                                ui.label(&self.cpu.brand);
                                ui.label(format!(
                                    "{}: {}",
                                    self.language.tr("Physical cores", "Core fisici"),
                                    self.physical
                                ));
                                ui.label(format!(
                                    "{}: {}",
                                    self.language.tr("Logical processors", "Processori logici"),
                                    self.cpu.logical_processors
                                ));
                                ui.label(format!(
                                    "{}: {}",
                                    self.language.tr("Architecture", "Architettura"),
                                    self.cpu.architecture
                                ));
                                ui.label(format!(
                                    "AVX2: {} | FMA: {}",
                                    self.cpu.avx2, self.cpu.fma
                                ));
                            });
                            cols[0].add_space(12.0);
                            self.console_panel(&mut cols[0]);
                        });
                    }
                    1 => {
                        ui.heading(
                            self.language
                                .tr("Hardware Information", "Informazioni hardware"),
                        );
                        ui.label(&self.cpu.brand);
                        ui.label(format!(
                            "{}: {}",
                            self.language.tr("Vendor", "Produttore"),
                            self.cpu.vendor
                        ));
                        ui.label(format!(
                            "{}: {}",
                            self.language.tr("Physical cores", "Core fisici"),
                            self.physical
                        ));
                        ui.label(format!(
                            "{}: {}",
                            self.language.tr("Logical processors", "Processori logici"),
                            self.cpu.logical_processors
                        ));
                        ui.label(format!(
                            "AVX: {} | AVX2: {} | AVX512: {}",
                            self.cpu.avx, self.cpu.avx2, self.cpu.avx512f
                        ));
                        ui.label(format!("AES: {} | FMA: {}", self.cpu.aes, self.cpu.fma));
                    }
                    4 => {
                        self.settings_panel(ui);
                        ui.add_space(16.0);
                        self.update_panel(ui);
                        self.update_status_panel(ui);
                    }
                    3 => {
                        ui.push_id("dedicated_leaderboard", |ui| self.leaderboard_panel(ui));
                    }
                    _ => {
                        ui.heading(
                            [
                                "Benchmark",
                                "Hardware",
                                self.language.tr("Monitor", "Monitoraggio"),
                                self.language.tr("Ranking", "Classifica"),
                                self.language.tr("Settings", "Impostazioni"),
                            ][self.tab],
                        );
                        ui.label(
                            self.language
                                .tr("Module under development", "Modulo in sviluppo"),
                        );
                    }
                });
        });
    }
}
fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_icon(
                eframe::icon_data::from_png_bytes(include_bytes!("../../assets/bellatech.png"))
                    .expect("Invalid BellaTech icon"),
            )
            .with_inner_size([1280.0, 900.0])
            .with_min_inner_size([800.0, 600.0]),
        ..Default::default()
    };
    eframe::run_native(
        "BellaTech Benchmark",
        options,
        Box::new(|cc| {
            let mut visuals = egui::Visuals::dark();
            visuals.override_text_color = Some(egui::Color32::from_rgb(220, 226, 235));
            visuals.widgets.inactive.fg_stroke.color = egui::Color32::from_rgb(205, 213, 225);
            visuals.panel_fill = egui::Color32::from_rgb(16, 20, 28);
            visuals.window_fill = egui::Color32::from_rgb(25, 31, 42);
            visuals.selection.bg_fill = egui::Color32::from_rgb(180, 100, 30);
            cc.egui_ctx.set_visuals(visuals);
            let mut app = BellaApp::default();
            app.load_history();
            app.refresh_cloud();
            if app.auto_update {
                app.refresh_updates();
            }
            Ok(Box::new(app))
        }),
    )
}

impl BellaApp {
    fn cloud_category(&self) -> &'static str {
        match self.ranking_category {
            Category::Overall => "overall",
            Category::SingleCore => "single_core",
            Category::MultiCore => "multi_core",
            Category::Fp32 => "fp32",
            Category::Fp64 => "fp64",
            Category::Avx => "avx",
            Category::Fma => "fma",
            Category::MemoryRead => "memory_read",
            Category::MemoryWrite => "memory_write",
            Category::MemoryLatency => "memory_latency",
        }
    }
}
impl BellaApp {
    fn refresh_cloud(&mut self) {
        if self.delete_worker.is_some() || self.delete_confirmation.is_some() {
            return;
        }
        if !bellatech_benchmark::release::CLOUD_ENABLED {
            return;
        }
        if self.worker.is_some() || self.cloud_worker.is_some() {
            return;
        }
        self.cloud_error = None;
        match CloudWorker::spawn(self.cloud_category().into(), 50) {
            Ok(w) => self.cloud_worker = Some(w),
            Err(e) => self.cloud_error = Some(e),
        }
    }
}
impl BellaApp {
    fn poll_cloud(&mut self) {
        let result = match &self.cloud_worker {
            Some(w) => w.receiver.try_recv(),
            None => return,
        };
        match result {
            Ok(Ok(snapshot)) => {
                self.cloud_snapshot = Some(snapshot);
                self.cloud_error = None;
                self.cloud_worker = None;
            }
            Ok(Err(e)) => {
                self.cloud_error = Some(e);
                self.cloud_worker = None;
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.cloud_error = Some("Cloud worker disconnected".into());
                self.cloud_worker = None;
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
        }
    }
}
impl BellaApp {
    fn global_panel(&mut self, ui: &mut egui::Ui) {
        let _orange = egui::Color32::from_rgb(255, 157, 56);
        ui.group(|ui| {
            ui.heading(self.language.tr("GLOBAL LEADERBOARD", "CLASSIFICA GLOBALE"));
            let previous = self.ranking_category;
            egui::ComboBox::from_id_salt("cloud_category")
                .selected_text(category_label(self.language, self.ranking_category))
                .show_ui(ui, |ui| {
                    for category in Category::ALL {
                        ui.selectable_value(
                            &mut self.ranking_category,
                            category,
                            category_label(self.language, category),
                        );
                    }
                });
            if previous != self.ranking_category {
                self.refresh_cloud();
            }
            if ui
                .add_enabled(
                    self.worker.is_none() && self.cloud_worker.is_none(),
                    egui::Button::new(self.language.tr("Refresh Cloud", "Aggiorna cloud")),
                )
                .clicked()
            {
                self.refresh_cloud();
            }
            if self.cloud_worker.is_some() {
                ui.spinner();
                ui.small(self.language.tr("Synchronizing...", "Sincronizzazione..."));
            }
            if let Some(e) = &self.cloud_error {
                ui.colored_label(egui::Color32::LIGHT_RED, format!("Cloud unavailable: {e}"));
            }
            if let Some(s) = &self.cloud_snapshot {
                ui.small(format!(
                    "{} benchmarks | {} CPU models",
                    s.stats.stats.benchmarks, s.stats.stats.cpu_models
                ));
                if s.ranking.category == self.cloud_category() {
                    egui::ScrollArea::vertical()
                        .id_salt("cloud_ranking_scroll")
                        .max_height(if self.tab == 3 { f32::INFINITY } else { 420.0 })
                        .show(ui, |ui| {
                            for r in &s.ranking.results {
                                ui.separator();
                                cloud_cpu_details(ui, r, self.language);
                            }
                        });
                } else {
                    ui.small(self.language.tr(
                        "Refresh to load selected category.",
                        "Aggiorna per caricare la categoria selezionata.",
                    ));
                }
            } else {
                ui.label(self.language.tr(
                    "No cloud results loaded.",
                    "Nessun risultato cloud caricato.",
                ));
            }
        });
    }
}
impl BellaApp {
    fn leaderboard_panel(&mut self, ui: &mut egui::Ui) {
        if !bellatech_benchmark::release::CLOUD_ENABLED {
            self.ranking_panel(ui);
            return;
        }
        let previous = self.global_ranking;
        ui.horizontal(|ui| {
            ui.selectable_value(
                &mut self.global_ranking,
                false,
                self.language.tr("Local", "Locale"),
            );
            ui.selectable_value(
                &mut self.global_ranking,
                true,
                self.language.tr("Global", "Globale"),
            );
        });
        if self.global_ranking {
            if !previous {
                self.refresh_cloud();
            }
            self.global_panel(ui);
        } else {
            self.ranking_panel(ui);
        }
    }
}
impl BellaApp {
    fn console_panel(&self, ui: &mut egui::Ui) {
        ui.heading(
            self.language
                .tr("LIVE BENCHMARK CONSOLE", "CONSOLE BENCHMARK IN TEMPO REALE"),
        );
        egui::Frame::new()
            .fill(egui::Color32::from_rgb(8, 12, 17))
            .inner_margin(12.0)
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.set_min_height(300.0);
                egui::ScrollArea::vertical()
                    .id_salt("live_console")
                    .min_scrolled_height(300.0)
                    .max_height(300.0)
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        for line in &self.logs {
                            let color = if line.contains("[ERROR]") {
                                egui::Color32::LIGHT_RED
                            } else {
                                egui::Color32::from_rgb(102, 217, 154)
                            };
                            ui.label(egui::RichText::new(line).monospace().color(color));
                        }
                    });
            });
    }
}

impl BellaApp {
    fn cloud_indicator(&self, ui: &mut egui::Ui) {
        if !bellatech_benchmark::release::CLOUD_ENABLED {
            ui.colored_label(
                egui::Color32::GRAY,
                self.language.tr("CLOUD | COMING SOON", "CLOUD | IN ARRIVO"),
            );
            return;
        }
        let (label, color) = if self.cloud_worker.is_some() {
            (
                self.language
                    .tr("CLOUD | CONNECTING", "CLOUD | CONNESSIONE"),
                egui::Color32::from_rgb(255, 157, 56),
            )
        } else if self.cloud_error.is_some() {
            (
                self.language
                    .tr("CLOUD | UNAVAILABLE", "CLOUD | NON DISPONIBILE"),
                egui::Color32::LIGHT_RED,
            )
        } else if self.cloud_snapshot.is_some() {
            (
                self.language.tr("CLOUD | CONNECTED", "CLOUD | CONNESSO"),
                egui::Color32::LIGHT_GREEN,
            )
        } else {
            (
                self.language
                    .tr("CLOUD | NOT CONNECTED", "CLOUD | NON CONNESSO"),
                egui::Color32::GRAY,
            )
        };
        ui.colored_label(color, label);
    }
}
fn cloud_cpu_details(
    ui: &mut egui::Ui,
    r: &bellatech_benchmark::cloud::models::RankingEntry,
    lang: Language,
) {
    let orange = egui::Color32::from_rgb(255, 157, 56);
    egui::CollapsingHeader::new(
        egui::RichText::new(format!("#{} | {} | {:.2}", r.rank, r.cpu_model, r.score))
            .color(orange),
    )
    .id_salt(&r.result_id)
    .show(ui, |ui| {
        ui.small(format!(
            "{} {} / {} {}",
            r.physical_cores,
            lang.tr("physical cores", "core fisici"),
            r.logical_threads,
            lang.tr("logical threads", "thread logici")
        ));
        ui.separator();
        for (name, value) in [
            (category_label(lang, Category::Overall), r.overall),
            (category_label(lang, Category::SingleCore), r.single_core),
            (category_label(lang, Category::MultiCore), r.multi_core),
            ("FP32", r.fp32),
            ("FP64", r.fp64),
            ("AVX", r.avx),
            ("FMA", r.fma),
            (category_label(lang, Category::MemoryRead), r.memory_read),
            (category_label(lang, Category::MemoryWrite), r.memory_write),
            (
                category_label(lang, Category::MemoryLatency),
                r.memory_latency,
            ),
        ] {
            ui.horizontal(|ui| {
                ui.label(name);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.colored_label(
                        orange,
                        value
                            .map(|v| format!("{:.2}", v))
                            .unwrap_or_else(|| "N/A".to_owned()),
                    );
                });
            });
            if let Some(v) = value {
                ui.add(
                    egui::ProgressBar::new((v / 2000.0).clamp(0.0, 1.0) as f32)
                        .fill(orange)
                        .desired_height(5.0),
                );
            }
        }
    });
}

impl BellaApp {
    fn settings_panel(&mut self, ui: &mut egui::Ui) {
        self.privacy_panel(ui);
        self.data_control_panel(ui);
        ui.add_space(12.0);
        let lang = self.language;
        ui.heading(lang.tr("Settings", "Impostazioni"));
        ui.add_space(12.0);
        ui.group(|ui| {
            ui.heading(lang.tr("Application language", "Lingua dell'applicazione"));
            ui.add_space(8.0);
            ui.radio_value(&mut self.language, Language::English, "English");
            ui.radio_value(&mut self.language, Language::Italian, "Italiano");
            if lang != self.language
                && let Err(e) = bellatech_benchmark::ui::preferences::save_language(self.language)
            {
                self.logs.push(format!("[ERROR] Settings: {e}"));
            }
        });
    }
}
fn category_label(lang: Language, category: Category) -> &'static str {
    match category {
        Category::Overall => lang.tr("Overall BellaScore", "BellaScore complessivo"),
        Category::SingleCore => lang.tr("Single Core", "Singolo core"),
        Category::MultiCore => lang.tr("Multi Core", "Multicore"),
        Category::Fp32 => "FP32",
        Category::Fp64 => "FP64",
        Category::Avx => "AVX",
        Category::Fma => "FMA",
        Category::MemoryRead => lang.tr("Memory Read", "Lettura memoria"),
        Category::MemoryWrite => lang.tr("Memory Write", "Scrittura memoria"),
        Category::MemoryLatency => lang.tr("Memory Latency", "Latenza memoria"),
    }
}

fn status_label(lang: Language, status: &str) -> &str {
    match status {
        "READY" => lang.tr("READY", "PRONTO"),
        "RUNNING" => lang.tr("RUNNING", "IN ESECUZIONE"),
        "COMPLETED" => lang.tr("COMPLETED", "COMPLETATO"),
        "FAILED" => lang.tr("FAILED", "ERRORE"),
        "STOPPING" => lang.tr("STOPPING", "INTERRUZIONE"),
        "CANCELLED" => lang.tr("CANCELLED", "ANNULLATO"),
        _ => status,
    }
}

impl BellaApp {
    fn refresh_updates(&mut self) {
        if self.delete_worker.is_some() || self.delete_confirmation.is_some() {
            return;
        }
        if self.update_worker.is_some() || self.worker.is_some() {
            return;
        }
        self.update_error = None;
        self.update_status = None;
        match UpdateWorker::spawn() {
            Ok(w) => self.update_worker = Some(w),
            Err(e) => self.update_error = Some(e),
        }
    }
    fn poll_updates(&mut self) {
        let result = match &self.update_worker {
            Some(w) => w.receiver.try_recv(),
            None => return,
        };
        match result {
            Ok(Ok(status)) => {
                self.update_status = Some(status);
                self.update_worker = None;
            }
            Ok(Err(e)) => {
                self.update_error = Some(e);
                self.update_worker = None;
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.update_error = Some("Update worker disconnected".into());
                self.update_worker = None;
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
        }
    }
}
impl BellaApp {
    fn update_panel(&mut self, ui: &mut egui::Ui) {
        let lang = self.language;
        ui.group(|ui| {
            ui.heading("BellaTech Update Center");
            ui.add_space(8.0);
            ui.label(format!(
                "{}: {}",
                lang.tr("Installed version", "Versione installata"),
                env!("CARGO_PKG_VERSION")
            ));
            ui.label(lang.tr("Channel: Stable", "Canale: Stabile"));
            ui.label("Provider: GitHub Releases");
            if ui
                .checkbox(
                    &mut self.auto_update,
                    lang.tr(
                        "Check for updates at startup",
                        "Controlla aggiornamenti all\u{0027}avvio",
                    ),
                )
                .changed()
                && let Err(e) =
                    bellatech_benchmark::ui::preferences::save_auto_update(self.auto_update)
            {
                self.logs.push(format!("[ERROR] Settings: {e}"));
            }
            ui.add_space(8.0);
            if ui
                .add_enabled(
                    self.update_worker.is_none() && self.worker.is_none(),
                    egui::Button::new(lang.tr("Check for updates", "Controlla aggiornamenti")),
                )
                .clicked()
            {
                self.refresh_updates();
            }
        });
    }
}
impl BellaApp {
    fn update_status_panel(&self, ui: &mut egui::Ui) {
        let lang = self.language;
        if self.update_worker.is_some() {
            ui.spinner();
            ui.label(lang.tr("Checking for updates...", "Ricerca aggiornamenti..."));
        }
        if let Some(e) = &self.update_error {
            ui.colored_label(
                egui::Color32::LIGHT_RED,
                format!("{}: {e}", lang.tr("Update error", "Errore aggiornamenti")),
            );
        }
        match &self.update_status {
            Some(UpdateStatus::UpToDate) => {
                ui.colored_label(
                    egui::Color32::LIGHT_GREEN,
                    lang.tr("Application is up to date", "Applicazione aggiornata"),
                );
            }
            Some(UpdateStatus::NoRelease) => {
                ui.label(lang.tr(
                    "No stable release available",
                    "Nessuna release stabile disponibile",
                ));
            }
            Some(UpdateStatus::Available(r)) => {
                ui.colored_label(
                    egui::Color32::from_rgb(255, 157, 56),
                    format!(
                        "{}: {}",
                        lang.tr("New version available", "Nuova versione disponibile"),
                        r.tag_name
                    ),
                );
                if let Some(body) = &r.body {
                    ui.label(body);
                }
                ui.hyperlink_to(
                    lang.tr("View GitHub release", "Visualizza release GitHub"),
                    "https://github.com/BellaTech25/BellaTech-Benchmark/releases",
                );
            }
            None => {}
        }
    }
}
impl BellaApp {
    fn update_notification(&mut self, ui: &mut egui::Ui) {
        let lang = self.language;
        if let Some(UpdateStatus::Available(release)) = &self.update_status {
            ui.group(|ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.colored_label(
                        egui::Color32::from_rgb(255, 157, 56),
                        format!(
                            "{}: {}",
                            lang.tr("New update available", "Nuovo aggiornamento disponibile"),
                            release.tag_name
                        ),
                    );
                    if ui
                        .button(lang.tr("View update", "Visualizza aggiornamento"))
                        .clicked()
                    {
                        self.tab = 4;
                    }
                });
            });
        }
    }
}

impl BellaApp {
    fn start_publish(&mut self) {
        if self.delete_worker.is_some() || self.delete_confirmation.is_some() {
            return;
        }
        if self.worker.is_some()
            || self.publish_worker.is_some()
            || self.cloud_worker.is_some()
            || self.update_worker.is_some()
        {
            return;
        }
        let Some(path) = self.report_path.clone() else {
            return;
        };
        match bellatech_benchmark::cloud::publish_worker::PublishWorker::spawn(
            std::path::PathBuf::from(path),
        ) {
            Ok(worker) => {
                self.publish_worker = Some(worker);
                self.publish_status = "PUBLISHING".into();
                self.logs.push("[CLOUD] Publishing benchmark...".into());
            }
            Err(e) => {
                self.publish_status = "FAILED".into();
                self.logs.push(format!("[CLOUD ERROR] {e}"));
            }
        }
    }
}
impl BellaApp {
    fn poll_publish(&mut self) {
        let Some(worker) = &self.publish_worker else {
            return;
        };
        match worker.receiver.try_recv() {
            Ok(Ok(result)) => {
                self.publish_worker = None;
                self.publish_status = "PUBLISHED".into();
                self.logs.push(format!(
                    "[CLOUD] Published | Duplicate: {}",
                    result.duplicate
                ));
                self.refresh_cloud();
            }
            Ok(Err(e)) => {
                self.publish_worker = None;
                self.publish_status = "FAILED".into();
                self.logs.push(format!("[CLOUD ERROR] {e}"));
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.publish_worker = None;
                self.publish_status = "FAILED".into();
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
        }
    }
}

impl BellaApp {
    fn publishing_controls(&mut self, ui: &mut egui::Ui) {
        let lang = self.language;
        let enabled = self.delete_worker.is_none()
            && self.delete_confirmation.is_none()
            && self.report_path.is_some()
            && self.worker.is_none()
            && self.publish_worker.is_none()
            && self.cloud_worker.is_none()
            && self.update_worker.is_none()
            && self.publish_status != "PUBLISHED";
        if ui
            .add_enabled(
                enabled,
                egui::Button::new(lang.tr("PUBLISH RESULT", "PUBBLICA RISULTATO"))
                    .min_size(egui::vec2(180.0, 30.0)),
            )
            .clicked()
        {
            self.start_publish();
        }
        ui.small(lang.tr(
            "Shares hardware details and benchmark results with the public ranking.",
            "Condivide dati hardware e risultati con la classifica pubblica.",
        ));
        match self.publish_status.as_str() {
            "PUBLISHING" => {
                ui.spinner();
                ui.label(lang.tr("Publishing...", "Pubblicazione in corso..."));
            }
            "PUBLISHED" => {
                ui.colored_label(
                    egui::Color32::LIGHT_GREEN,
                    lang.tr("Published successfully", "Pubblicato correttamente"),
                );
            }
            "FAILED" => {
                ui.colored_label(
                    egui::Color32::LIGHT_RED,
                    lang.tr(
                        "Publication failed. Retry available.",
                        "Pubblicazione fallita. Puoi riprovare.",
                    ),
                );
            }
            _ => {}
        }
    }
}
impl BellaApp {
    fn privacy_panel(&mut self, ui: &mut egui::Ui) {
        let lang = self.language;
        ui.group(|ui| { ui.heading(lang.tr("Cloud & Privacy", "Cloud e Privacy")); let previous = self.auto_publish; if ui.add_enabled_ui(self.delete_worker.is_none() && self.delete_confirmation.is_none(), |ui| ui.checkbox(&mut self.auto_publish, lang.tr("Automatically publish new complete benchmarks", "Pubblica automaticamente i nuovi benchmark completi"))).inner.changed() && let Err(e) = bellatech_benchmark::ui::preferences::save_auto_publish(self.auto_publish) { self.auto_publish = previous; self.logs.push(format!("[ERROR] Settings: {e}")); }
ui.small(lang.tr("No account required. Hardware and benchmark data are shared using a pseudonymous installation identity.", "Nessun account richiesto. I dati hardware e dei benchmark vengono condivisi tramite una identita pseudonimizzata.")); });
    }
}

impl BellaApp {
    fn start_delete(&mut self, remove_installation: bool) {
        if self.worker.is_some()
            || self.publish_worker.is_some()
            || self.delete_worker.is_some()
            || self.cloud_worker.is_some()
            || self.update_worker.is_some()
        {
            return;
        }
        if let Err(e) = bellatech_benchmark::ui::preferences::save_auto_publish(false) {
            self.delete_status = format!("Settings error: {e}");
            return;
        }
        self.auto_publish = false;
        match bellatech_benchmark::cloud::delete_worker::DeleteWorker::spawn(remove_installation) {
            Ok(worker) => {
                self.delete_worker = Some(worker);
                self.delete_status = "PROCESSING".into();
            }
            Err(e) => {
                self.delete_status = format!("ERROR: {e}");
            }
        }
    }
}
impl BellaApp {
    fn poll_delete(&mut self) {
        let Some(worker) = &self.delete_worker else {
            return;
        };
        match worker.receiver.try_recv() {
            Ok(result) => {
                self.delete_worker = None;
                match result {
                    Ok(Some(response)) => {
                        self.delete_status = format!(
                            "Deleted results: {} | Identity deleted: {}",
                            response.deleted_results, response.installation_deleted
                        );
                        self.publish_status.clear();
                        self.cloud_snapshot = None;
                        self.refresh_cloud();
                    }
                    Ok(None) => {
                        self.delete_status = "No local cloud identity found".into();
                    }
                    Err(e) => {
                        self.delete_status = format!("ERROR: {e}");
                    }
                }
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.delete_worker = None;
                self.delete_status = "ERROR: Worker disconnected".into();
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
        }
    }
}

impl BellaApp {
    fn data_control_panel(&mut self, ui: &mut egui::Ui) {
        let lang = self.language;
        let idle = self.worker.is_none()
            && self.publish_worker.is_none()
            && self.delete_worker.is_none()
            && self.cloud_worker.is_none()
            && self.update_worker.is_none();
        ui.group(|ui| {
            ui.heading(lang.tr("Data Control", "Gestione dati"));
            ui.small(lang.tr(
                "Local benchmark reports will be preserved.",
                "I report locali dei benchmark saranno conservati.",
            ));
            if ui
                .add_enabled(
                    idle && self.delete_confirmation.is_none(),
                    egui::Button::new(
                        lang.tr("Delete online results", "Cancella risultati online"),
                    ),
                )
                .clicked()
            {
                self.delete_confirmation = Some(false);
            }
            if ui
                .add_enabled(
                    idle && self.delete_confirmation.is_none(),
                    egui::Button::new(lang.tr("Delete cloud identity", "Elimina identita cloud")),
                )
                .clicked()
            {
                self.delete_confirmation = Some(true);
            }
            if let Some(remove_identity) = self.delete_confirmation {
                ui.separator();
                ui.colored_label(
                    egui::Color32::from_rgb(255, 160, 60),
                    if remove_identity {
                        lang.tr(
                            "Permanently delete your cloud identity and online results?",
                            "Eliminare definitivamente identita cloud e risultati online?",
                        )
                    } else {
                        lang.tr(
                            "Permanently delete your online results?",
                            "Eliminare definitivamente i risultati online?",
                        )
                    },
                );
                ui.small(lang.tr(
                    "Automatic publishing will be disabled.",
                    "La pubblicazione automatica verra disattivata.",
                ));
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(
                            idle,
                            egui::Button::new(
                                lang.tr("Confirm deletion", "Conferma cancellazione"),
                            ),
                        )
                        .clicked()
                    {
                        self.delete_confirmation = None;
                        self.start_delete(remove_identity);
                    }
                    if ui.button(lang.tr("Cancel", "Annulla")).clicked() {
                        self.delete_confirmation = None;
                    }
                });
            }
            if self.delete_worker.is_some() {
                ui.spinner();
            }
            if !self.delete_status.is_empty() {
                ui.label(&self.delete_status);
            }
        });
    }
}
