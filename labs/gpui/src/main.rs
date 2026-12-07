use gpui_kit::component::button::*;
use gpui_kit::component::label::Label;
use gpui_kit::component::*;
use gpui_kit::*;
use plybridge_lab::paging::{ACTIONS, PageState};
#[derive(Default)]
struct Probe {
    page: PageState,
}
impl Render for Probe {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut controls = div().h_flex().gap_2();
        for (action, label) in ACTIONS {
            controls = controls.child(Button::new(action).label(label).on_click(cx.listener(
                move |this, _, _, cx| {
                    this.page.action(action);
                    cx.notify();
                },
            )));
        }
        div()
            .v_flex()
            .gap_2()
            .size_full()
            .p_4()
            .child(Label::new("PlyBridge GPUI lab"))
            .child(controls)
            .child(Label::new(self.page.heading()))
            .child(
                div()
                    .id("rows")
                    .v_flex()
                    .flex_1()
                    .overflow_y_scroll()
                    .children(self.page.rows().into_iter().map(Label::new)),
            )
    }
}
fn main() {
    gpui_kit::application().run(|cx| {
        gpui_kit::init(cx);
        gpui_kit::open_window(WindowOptions::default(), cx, |_, cx| {
            cx.new(|_| Probe::default())
        })
        .expect("open window");
    });
}
