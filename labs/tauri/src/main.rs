use plybridge_lab::lab::LabState;
use std::sync::Mutex;
#[tauri::command]
fn navigate(
    action: String,
    state: tauri::State<'_, Mutex<LabState>>,
) -> Result<(usize, usize, String, String, bool, Option<usize>), String> {
    let mut lab = state
        .lock()
        .map_err(|_| "Navigation state unavailable".to_owned())?;
    lab.action(&action);
    let (status, running) = lab.snapshot();
    Ok((
        lab.order().count(),
        lab.selection_position().unwrap_or(lab.offset()),
        lab.selection_label(),
        status,
        running,
        lab.selected(),
    ))
}
#[tauri::command]
fn visible_rows(
    start: usize,
    limit: usize,
    state: tauri::State<'_, Mutex<LabState>>,
) -> Result<Vec<(usize, Vec<String>)>, String> {
    let order = state
        .lock()
        .map_err(|_| "Navigation state unavailable".to_owned())?
        .order();
    let end = start.saturating_add(limit.min(100)).min(order.count());
    Ok((start.min(order.count())..end)
        .filter_map(|p| {
            Some((
                order.id(p)?,
                (0..4).filter_map(|c| order.cell(p, c)).collect(),
            ))
        })
        .collect())
}
fn main() {
    tauri::Builder::default()
        .manage(Mutex::new(LabState::default()))
        .invoke_handler(tauri::generate_handler![navigate, visible_rows])
        .run(tauri::generate_context!())
        .expect("run probe");
}
