use plybridge_lab::paging::{ACTIONS, PageState};
#[derive(Default)]
struct Probe {
    page: PageState,
}
impl eframe::App for Probe {
    fn ui(&mut self, ui: &mut eframe::egui::Ui, _: &mut eframe::Frame) {
        ui.heading("PlyBridge egui lab");
        ui.horizontal_wrapped(|ui| {
            for (action, label) in ACTIONS {
                if ui.button(label).clicked() {
                    self.page.action(action);
                }
            }
        });
        ui.label(self.page.heading());
        eframe::egui::ScrollArea::vertical().show(ui, |ui| {
            for row in self.page.rows() {
                ui.label(row);
            }
        });
    }
}
fn main() -> eframe::Result {
    eframe::run_native(
        "PlyBridge egui lab",
        eframe::NativeOptions::default(),
        Box::new(|_| Ok(Box::new(Probe::default()))),
    )
}
