use gpui::{ClickEvent, Role};
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::icons::{CheckIcon, PencilIcon};
use ndekoui_gpui::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::{
    PRESS_LEAD_MS, hold, pressed_quiet_of, pressed_solid_of, spoken_unless, use_press,
};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};

use super::parts::sample_note::SampleNote;
use super::parts::ticket::{Paper, PaperEdge, TearDirection, TearLine};
use super::parts::use_card_demo::use_card_demo;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ReceiptService {
    pub id: &'static str,
    pub name: &'static str,
    pub detail: &'static str,
    pub price: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReceiptStatus {
    Draft,
    Starting,
    Confirmed,
}

fn tear_look() -> Look {
    Look::new().absolute().left_3().right_3().top_0()
}

fn head_look() -> Look {
    Look::new()
        .relative()
        .grid()
        .grid_columns(&[Track::Auto, Track::Fr(1.0)])
        .items_start()
        .gap_x_3()
        .px_5()
        .pt_5()
        .pb_4()
        .at_container(px(288.0), |look| {
            look.grid_columns(&[Track::Auto, Track::Fr(1.0), Track::Auto])
        })
}

fn head_text_look() -> Look {
    Look::new()
        .col_start(2)
        .truncate()
        .below_container(px(288.0), |look| look.whitespace_normal())
}

fn status_place_look() -> Look {
    Look::new()
        .col_start(2)
        .row_start(3)
        .mt_1p5()
        .mr_auto()
        .at_container(px(288.0), |look| look.col_start(3).row_start(1).mt_0())
}

fn line_look() -> Look {
    Look::new()
        .mx_neg_2()
        .flex()
        .items_start()
        .gap_3()
        .rounded(theme().radius_lg)
        .px_2()
        .py_1p5()
        .transition(
            Moves::MOVE | Moves::COLORS | Moves::OPACITY,
            150,
            Curve::OutStrong,
        )
}

fn line_open_look() -> Look {
    Look::new()
        .cursor_pointer()
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
}

const LOCALE: NumberLocale = NumberLocale::EnUs;

const MONEY: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    maximum_fraction_digits: Some(0),
    ..NumberFormatOptions::new()
};

const CLIENT: &str = "Halden Works";

const START_MS: u64 = 900;

const CONFIRMED_HOLD_MS: f64 = 3100.0;

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

const START: &str = "start";

fn money_of(amount: f64) -> String {
    let format = NumberFormat::new(LOCALE, &MONEY);
    let Ok(format) = format else {
        return amount.to_string();
    };
    format.format(amount)
}

