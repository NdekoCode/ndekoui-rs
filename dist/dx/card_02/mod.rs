use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, PencilIcon};
use ndekoui_dioxus::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};
use ndekoui_dioxus::{cn, use_id};

use crate::components::motion_number::MotionNumber;
use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::use_timeouts::use_timeouts;
use crate::components::demonstration::{
    PRESS_LEAD_MS, hold, pressed_quiet_of, pressed_solid_of, spoken_unless, use_press,
};
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::chat_motion::Swap;
use crate::components::checkbox::Checkbox;
use crate::components::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::live_region::LiveRegion;
use crate::components::morph_button::{MorphButton, MorphLabels, MorphState};

use self::parts::sample_note::SampleNote;
use self::parts::ticket::{TearDirection, TearLine, ticket_mask_of, ticket_outline_filter};
use self::parts::use_card_demo::use_card_demo;

/// One service a receipt offers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ReceiptService {
    pub id: &'static str,
    pub name: &'static str,
    pub detail: &'static str,
    pub price: f64,
}

/// A receipt is a draft until Start project is pressed, and confirmed once
/// the start went through.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReceiptStatus {
    Draft,
    Starting,
    Confirmed,
}

const TEAR: &str = "absolute inset-x-3 top-0";

/// Under 18rem the status goes under the reference, so the client and the
/// reference keep the whole width.
const HEAD: &str = "bg-card grid grid-cols-[auto_minmax(0,1fr)] items-start gap-x-3 rounded-t-xl px-5 pt-5 pb-4 @2xs:grid-cols-[auto_minmax(0,1fr)_auto]";

const HEAD_TEXT: &str = "col-start-2 truncate @max-2xs:whitespace-normal";

const STATUS_PLACE: &str =
    "col-start-2 row-start-3 mt-1.5 justify-self-start @2xs:col-start-3 @2xs:row-start-1 @2xs:mt-0";

const LINE: &str = "-mx-2 flex items-start gap-3 rounded-lg px-2 py-1.5 transition-[scale,background-color,opacity] duration-150 ease-(--ease-out-strong)";

const LINE_OPEN: &str = "cursor-pointer hover:bg-foreground/[0.03]";

const LOCALE: NumberLocale = NumberLocale::EnUs;

const MONEY: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    maximum_fraction_digits: Some(0),
    ..NumberFormatOptions::new()
};

const CLIENT: &str = "Halden Works";

const START_MS: u64 = 900;

/// Long enough for the start to go through and for the confirmed receipt
/// to be read.
const CONFIRMED_HOLD_MS: f64 = 3100.0;

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

const START: &str = "start";

/// Where the script takes the id of the receipt's title.
const ID_SLOT: &str = "__ID__";

/// Edit hides once the receipt is a draft again, so the focus moves first
/// to Start project, which stays.
const FOCUS_START: &str = r#"
const receipt = document.querySelector(`[aria-labelledby="__ID__"]`);
const start = receipt?.querySelector(".mt-4 > button:last-child");
start?.focus();
"#;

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

fn line_state_of(is_locked: bool) -> &'static str {
    if is_locked {
        return "";
    }
    LINE_OPEN
}

fn left_out_of(is_left_out: bool) -> &'static str {
    if is_left_out {
        return "opacity-50";
    }
    ""
}

fn edit_visibility_of(is_confirmed: bool) -> &'static str {
    if is_confirmed {
        return "";
    }
    "invisible"
}

fn morph_state_of(status: ReceiptStatus) -> MorphState {
    match status {
        ReceiptStatus::Draft => MorphState::Idle,
        ReceiptStatus::Starting => MorphState::Busy,
        ReceiptStatus::Confirmed => MorphState::Done,
    }
}

/// One service of the receipt, ticked in or left out.
#[component]
fn ServiceLine(
    service: ReceiptService,
    is_selected: bool,
    is_locked: bool,
    is_pressed: bool,
    on_change: EventHandler<bool>,
) -> Element {
    let price = money_of(service.price);
    let is_left_out = is_locked && !is_selected;
    let state = line_state_of(is_locked);
    let left_out = left_out_of(is_left_out);
    let pressed = pressed_quiet_of(is_pressed);
    let classes = cn(&[LINE, state, left_out, pressed]);
    rsx! {
        li {
            label { class: classes,
                Checkbox {
                    checked: is_selected,
                    disabled: is_locked,
                    on_checked_change: move |is_ticked: bool| on_change.call(is_ticked),
                    class: "mt-0.5 data-disabled:opacity-100",
                }
                span { class: "min-w-0 flex-1",
                    span { class: "block truncate text-[13px] font-medium", "{service.name}" }
                    span { class: "text-muted-foreground block text-xs", "{service.detail}" }
                }
                span { class: "text-[13px] tabular-nums", "{price}" }
            }
        }
    }
}

