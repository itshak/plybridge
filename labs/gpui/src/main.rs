use gpui_kit::component::button::*;
use gpui_kit::component::label::Label;
use gpui_kit::component::table::{Column, DataTable, TableDelegate, TableEvent, TableState};
use gpui_kit::component::*;
use gpui_kit::*;
use plybridge_lab::{
    lab::{JOB_ACTIONS, LabState},
    paging::ACTIONS,
    table::{HEADERS, TableOrder, WIDTHS},
};
#[derive(Default)]
struct Games {
    order: TableOrder,
}
impl TableDelegate for Games {
    fn columns_count(&self, _: &App) -> usize {
        HEADERS.len()
    }
    fn rows_count(&self, _: &App) -> usize {
        self.order.count()
    }
    fn column(&self, column: usize, _: &App) -> Column {
        Column::new(HEADERS[column], HEADERS[column]).width(px(WIDTHS[column]))
    }
    fn render_td(
        &mut self,
        row: usize,
        column: usize,
        _: &mut Window,
        _: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        self.order.cell(row, column).unwrap_or_default()
    }
    fn cell_label(&self, row: usize, column: usize, _: &App) -> Option<SharedString> {
        self.order.cell(row, column).map(Into::into)
    }
    fn cell_text(&self, row: usize, column: usize, _: &App) -> String {
        self.order.cell(row, column).unwrap_or_default()
    }
}
struct Probe {
    page: LabState,
    polling: bool,
    table: Entity<TableState<Games>>,
    _subscription: Subscription,
}
impl Probe {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let table = cx.new(|cx| TableState::new(Games::default(), window, cx).row_selectable(true));
        let subscription = cx.subscribe(&table, |this, _, event: &TableEvent, cx| {
            if let TableEvent::SelectRow(position) = event {
                if let Some(id) = this.page.order().id(*position) {
                    this.page.action(&format!("select:{id}"));
                    cx.notify();
                }
            }
        });
        Self {
            page: LabState::default(),
            polling: false,
            table,
            _subscription: subscription,
        }
    }
    fn navigate(&mut self, action: &str, cx: &mut Context<Self>) {
        self.page.action(action);
        let order = self.page.order();
        let position = self.page.selection_position().unwrap_or(self.page.offset());
        self.table.update(cx, |table, cx| {
            table.delegate_mut().order = order;
            table.refresh(cx);
            table.set_selected_row(position, cx);
            table.scroll_to_row(position, cx);
        });
        cx.notify();
    }
}
impl Render for Probe {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut controls = div().h_flex().gap_2();
        for (action, label) in ACTIONS {
            controls = controls.child(
                Button::new(action)
                    .label(label)
                    .on_click(cx.listener(move |this, _, _, cx| this.navigate(action, cx))),
            );
        }
        let mut jobs = div().h_flex().gap_2();
        for (action, label) in JOB_ACTIONS {
            jobs = jobs.child(Button::new(action).label(label).on_click(cx.listener(
                move |this, _, _, cx| {
                    this.page.action(action);
                    cx.notify();
                    if this.page.running() && !this.polling {
                        this.polling = true;
                        cx.spawn(async move |this, cx| {
                            loop {
                                cx.background_executor()
                                    .timer(std::time::Duration::from_millis(100))
                                    .await;
                                let active = this.update(cx, |this, cx| {
                                    let active = this.page.running();
                                    this.polling = active;
                                    cx.notify();
                                    active
                                });
                                if !matches!(active, Ok(true)) {
                                    break;
                                }
                            }
                        })
                        .detach();
                    }
                },
            )));
        }
        div()
            .v_flex()
            .gap_2()
            .size_full()
            .p_4()
            .child(Label::new("PlyBridge GPUI lab"))
            .child(controls)
            .child(jobs)
            .child(Label::new(self.page.status()))
            .child(Label::new(format!(
                "{} logical rows",
                self.page.order().count()
            )))
            .child(Label::new(self.page.selection_label()))
            .child(
                div().flex_1().min_h_0().child(
                    DataTable::new(&self.table)
                        .accessibility_label("Synthetic games")
                        .stripe(true),
                ),
            )
    }
}
fn main() {
    gpui_kit::application().run(|cx| {
        gpui_kit::init(cx);
        gpui_kit::open_window(WindowOptions::default(), cx, |window, cx| {
            cx.new(|cx| Probe::new(window, cx))
        })
        .expect("open window");
    });
}
