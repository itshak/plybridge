use plybridge_lab::{lab::LabState, preview::CHART};
use std::sync::Mutex;
#[tauri::command]
fn navigate(
    action: String,
    state: tauri::State<'_, Mutex<LabState>>,
) -> Result<
    (
        usize,
        usize,
        String,
        String,
        bool,
        Option<usize>,
        String,
        u32,
    ),
    String,
> {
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
        lab.preview().view().name().to_owned(),
        lab.scale(),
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
#[tauri::command]
fn preview(
    state: tauri::State<'_, Mutex<LabState>>,
) -> Result<(String, Vec<(String, String)>, Vec<(String, u32)>), String> {
    let lab = state
        .lock()
        .map_err(|_| "Preview state unavailable".to_owned())?;
    Ok((
        lab.preview().description(),
        (0..64).map(|i| lab.preview().square(i)).collect(),
        CHART.into_iter().map(|(n, v)| (n.to_owned(), v)).collect(),
    ))
}
#[tauri::command]
async fn native_dialog(action: String) -> Result<String, String> {
    let action =
        plybridge_native_dialogs::Action::parse(&action).ok_or("Unknown file dialog action")?;
    Ok(plybridge_native_dialogs::run_async(action).await)
}
fn main() {
    tauri::Builder::default()
        .manage(Mutex::new(LabState::default()))
        .invoke_handler(tauri::generate_handler![
            navigate,
            visible_rows,
            preview,
            native_dialog
        ])
        .run(tauri::generate_context!())
        .expect("run probe");
}
