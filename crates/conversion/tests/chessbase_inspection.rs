use plybridge_conversion::{Cancel, Format, Policy, detect, inspect, plan, verify};
use std::{
    fs,
    path::{Path, PathBuf},
};
fn fixture(name: &str, extension: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/chessbase")
        .join(name)
        .join(format!("{name}.{extension}"))
}
fn copy_fixture(name: &str, extension: &str, destination: &Path) -> PathBuf {
    let source = fixture(name, extension);
    for item in fs::read_dir(source.parent().unwrap()).unwrap() {
        let item = item.unwrap();
        fs::copy(item.path(), destination.join(item.file_name())).unwrap();
    }
    destination.join(source.file_name().unwrap())
}
fn snapshot(path: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut files: Vec<_> = fs::read_dir(path)
        .unwrap()
        .map(|e| {
            let p = e.unwrap().path();
            (p.clone(), fs::read(p).unwrap())
        })
        .collect();
    files.sort_by(|a, b| a.0.cmp(&b.0));
    files
}
#[test]
fn classic_and_modern_inspection_counts_and_source_preservation() {
    for (name, extension, format, plies, other) in [
        ("classic", "cbh", Format::Cbh, 3, "guiding_text"),
        ("modern", "2cbh", Format::TwoCbh, 4, "inactive"),
    ] {
        let temp = tempfile::tempdir().unwrap();
        let path = copy_fixture(name, extension, temp.path());
        let before = snapshot(temp.path());
        assert_eq!(detect(&path).unwrap(), format);
        let inspected = inspect(&path, format, 1, &Cancel::default()).unwrap();
        assert_eq!(inspected.record_count, Some(2));
        assert_eq!(inspected.preview.len(), 1);
        assert_eq!(inspected.preview[0].plies, plies);
        assert!(inspected.native_format_revision.is_some());
        assert!(!inspected.driver.write);
        let c = inspected.chessbase.unwrap();
        assert_eq!(c.record_kinds.get("game"), Some(&1));
        assert_eq!(c.record_kinds.get(other), Some(&1));
        if format == Format::TwoCbh {
            // The upstream fixture builder adds an empty frame to the inactive record.
            assert_eq!(c.annotation_references, Some(2));
            assert_eq!(c.checked_playable_annotation_frames, 1);
            assert_eq!(c.annotation_kinds.get("TextBefore"), Some(&1));
            assert_eq!(c.annotation_kinds.get("Symbols"), Some(&1));
        }
        assert!(!c.conversion_available);
        assert!(c.annotation_payload_coverage.starts_with("unknown"));
        assert!(
            plan(
                &path,
                format,
                &temp.path().join("result.pgn"),
                Format::Pgn,
                Policy::Strict
            )
            .is_err()
        );
        assert!(
            plan(
                &path,
                format,
                &temp.path().join("result.pb"),
                Format::PlyByte,
                Policy::Strict
            )
            .is_err()
        );
        assert!(
            verify(
                &path,
                format,
                &path,
                format,
                Policy::Strict,
                &Cancel::default()
            )
            .is_err()
        );
        assert_eq!(snapshot(temp.path()), before);
    }
}
#[test]
fn missing_companion_and_malformed_archive_are_actionable() {
    let temp = tempfile::tempdir().unwrap();
    let path = copy_fixture("classic", "cbh", temp.path());
    fs::remove_file(temp.path().join("classic.cbg")).unwrap();
    let e = inspect(&path, Format::Cbh, 1, &Cancel::default()).unwrap_err();
    assert!(e.message.contains("classic.cbg"), "{e}");
    for (extension, format) in [("cbv", Format::Cbv), ("cbz", Format::Cbz)] {
        let path = temp.path().join(format!("invalid.{extension}"));
        fs::write(&path, b"invalid archive").unwrap();
        assert_eq!(detect(&path).unwrap(), format);
        assert!(
            inspect(&path, format, 1, &Cancel::default())
                .unwrap_err()
                .message
                .contains("CBVault archive")
        );
    }
}
#[test]
fn cancelled_inspection_and_chessbase_output_refused() {
    let c = Cancel::default();
    c.cancel();
    assert!(
        inspect(&fixture("modern", "2cbh"), Format::TwoCbh, 1, &c)
            .unwrap_err()
            .cancelled
    );
    let temp = tempfile::tempdir().unwrap();
    let pgn = temp.path().join("source.pgn");
    fs::write(&pgn, b"1. e4 *").unwrap();
    assert!(
        plan(
            &pgn,
            Format::Pgn,
            &temp.path().join("new.cbh"),
            Format::Cbh,
            Policy::Strict
        )
        .is_err()
    );
}
