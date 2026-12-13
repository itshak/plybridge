#![forbid(unsafe_code)]
//! Local conversion orchestration over native records. No chess model of our own.
use cbvault::logical::NativeCoverage;
use chessdb::read::{Database as ReadDatabase, RecordCatalogue, RecordStream, VisitError};
pub use plybyte::Cancel;
mod chessbase;
pub use chessbase::Coverage as ChessBaseCoverage;
use plybyte::{
    Error as NativeError, GameId, IndexOptions, NativeDatabase, NativeOptions,
    Result as NativeResult, pgn,
    records::{PlayableRecord, RecordAttributes},
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File, OpenOptions},
    io::{BufReader, BufWriter, Read, Write},
    path::{Path, PathBuf},
    time::Instant,
};

/// Explicit native worker stack for GUI and CLI. Windows executable main stacks
/// can be smaller than Rust test-thread stacks; native decoding and verification
/// must run on a consistently sized worker, not the UI or process main thread.
pub const WORKER_STACK_BYTES: usize = 8 * 1024 * 1024;

pub type Result<T> = std::result::Result<T, Failure>;
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Failure {
    pub message: String,
    pub cancelled: bool,
}
impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}
impl std::error::Error for Failure {}
impl From<NativeError> for Failure {
    fn from(e: NativeError) -> Self {
        Self {
            cancelled: matches!(e, NativeError::Cancelled),
            message: e.to_string(),
        }
    }
}
impl From<std::io::Error> for Failure {
    fn from(e: std::io::Error) -> Self {
        fail(e.to_string())
    }
}
fn fail(message: impl Into<String>) -> Failure {
    Failure {
        message: message.into(),
        cancelled: false,
    }
}
fn native(e: impl std::fmt::Display) -> NativeError {
    NativeError::Io(e.to_string())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Format {
    Pgn,
    #[serde(rename = "plybyte")]
    PlyByte,
    Cbh,
    #[serde(rename = "2cbh")]
    TwoCbh,
    Cbv,
    Cbz,
}
impl Format {
    pub fn extension(self) -> &'static str {
        match self {
            Self::Pgn => "pgn",
            Self::PlyByte => "plybyte",
            Self::Cbh => "cbh",
            Self::TwoCbh => "2cbh",
            Self::Cbv => "cbv",
            Self::Cbz => "cbz",
        }
    }
    pub fn other(self) -> Option<Self> {
        match self {
            Self::Pgn => Some(Self::PlyByte),
            Self::PlyByte => Some(Self::Pgn),
            Self::Cbh | Self::TwoCbh => Some(Self::PlyByte),
            _ => None,
        }
    }
    pub fn is_native_chessbase(self) -> bool {
        matches!(self, Self::Cbh | Self::TwoCbh)
    }
    pub fn conversion_available(self) -> bool {
        matches!(self, Self::Pgn | Self::PlyByte | Self::Cbh | Self::TwoCbh)
    }
    fn writable(self) -> bool {
        matches!(self, Self::Pgn | Self::PlyByte)
    }

    pub fn driver(self) -> Driver {
        if !self.writable() {
            return chessbase::driver(self);
        }
        let mut capabilities = vec![
            Capability::Headers,
            Capability::Moves,
            Capability::Comments,
            Capability::Nags,
            Capability::NestedVariations,
            Capability::CustomStarts,
            Capability::Chess960,
            Capability::NullMoves,
        ];
        let limitations = match self {
            Self::Pgn => vec![
                "UTF-8 PGN; explicit result and consistent supplied move indicators required; unknown variants rejected".into(),
                "Logical content, not PGN spelling, whitespace, tag order or unknown-value spelling".into(),
                "Native-only facts and entity IDs are not representable".into(),
            ],
            Self::PlyByte => {
                capabilities.extend([Capability::NativeEntityIds, Capability::NativeRecordFacts]);
                vec![
                    "Experimental single-file native format; lock/ownership sidecars may be created on read-only open".into(),
                    "16 GiB default map bound; 120 second native read lease".into(),
                ]
            }
            _ => unreachable!("ChessBase has its own driver"),
        };
        Driver {
            format: self,
            id: match self {
                Self::Pgn => "plybyte-pgn",
                Self::PlyByte => "plybyte-native",
                _ => unreachable!("ChessBase has its own driver"),
            }
            .into(),
            version: "0.3.0+git.e5188aa".into(),
            read: true,
            write: true,
            capabilities,
            limitations,
        }
    }
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Capability {
    Headers,
    Moves,
    Comments,
    Nags,
    NestedVariations,
    CustomStarts,
    Chess960,
    NullMoves,
    NativeEntityIds,
    NativeRecordFacts,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Driver {
    pub format: Format,
    pub id: String,
    pub version: String,
    pub read: bool,
    pub write: bool,
    pub capabilities: Vec<Capability>,
    pub limitations: Vec<String>,
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Policy {
    #[default]
    Strict,
    DropEntityIds,
    /// Explicit consent to the documented native logical projection and non-playable exclusions.
    AllowNativeProjection,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Preview {
    pub ordinal: u64,
    pub white: Option<String>,
    pub black: Option<String>,
    pub event: Option<String>,
    pub result: String,
    pub plies: u32,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Inspection {
    pub driver: Driver,
    pub record_count: Option<u64>,
    pub preview: Vec<Preview>,
    pub preview_complete: bool,
    pub native_format_revision: Option<u32>,
    pub warnings: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chessbase: Option<ChessBaseCoverage>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Plan {
    pub source: PathBuf,
    pub destination: PathBuf,
    pub source_driver: Driver,
    pub destination_driver: Driver,
    pub policy: Policy,
    pub warnings: Vec<String>,
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Writing,
    Verifying,
    Finalizing,
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Progress {
    pub phase: Phase,
    pub records: u64,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NativeSourceCoverage {
    pub catalogue: RecordCatalogue,
    pub projection: NativeCoverage,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Losses {
    pub records: u64,
    pub fields: u64,
    pub white_ids: u64,
    pub black_ids: u64,
    pub event_ids: u64,
    pub site_ids: u64,
    pub examples: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub native_source: Option<NativeSourceCoverage>,
    #[serde(default)]
    pub native_record_fields: std::collections::BTreeMap<String, u64>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Verification {
    pub equal: bool,
    pub source_records: u64,
    pub destination_records: u64,
    pub source_digest: String,
    pub destination_digest: String,
    pub digest_schema: String,
    pub policy: Policy,
    pub permitted_losses: Losses,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Completed,
    Failed,
    Cancelled,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Receipt {
    pub schema_version: u32,
    pub plan: Plan,
    pub outcome: Outcome,
    pub written_records: u64,
    pub losses: Losses,
    pub verification: Option<Verification>,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
    pub staging_residue: Option<PathBuf>,
    pub elapsed_ms: u64,
}

/// Route a new output path. There is deliberately no content to detect yet.
pub fn destination_format(path: &Path) -> Result<Format> {
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or_default();
    if ext.eq_ignore_ascii_case("pgn") {
        Ok(Format::Pgn)
    } else if ext.eq_ignore_ascii_case("plybyte") || ext.eq_ignore_ascii_case("pb") {
        Ok(Format::PlyByte)
    } else {
        Err(fail(
            "Select .pgn or .plybyte, or specify the destination format explicitly",
        ))
    }
}
/// Inspect a bounded content prefix. LMDB's magic identifies a native candidate,
/// not proof that it is PlyByte: the native open validates the format revision,
/// tables, and record content. Text is a PGN candidate validated by the parser.
pub fn detect(path: &Path) -> Result<Format> {
    if !path.metadata()?.is_file() {
        return Err(fail("Source must be a regular file"));
    }
    if let Some(format) = chessbase::candidate(path) {
        return Ok(format);
    }
    let mut prefix = Vec::with_capacity(4096);
    File::open(path)?.take(4096).read_to_end(&mut prefix)?;
    if prefix.get(24..28) == Some(&[0xde, 0xc0, 0xef, 0xbe]) {
        return Ok(Format::PlyByte);
    }
    if prefix.is_empty() {
        return destination_format(path).or(Ok(Format::Pgn));
    }
    // A UTF-8 character may straddle the bounded read boundary.
    let utf8 = match std::str::from_utf8(&prefix) {
        Ok(_) => true,
        Err(e) => e.error_len().is_none(),
    };
    if utf8 && !prefix.iter().any(|b| *b < 32 && !b.is_ascii_whitespace()) {
        return Ok(Format::Pgn);
    }
    // Preserve a useful native reader error for damaged named native files.
    if destination_format(path).ok() == Some(Format::PlyByte) {
        return Ok(Format::PlyByte);
    }
    Err(fail(
        "Unrecognized binary or non-UTF-8 source; supported conversion formats are PGN and native PlyByte",
    ))
}
fn open_read(path: &Path) -> NativeResult<NativeDatabase> {
    NativeDatabase::open_read_only(
        &path.canonicalize().map_err(native)?,
        NativeOptions::default(),
    )
}
/// Both native sources use one statically dispatched stream contract;
/// preserve the exact driver coverage type through the callback.
fn visit_native<S: RecordStream>(
    session: &S,
    mut f: impl FnMut(PlayableRecord, S::Coverage) -> NativeResult<()>,
) -> std::result::Result<RecordCatalogue, VisitError<S::Error, NativeError>> {
    session.stream_records(chessdb::query::Eligibility::GamesAndAnalysis, |r| {
        if r.state != chessdb::lifecycle::RecordState::Active {
            return Err(NativeError::Unsupported(
                "nonactive record transfer requires explicit policy",
            ));
        }
        f(r.record, r.coverage)
    })
}
fn visit(
    path: &Path,
    format: Format,
    cancel: &Cancel,
    mut f: impl FnMut(PlayableRecord) -> NativeResult<()>,
) -> NativeResult<Option<NativeSourceCoverage>> {
    match format {
        Format::Pgn => {
            pgn::read_pgn(
                BufReader::new(File::open(path).map_err(native)?),
                cancel,
                |game| {
                    let attributes = RecordAttributes::authored(&game)?;
                    f(PlayableRecord { game, attributes })
                },
            )?;
            Ok(None)
        }
        Format::PlyByte => {
            let db = open_read(path)?;
            let result = ReadDatabase::read(&db, cancel, |s| {
                let expected = s.count()?;
                let catalogue = visit_native(s, |record, _| f(record)).map_err(|e| match e {
                    VisitError::Request(e) => e,
                    VisitError::Driver(e) => e,
                    VisitError::Visitor(e) => e,
                })?;
                if catalogue.selected != expected {
                    return Err(NativeError::Corrupt(
                        "Native snapshot count differs from visited records".into(),
                    ));
                }
                Ok(())
            });
            db.close();
            result.map(|()| None)
        }
        Format::Cbh | Format::TwoCbh => {
            if chessbase::candidate(path) != Some(format) {
                return Err(NativeError::Invalid(
                    "selected ChessBase generation does not match source".into(),
                ));
            }
            let mut projection = NativeCoverage::default();
            let db = cbvault::bridge::Database::open(path)
                .map_err(cbvault::query::NativeQueryError::from)
                .map_err(NativeError::from)?;
            let catalogue = ReadDatabase::read(&db, cancel, |s| {
                let res = visit_native(s, |record, coverage| {
                    projection.accumulate(&coverage);
                    f(record)
                });
                Ok(res)
            })
            .map_err(NativeError::from)?
            .map_err(|e| match e {
                VisitError::Request(e) => e,
                VisitError::Driver(e) => NativeError::from(e),
                VisitError::Visitor(e) => e,
            })?;
            Ok(Some(NativeSourceCoverage {
                catalogue,
                projection,
            }))
        }
        _ => Err(NativeError::Unsupported(
            "archive conversion is not qualified",
        )),
    }
}
pub fn inspect(path: &Path, format: Format, limit: usize, cancel: &Cancel) -> Result<Inspection> {
    let limit = limit.clamp(1, 200);
    if !format.writable() {
        return chessbase::inspect(path, format, limit, cancel);
    }
    let mut out = Inspection {
        driver: format.driver(),
        record_count: None,
        preview: vec![],
        preview_complete: false,
        native_format_revision: None,
        warnings: vec![],
        chessbase: None,
    };
    let mut stopped = false;
    let mut collect = |r: PlayableRecord| {
        if out.preview.len() >= limit {
            stopped = true;
            return Err(NativeError::Cancelled);
        }
        let h = r.game.header;
        out.preview.push(Preview {
            ordinal: out.preview.len() as u64 + 1,
            white: h.white.name,
            black: h.black.name,
            event: h.event.name,
            result: format!("{:?}", h.result),
            plies: h.mainline_plies,
        });
        Ok(())
    };
    let status = match format {
        Format::Pgn => visit(path, format, cancel, &mut collect).map(|_| ()),
        Format::PlyByte => {
            let db = open_read(path)?;
            out.native_format_revision = Some(db.capabilities(cancel)?.format_revision);
            let result = db.read(cancel, |s| {
                out.record_count = Some(s.count()?);
                s.visit(&mut collect)
            });
            db.close();
            result
        }
        _ => unreachable!("ChessBase inspected separately"),
    };
    match status {
        Ok(()) => {
            out.preview_complete = true;
            if out.record_count.is_none() {
                out.record_count = Some(out.preview.len() as u64);
            }
        }
        Err(NativeError::Cancelled) if stopped => {
            cancel.check()?;
            out.warnings
                .push("Preview is bounded; later records have not been checked.".into());
        }
        Err(e) => return Err(e.into()),
    }
    Ok(out)
}
fn sidecar(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    name.into()
}
fn absent(path: &Path) -> Result<()> {
    match fs::symlink_metadata(path) {
        Ok(_) => Err(fail(format!(
            "Destination already exists: {}",
            path.display()
        ))),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e.into()),
    }
}
fn check_policy(source: Format, destination: Format, policy: Policy) -> Result<()> {
    if !destination.writable() {
        return Err(fail("ChessBase writing is not supported"));
    }
    if !source.conversion_available() {
        return Err(fail("Archive conversion is not qualified"));
    }
    if source.is_native_chessbase() {
        if policy != Policy::AllowNativeProjection {
            return Err(fail(
                "Native projection requires explicit consent: non-playable records and unsupported native facts cannot be preserved. Strict lossless ChessBase conversion is not available.",
            ));
        }
    } else {
        if policy == Policy::AllowNativeProjection {
            return Err(fail(
                "Native projection consent applies only to ChessBase sources",
            ));
        }
        if policy != Policy::Strict && destination != Format::Pgn {
            return Err(fail("Entity ID loss consent is only valid for PGN output"));
        }
    }
    Ok(())
}
pub fn plan(
    source: &Path,
    source_format: Format,
    destination: &Path,
    destination_format: Format,
    policy: Policy,
) -> Result<Plan> {
    check_policy(source_format, destination_format, policy)?;
    if source_format == destination_format {
        return Err(fail("Choose a different output format"));
    }
    let source = source.canonicalize()?;
    if !source.is_file() {
        return Err(fail("Source must be a regular file"));
    }
    let parent = destination
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
        .canonicalize()?;
    let destination = parent.join(
        destination
            .file_name()
            .ok_or_else(|| fail("Destination filename required"))?,
    );
    if source == destination {
        return Err(fail("Source and destination collide"));
    }
    absent(&destination)?;
    if source_format.is_native_chessbase() {
        if chessbase::candidate(&source) != Some(source_format) {
            return Err(fail("Selected native format does not match source"));
        }
        let db = cbvault::bridge::Database::open(&source).map_err(|e| fail(e.to_string()))?;
        let m = db.members();
        if [
            &m.headers,
            &m.moves,
            &m.annotations,
            &m.players,
            &m.tournaments,
            &m.annotators,
            &m.sources,
        ]
        .into_iter()
        .any(|p| p == &destination)
            || m.optional().into_iter().any(|(_, p)| p == destination)
        {
            return Err(fail("Destination is a native source-family member"));
        }
    }
    if destination_format == Format::PlyByte {
        absent(&sidecar(&destination, "-lock"))?;
        absent(&sidecar(&destination, ".plybyte-owner"))?;
    }
    let mut warnings=vec![
        "Path preflight only; full content and fidelity are checked while streaming and reopening the staged output.".into(),
        "Game IDs are source-local; verification compares record order and logical content, not physical IDs or formatting.".into(),
    ];
    if source_format.is_native_chessbase() {
        warnings.push("Native projection: only playable records are converted. Known annotation omissions and incomplete native metadata coverage are reported; equality verifies the selected logical projection, not the complete proprietary database.".into());
    }
    Ok(Plan {
        source,
        destination,
        source_driver: source_format.driver(),
        destination_driver: destination_format.driver(),
        policy,
        warnings,
    })
}
/// Canonical logical digest excludes source-local game IDs, not entity IDs.
/// Start representations are normalized to the native board bytes, not SAN/FEN.
struct Logical {
    count: u64,
    sha: Sha256,
}
impl Logical {
    fn new() -> Self {
        Self {
            count: 0,
            sha: Sha256::new(),
        }
    }
    fn add(&mut self, r: &PlayableRecord) -> NativeResult<()> {
        let mut header = r.game.header.clone();
        header.id = GameId(0);
        let board = r.game.start.board()?.to_board96().map_err(native)?;
        struct HashWriter<'a>(&'a mut Sha256);
        impl Write for HashWriter<'_> {
            fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
                self.0.update(bytes);
                Ok(bytes.len())
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        // Each compact JSON tuple contains no literal newlines; newline
        // framing is unambiguous. This is verification only, not a driver
        // interchange format. The move tree and attributes remain borrowed.
        serde_json::to_writer(
            HashWriter(&mut self.sha),
            &(&header, board.as_slice(), &r.game.line, &r.attributes),
        )
        .map_err(native)?;
        self.sha.update(b"\n");
        self.count += 1;
        Ok(())
    }
    fn finish(self) -> (u64, String) {
        (self.count, format!("{:x}", self.sha.finalize()))
    }
}
fn project(
    r: &mut PlayableRecord,
    target: Format,
    policy: Policy,
    losses: &mut Losses,
    ordinal: u64,
) -> NativeResult<()> {
    if target != Format::Pgn {
        return Ok(());
    }
    let authored = RecordAttributes::authored(&r.game)?;
    let mut fields = Vec::new();
    use chessdb::metadata::{Fact, Score};
    if !matches!(
        r.game.header.result,
        Fact::Missing | Fact::Value(Score::WhiteWin | Score::BlackWin | Score::Draw)
    ) {
        if policy != Policy::AllowNativeProjection {
            return Err(NativeError::Unsupported(
                "score cannot be represented faithfully in PGN",
            ));
        }
        r.game.header.result = Fact::Missing;
        *losses
            .native_record_fields
            .entry("score".into())
            .or_default() += 1;
        losses.fields += 1;
        fields.push("score");
    }
    if r.attributes != authored {
        if policy != Policy::AllowNativeProjection {
            return Err(NativeError::Unsupported(
                "native record facts cannot be represented in PGN",
            ));
        }
        let a = &r.attributes;
        for (name, lost) in [
            ("record_kind", a.kind != authored.kind),
            ("source_provenance", a.provenance.is_some()),
            ("white_last_name", a.names[0].last.is_some()),
            ("white_first_name", a.names[0].first.is_some()),
            ("black_last_name", a.names[1].last.is_some()),
            ("black_first_name", a.names[1].first.is_some()),
            ("author", a.author.is_some()),
            ("annotator", a.annotator.is_some()),
            ("source", a.source.is_some()),
            ("additional_metadata", a.additional.is_some()),
            ("structured_eco", a.eco != authored.eco),
            (
                "reported_moves",
                a.additional.as_ref().is_some_and(|m| !m.counts.is_empty()),
            ),
            ("round", a.round.is_some()),
            ("subround", a.subround.is_some()),
            ("time_controls", a.time_controls != authored.time_controls),
        ] {
            if lost {
                *losses.native_record_fields.entry(name.into()).or_default() += 1;
                losses.fields += 1;
                fields.push(name);
            }
        }
        r.attributes = authored;
    }
    if matches!(
        policy,
        Policy::DropEntityIds | Policy::AllowNativeProjection
    ) {
        let h = &mut r.game.header;
        for (label, entity, count) in [
            ("white", &mut h.white, &mut losses.white_ids),
            ("black", &mut h.black, &mut losses.black_ids),
            ("event", &mut h.event, &mut losses.event_ids),
            ("site", &mut h.site, &mut losses.site_ids),
        ] {
            if entity.id.take().is_some() {
                *count += 1;
                losses.fields += 1;
                fields.push(label);
            }
        }
    }
    if !fields.is_empty() {
        losses.records += 1;
        if losses.examples.len() < 10 {
            losses
                .examples
                .push(format!("Record {ordinal}: {}", fields.join(", ")));
        }
    }
    Ok(())
}
fn comparison(a: Logical, b: Logical, policy: Policy, permitted_losses: Losses) -> Verification {
    let (source_records, source_digest) = a.finish();
    let (destination_records, destination_digest) = b.finish();
    Verification {
        equal: source_records == destination_records && source_digest == destination_digest,
        source_records,
        destination_records,
        source_digest,
        destination_digest,
        digest_schema: "plybridge-logical-v2-sha256".into(),
        policy,
        permitted_losses,
    }
}
pub fn verify(
    source: &Path,
    source_format: Format,
    destination: &Path,
    destination_format: Format,
    policy: Policy,
    cancel: &Cancel,
) -> Result<Verification> {
    check_policy(source_format, destination_format, policy)?;
    let mut a = Logical::new();
    let mut losses = Losses::default();
    let native_source = visit(source, source_format, cancel, |mut r| {
        project(&mut r, destination_format, policy, &mut losses, a.count + 1)?;
        a.add(&r)
    })?;
    losses.native_source = native_source;
    let mut b = Logical::new();
    visit(destination, destination_format, cancel, |r| b.add(&r))?;
    Ok(comparison(a, b, policy, losses))
}
pub fn execute(plan: Plan, cancel: &Cancel, mut progress: impl FnMut(Progress)) -> Receipt {
    let start = Instant::now();
    let mut receipt = Receipt {
        schema_version: 2,
        plan,
        outcome: Outcome::Failed,
        written_records: 0,
        losses: Losses::default(),
        verification: None,
        errors: vec![],
        warnings: vec![],
        staging_residue: None,
        elapsed_ms: 0,
    };
    receipt.warnings.extend(receipt.plan.warnings.clone());
    let result = execute_inner(&mut receipt, cancel, &mut progress);
    match result {
        Ok(()) => receipt.outcome = Outcome::Completed,
        Err(e) => {
            receipt.outcome = if e.cancelled {
                Outcome::Cancelled
            } else {
                Outcome::Failed
            };
            receipt.errors.push(e.message);
        }
    }
    receipt.elapsed_ms = start.elapsed().as_millis().min(u64::MAX as u128) as u64;
    receipt
}
fn execute_inner(
    receipt: &mut Receipt,
    cancel: &Cancel,
    progress: &mut impl FnMut(Progress),
) -> Result<()> {
    cancel.check()?;
    let p = &receipt.plan;
    let p = plan(
        &p.source,
        p.source_driver.format,
        &p.destination,
        p.destination_driver.format,
        p.policy,
    )?;
    let staging = tempfile::Builder::new()
        .prefix(".plybridge-stage-")
        .tempdir_in(
            p.destination
                .parent()
                .ok_or_else(|| fail("Missing destination parent"))?,
        )?;
    let owned_path = staging.path().to_owned();
    let staged = owned_path.join(format!(
        "output.{}",
        p.destination_driver.format.extension()
    ));
    let result = (|| -> Result<()> {
        let mut a = Logical::new();
        let src = p.source_driver.format;
        let dst = p.destination_driver.format;
        progress(Progress {
            phase: Phase::Writing,
            records: 0,
        });
        match dst {
            Format::PlyByte => {
                let db = NativeDatabase::create(
                    &staged,
                    IndexOptions::COMPACT,
                    NativeOptions::default(),
                )?;
                let expected = db.snapshot_id()?;
                let imported = db.import_batches_with_progress(
                    expected,
                    4,
                    cancel,
                    |r| {
                        receipt.written_records = r.committed;
                        progress(Progress {
                            phase: Phase::Writing,
                            records: r.committed,
                        });
                        Ok(())
                    },
                    |push| {
                        receipt.losses.native_source = visit(&p.source, src, cancel, |r| {
                            a.add(&r)?;
                            push(plybyte::Mutation::InsertRecord(r))
                        })?;
                        Ok(())
                    },
                );
                db.close();
                imported.map_err(|e| Failure::from(e.error))?;
            }
            Format::Pgn => {
                let file = OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(&staged)?;
                let mut out = BufWriter::new(file);
                let native_source = visit(&p.source, src, cancel, |mut r| {
                    project(&mut r, dst, p.policy, &mut receipt.losses, a.count + 1)?;
                    pgn::write_pgn(&r.game, &mut out, cancel)?;
                    a.add(&r)?;
                    receipt.written_records = a.count;
                    progress(Progress {
                        phase: Phase::Writing,
                        records: a.count,
                    });
                    Ok(())
                })?;
                receipt.losses.native_source = native_source;
                out.flush()?;
                out.get_ref().sync_all()?;
                drop(out);
            }
            _ => return Err(fail("ChessBase writing is not supported")),
        }
        let mut b = Logical::new();
        progress(Progress {
            phase: Phase::Verifying,
            records: 0,
        });
        visit(&staged, dst, cancel, |r| {
            b.add(&r)?;
            progress(Progress {
                phase: Phase::Verifying,
                records: b.count,
            });
            Ok(())
        })?;
        let v = comparison(a, b, p.policy, receipt.losses.clone());
        let equal = v.equal;
        receipt.verification = Some(v);
        if !equal {
            return Err(fail(
                "Reopened staged destination differs from logical source",
            ));
        }
        progress(Progress {
            phase: Phase::Finalizing,
            records: receipt.written_records,
        });
        cancel.check()?;
        // Single-file native database and PGN. Hard-link publication is atomic
        // and never replaces an existing path; unsupported filesystems fail.
        if dst == Format::PlyByte {
            absent(&sidecar(&p.destination, "-lock"))?;
            absent(&sidecar(&p.destination, ".plybyte-owner"))?;
        }
        fs::hard_link(&staged, &p.destination)?;
        Ok(())
    })();
    if let Err(e) = staging.close() {
        receipt.staging_residue = Some(owned_path);
        receipt
            .warnings
            .push(format!("Owned staging cleanup failed: {e}"));
    }
    result
}
pub fn export_receipt(path: &Path, receipt: &Receipt) -> Result<()> {
    absent(path)?;
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut out = tempfile::NamedTempFile::new_in(parent)?;
    serde_json::to_writer_pretty(&mut out, receipt).map_err(|e| fail(e.to_string()))?;
    out.write_all(b"\n")?;
    out.as_file().sync_all()?;
    out.persist_noclobber(path)
        .map_err(|e| fail(e.error.to_string()))?;
    Ok(())
}
