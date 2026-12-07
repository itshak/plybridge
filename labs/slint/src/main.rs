use plybridge_lab::lab::LabState;
use std::{cell::RefCell, rc::Rc};
slint::slint! {
    import { Button, VerticalBox, HorizontalBox, ListView } from "std-widgets.slint";
    export component Probe inherits Window {
        title: "PlyBridge Slint lab";
        preferred-width: 900px;
        preferred-height: 650px;
        in property <string> heading;
        in property <string> status;
        in property <[string]> rows;
        callback navigate(string);
        VerticalBox {
            Text { text: "PlyBridge Slint lab"; }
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
            ListView { for row in root.rows: Text { text: row; height: 24px; } }
        }
    }
}
fn refresh(ui: &Probe, state: &LabState) {
    ui.set_heading(state.heading().into());
    ui.set_status(state.status().into());
    let rows = state
        .rows()
        .into_iter()
        .map(slint::SharedString::from)
        .collect::<Vec<_>>();
    ui.set_rows(slint::ModelRc::new(slint::VecModel::from(rows)));
}
fn main() -> Result<(), slint::PlatformError> {
    let ui = Probe::new()?;
    let page = Rc::new(RefCell::new(LabState::default()));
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
    let weak = ui.as_weak();
    ui.on_navigate(move |action| {
        let mut page = page.borrow_mut();
        page.action(action.as_str());
        if let Some(ui) = weak.upgrade() {
            refresh(&ui, &page);
        }
    });
    ui.run()
}
