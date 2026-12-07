slint::slint! {
    import { Button, VerticalBox } from "std-widgets.slint";
    export component Probe inherits Window {
        title: "PlyBridge Slint lab";
        in property <string> heading;
        callback read-row();
        VerticalBox {
            Text { text: root.heading; }
            Button { text: "Read last synthetic row"; clicked => { root.read-row(); } }
        }
    }
}
fn main() -> Result<(), slint::PlatformError> {
    let ui = Probe::new()?;
    ui.set_heading(format!("PlyBridge lab: {} logical rows", plybridge_lab::ROWS).into());
    ui.on_read_row(|| println!("{:?}", plybridge_lab::row(plybridge_lab::ROWS - 1)));
    ui.run()
}
