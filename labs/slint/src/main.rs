use plybridge_lab::{
    lab::LabState,
    preview::CHART,
    table::{HEADERS, TableOrder},
};
use std::{cell::RefCell, rc::Rc};
slint::slint! {
    import { Button, VerticalBox, HorizontalBox, StandardTableView, ProgressIndicator, ScrollView } from "std-widgets.slint";
    export component Probe inherits Window {
        title: "PlyBridge Slint lab";
        preferred-width: 900px;
        preferred-height: 650px;
        in property <string> heading;
        in property <string> status;
        in property <string> selection;
        in property <string> view: "games";
        in property <int> text-scale: 100;
        in property <string> scale-label;
        in property <string> dialog-status;
        default-font-size: 16px * root.text-scale / 100;
        in property <string> board-description;
        in property <[[string]]> board-rows;
        in property <[string]> chart-labels;
        in property <[float]> chart-values;
        in property <[[StandardListViewItem]]> rows;
        in property <[TableColumn]> headers;
        callback navigate(string);
        callback selected(int);
        public function reveal(index: int) { if index < 0 { table.current-row = -1; } else { table.set-current-row(index); } }
        VerticalBox {
            Text { text: "PlyBridge Slint lab"; }
            HorizontalBox {
                Button { text: "Game table"; clicked => { root.navigate("games"); } }
                Button { text: "Chart preview"; clicked => { root.navigate("chart"); } }
                Button { text: "Board preview"; clicked => { root.navigate("board"); } }
                Button { text: "Settings"; clicked => { root.navigate("settings"); } }
            }
            if root.view == "settings": ScrollView {
                vertical-stretch: 1;
                VerticalBox {
                    Text { text: root.scale-label; }
                    Button { text: "100% text"; clicked => { root.navigate("scale:100"); } }
                    Button { text: "150% text"; clicked => { root.navigate("scale:150"); } }
                    Button { text: "200% text"; clicked => { root.navigate("scale:200"); } }
                    Text { text: root.dialog-status; }
                    Button { text: "Open source"; clicked => { root.navigate("open-source"); } }
                    Button { text: "Export report"; clicked => { root.navigate("export-report"); } }
                }
            }
            if root.view == "chart": VerticalBox {
                Text { text: "Synthetic chart — not measured"; }
                for label[i] in root.chart-labels: HorizontalBox {
                    Text { text: label; }
                    ProgressIndicator { progress: root.chart-values[i]; }
                }
            }
            if root.view == "board": VerticalBox {
                HorizontalBox {
                    Button { text: "Flip board"; clicked => { root.navigate("flip"); } }
                    Button { text: "Next position"; clicked => { root.navigate("position"); } }
                    Button { text: "Reset board"; clicked => { root.navigate("reset-board"); } }
                }
                Text { text: root.board-description; }
                for rank[r] in root.board-rows: HorizontalBox {
                    for square[c] in rank: Button {
                        text: square;
                        clicked => { root.navigate("square:" + (r * 8 + c)); }
                    }
                }
            }
            // Keep the table entity alive when switching views.
            Rectangle {
              visible: root.view == "games";
              vertical-stretch: root.view == "games" ? 1 : 0;
              min-height: root.view == "games" ? 240px : 0px;
              preferred-height: root.view == "games" ? 400px : 0px;
              max-height: root.view == "games" ? 100000px : 0px;
              VerticalLayout {
            HorizontalBox {
                Button { text: "First"; clicked => { root.navigate("first"); } }
                Button { text: "Previous"; clicked => { root.navigate("previous"); } }
                Button { text: "Next"; clicked => { root.navigate("next"); } }
                Button { text: "Last"; clicked => { root.navigate("last"); } }
                Button { text: "Reverse order"; clicked => { root.navigate("sort"); } }
                Button { text: "Toggle even IDs"; clicked => { root.navigate("filter"); } }
            }
            HorizontalBox {
                Button { text: "Start work"; clicked => { root.navigate("start"); } }
                Button { text: "Cancel work"; clicked => { root.navigate("cancel"); } }
                Button { text: "Refresh progress"; clicked => { root.navigate("refresh"); } }
            }
            Text { text: root.status; }
            Text { text: root.heading; }
            Text { text: root.selection; }
            table := StandardTableView {
                accessible-label: "Synthetic games";
                columns: root.headers;
                rows: root.rows;
                current-row-changed(index) => { root.selected(index); }
            }
              }
            }
        }
    }
}
struct Rows(TableOrder);
impl slint::Model for Rows {
    type Data = slint::ModelRc<slint::StandardListViewItem>;
    fn row_count(&self) -> usize {
        self.0.count()
    }
    fn row_data(&self, row: usize) -> Option<Self::Data> {
        self.0.id(row)?;
        let cells = (0..HEADERS.len())
            .map(|c| {
                slint::StandardListViewItem::from(slint::SharedString::from(
                    self.0.cell(row, c).unwrap(),
                ))
            })
            .collect::<Vec<_>>();
        Some(slint::ModelRc::new(slint::VecModel::from(cells)))
    }
    fn model_tracker(&self) -> &dyn slint::ModelTracker {
        &()
    }
}
fn refresh(ui: &Probe, state: &LabState) {
    ui.set_view(state.preview().view().name().into());
    ui.set_text_scale(state.scale() as i32);
    ui.set_scale_label(state.scale_label().into());
    ui.set_dialog_status(state.dialog_status().into());
    ui.set_board_description(state.preview().description().into());
    if state.preview().view().name() == "board" {
        let rows = (0..8)
            .map(|r| {
                let cells = (0..8)
                    .map(|c| slint::SharedString::from(state.preview().square(r * 8 + c).1))
                    .collect::<Vec<_>>();
                slint::ModelRc::new(slint::VecModel::from(cells))
            })
            .collect::<Vec<_>>();
        ui.set_board_rows(slint::ModelRc::new(slint::VecModel::from(rows)));
    }
    ui.set_heading(format!("{} logical rows", state.order().count()).into());
    ui.set_status(state.status().into());
    ui.set_selection(state.selection_label().into());
}
fn main() -> Result<(), slint::PlatformError> {
    let ui = Probe::new()?;
    ui.set_chart_labels(slint::ModelRc::new(slint::VecModel::from(
        CHART
            .map(|(n, v)| slint::SharedString::from(format!("{n}: {v} units")))
            .to_vec(),
    )));
    ui.set_chart_values(slint::ModelRc::new(slint::VecModel::from(
        CHART.map(|(_, v)| v as f32 / 100.).to_vec(),
    )));
    let page = Rc::new(RefCell::new(LabState::default()));
    let columns = HEADERS
        .iter()
        .map(|title| {
            let mut column = slint::TableColumn::default();
            column.title = (*title).into();
            column
        })
        .collect::<Vec<_>>();
    ui.set_headers(slint::ModelRc::new(slint::VecModel::from(columns)));
    ui.set_rows(slint::ModelRc::new(Rows(page.borrow().order())));
    refresh(&ui, &page.borrow());
    let timer = slint::Timer::default();
    let timer_page = page.clone();
    let timer_ui = ui.as_weak();
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(100),
        move || {
            if let Some(ui) = timer_ui.upgrade() {
                let status = timer_page.borrow().status();
                if ui.get_status().as_str() != status {
                    ui.set_status(status.into());
                }
            }
        },
    );
    let selection_page = page.clone();
    let selection_ui = ui.as_weak();
    ui.on_selected(move |index| {
        if index < 0 {
            return;
        }
        let mut state = selection_page.borrow_mut();
        if let Some(id) = state.order().id(index as usize) {
            state.action(&format!("select:{id}"));
            if let Some(ui) = selection_ui.upgrade() {
                ui.set_selection(state.selection_label().into());
            }
        }
    });
    let weak = ui.as_weak();
    ui.on_navigate(move |action| {
        if let Some(dialog) = plybridge_native_dialogs::Action::parse(action.as_str()) {
            // No RefCell borrow while a native modal may pump the event loop.
            let status = plybridge_native_dialogs::run(dialog);
            page.borrow_mut().set_dialog_status(status);
            if let Some(ui) = weak.upgrade() {
                refresh(&ui, &page.borrow());
            }
            return;
        }
        let (order, changed, position) = {
            let mut state = page.borrow_mut();
            let before = state.order();
            state.action(action.as_str());
            if let Some(ui) = weak.upgrade() {
                refresh(&ui, &state);
            }
            (
                state.order(),
                before != state.order(),
                state.selection_position(),
            )
        };
        if let Some(ui) = weak.upgrade() {
            if changed {
                ui.set_rows(slint::ModelRc::new(Rows(order)));
            }
            if matches!(
                action.as_str(),
                "first" | "previous" | "next" | "last" | "sort" | "filter"
            ) {
                ui.invoke_reveal(position.map(|p| p as i32).unwrap_or(-1));
            }
        }
    });
    ui.run()
}