fn is_chosen(selected_ids: &[&'static str], service_id: &str) -> bool {
    selected_ids.contains(&service_id)
}

fn selected_count_of(services: &[ReceiptService], selected_ids: &[&'static str]) -> usize {
    let chosen = services
        .iter()
        .filter(|service| is_chosen(selected_ids, service.id));
    chosen.count()
}

fn total_of(services: &[ReceiptService], selected_ids: &[&'static str]) -> f64 {
    let mut total = 0.0;
    for service in services {
        if is_chosen(selected_ids, service.id) {
            total += service.price;
        }
    }
    total
}

fn service_word_of(count: usize) -> &'static str {
    if count == 1 {
        return "service";
    }
    "services"
}

fn count_line_of(selected_count: usize, service_count: usize) -> String {
    if selected_count == 0 {
        return "Pick a service to start".to_string();
    }
    let word = service_word_of(service_count);
    format!("{selected_count} of {service_count} {word}")
}

fn line_state_of(is_locked: bool) -> Look {
    if is_locked {
        return Look::new();
    }
    line_open_look()
}

fn left_out_of(is_left_out: bool) -> Look {
    if is_left_out {
        return Look::new().opacity(0.5);
    }
    Look::new()
}

fn edit_visibility_of(is_confirmed: bool) -> Look {
    if is_confirmed {
        return Look::new();
    }
    Look::new().invisible()
}

fn morph_state_of(status: ReceiptStatus) -> MorphState {
    match status {
        ReceiptStatus::Draft => MorphState::Idle,
        ReceiptStatus::Starting => MorphState::Busy,
        ReceiptStatus::Confirmed => MorphState::Done,
    }
}

struct ServiceLine {
    key: Key,
    service: ReceiptService,
    is_selected: bool,
    is_locked: bool,
    is_pressed: bool,
    on_change: EventHandler<bool>,
}

component!(ServiceLine);

impl ServiceLine {
    #[track_caller]
    pub fn new(service: ReceiptService) -> Self {
        Self {
            key: Key::here(),
            service,
            is_selected: false,
            is_locked: false,
            is_pressed: false,
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn is_selected(mut self, is_selected: bool) -> Self {
        self.is_selected = is_selected;
        self
    }

    pub fn is_locked(mut self, is_locked: bool) -> Self {
        self.is_locked = is_locked;
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(bool) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for ServiceLine {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            service,
            is_selected,
            is_locked,
            is_pressed,
            on_change,
            ..
        } = self;

        let price = money_of(service.price);
        let is_left_out = is_locked && !is_selected;
        let state = line_state_of(is_locked);
        let left_out = left_out_of(is_left_out);
        let pressed = pressed_quiet_of(is_pressed);
        let looks = cn([line_look(), state, left_out, pressed]);
        div().child(
            html::label()
                .look(looks)
                .child(
                    Checkbox::new()
                        .look(
                            Look::new()
                                .mt_0p5()
                                .when_data("disabled", |look| look.opacity(1.0)),
                        )
                        .checked(is_selected)
                        .disabled(is_locked)
                        .on_checked_change(move |is_ticked: bool| on_change.call(is_ticked)),
                )
                .child(
                    div()
                        .look(Look::new().min_w_0().flex_1())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .block()
                                        .truncate()
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child(service.name),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .block()
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child(service.detail),
                        ),
                )
                .child(
                    div()
                        .look(Look::new().text_size(px(13.0)).tabular())
                        .child(price),
                ),
        )
    }
}

struct StatusBadge {
    key: Key,
    status: ReceiptStatus,
}

component!(StatusBadge);

impl StatusBadge {
    #[track_caller]
    pub fn new(status: ReceiptStatus) -> Self {
        Self {
            key: Key::here(),
            status,
        }
    }
}

impl RenderOnce for StatusBadge {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { status, .. } = self;

        let is_confirmed = status == ReceiptStatus::Confirmed;
        let swap_key = is_confirmed.to_string();
        Swap::new().swap_key(swap_key).content(move || {
            Roots::new()
                .when(is_confirmed, |parent| {
                    parent.child(
                        Badge::new()
                            .variant(BadgeVariant::Success)
                            .child(CheckIcon::new())
                            .child("Confirmed"),
                    )
                })
                .when(!is_confirmed, |parent| {
                    parent.child(Badge::new().variant(BadgeVariant::Secondary).child("Draft"))
                })
        })
    }
}

struct ServiceReceipt {
    key: Key,
    client: String,
    reference: String,
    services: Vec<ReceiptService>,
    selected_ids: Vec<&'static str>,
    on_selected_change: EventHandler<(&'static str, bool)>,
    status: ReceiptStatus,
    on_start: EventHandler<()>,
    on_edit: EventHandler<()>,
    note: Option<String>,
    pressed_service_id: Option<&'static str>,
    is_start_pressed: bool,
}

component!(ServiceReceipt);

impl ServiceReceipt {
    #[track_caller]
    pub fn new(
        services: Vec<ReceiptService>,
        selected_ids: Vec<&'static str>,
        status: ReceiptStatus,
    ) -> Self {
        Self {
            key: Key::here(),
            client: String::new(),
            reference: String::new(),
            services,
            selected_ids,
            on_selected_change: Callback::new(|_| {}),
            status,
            on_start: Callback::new(|_| {}),
            on_edit: Callback::new(|_| {}),
            note: None,
            pressed_service_id: None,
            is_start_pressed: false,
        }
    }

    pub fn client(mut self, client: impl Into<String>) -> Self {
        self.client = client.into();
        self
    }

    pub fn reference(mut self, reference: impl Into<String>) -> Self {
        self.reference = reference.into();
        self
    }

    pub fn on_selected_change(
        mut self,
        on_selected_change: impl Fn((&'static str, bool)) + 'static,
    ) -> Self {
        self.on_selected_change = Callback::new(on_selected_change);
        self
    }

    pub fn on_start(mut self, on_start: impl Fn(()) + 'static) -> Self {
        self.on_start = Callback::new(on_start);
        self
    }

    pub fn on_edit(mut self, on_edit: impl Fn(()) + 'static) -> Self {
        self.on_edit = Callback::new(on_edit);
        self
    }

    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    pub fn pressed_service_id(mut self, pressed_service_id: &'static str) -> Self {
        self.pressed_service_id = Some(pressed_service_id);
        self
    }

    pub fn is_start_pressed(mut self, is_start_pressed: bool) -> Self {
        self.is_start_pressed = is_start_pressed;
        self
    }
}

impl RenderOnce for ServiceReceipt {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            client,
            reference,
            services,
            selected_ids,
            on_selected_change,
            status,
            on_start,
            on_edit,
            note,
            pressed_service_id,
            is_start_pressed,
            ..
        } = self;

        let total = total_of(&services, &selected_ids);
        let selected_count = selected_count_of(&services, &selected_ids);
        let has_selection = selected_count > 0;
        let is_locked = status != ReceiptStatus::Draft;
        let is_confirmed = status == ReceiptStatus::Confirmed;
        let visibility = edit_visibility_of(is_confirmed);
        let edit_look = cn([
            Look::new().text_color(theme().muted_foreground).ml_neg_2(),
            visibility,
        ]);
        let own_start_look = pressed_solid_of(is_start_pressed);
        let count_line = count_line_of(selected_count, services.len());
        let edit = move |_: ClickEvent| {
            page::focus_on("[data-receipt-start]");
            on_edit.call(());
        };
        let paper = Paper::new(theme().card);
        let head_paper = Paper {
            bottom: PaperEdge::Torn,
            ..paper
        };
        let lines_paper = Paper {
            top: PaperEdge::Torn,
            bottom: PaperEdge::Torn,
            ..paper
        };
        let foot_paper = Paper {
            top: PaperEdge::Torn,
            bottom: PaperEdge::Scalloped,
            ..paper
        };
        let title_look = cn([
            head_text_look(),
            Look::new()
                .row_start(1)
                .text_sm()
                .line_height(rems(1.25))
                .font_weight(FontWeight::MEDIUM),
        ]);
        let reference_look = cn([
            head_text_look(),
            Look::new()
                .text_color(theme().muted_foreground)
                .row_start(2)
                .text_xs()
                .line_height(rems(1.0))
                .at_container(px(288.0), |look| look.col_start(2).col_end(4)),
        ]);
        let mark_seed = client.clone();
        div()
            .look(Look::new().container().flex().w_full().flex_col())
            .child(
                div()
                    .look(head_look())
                    .child(head_paper.picture())
                    .child(
                        CompanyMark::new()
                            .look(Look::new().row_span(2).mt_0p5())
                            .seed(mark_seed)
                            .size(CompanyMarkSize::Lg),
                    )
                    .child(div().look(title_look).child(client))
                    .child(div().look(reference_look).child(reference))
                    .child(
                        div()
                            .look(status_place_look())
                            .child(StatusBadge::new(status)),
                    ),
            )
            .child(
                div()
                    .look(Look::new().relative())
                    .child(TearLine::new(TearDirection::Row).look(tear_look())),
            )
            .child(
                div()
                    .look(Look::new().relative().px_5().py_2())
                    .child(lines_paper.picture())
                    .child(
                        div()
                            .look(Look::new().flex().flex_col())
                            .role(Role::List)
                            .aria_label("Services")
                            .children(services.into_iter().map(|service| {
                                ServiceLine::new(service)
                                    .key(service.id)
                                    .is_selected(is_chosen(&selected_ids, service.id))
                                    .is_locked(is_locked)
                                    .is_pressed(pressed_service_id == Some(service.id))
                                    .on_change({
                                        let on_selected_change = on_selected_change.clone();
                                        move |is_ticked: bool| {
                                            on_selected_change.call((service.id, is_ticked))
                                        }
                                    })
                            })),
                    ),
            )
            .child(
                div()
                    .look(Look::new().relative())
                    .child(TearLine::new(TearDirection::Row).look(tear_look())),
            )
            .child(
                div()
                    .look(Look::new().relative().px_5().pt_4().pb_6())
                    .child(foot_paper.picture())
                    .child(
                        div()
                            .look(Look::new().flex().items_end().justify_between().gap_3())
                            .child(
                                div()
                                    .look(Look::new().min_w_0())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child("Total"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .truncate()
                                                    .text_xs()
                                                    .line_height(rems(1.0))
                                                    .tabular(),
                                            )
                                            .child(count_line),
                                    ),
                            )
                            .child(
                                MotionNumber::new()
                                    .look(
                                        Look::new()
                                            .text_2xl()
                                            .line_height(rems(2.0))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .value(total)
                                    .locale(LOCALE)
                                    .format(MONEY),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .mt_4()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap_2(),
                            )
                            .child(
                                Button::new()
                                    .look(edit_look)
                                    .r#type("button")
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .on_click(edit)
                                    .child(PencilIcon::new())
                                    .child(
                                        div()
                                            .look(
                                                Look::new().below_container(px(256.0), |look| {
                                                    look.sr_only()
                                                }),
                                            )
                                            .child("Edit"),
                                    ),
                            )
                            .child(
                                MorphButton::new()
                                    .look(own_start_look)
                                    .r#type("button")
                                    .state(morph_state_of(status))
                                    .labels(MorphLabels::new(
                                        "Start project",
                                        "Starting",
                                        "Project started",
                                    ))
                                    .disabled(!has_selection)
                                    .data("receipt-start", true)
                                    .on_click(move |_| on_start.call(())),
                            ),
                    )
                    .when_some(note, |parent, text| {
                        parent.child(
                            SampleNote::new()
                                .look(Look::new().mt_3().block())
                                .text(text),
                        )
                    }),
            )
    }
}

fn services() -> Vec<ReceiptService> {
    vec![
        ReceiptService {
            id: "design",
            name: "Interface design",
            detail: "Eight screens, light and dark",
            price: 2400.0,
        },
        ReceiptService {
            id: "build",
            name: "Front-end build",
            detail: "Responsive, tested on phones",
            price: 3800.0,
        },
        ReceiptService {
            id: "motion",
            name: "Motion pass",
            detail: "Transitions and micro-interactions",
            price: 900.0,
        },
        ReceiptService {
            id: "copy",
            name: "Copy review",
            detail: "Every label, error and empty state",
            price: 600.0,
        },
    ]
}

fn first_selection() -> Vec<&'static str> {
    vec!["design", "build"]
}

fn with_service(selected_ids: &mut Vec<&'static str>, service_id: &'static str, is_selected: bool) {
    selected_ids.retain(|selected_id| *selected_id != service_id);
    if is_selected {
        selected_ids.push(service_id);
    }
}

fn announcement_of(status: ReceiptStatus, total: f64, count: usize) -> String {
    let word = service_word_of(count);
    let amount = money_of(total);
    let summary = format!("{count} {word}, total {amount}");
    if status == ReceiptStatus::Confirmed {
        return format!("Project started with {summary}");
    }
    summary
}

pub struct Card02 {
    key: Key,
}

component!(Card02);
ndekoui_gpui::default_new!(Card02);

#[allow(dead_code)]
impl Card02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Card02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let selected_ids = use_signal(window, cx, first_selection);
        let status = use_signal(window, cx, || ReceiptStatus::Draft);
        let timeouts = use_timeouts(window, cx);
        let (line_pressed, press_line) = use_press::<&'static str>(window, cx);
        let (start_pressed, press_start) = use_press::<&'static str>(window, cx);
        let change_selected = {
            let selected_ids = selected_ids.clone();
            move |service_id: &'static str, is_selected: bool| {
                selected_ids.with_mut(|current| with_service(current, service_id, is_selected));
            }
        };
        let start_project = {
            let selected_ids = selected_ids.clone();
            let status = status.clone();
            let timeouts = timeouts.clone();
            move || {
                let is_draft = *status.peek() == ReceiptStatus::Draft;
                let has_selection = !selected_ids.peek().is_empty();
                let can_start = is_draft && has_selection;
                if !can_start {
                    return;
                }
                status.set(ReceiptStatus::Starting);
                timeouts.schedule(
                    {
                        let status = status.clone();
                        move || status.set(ReceiptStatus::Confirmed)
                    },
                    START_MS,
                );
            }
        };
        let back_to_draft = {
            let status = status.clone();
            move || {
                timeouts.clear_all();
                status.set(ReceiptStatus::Draft);
            }
        };
        let demo = use_card_demo(
            window,
            cx,
            vec![
                AutoplayStep::new(1400.0, {
                    let press_line = press_line.clone();
                    move || press_line.call("motion")
                }),
                AutoplayStep::new(PRESS_LEAD, {
                    let change_selected = change_selected.clone();
                    move || change_selected("motion", true)
                }),
                AutoplayStep::new(1200.0, {
                    let press_line = press_line.clone();
                    move || press_line.call("copy")
                }),
                AutoplayStep::new(PRESS_LEAD, {
                    let change_selected = change_selected.clone();
                    move || change_selected("copy", true)
                }),
                AutoplayStep::new(1300.0, move || press_line.call("design")),
                AutoplayStep::new(PRESS_LEAD, {
                    let change_selected = change_selected.clone();
                    move || change_selected("design", false)
                }),
                AutoplayStep::new(1400.0, move || press_start.call(START)),
                AutoplayStep::new(PRESS_LEAD, start_project),
                AutoplayStep::new(CONFIRMED_HOLD_MS, hold),
            ],
            AutoplayOptions::new().loop_after(1200.0).on_reset({
                let back_to_draft = back_to_draft.clone();
                let selected_ids = selected_ids.clone();
                move || {
                    back_to_draft();
                    selected_ids.set(first_selection());
                }
            }),
        );
        let chosen = selected_ids();
        let all = services();
        let total = total_of(&all, &chosen);
        let summary = announcement_of(status(), total, chosen.len());
        let message = spoken_unless(demo.is_autoplaying(), &summary).to_string();
        let is_start_pressed = start_pressed() == Some(START);
        div()
            .look(cn([
                Look::new().min_h(rems(27.0)).w_full().max_w_80(),
                Look::new().min_h(demo.kept.min_height()),
            ]))
            .child(
                ServiceReceipt::new(all, chosen, status())
                    .client(CLIENT)
                    .reference("Quote 0482, website refresh")
                    .on_selected_change(move |(service_id, is_selected): (&'static str, bool)| {
                        change_selected(service_id, is_selected);
                    })
                    .on_start(move |_| start_project())
                    .on_edit(move |_| back_to_draft())
                    .note("Illustrative prices")
                    .when_some(line_pressed(), |parent, pressed_service_id| {
                        parent.pressed_service_id(pressed_service_id)
                    })
                    .is_start_pressed(is_start_pressed),
            )
            .child(LiveRegion::new().message(message))
            .child(demo.autoplay.probe())
            .child(demo.kept.probe())
    }
}
