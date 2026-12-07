#[tauri::command]
fn fixture_rows() -> usize {
    plybridge_lab::ROWS
}
#[tauri::command]
fn read_row() -> Option<String> {
    plybridge_lab::row(plybridge_lab::ROWS - 1)
}
fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![fixture_rows, read_row])
        .run(tauri::generate_context!())
        .expect("run probe");
}
