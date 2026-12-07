//! Read-only source catalogue, with native projection routes for unpacked databases.
use super::{Cancel, Capability, Driver, Format, Inspection, Preview, Result, fail};
use cbvault::bridge::{Database, GameBuf, Generation, ReadMode, generation_of, stem_of};
use cbvault_format::{archive::Archive, game::RecordKind};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Coverage {
    pub generation: String,
    pub observed_header_version: Option<u8>,
    pub family_members: Vec<PathBuf>,
    pub record_kinds: BTreeMap<String, u64>,
    pub annotation_references: Option<u64>,
    pub annotation_payload_coverage: String,
    pub checked_playable_annotation_frames: u64,
    pub annotation_kinds: BTreeMap<String, u64>,
    pub archive_members: Option<u64>,
    pub archive_member_preview: Vec<String>,
    pub conversion_available: bool,
}

pub(super) fn candidate(path: &Path) -> Option<Format> {
    let extension = path.extension()?.to_str()?.to_ascii_lowercase();
    match extension.as_str() {
        "cbv" => Some(Format::Cbv),
        "cbz" => Some(Format::Cbz),
        _ if stem_of(path) != path => match generation_of(path) {
            Generation::Classic => Some(Format::Cbh),
            Generation::TwoCbh => Some(Format::TwoCbh),
            Generation::Unknown => None,
        },
        _ => None,
    }
}

pub(super) fn driver(format: Format) -> Driver {
    let archive = matches!(format, Format::Cbv | Format::Cbz);
    Driver {
        format,
        id: if archive {
            "cbvault-archive"
        } else {
            "cbvault-native"
        }
        .into(),
        version: "0.5.1+git.e2106f6".into(),
        read: true,
        write: false,
        capabilities: if archive {
            vec![]
        } else {
            vec![Capability::Headers, Capability::Moves,Capability::Comments,Capability::Nags,Capability::NestedVariations,Capability::CustomStarts,Capability::Chess960,Capability::NullMoves,Capability::NativeRecordFacts]
        },
        limitations: vec![
            if archive {"Archive inspection only; extraction and conversion are not qualified.".into()}else{"Direct playable-record projection requires explicit loss consent. Native metadata is incomplete; no lossless ChessBase round-trip claim.".into()},
            "Inspection checks frames, not full logical conversion. Conversion receipts account for unsupported and unresolved annotations.".into(),
            if archive {
                "Unencrypted archive directory inspection only; no extraction or password handling. Initial inspection capped at 64 MiB.".into()
            } else {
                "Record-kind counts are header catalogue counts; only preview records have their mainline decoded. Non-playable records are not converted.".into()
            },
        ],
    }
}

