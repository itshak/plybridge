use plybridge_lab::lab::LabState;
use std::sync::Mutex;
#[tauri::command]
fn navigate(
    action: String,
    state: tauri::State<'_, Mutex<LabState>>,
) -> Result<(String, Vec<String>, String, bool), String> {
    let mut page = state
        .lock()
        .map_err(|_| "Navigation state unavailable".to_owned())?;
    page.action(&action);
    let (status, running) = page.snapshot();
    Ok((page.heading(), page.rows(), status, running))
}
fn main() {
    tauri::Builder::default()
        .manage(Mutex::new(LabState::default()))
        .invoke_handler(tauri::generate_handler![navigate])
        .run(tauri::generate_context!())
        .expect("run probe");
}
