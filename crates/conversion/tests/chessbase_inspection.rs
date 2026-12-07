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
        assert!(c.conversion_available);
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

#[test]
fn direct_native_conversion_both_generations_and_destinations() {
    use plybridge_conversion::{Outcome, execute};
    for (name, extension, format, plies) in [
        ("classic", "cbh", Format::Cbh, 3),
        ("modern", "2cbh", Format::TwoCbh, 4),
    ] {
        let src = tempfile::tempdir().unwrap();
        let out = tempfile::tempdir().unwrap();
        let path = copy_fixture(name, extension, src.path());
        let before = snapshot(src.path());
        let c = Cancel::default();
        for (ext, dst) in [("plybyte", Format::PlyByte), ("pgn", Format::Pgn)] {
            let destination = out.path().join(format!("result.{ext}"));
            let p = plan(
                &path,
                format,
                &destination,
                dst,
                Policy::AllowNativeProjection,
            )
            .unwrap();
            let r = execute(p, &c, |_| {});
            assert_eq!(r.outcome, Outcome::Completed, "{r:?}");
            assert_eq!(r.written_records, 1);
            assert!(r.verification.as_ref().unwrap().equal);
            let coverage = r.losses.native_source.as_ref().unwrap();
            assert_eq!(coverage.catalogue.active.games, 1);
            assert_eq!(coverage.catalogue.selected, 1);
            assert!(coverage.projection.metadata_coverage_incomplete);
            if format == Format::TwoCbh {
                assert_eq!(coverage.catalogue.marked_deleted.total(), 1);
                assert_eq!(coverage.projection.source_items, 2);
            } else {
                assert_eq!(coverage.catalogue.active.guiding_texts, 1);
            }
            let v = verify(
                &path,
                format,
                &destination,
                dst,
                Policy::AllowNativeProjection,
                &c,
            )
            .unwrap();
            assert!(v.equal, "{v:?}");
            assert_eq!(v.source_records, 1);
            assert_eq!(v.destination_records, 1);
            if dst == Format::PlyByte {
                let db = plybyte::NativeDatabase::open_read_only(&destination, Default::default())
                    .unwrap();
                db.read(&c, |s| {
                    assert_eq!(s.count()?, 1);
                    let g = s.game(plybyte::GameId(1))?;
                    assert_eq!(g.line.moves.len(), plies);
                    if format == Format::Cbh {
                        assert_eq!(g.line.moves[2].alternatives.len(), 1);
                    } else {
                        assert_eq!(g.line.initial_comments, ["Pre-game comment"]);
                        assert_eq!(g.line.moves[0].annotation.nags, [1]);
                    }
                    Ok(())
                })
                .unwrap();
                db.close();
            } else {
                assert!(r.losses.fields > 0);
            }
        }
        let cancelled = out.path().join("cancelled.pgn");
        let p = plan(
            &path,
            format,
            &cancelled,
            Format::Pgn,
            Policy::AllowNativeProjection,
        )
        .unwrap();
        let c = Cancel::default();
        c.cancel();
        assert_eq!(execute(p, &c, |_| {}).outcome, Outcome::Cancelled);
        assert!(!cancelled.exists());
        assert_eq!(snapshot(src.path()), before);
    }
}