pub(super) fn inspect(
    path: &Path,
    format: Format,
    limit: usize,
    cancel: &Cancel,
) -> Result<Inspection> {
    cancel.check()?;
    if candidate(path) != Some(format) {
        return Err(fail(
            "Selected ChessBase format does not match the source family or archive extension",
        ));
    }
    let mut out = Inspection {
        driver: driver(format),
        record_count: None,
        preview: vec![],
        preview_complete: false,
        native_format_revision: None,
        warnings: vec![],
        chessbase: None,
    };
    let mut coverage = Coverage {
        conversion_available: format.is_native_chessbase(),
        annotation_payload_coverage: "unknown: no complete native logical annotation traversal"
            .into(),
        ..Default::default()
    };
    if matches!(format, Format::Cbv | Format::Cbz) {
        if path.metadata()?.len() > 64 * 1024 * 1024 {
            return Err(fail(
                "Archive exceeds the current bounded directory-inspection limit (64 MiB)",
            ));
        }
        let archive = Archive::open(path).map_err(|e| {
            fail(format!(
                "CBVault archive: {e}; encrypted and unsupported variants are not handled"
            ))
        })?;
        coverage.generation = "CBVault archive directory (payload not checked)".into();
        coverage.family_members.push(path.to_owned());
        coverage.archive_members = Some(archive.list().len() as u64);
        for member in archive.list().iter().take(limit) {
            cancel.check()?;
            coverage
                .archive_member_preview
                .push(member.name().to_owned());
        }
        out.warnings
            .push("Archive member count is not a chess record count; no members extracted.".into());
    } else {
        let db = Database::open_with_mode(path, ReadMode::Positioned)
            .map_err(|e| fail(format!("CBVault source family: {e}")))?;
        coverage.generation = db.generation().as_str().into();
        let expected = match format {
            Format::Cbh => Generation::Classic,
            _ => Generation::TwoCbh,
        };
        if db.generation() != expected {
            return Err(fail("CBVault generation does not match selected format"));
        }
        let header = db.header_source();
        coverage.observed_header_version = if let Some(classic) = header.as_classic() {
            Some(classic.format_version())
        } else if let Some(modern) = header.as_twocbh() {
            Some(
                modern
                    .generation_byte()
                    .map_err(|e| fail(format!("CBVault header generation: {e}")))?,
            )
        } else {
            None
        };
        out.native_format_revision = coverage.observed_header_version.map(u32::from);
        let m = db.members();
        let mut paths = BTreeSet::new();
        for path in [
            &m.headers,
            &m.moves,
            &m.annotations,
            &m.players,
            &m.tournaments,
            &m.annotators,
            &m.sources,
        ] {
            if path.is_file() {
                paths.insert(path.clone());
            }
        }
        for (_, path) in m.optional() {
            if path.is_file() {
                paths.insert(path.to_owned());
            }
        }
        coverage.family_members = paths.into_iter().collect();
        out.record_count = Some(u64::from(db.records()));
        let mut annotations = 0;
        let mut playable = 0usize;
        let mut buf = GameBuf::new();
        let mut annotation_scratch = Vec::new();
        for id in 1..=db.records() {
            cancel.check()?;
            let h = db
                .header_ref(id)
                .map_err(|e| fail(format!("CBVault record {id}: {e}")))?;
            let kind = if h.is_deleted() {
                "inactive"
            } else {
                match h.kind() {
                    RecordKind::Game => "game",
                    RecordKind::Analysis => "analysis",
                    RecordKind::Text => "guiding_text",
                    RecordKind::Unknown(_) => "unknown",
                }
            };
            *coverage.record_kinds.entry(kind.into()).or_default() += 1;
            let referenced = db
                .annotation_offset(&h)
                .map_err(|e| fail(format!("CBVault annotation pointer {id}: {e}")))?
                != 0;
            if referenced {
                annotations += 1;
            }
            if matches!(kind, "game" | "analysis") {
                playable += 1;
                if referenced {
                    db.visit_annotation_facts(id, &mut annotation_scratch, |fact| {
                        *coverage
                            .annotation_kinds
                            .entry(format!("{:?}", fact.kind()))
                            .or_default() += 1;
                        Ok(())
                    })
                    .map_err(|e| fail(format!("CBVault annotation frame {id}: {e}")))?;
                    coverage.checked_playable_annotation_frames += 1;
                }
                if out.preview.len() < limit {
                    let g = db
                        .game_with(id, &mut buf, false)
                        .map_err(|e| fail(format!("CBVault record {id}: {e}")))?;
                    let named = |s: &str| (!s.is_empty()).then(|| s.to_owned());
                    let result = match h.result().field() {
                        0 | 4 => "BlackWin",
                        1 | 5 => "Draw",
                        2 | 6 => "WhiteWin",
                        3 => "Unfinished",
                        _ => "Unknown",
                    };
                    out.preview.push(Preview {
                        ordinal: u64::from(id),
                        white: named(g.white),
                        black: named(g.black),
                        event: named(g.event),
                        result: result.into(),
                        plies: u32::try_from(g.moves.len())
                            .map_err(|_| fail("Native ply count overflow"))?,
                    });
                }
            }
        }
        coverage.annotation_references = Some(annotations);
        out.preview_complete = playable == out.preview.len();
        out.warnings.push("References include inactive records. Native playable annotation frames are checked, but attachments, language fidelity and destination representability are not established. Observed header version is not proof of conversion support.".into());
    }
    cancel.check()?;
    out.chessbase = Some(coverage);
    Ok(out)
}
