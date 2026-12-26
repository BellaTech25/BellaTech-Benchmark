use eframe::egui::{self, Color32, Frame, Margin, RichText, Stroke};
pub const ACCENT: Color32 = Color32::from_rgb(255, 157, 56);
pub const SURFACE: Color32 = Color32::from_rgb(28, 37, 49);
pub const BORDER: Color32 = Color32::from_rgb(55, 69, 87);
pub const MUTED: Color32 = Color32::from_rgb(155, 169, 187);
pub fn panel() -> Frame {
    Frame::new()
        .fill(SURFACE)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(10)
        .inner_margin(Margin::same(16))
}
pub fn metric(ui: &mut egui::Ui, label: &str, value: &str, description: &str) {
    panel().show(ui, |ui| {
        ui.set_min_width(180.0);
        ui.label(RichText::new(label).color(MUTED).size(13.0));
        ui.add_space(5.0);
        ui.label(RichText::new(value).color(ACCENT).size(28.0).strong());
        ui.label(RichText::new(description).color(MUTED).size(11.0));
    });
}
pub fn section(ui: &mut egui::Ui, name: &str) {
    ui.add_space(12.0);
    ui.label(RichText::new(name).color(ACCENT).size(18.0).strong());
    ui.add_space(6.0);
}
