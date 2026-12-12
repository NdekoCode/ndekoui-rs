use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, HtmlElement};
use ndekoui_leptos::icons::{CheckIcon, PencilIcon};
use ndekoui_leptos::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};
use ndekoui_leptos::{cn, use_id};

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
use super::parts::ticket::{TearDirection, TearLine, ticket_mask_of, ticket_outline_filter};
use super::parts::use_card_demo::use_card_demo;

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

/// Moves the focus to the control after `event`'s own: Start project,
/// which stays when Edit hides.
fn focus_next_control(event: &ev::MouseEvent) {
    let Some(target) = event.current_target() else {
        return;
    };
    let Some(button) = target.dyn_ref::<Element>() else {
        return;
    };
    let Some(next) = button.next_element_sibling() else {
        return;
    };
    let Some(next) = next.dyn_ref::<HtmlElement>() else {
        return;
    };
    let _ = next.focus();
}

/// One service of the receipt, ticked in or left out.
#[component]
fn ServiceLine(
    service: ReceiptService,
    is_selected: Signal<bool>,
    is_locked: Signal<bool>,
    is_pressed: Signal<bool>,
    on_change: Callback<bool>,
) -> impl IntoView {
    let price = money_of(service.price);
    let classes = move || {
        let locked = is_locked.get();
        let is_left_out = locked && !is_selected.get();
        let state = line_state_of(locked);
        let left_out = left_out_of(is_left_out);
        let pressed = pressed_quiet_of(is_pressed.get());
        cn(&[LINE, state, left_out, pressed])
    };
    view! {
        <li>
            <label class=classes>
                <Checkbox
                    checked=is_selected
                    disabled=is_locked
                    on_checked_change=on_change
                    class="mt-0.5 data-disabled:opacity-100"
                />
                <span class="min-w-0 flex-1">
                    <span class="block truncate text-[13px] font-medium">{service.name}</span>
                    <span class="text-muted-foreground block text-xs">{service.detail}</span>
                </span>
                <span class="text-[13px] tabular-nums">{price}</span>
            </label>
        </li>
    }
}

/// Draft or Confirmed, one badge becoming the other.
#[component]
fn StatusBadge(status: Signal<ReceiptStatus>) -> impl IntoView {
    let is_confirmed = move || status.get() == ReceiptStatus::Confirmed;
    let swap_key = Signal::derive(move || is_confirmed().to_string());
    view! {
        <Swap swap_key=swap_key>
            <Show when=is_confirmed>
                <Badge variant=BadgeVariant::Success>
                    <CheckIcon />
                    "Confirmed"
                </Badge>
            </Show>
            <Show when=move || !is_confirmed()>
                <Badge variant=BadgeVariant::Secondary>"Draft"</Badge>
            </Show>
        </Swap>
    }
}

