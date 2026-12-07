use gpui_kit::component::button::*;
use gpui_kit::component::label::Label;
use gpui_kit::component::*;
use gpui_kit::*;
struct Probe;
impl Render for Probe {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .v_flex()
            .gap_2()
            .size_full()
            .items_center()
            .justify_center()
            .child(Label::new(format!(
                "PlyBridge lab: {} logical rows",
                plybridge_lab::ROWS
            )))
            .child(
                Button::new("probe")
                    .primary()
                    .label("Read last synthetic row")
                    .on_click(|_, _, _| {
                        println!("{:?}", plybridge_lab::row(plybridge_lab::ROWS - 1))
                    }),
            )
    }
}
fn main() {
    gpui_kit::application().run(|cx| {
        gpui_kit::init(cx);
        gpui_kit::open_window(WindowOptions::default(), cx, |_, cx| cx.new(|_| Probe))
            .expect("open window");
    });
}
