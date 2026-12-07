use plybridge_lab::paging::PageState;
use std::sync::Mutex;
#[tauri::command]
fn navigate(
    action: String,
    state: tauri::State<'_, Mutex<PageState>>,
) -> Result<(String, Vec<String>), String> {
    let mut page = state
        .lock()
        .map_err(|_| "Navigation state unavailable".to_owned())?;
    page.action(&action);
    Ok((page.heading(), page.rows()))
}
fn main() {
    tauri::Builder::default()
        .manage(Mutex::new(PageState::default()))
        .invoke_handler(tauri::generate_handler![navigate])
        .run(tauri::generate_context!())
        .expect("run probe");
}
