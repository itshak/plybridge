use plybridge_conversion::*;
use std::{fs, path::Path};
fn fixture(path: &Path) {
    fs::write(path, include_bytes!("fixtures/annotated.pgn")).unwrap();
}
fn convert(a: &Path, b: &Path, cancel: &Cancel) -> Receipt {
    execute(
        plan(a, detect(a).unwrap(), b, detect(b).unwrap(), Policy::Strict).unwrap(),
        cancel,
        |_| {},
    )
}
#[test]
fn real_native_roundtrip_and_golden_expectations() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("games.pgn");
    let database = dir.path().join("games.plybyte");
    let export = dir.path().join("export.pgn");
    fixture(&source);
    let before = fs::read(&source).unwrap();
    let c = Cancel::default();
    let preview = inspect(&source, Format::Pgn, 1, &c).unwrap();
    assert_eq!(preview.preview[0].white.as_deref(), Some("Alice Example"));
    assert_eq!(preview.preview[0].plies, 4);
    assert!(!preview.preview_complete);
    let receipt = convert(&source, &database, &c);
    assert_eq!(receipt.outcome, Outcome::Completed, "{receipt:?}");
    assert_eq!(receipt.written_records, 3);
    let db_before = fs::read(&database).unwrap();
    let db = plybyte::NativeDatabase::open_read_only(&database, Default::default()).unwrap();
    db.read(&c, |s| {
        assert_eq!(s.count()?, 3);
        let g = s.game(plybyte::GameId(1))?;
        assert_eq!(
            g.header.tags.get("CustomTag").map(String::as_str),
            Some("retained")
        );
        assert_eq!(g.header.white_elo, Some(2100));
        assert_eq!(g.line.initial_comments, ["opening note"]);
        let n = &g.line.moves[0];
        assert_eq!(n.annotation.before, ["before e4"]);
        assert_eq!(n.annotation.after, ["after e4"]);
        assert_eq!(n.annotation.nags, [1]);
        assert_eq!(n.alternatives.len(), 1);
        assert_eq!(
            n.alternatives[0].moves[1].alternatives[0].moves[0]
                .annotation
                .nags,
            [5]
        );
        assert_eq!(
            s.game(plybyte::GameId(2))?.start.board()?.fullmove_number(),
            42
        );
        assert_eq!(s.game(plybyte::GameId(3))?.line.moves.len(), 0);
        Ok(())
    })
    .unwrap();
    db.close();
    let receipt = convert(&database, &export, &c);
    assert_eq!(receipt.outcome, Outcome::Completed, "{receipt:?}");
    assert!(
        verify(
            &source,
            Format::Pgn,
            &export,
            Format::Pgn,
            Policy::Strict,
            &c
        )
        .unwrap()
        .equal
    );
    assert_eq!(fs::read(&source).unwrap(), before);
    assert_eq!(fs::read(&database).unwrap(), db_before);
    assert!(fs::read_to_string(&export).unwrap().contains("{after e4}"));
}
#[test]
fn malformed_unsupported_cancellation_and_conflict() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("bad.pgn");
    let dest = dir.path().join("out.plybyte");
    let c = Cancel::default();
    for bad in ["1. e4", "[Variant \"Atomic\"]\n\n*", "1. e4 (1. d4 *"] {
        fs::write(&source, bad).unwrap();
        assert_eq!(convert(&source, &dest, &c).outcome, Outcome::Failed);
        assert!(!dest.exists());
    }
    fixture(&source);
    let plan_before = plan(&source, Format::Pgn, &dest, Format::PlyByte, Policy::Strict).unwrap();
    fs::write(&dest, "existing").unwrap();
    assert_eq!(execute(plan_before, &c, |_| {}).outcome, Outcome::Failed);
    assert_eq!(fs::read(&dest).unwrap(), b"existing");
    fs::remove_file(&dest).unwrap();
    let p = plan(&source, Format::Pgn, &dest, Format::PlyByte, Policy::Strict).unwrap();
    let receipt = execute(p, &c, |p| {
        if matches!(p.phase, Phase::Verifying) {
            c.cancel();
        }
    });
    assert_eq!(receipt.outcome, Outcome::Cancelled);
    assert!(!dest.exists());
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
}
#[test]
fn empty_and_mismatch() {
    let dir = tempfile::tempdir().unwrap();
    let a = dir.path().join("a.pgn");
    let b = dir.path().join("b.plybyte");
    let c = Cancel::default();
    fs::write(&a, "").unwrap();
    let r = convert(&a, &b, &c);
    assert_eq!(r.outcome, Outcome::Completed, "{r:?}");
    assert_eq!(r.written_records, 0);
    fs::write(&a, "1. e4 *").unwrap();
    assert!(
        !verify(&a, Format::Pgn, &b, Format::PlyByte, Policy::Strict, &c)
            .unwrap()
            .equal
    );
}
#[test]
fn finalization_race_does_not_replace() {
    let dir = tempfile::tempdir().unwrap();
    let a = dir.path().join("a.pgn");
    let b = dir.path().join("b.plybyte");
    fixture(&a);
    let p = plan(&a, Format::Pgn, &b, Format::PlyByte, Policy::Strict).unwrap();
    let r = execute(p, &Cancel::default(), |p| {
        if matches!(p.phase, Phase::Finalizing) {
            fs::write(&b, b"racing writer").unwrap();
        }
    });
    assert_eq!(r.outcome, Outcome::Failed);
    assert_eq!(fs::read(&b).unwrap(), b"racing writer");
}
