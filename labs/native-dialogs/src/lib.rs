//! Native file-dialog probes. Never read personal source contents or overwrite files.
use std::{
    fs::OpenOptions,
    io::Write,
    path::{Path, PathBuf},
};
#[derive(Clone, Copy)]
pub enum Action {
    Source,
    Export,
}
impl Action {
    pub fn parse(action: &str) -> Option<Self> {
        match action {
            "open-source" => Some(Self::Source),
            "export-report" => Some(Self::Export),
            _ => None,
        }
    }
    fn title(self) -> &'static str {
        match self {
            Self::Source => "PlyBridge — select PGN source",
            Self::Export => "PlyBridge — export synthetic report",
        }
    }
}
fn finish(action: Action, path: Option<PathBuf>) -> String {
    let Some(path) = path else {
        return "File dialog cancelled".into();
    };
    match action {
        Action::Source => {
            if path
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("pgn"))
                && path.is_file()
            {
                "Source selected (contents not read)".into()
            } else {
                "Source error: select a PGN file".into()
            }
        }
        Action::Export => match write_report(&path) {
            Ok(()) => "Synthetic report exported".into(),
            Err(error) => format!("Export error: {}", error.kind()),
        },
    }
}
fn write_report(path: &Path) -> std::io::Result<()> {
    let mut f = OpenOptions::new().write(true).create_new(true).open(path)?;
    f.write_all(b"PlyBridge synthetic GUI lab report\nNo real conversion data.\n")
}
pub fn run(action: Action) -> String {
    let dialog = rfd::FileDialog::new().set_title(action.title());
    let path = match action {
        Action::Source => dialog.add_filter("PGN", &["pgn"]).pick_file(),
        Action::Export => dialog
            .add_filter("Text report", &["txt"])
            .set_file_name("plybridge-lab-report.txt")
            .save_file(),
    };
    finish(action, path)
}
pub async fn run_async(action: Action) -> String {
    let dialog = rfd::AsyncFileDialog::new().set_title(action.title());
    let handle = match action {
        Action::Source => dialog.add_filter("PGN", &["pgn"]).pick_file().await,
        Action::Export => {
            dialog
                .add_filter("Text report", &["txt"])
                .set_file_name("plybridge-lab-report.txt")
                .save_file()
                .await
        }
    };
    finish(action, handle.map(|h| h.path().to_path_buf()))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_overwrite_and_cancellation() {
        let file = std::env::temp_dir().join(format!(
            "plybridge-dialog-test-{}-{}.txt",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        assert_eq!(finish(Action::Source, None), "File dialog cancelled");
        assert_eq!(
            finish(Action::Export, Some(file.clone())),
            "Synthetic report exported"
        );
        assert!(finish(Action::Export, Some(file.clone())).starts_with("Export error:"));
        assert_eq!(
            std::fs::read_to_string(&file).unwrap(),
            "PlyBridge synthetic GUI lab report\nNo real conversion data.\n"
        );
        std::fs::remove_file(file).unwrap();
    }
}
