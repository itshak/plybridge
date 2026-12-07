use plybridge_lab::paging::PageState;
use std::{cell::RefCell, rc::Rc};
slint::slint! {
    import { Button, VerticalBox, HorizontalBox, ListView } from "std-widgets.slint";
    export component Probe inherits Window {
        title: "PlyBridge Slint lab";
        preferred-width: 900px;
        preferred-height: 650px;
        in property <string> heading;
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
            Text { text: root.heading; }
            ListView { for row in root.rows: Text { text: row; height: 24px; } }
        }
    }
}
fn refresh(ui: &Probe, state: &PageState) {
    ui.set_heading(state.heading().into());
    let rows = state
        .rows()
        .into_iter()
        .map(slint::SharedString::from)
        .collect::<Vec<_>>();
    ui.set_rows(slint::ModelRc::new(slint::VecModel::from(rows)));
}
fn main() -> Result<(), slint::PlatformError> {
    let ui = Probe::new()?;
    let page = Rc::new(RefCell::new(PageState::default()));
    refresh(&ui, &page.borrow());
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
