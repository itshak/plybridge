struct Probe;
impl eframe::App for Probe {
    fn ui(&mut self, ui: &mut eframe::egui::Ui, _: &mut eframe::Frame) {
        ui.heading(format!(
            "PlyBridge lab: {} logical rows",
            plybridge_lab::ROWS
        ));
        if ui.button("Read last synthetic row").clicked() {
            println!("{:?}", plybridge_lab::row(plybridge_lab::ROWS - 1));
        }
    }
}
fn main() -> eframe::Result {
    eframe::run_native(
        "PlyBridge egui lab",
        eframe::NativeOptions::default(),
        Box::new(|_| Ok(Box::new(Probe))),
    )
}
