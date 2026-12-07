use gpui_kit::component::button::*;
use gpui_kit::component::label::Label;
use gpui_kit::component::live_region::LiveRegion;
use gpui_kit::component::table::{Column, DataTable, TableDelegate, TableState};
use gpui_kit::component::*;
use gpui_kit::*;
use plybridge_conversion as core;
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
    time::Duration,
};

#[derive(Default)]
struct Games(Vec<core::Preview>, u32);
impl Games {
    fn cell(&self, row: usize, col: usize) -> String {
        let Some(r) = self.0.get(row) else {
            return String::new();
        };
        match col {
            0 => r.ordinal.to_string(),
            1 => r.white.clone().unwrap_or_else(|| "?".into()),
            2 => r.black.clone().unwrap_or_else(|| "?".into()),
            3 => r.event.clone().unwrap_or_else(|| "?".into()),
            4 => match r.result.as_str() {
                "WhiteWin" => "1–0".into(),
                "BlackWin" => "0–1".into(),
                "Draw" => "½–½".into(),
                "Unfinished" => "*".into(),
                _ => r.result.clone(),
            },
            5 => r.plies.to_string(),
            _ => String::new(),
        }
    }
}
impl TableDelegate for Games {
    fn columns_count(&self, _: &App) -> usize {
        6
    }
    fn rows_count(&self, _: &App) -> usize {
        self.0.len()
    }
    fn column(&self, column: usize, _: &App) -> Column {
        let name = ["Game", "White", "Black", "Event", "Result", "Plies"][column];
        Column::new(name, name).width(px([64., 150., 150., 210., 105., 62.][column]
            * self.1.max(100) as f32
            / 100.))
    }
    fn render_td(
        &mut self,
        row: usize,
        column: usize,
        _: &mut Window,
        _: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        self.cell(row, column)
    }
    fn cell_label(&self, row: usize, column: usize, _: &App) -> Option<SharedString> {
        Some(self.cell(row, column).into())
    }
    fn cell_text(&self, row: usize, column: usize, _: &App) -> String {
        self.cell(row, column)
    }
}