/// Draft or Confirmed, one badge becoming the other.
#[component]
fn StatusBadge(status: ReceiptStatus) -> Element {
    let is_confirmed = status == ReceiptStatus::Confirmed;
    let swap_key = is_confirmed.to_string();
    rsx! {
        Swap { swap_key,
            if is_confirmed {
                Badge { variant: BadgeVariant::Success,
                    CheckIcon {}
                    "Confirmed"
                }
            }
            if !is_confirmed {
                Badge { variant: BadgeVariant::Secondary, "Draft" }
            }
        }
    }
}

/// A receipt cut like a ticket: the client, the services to tick, and the
/// total, with Start project at its foot. Started, the lines lock until
/// Edit takes it back to a draft.
#[component]
fn ServiceReceipt(
    #[props(into)] client: String,
    /// What the receipt is for, with its number.
    #[props(into)]
    reference: String,
    services: Vec<ReceiptService>,
    selected_ids: Vec<&'static str>,
    on_selected_change: EventHandler<(&'static str, bool)>,
    status: ReceiptStatus,
    on_start: EventHandler<()>,
    /// Back to a draft, to change the selection after the start.
    on_edit: EventHandler<()>,
    /// Says the prices are made up. Leave it out for real prices.
    #[props(into)]
    note: Option<String>,
    /// The service line a demonstration ticks, shown held down.
    pressed_service_id: Option<&'static str>,
    /// Shows Start project held down.
    #[props(default)]
    is_start_pressed: bool,
) -> Element {
    let title_id = use_id();
    let total = total_of(&services, &selected_ids);
    let selected_count = selected_count_of(&services, &selected_ids);
    let has_selection = selected_count > 0;
    let is_locked = status != ReceiptStatus::Draft;
    let is_confirmed = status == ReceiptStatus::Confirmed;
    let visibility = edit_visibility_of(is_confirmed);
    let edit_class = cn(&["text-muted-foreground -ms-2", visibility]);
    let start_class = pressed_solid_of(is_start_pressed);
    let count_line = count_line_of(selected_count, services.len());
    let focus_script = FOCUS_START.replace(ID_SLOT, &title_id);
    let edit = move |_: MouseEvent| {
        // The script needs no answer: it runs on its own.
        let _ = document::eval(&focus_script);
        on_edit.call(());
    };
    let outline = format!("filter:{}", ticket_outline_filter());
    let head_mask = ticket_mask_of(&["left bottom", "right bottom"], false);
    let lines_mask = ticket_mask_of(
        &["left top", "right top", "left bottom", "right bottom"],
        false,
    );
    let foot_mask = ticket_mask_of(&["left top", "right top"], true);
    let title_class = cn(&[HEAD_TEXT, "row-start-1 text-sm font-medium"]);
    let reference_class = cn(&[
        HEAD_TEXT,
        "text-muted-foreground row-start-2 text-xs @2xs:col-[2/4]",
    ]);
    let labelled_by = title_id.clone();
    let mark_seed = client.clone();
    rsx! {
        section {
            "aria-labelledby": labelled_by,
            style: outline,
            class: "@container flex w-full flex-col",
            div { style: head_mask, class: HEAD,
                CompanyMark {
                    seed: mark_seed,
                    size: CompanyMarkSize::Lg,
                    class: "row-span-2 mt-0.5",
                }
                h3 { id: title_id, class: title_class, "{client}" }
                p { class: reference_class, "{reference}" }
                span { class: STATUS_PLACE,
                    StatusBadge { status }
                }
            }
            div { class: "relative",
                TearLine { direction: TearDirection::Row, class: TEAR }
            }
            div { style: lines_mask, class: "bg-card px-5 py-2",
                ul { "aria-label": "Services", class: "flex flex-col",
                    for service in services {
                        ServiceLine {
                            key: "{service.id}",
                            service,
                            is_selected: is_chosen(&selected_ids, service.id),
                            is_locked,
                            is_pressed: pressed_service_id == Some(service.id),
                            on_change: move |is_ticked: bool| on_selected_change.call((service.id, is_ticked)),
                        }
                    }
                }
            }
            div { class: "relative",
                TearLine { direction: TearDirection::Row, class: TEAR }
            }
            div { style: foot_mask, class: "bg-card px-5 pt-4 pb-6",
                div { class: "flex items-end justify-between gap-3",
                    div { class: "min-w-0",
                        p { class: "text-[13px] font-medium", "Total" }
                        p { class: "text-muted-foreground truncate text-xs tabular-nums",
                            "{count_line}"
                        }
                    }
                    MotionNumber {
                        value: total,
                        locale: LOCALE,
                        format: MONEY,
                        class: "text-2xl font-semibold",
                    }
                }
                div { class: "mt-4 flex items-center justify-between gap-2",
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        onclick: edit,
                        class: edit_class,
                        PencilIcon {}
                        span { class: "@max-3xs:sr-only", "Edit" }
                    }
                    MorphButton {
                        r#type: "button",
                        state: morph_state_of(status),
                        labels: MorphLabels::new("Start project", "Starting", "Project started"),
                        disabled: !has_selection,
                        onclick: move |_| on_start.call(()),
                        class: start_class,
                    }
                }
                if let Some(text) = note {
                    SampleNote { text, class: "mt-3 block" }
                }
            }
        }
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

/// Keeps `service_id` among the ticked services, or leaves it out.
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

/// A service receipt cut like a ticket: tick the services, read the total,
/// start the project. The demonstration ticks two services, unticks one
/// and starts the project.
#[component]
pub fn Card02() -> Element {
    let mut selected_ids = use_signal(first_selection);
    let mut status = use_signal(|| ReceiptStatus::Draft);
    let timeouts = use_timeouts();
    let (line_pressed, press_line) = use_press::<&'static str>();
    let (start_pressed, press_start) = use_press::<&'static str>();
    let mut change_selected = move |service_id: &'static str, is_selected: bool| {
        selected_ids.with_mut(|current| with_service(current, service_id, is_selected));
    };
    let mut start_project = move || {
        let is_draft = *status.peek() == ReceiptStatus::Draft;
        let has_selection = !selected_ids.peek().is_empty();
        let can_start = is_draft && has_selection;
        if !can_start {
            return;
        }
        status.set(ReceiptStatus::Starting);
        timeouts.schedule(move || status.set(ReceiptStatus::Confirmed), START_MS);
    };
    let mut back_to_draft = move || {
        timeouts.clear_all();
        status.set(ReceiptStatus::Draft);
    };
    let demo = use_card_demo(
        vec![
            AutoplayStep::new(1400.0, move || press_line.call("motion")),
            AutoplayStep::new(PRESS_LEAD, move || change_selected("motion", true)),
            AutoplayStep::new(1200.0, move || press_line.call("copy")),
            AutoplayStep::new(PRESS_LEAD, move || change_selected("copy", true)),
            AutoplayStep::new(1300.0, move || press_line.call("design")),
            AutoplayStep::new(PRESS_LEAD, move || change_selected("design", false)),
            AutoplayStep::new(1400.0, move || press_start.call(START)),
            AutoplayStep::new(PRESS_LEAD, start_project),
            AutoplayStep::new(CONFIRMED_HOLD_MS, hold),
        ],
        AutoplayOptions::new().loop_after(1200.0).on_reset(move || {
            back_to_draft();
            selected_ids.set(first_selection());
        }),
    );
    let chosen = selected_ids();
    let all = services();
    let total = total_of(&all, &chosen);
    let summary = announcement_of(status(), total, chosen.len());
    let message = spoken_unless(demo.is_autoplaying(), &summary).to_string();
    let is_start_pressed = start_pressed() == Some(START);
    rsx! {
        div {
            class: "min-h-[27rem] w-full max-w-[20rem]",
            "data-ndekoui-autoplay": demo.autoplay_mark(),
            "data-ndekoui-kept-height": demo.kept_mark(),
            onmounted: move |event| demo.on_mounted(event),
            ServiceReceipt {
                client: CLIENT,
                reference: "Quote 0482, website refresh",
                services: all,
                selected_ids: chosen,
                on_selected_change: move |(service_id, is_selected): (&'static str, bool)| {
                    change_selected(service_id, is_selected);
                },
                status: status(),
                on_start: move |_| start_project(),
                on_edit: move |_| back_to_draft(),
                note: "Illustrative prices",
                pressed_service_id: line_pressed(),
                is_start_pressed,
            }
            LiveRegion { message }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
