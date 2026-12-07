use plybridge_lab::{
    lab::{JOB_ACTIONS, LabState, SETTINGS_ACTIONS},
    paging::ACTIONS,
    preview::{BOARD_ACTIONS, CHART, VIEW_ACTIONS, View},
    table::{HEADERS, WIDTHS},
};
#[derive(Default)]
struct Probe {
    page: LabState,
    jump: Option<usize>,
}
impl eframe::App for Probe {
    fn ui(&mut self, ui: &mut eframe::egui::Ui, _: &mut eframe::Frame) {
        use eframe::egui::*;
        ui.heading("PlyBridge egui lab");
        ui.horizontal_wrapped(|ui| {
            for (action, label) in VIEW_ACTIONS {
                if ui.button(label).clicked() {
                    self.page.action(action);
                }
            }
        });
        match self.page.preview().view() {
            View::Chart => {
                ui.heading("Synthetic chart — not measured");
                for (name, value) in CHART {
                    ui.horizontal(|ui| {
                        ui.label(format!("{name}: {value} units"));
                        ui.add(ProgressBar::new(value as f32 / 100.).desired_width(240.));
                    });
                }
                return;
            }
            View::Board => {
                ui.horizontal_wrapped(|ui| {
                    for (action, label) in BOARD_ACTIONS {
                        if ui.button(label).clicked() {
                            self.page.action(action);
                        }
                    }
                });
                ui.label(self.page.preview().description());
                Grid::new("board-grid").show(ui, |ui| {
                    for i in 0..64 {
                        let (display, description) = self.page.preview().square(i);
                        // Full spoken text is the button label; do not rely on tooltip alone.
                        if ui
                            .add_sized([110., 36.], Button::new(description))
                            .on_hover_text(display)
                            .clicked()
                        {
                            self.page.action(&format!("square:{i}"));
                        }
                        if i % 8 == 7 {
                            ui.end_row();
                        }
                    }
                });
                return;
            }
            View::Settings => {
                ui.label(self.page.scale_label());
                ui.label(self.page.dialog_status());
                for (action, label) in SETTINGS_ACTIONS {
                    if ui.button(label).clicked() {
                        if let Some(dialog) = plybridge_native_dialogs::Action::parse(action) {
                            self.page
                                .set_dialog_status(plybridge_native_dialogs::run(dialog));
                        } else {
                            self.page.action(action);
                            ui.ctx().set_zoom_factor(self.page.scale() as f32 / 100.);
                        }
                    }
                }
                return;
            }
            View::Games => {}
        }

        ui.horizontal_wrapped(|ui| {
            for (action, label) in ACTIONS {
                if ui.button(label).clicked() {
                    self.page.action(action);
                    self.jump = Some(self.page.selection_position().unwrap_or(self.page.offset()));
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
        ui.label(format!("{} logical rows", self.page.order().count()));
        ui.label(self.page.selection_label());
        ui.horizontal(|ui| {
            for (header, width) in HEADERS.into_iter().zip(WIDTHS) {
                ui.add_sized([width, 24.], Label::new(RichText::new(header).strong()));
            }
        });
        let row_height = 24.;
        let order = self.page.order();
        let mut scroll = ScrollArea::vertical().id_salt("million-row-table");
        if let Some(position) = self.jump.take() {
            scroll = scroll.vertical_scroll_offset(
                position as f32 * (row_height + ui.spacing().item_spacing.y),
            );
        }
        scroll.show_rows(ui, row_height, order.count(), |ui, range| {
            for position in range {
                let id = order.id(position).unwrap();
                ui.horizontal(|ui| {
                    let label = order.cell(position, 0).unwrap();
                    if ui
                        .add_sized(
                            [WIDTHS[0], row_height],
                            Button::selectable(self.page.selected() == Some(id), label),
                        )
                        .clicked()
                    {
                        self.page.action(&format!("select:{id}"));
                    }
                    for (column, width) in WIDTHS.into_iter().enumerate().skip(1) {
                        ui.add_sized(
                            [width, row_height],
                            Label::new(order.cell(position, column).unwrap()),
                        );
                    }
                });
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