enum Finished {
    Inspection(core::Result<Box<core::Inspection>>),
    Conversion(Box<core::Receipt>),
}
#[derive(Default)]
struct Mailbox {
    progress: Option<core::Progress>,
    finished: Option<Finished>,
}
struct Workspace {
    source: Option<PathBuf>,
    destination: Option<PathBuf>,
    inspection: Option<core::Inspection>,
    receipt: Option<core::Receipt>,
    status: String,
    policy: core::Policy,
    cancel: Option<core::Cancel>,
    table: Entity<TableState<Games>>,
    scale: u32,
    source_focus: FocusHandle,
    destination_focus: FocusHandle,
    receipt_focus: FocusHandle,
    operation_focus: FocusHandle,
    smaller_focus: FocusHandle,
    larger_focus: FocusHandle,
    appearance_focus: FocusHandle,
    policy_focus: FocusHandle,
    scroll: ScrollHandle,
    focus_subscriptions: Vec<Subscription>,
    restore_source_focus: bool,
    dark: bool,
}
impl Workspace {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        window.set_window_title("PlyBridge — Convert");
        let dark = ThemeMode::from(window.appearance()).is_dark();
        Theme::change(ThemeMode::from(window.appearance()), Some(window), cx);
        Theme::update(cx, |theme| theme.table_head_foreground = theme.foreground);
        let table = cx.new(|cx| TableState::new(Games::default(), window, cx).row_selectable(true));
        let mut this = Self {
            source: None,
            destination: None,
            inspection: None,
            receipt: None,
            status: "Select a local chess database to begin.".into(),
            policy: core::Policy::Strict,
            cancel: None,
            table,
            scale: 100,
            source_focus: cx.focus_handle(),
            destination_focus: cx.focus_handle(),
            receipt_focus: cx.focus_handle(),
            operation_focus: cx.focus_handle(),
            smaller_focus: cx.focus_handle(),
            larger_focus: cx.focus_handle(),
            appearance_focus: cx.focus_handle(),
            policy_focus: cx.focus_handle(),
            scroll: ScrollHandle::new(),
            focus_subscriptions: Vec::new(),
            restore_source_focus: false,
            dark,
        };
        // Reveal the start of lower sections at enlarged text sizes, rather than
        // relying on minimum visibility of a potentially taller-than-viewport section.
        let table_focus = this.table.read(cx).focus_handle(cx);
        for (handle, section) in [
            (this.smaller_focus.clone(), 0),
            (this.larger_focus.clone(), 0),
            (this.appearance_focus.clone(), 0),
            (this.source_focus.clone(), 2),
            (table_focus, 3),
            (this.destination_focus.clone(), 4),
            (this.policy_focus.clone(), 4),
            (this.operation_focus.clone(), 5),
            (this.receipt_focus.clone(), 5),
        ] {
            this.focus_subscriptions
                .push(cx.on_focus(&handle, window, move |this, _, cx| {
                    if this.scale >= 175 && section >= 4 {
                        this.scroll.scroll_to_top_of_item(section);
                    } else {
                        this.scroll.scroll_to_item(section);
                    }
                    cx.notify();
                }));
        }
        // Optional local source argument for opening files and reproducible runtime tests.
        let mut args = std::env::args_os().skip(1);
        if let Some(source) = args.next() {
            this.select(PathBuf::from(source), window, cx);
            this.destination = args.next().map(PathBuf::from);
        }
        this
    }
    fn set_scale(&mut self, scale: u32, window: &mut Window, cx: &mut Context<Self>) {
        self.scale = scale.clamp(100, 200);
        let size = px(16. * self.scale as f32 / 100.);
        Theme::update(cx, |theme| {
            theme.font_size = size;
            theme.table_head_foreground = theme.foreground;
        });
        window.set_rem_size(size);
        self.table.update(cx, |table, cx| {
            table.delegate_mut().1 = self.scale;
            table.refresh(cx);
        });
        cx.notify();
    }
    fn busy(&self) -> bool {
        self.cancel.is_some()
    }
    fn select(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy() {
            return;
        }
        self.source = Some(path.clone());
        self.destination = None;
        self.inspection = None;
        self.receipt = None;
        self.policy = core::Policy::Strict;
        self.table.update(cx, |t, cx| {
            t.delegate_mut().0.clear();
            t.refresh(cx);
            t.clear_selection(cx);
        });
        self.status = "Inspecting source…".into();
        let cancel = core::Cancel::default();
        self.cancel = Some(cancel.clone());
        let mailbox = Arc::new(Mutex::new(Mailbox::default()));
        let worker = mailbox.clone();
        let spawned = std::thread::Builder::new()
            .name("plybridge-native".into())
            .stack_size(core::WORKER_STACK_BYTES)
            .spawn(move || {
                let result = core::detect(&path).and_then(|f| core::inspect(&path, f, 40, &cancel));
                worker.lock().expect("mailbox").finished =
                    Some(Finished::Inspection(result.map(Box::new)));
            });
        if let Err(e) = spawned {
            self.cancel = None;
            self.status = format!("Cannot start native worker: {e}");
            cx.notify();
            return;
        }
        self.poll(mailbox, window, cx);
    }
    fn preflight(&self) -> core::Result<core::Plan> {
        let failure = || core::Failure {
            message: "Choose an inspected source and a new destination.".into(),
            cancelled: false,
        };
        let source = self.source.as_ref().ok_or_else(failure)?;
        let destination = self.destination.as_ref().ok_or_else(failure)?;
        let format = self.inspection.as_ref().ok_or_else(failure)?.driver.format;
        core::plan(
            source,
            format,
            destination,
            if format.is_native_chessbase() {
                core::destination_format(destination)?
            } else {
                format.other().ok_or_else(|| core::Failure {
                    message: "No qualified conversion route for this source.".into(),
                    cancelled: false,
                })?
            },
            self.policy,
        )
    }
    fn start(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy() {
            return;
        }
        let plan = match self.preflight() {
            Ok(p) => p,
            Err(e) => {
                self.status = e.to_string();
                cx.notify();
                return;
            }
        };
        self.receipt = None;
        self.status = "Starting conversion…".into();
        let cancel = core::Cancel::default();
        self.cancel = Some(cancel.clone());
        let mailbox = Arc::new(Mutex::new(Mailbox::default()));
        let worker = mailbox.clone();
        let spawned = std::thread::Builder::new()
            .name("plybridge-native".into())
            .stack_size(core::WORKER_STACK_BYTES)
            .spawn(move || {
                let receipt = core::execute(plan, &cancel, |p| {
                    worker.lock().expect("mailbox").progress = Some(p)
                });
                worker.lock().expect("mailbox").finished =
                    Some(Finished::Conversion(Box::new(receipt)));
            });
        if let Err(e) = spawned {
            self.cancel = None;
            self.status = format!("Cannot start native worker: {e}");
            cx.notify();
            return;
        }
        self.poll(mailbox, window, cx);
    }
    fn poll(&self, mailbox: Arc<Mutex<Mailbox>>, window: &mut Window, cx: &mut Context<Self>) {
        cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(100))
                    .await;
                let (progress, finished) = {
                    let mut m = mailbox.lock().expect("mailbox");
                    (m.progress.take(), m.finished.take())
                };
                let done = finished.is_some();
                let result = this.update_in(cx, |this, window, cx| {
                    if let Some(p) = progress {
                        this.status = format!("{:?}: {} records", p.phase, p.records);
                    }
                    if let Some(done) = finished {
                        this.cancel = None;
                        if this.restore_source_focus {
                            this.restore_source_focus = false;
                            this.source_focus.focus(window, cx);
                        }
                        match done {
                            Finished::Inspection(Ok(info)) => {
                                this.status = if !info.driver.format.conversion_available() {
                                    "Source inspected. No qualified conversion route."
                                } else if this.destination.is_some() {
                                    "Source inspected. Review the destination and start conversion."
                                } else {
                                    "Source inspected. Choose a new destination."
                                }
                                .into();
                                this.table.update(cx, |t, cx| {
                                    t.delegate_mut().0 = info.preview.clone();
                                    t.refresh(cx);
                                });
                                this.inspection = Some(*info);
                            }
                            Finished::Inspection(Err(e)) => {
                                this.status = format!("Inspection failed: {e}")
                            }
                            Finished::Conversion(receipt) => {
                                this.status = format!(
                                    "{:?}: {} records; verification {}; {} lost fields.",
                                    receipt.outcome,
                                    receipt.written_records,
                                    if receipt.verification.as_ref().is_some_and(|v| v.equal) {
                                        "passed"
                                    } else {
                                        "not passed"
                                    },
                                    receipt.losses.fields
                                );
                                this.receipt = Some(*receipt);
                            }
                        }
                    }
                    cx.notify();
                });
                if done || result.is_err() {
                    break;
                }
            }
        })
        .detach();
    }
}
impl Render for Workspace {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let busy = self.busy();
        let source_label = self
            .source
            .as_ref()
            .map_or("No source selected".into(), |p| p.display().to_string());
        let dest_label = self
            .destination
            .as_ref()
            .map_or("No destination selected".into(), |p| {
                p.display().to_string()
            });
        let source_info =
            self.inspection
                .as_ref()
                .map_or("Format and driver not yet identified".into(), |i| {
                    format!(
                        "{}  •  {}  •  {} records",
                        i.driver.id,
                        i.driver.version,
                        i.record_count
                            .map_or("not counted".into(), |n| n.to_string())
                    )
                });
        let destination_info =
            self.inspection
                .as_ref()
                .map_or("Choose a source first".into(), |i| {
                    let Some(target) = (if i.driver.format.is_native_chessbase() {
                        self.destination
                            .as_ref()
                            .and_then(|p| core::destination_format(p).ok())
                            .or(i.driver.format.other())
                    } else {
                        i.driver.format.other()
                    })
                    .map(core::Format::driver) else {
                        return "Inspection only — no qualified conversion route".into();
                    };
                    format!(
                        "Output: {}  •  {} {}",
                        target.format.extension(),
                        target.id,
                        target.version
                    )
                });
        let can_loss = self.inspection.as_ref().is_some_and(|i| {
            i.driver.format == core::Format::PlyByte || i.driver.format.is_native_chessbase()
        });
        let native_source = self
            .inspection
            .as_ref()
            .is_some_and(|i| i.driver.format.is_native_chessbase());
        let mut details = div()
            .v_flex()
            .flex_shrink_0()
            .gap_1()
            .p_3()
            .rounded_md()
            .bg(cx.theme().muted);
        if let Some(i) = &self.inspection {
            details = details.child(Label::new("Fidelity and format capabilities").font_semibold());
            if let Some(c) = &i.chessbase {
                details = details.child(Label::new(format!(
                    "Generation: {} • observed header version: {:?}",
                    c.generation, c.observed_header_version
                )));
                for (kind, count) in &c.record_kinds {
                    details = details.child(Label::new(format!("{kind}: {count}")));
                }
                details = details.child(Label::new(format!(
                    "Annotation references: {:?}; payload coverage: {}",
                    c.annotation_references, c.annotation_payload_coverage
                )));
                if let Some(count) = c.archive_members {
                    details = details.child(Label::new(format!("Archive members: {count}")));
                    for name in &c.archive_member_preview {
                        details = details.child(Label::new(name.clone()));
                    }
                }
            } else {
                details = details.child(Label::new("Headers, moves, comments, NAGs, nested variations, custom starts, Chess960 and null moves."));
            }
            for (index, message) in i.driver.limitations.iter().chain(&i.warnings).enumerate() {
                details = details.child(Label::new(message.clone()).id(("source-detail", index)));
            }
            if let Some(destination_driver) = i.driver.format.other().map(core::Format::driver) {
                for (index, message) in destination_driver.limitations.iter().enumerate() {
                    details = details.child(
                        Label::new(format!("Output: {message}")).id(("destination-detail", index)),
                    );
                }
            }
        }
        if let Some(r) = &self.receipt {
            if let Some(native) = &r.losses.native_source {
                let c = &native.catalogue;
                let p = &native.projection;
                details=details.child(Label::new(format!("Native projection: {} selected; {} guiding texts, {} marked-deleted, {} nonplayable slots excluded.",c.selected,c.active.guiding_texts,c.marked_deleted.total(),c.active.nonplayable)));
                details=details.child(Label::new(format!("Annotation items: {} read, {} text, {} symbols, {} unrepresented, {} unresolved.",p.source_items,p.text_items,p.symbol_items,p.unrepresented_items,p.unresolved_attachments)));
                details=details.child(Label::new(format!("Record text relocated: {}; language labels not stored: {}; symbol roles not stored: {}; metadata coverage incomplete: {}.",p.record_text_relocated,p.language_labels_not_stored,p.symbol_roles_not_stored,p.metadata_coverage_incomplete)));
            }
            for (index, message) in r
                .errors
                .iter()
                .chain(&r.warnings)
                .chain(&r.losses.examples)
                .enumerate()
            {
                details = details.child(Label::new(message.clone()).id(("receipt-detail", index)));
            }
            if let Some(residue) = &r.staging_residue {
                details = details.child(Label::new(format!(
                    "Staging residue: {}",
                    residue.display()
                )));
            }
        }
        let mut actions = div().h_flex().flex_wrap().gap_2();
        if busy {
            actions = actions.child(
                Button::new("cancel")
                    .label("Cancel operation")
                    .track_focus(&self.operation_focus)
                    .on_click(cx.listener(|this, _, _, cx| {
                        if let Some(c) = &this.cancel {
                            c.cancel();
                            this.status = "Cancellation requested…".into();
                            cx.notify();
                        }
                    })),
            );
        } else {
            actions = actions.child(
                Button::new("convert")
                    .label("Start conversion")
                    .track_focus(&self.operation_focus)
                    .primary()
                    .disabled(
                        self.inspection
                            .as_ref()
                            .is_none_or(|i| !i.driver.format.conversion_available())
                            || self.destination.is_none()
                            || (native_source
                                && self.policy != core::Policy::AllowNativeProjection),
                    )
                    .on_click(cx.listener(|this, _, window, cx| this.start(window, cx))),
            );
        }
        if self.receipt.is_some() && !busy {
            actions = actions.child(
                Button::new("receipt")
                    .label("Export receipt")
                    .track_focus(&self.receipt_focus)
                    .on_click(cx.listener(|this, _, window, cx| {
                        let path = rfd::FileDialog::new()
                            .set_title("PlyBridge — Export receipt")
                            .set_parent(window)
                            .set_file_name("conversion-receipt.json")
                            .save_file();
                        this.receipt_focus.focus(window, cx);
                        if let Some(path) = path
                            && let Some(receipt) = &this.receipt
                        {
                            this.status = match core::export_receipt(&path, receipt) {
                                Ok(()) => "Receipt exported.".into(),
                                Err(e) => format!("Receipt export failed: {e}"),
                            };
                            cx.notify();
                        }
                    })),
            );
        }
        div().id("conversion-workspace").v_flex().size_full().overflow_y_scroll().track_scroll(&self.scroll).p_5().gap_3().bg(cx.theme().background).text_color(cx.theme().foreground)
            .child(div().h_flex().flex_shrink_0().flex_wrap().justify_between().items_center()
                .child(div().text_2xl().font_semibold().child("PlyBridge"))
                .child(div().h_flex().flex_wrap().gap_2().items_center()
                    .child(Label::new(format!("Text size {}%", self.scale)))
                    .child(Button::new("smaller").label("Smaller text").track_focus(&self.smaller_focus).on_click(cx.listener(|this, _, w, cx| { this.set_scale(this.scale.saturating_sub(25), w, cx); })))
                    .child(Button::new("larger").label("Larger text").track_focus(&self.larger_focus).on_click(cx.listener(|this, _, w, cx| { this.set_scale(this.scale + 25, w, cx); })))
                    .child(Button::new("appearance").label(if self.dark { "Light appearance" } else { "Dark appearance" }).track_focus(&self.appearance_focus).on_click(cx.listener(|this, _, w, cx| {
                        this.dark = !this.dark;
                        Theme::change(if this.dark { ThemeMode::Dark } else { ThemeMode::Light }, Some(w), cx);
                        this.set_scale(this.scale, w, cx);
                    })))))