/// A receipt cut like a ticket: the client, the services to tick, and the
/// total, with Start project at its foot. Started, the lines lock until
/// Edit takes it back to a draft.
#[component]
fn ServiceReceipt(
    #[prop(into)] client: String,
    /// What the receipt is for, with its number.
    #[prop(into)]
    reference: String,
    services: Vec<ReceiptService>,
    #[prop(into)] selected_ids: Signal<Vec<&'static str>>,
    on_selected_change: Callback<(&'static str, bool)>,
    #[prop(into)] status: Signal<ReceiptStatus>,
    on_start: Callback<()>,
    /// Back to a draft, to change the selection after the start.
    on_edit: Callback<()>,
    /// Says the prices are made up. Leave it out for real prices.
    #[prop(into, optional)]
    note: Option<String>,
    /// The service line a demonstration ticks, shown held down.
    #[prop(into, optional)]
    pressed_service_id: Signal<Option<&'static str>>,
    /// Shows Start project held down.
    #[prop(into, optional)]
    is_start_pressed: Signal<bool>,
) -> impl IntoView {
    let title_id = use_id();
    let service_count = services.len();
    let all = StoredValue::new(services);
    let total = Signal::derive(move || {
        let chosen = selected_ids.get();
        all.with_value(|services| total_of(services, &chosen))
    });
    let selected_count = move || {
        let chosen = selected_ids.get();
        all.with_value(|services| selected_count_of(services, &chosen))
    };
    let is_locked = Signal::derive(move || status.get() != ReceiptStatus::Draft);
    let edit_class = Signal::derive(move || {
        let is_confirmed = status.get() == ReceiptStatus::Confirmed;
        let visibility = edit_visibility_of(is_confirmed);
        cn(&["text-muted-foreground -ms-2", visibility])
    });
    let morph_state = Signal::derive(move || morph_state_of(status.get()));
    let is_start_disabled = Signal::derive(move || selected_count() == 0);
    let start_class = Signal::derive(move || pressed_solid_of(is_start_pressed.get()).to_string());
    let count_line = move || count_line_of(selected_count(), service_count);
    let edit = Callback::new(move |event: ev::MouseEvent| {
        focus_next_control(&event);
        on_edit.run(());
    });
    let start = Callback::new(move |_: ev::MouseEvent| on_start.run(()));
    let lines = all
        .get_value()
        .into_iter()
        .map(|service| {
            let id = service.id;
            let is_selected =
                Signal::derive(move || selected_ids.with(|chosen| is_chosen(chosen, id)));
            let is_pressed = Signal::derive(move || pressed_service_id.get() == Some(id));
            let on_change =
                Callback::new(move |is_ticked: bool| on_selected_change.run((id, is_ticked)));
            view! {
                <ServiceLine
                    service=service
                    is_selected=is_selected
                    is_locked=is_locked
                    is_pressed=is_pressed
                    on_change=on_change
                />
            }
        })
        .collect_view();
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
    view! {
        <section aria-labelledby=labelled_by style=outline class="@container flex w-full flex-col">
            <div style=head_mask class=HEAD>
                <CompanyMark seed=mark_seed size=CompanyMarkSize::Lg class="row-span-2 mt-0.5" />
                <h3 id=title_id class=title_class>
                    {client}
                </h3>
                <p class=reference_class>{reference}</p>
                <span class=STATUS_PLACE>
                    <StatusBadge status=status />
                </span>
            </div>
            <div class="relative">
                <TearLine direction=TearDirection::Row class=TEAR />
            </div>
            <div style=lines_mask class="bg-card px-5 py-2">
                <ul aria-label="Services" class="flex flex-col">
                    {lines}
                </ul>
            </div>
            <div class="relative">
                <TearLine direction=TearDirection::Row class=TEAR />
            </div>
            <div style=foot_mask class="bg-card px-5 pt-4 pb-6">
                <div class="flex items-end justify-between gap-3">
                    <div class="min-w-0">
                        <p class="text-[13px] font-medium">"Total"</p>
                        <p class="text-muted-foreground truncate text-xs tabular-nums">
                            {count_line}
                        </p>
                    </div>
                    <MotionNumber
                        value=total
                        locale=LOCALE
                        format=MONEY
                        class="text-2xl font-semibold"
                    />
                </div>
                <div class="mt-4 flex items-center justify-between gap-2">
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        on_click=edit
                        class=edit_class
                    >
                        <PencilIcon />
                        <span class="@max-3xs:sr-only">"Edit"</span>
                    </Button>
                    <MorphButton
                        r#type="button"
                        state=morph_state
                        labels=MorphLabels::new("Start project", "Starting", "Project started")
                        disabled=is_start_disabled
                        on_click=start
                        class=start_class
                    />
                </div>
                {note.map(|text| view! { <SampleNote text=text class="mt-3 block" /> })}
            </div>
        </section>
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
pub fn Card02() -> impl IntoView {
    let selected_ids = RwSignal::new(first_selection());
    let status = RwSignal::new(ReceiptStatus::Draft);
    let timeouts = use_timeouts();
    let (line_pressed, press_line) = use_press::<&'static str>();
    let (start_pressed, press_start) = use_press::<&'static str>();
    let change_selected = move |service_id: &'static str, is_selected: bool| {
        selected_ids.update(|current| with_service(current, service_id, is_selected));
    };
    let start_project = move || {
        let is_draft = status.get_untracked() == ReceiptStatus::Draft;
        let has_selection = selected_ids.with_untracked(|chosen| !chosen.is_empty());
        let can_start = is_draft && has_selection;
        if !can_start {
            return;
        }
        status.set(ReceiptStatus::Starting);
        timeouts.schedule(move || status.set(ReceiptStatus::Confirmed), START_MS);
    };
    let back_to_draft = move || {
        timeouts.clear_all();
        status.set(ReceiptStatus::Draft);
    };
    let start_over = move || {
        back_to_draft();
        selected_ids.set(first_selection());
    };
    let steps = vec![
        AutoplayStep::new(1400.0, move || press_line.run("motion")),
        AutoplayStep::new(PRESS_LEAD, move || change_selected("motion", true)),
        AutoplayStep::new(1200.0, move || press_line.run("copy")),
        AutoplayStep::new(PRESS_LEAD, move || change_selected("copy", true)),
        AutoplayStep::new(1300.0, move || press_line.run("design")),
        AutoplayStep::new(PRESS_LEAD, move || change_selected("design", false)),
        AutoplayStep::new(1400.0, move || press_start.run(START)),
        AutoplayStep::new(PRESS_LEAD, start_project),
        AutoplayStep::new(CONFIRMED_HOLD_MS, hold),
    ];
    let options = AutoplayOptions::new()
        .loop_after(1200.0)
        .on_reset(start_over);
    let demo = use_card_demo(steps, options);
    let all = services();
    let announcement = Signal::derive(move || {
        let chosen = selected_ids.get();
        let total = total_of(&all, &chosen);
        let summary = announcement_of(status.get(), total, chosen.len());
        let is_silent = demo.is_autoplaying.get();
        spoken_unless(is_silent, &summary).to_string()
    });
    let on_selected_change =
        Callback::new(move |(service_id, is_selected): (&'static str, bool)| {
            change_selected(service_id, is_selected);
        });
    let on_start = Callback::new(move |_: ()| start_project());
    let on_edit = Callback::new(move |_: ()| back_to_draft());
    let is_start_pressed = Signal::derive(move || start_pressed.get() == Some(START));
    view! {
        <div node_ref=demo.node_ref class="min-h-[27rem] w-full max-w-[20rem]">
            <ServiceReceipt
                client=CLIENT
                reference="Quote 0482, website refresh"
                services=services()
                selected_ids=selected_ids
                on_selected_change=on_selected_change
                status=status
                on_start=on_start
                on_edit=on_edit
                note="Illustrative prices"
                pressed_service_id=line_pressed
                is_start_pressed=is_start_pressed
            />
            <LiveRegion message=announcement />
        </div>
    }
}
