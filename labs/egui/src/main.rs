use plybridge_lab::{
    lab::{JOB_ACTIONS, LabState},
    paging::ACTIONS,
};
#[derive(Default)]
struct Probe {
    page: LabState,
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
        ui.horizontal_wrapped(|ui| {
            for (action, label) in JOB_ACTIONS {
                if ui.button(label).clicked() {
                    self.page.action(action);
                }
            }
        });
        let (status, running) = self.page.snapshot();
        ui.label(status);
        if running {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(100));
        }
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