            .child(Label::new("Convert chess databases locally • Verify before publishing"))
            .child(div().v_flex().flex_shrink_0().gap_1()
                .child(div().h_flex().gap_3().items_center().child(Label::new("1. Source").font_semibold()).child(Button::new("source").label("Open source…").track_focus(&self.source_focus).disabled(busy).on_click(cx.listener(|this, _, window, cx| {
                    let path = rfd::FileDialog::new().set_title("PlyBridge — Open source").set_parent(window).add_filter("Chess databases", &["pgn", "plybyte", "pb", "cbh", "2cbh", "cbv", "cbz"]).pick_file();
                    this.source_focus.focus(window, cx);
                    if let Some(path) = path { this.restore_source_focus = true; this.select(path, window, cx); }
                }))))
                .child(Label::new(source_label)).child(Label::new(source_info)))
            .child(div().flex_1().flex_shrink_0().min_h(px(180. * self.scale as f32 / 100.)).child(DataTable::new(&self.table).with_size(gpui_kit::component::Size::Size(px(32. * self.scale as f32 / 100.))).accessibility_label("Source game preview").stripe(true)))
            .child(div().v_flex().flex_shrink_0().gap_1()
                .child(div().h_flex().gap_3().items_center().child(Label::new("2. Destination").font_semibold()).child(Button::new("destination").label("Choose destination…").track_focus(&self.destination_focus).disabled(busy || self.inspection.as_ref().is_none_or(|i| !i.driver.format.conversion_available())).on_click(cx.listener(|this, _, window, cx| {
                    if let Some(target) = this.inspection.as_ref().and_then(|i| i.driver.format.other()) {
                        let ext = target.extension();
                        let native=this.inspection.as_ref().is_some_and(|i|i.driver.format.is_native_chessbase());
                        let dialog=rfd::FileDialog::new().set_title("PlyBridge — Choose destination").set_parent(window);
                        let dialog=if native {dialog.add_filter("PlyByte", &["plybyte"]).add_filter("PGN",&["pgn"])}else{dialog.add_filter(ext,&[ext])};
                        let path=dialog.set_file_name(format!("converted.{ext}")).save_file();
                        this.destination_focus.focus(window, cx);
                        if let Some(path) = path {
                            this.destination = Some(path);
                            this.status = match this.preflight() { Ok(_) => "Path preflight passed. Existing files will not be replaced.".into(), Err(e) => format!("Preflight: {e}") };
                            cx.notify();
                        }
                    }
                }))))
                .child(Label::new(dest_label)).child(Label::new(destination_info))
                .child(Label::new(match self.policy {
                    core::Policy::Strict if native_source => "Fidelity: Strict; native conversion requires explicit projection consent",
                    core::Policy::Strict => "Fidelity: Strict (default; fail on unsupported content)",
                    core::Policy::DropEntityIds => "Fidelity: Allow removal of native entity IDs only",
                    core::Policy::AllowNativeProjection => "Fidelity: Allow playable-record projection; excluded records and omitted native facts are reported",
                }))
                .child(div().h_flex().child(Button::new("policy").label(if self.policy == core::Policy::Strict { if native_source {"Authorize native projection"}else{"Authorize entity ID loss"} } else { "Restore strict policy" }).track_focus(&self.policy_focus).disabled(busy || !can_loss).on_click(cx.listener(|this, _, _, cx| {
                    this.policy = if this.policy == core::Policy::Strict {
                        if this.inspection.as_ref().is_some_and(|i|i.driver.format.is_native_chessbase()){core::Policy::AllowNativeProjection}else{core::Policy::DropEntityIds}
                    } else { core::Policy::Strict };
                    cx.notify();
                })))))
            .child(div().v_flex().flex_shrink_0().gap_2().p_3().rounded_md().border_1().border_color(cx.theme().border)
                .child(Label::new("3. Conversion and verification").font_semibold())
                .child(actions)
                .child(LiveRegion::new("conversion-status", self.status.clone()).font_semibold()))
            .child(details)
            .into_any_element()
    }
}
fn main() {
    gpui_kit::application().run(|cx| {
        gpui_kit::init(cx);
        gpui_kit::open_window(WindowOptions::default(), cx, |window, cx| {
            cx.new(|cx| Workspace::new(window, cx))
        })
        .expect("open window");
    });
}
