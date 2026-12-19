use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, PlusIcon};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::number_format::{NumberFormat, NumberFormatOptions, NumberLocale};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::toggle::{Toggle, ToggleSize, ToggleVariant};

use super::data::{EVENT_NAMES, Endpoint, EventName};
use super::session::{
    DayTotals, FormPhase, FormState, Health, WebhookAction, WebhookState, health_of, hours_of,
    totals_of,
};

const RATE_FORMAT: NumberFormatOptions = NumberFormatOptions {
    minimum_fraction_digits: Some(1),
    maximum_fraction_digits: Some(1),
    ..NumberFormatOptions::new()
};

/// Moves the focus from the focused row to the row `step` away.
const MOVE_BETWEEN_ROWS: &str = r#"
const step = await dioxus.recv();
const active = document.activeElement;
const list = active?.closest("ul");
if (!list) {
  return;
}
const rows = Array.from(list.querySelectorAll("[data-row]"));
const current = rows.indexOf(active);
if (current === -1) {
  return;
}
rows[current + step]?.focus();
"#;

const ROW: &str = "focus-visible:ring-ring/25 flex w-full cursor-pointer flex-col gap-2 rounded-lg px-2.5 py-2.5 text-start transition-[background-color,scale] duration-150 outline-none focus-visible:ring-[3px] focus-visible:ring-inset";

const DOT: &str = "size-2 shrink-0 rounded-full transition-colors duration-300";

const LIST_CARD: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] rounded-xl p-1 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const SECRET_BOX: &str = "bg-card hairline-ring ring-foreground/12 dark:bg-foreground/[0.04] flex h-8 items-center gap-1 rounded-md ps-2.5 pe-1";

pub fn health_word_of(health: Health) -> &'static str {
    match health {
        Health::Healthy => "Healthy",
        Health::Retrying => "Retrying",
        Health::Failing => "Failing",
    }
}

/// Retrying is the one live state, so it is the one that breathes.
pub fn health_dot_of(health: Health) -> &'static str {
    match health {
        Health::Healthy => "bg-success",
        Health::Retrying => "bg-info animate-pulse",
        Health::Failing => "bg-destructive",
    }
}

fn rate_text_of(rate: f64) -> String {
    let format = NumberFormat::new(NumberLocale::EnUs, &RATE_FORMAT);
    let Ok(format) = format else {
        return format!("{rate}%");
    };
    let text = format.format(rate);
    format!("{text}%")
}

pub fn short_url_of(url: &str) -> String {
    url.replacen("https://", "", 1)
}

fn row_tone_of(is_selected: bool) -> &'static str {
    if is_selected {
        return "bg-foreground/[0.05]";
    }
    "hover:bg-foreground/[0.03]"
}

fn pressed_quiet_of(is_pressed: bool) -> &'static str {
    if is_pressed {
        return "scale-[0.985] bg-foreground/[0.07]";
    }
    ""
}

fn step_of(key: &Key) -> isize {
    if *key == Key::ArrowDown {
        return 1;
    }
    if *key == Key::ArrowUp {
        return -1;
    }
    0
}

/// The arrow keys walk the rows of a list: the row at `index` of `count`
/// hands the focus to its neighbour, when there is one.
pub fn move_between_rows(event: KeyboardEvent, index: usize, count: usize) {
    let step = step_of(&event.key());
    if step == 0 {
        return;
    }
    let Some(next) = index.checked_add_signed(step) else {
        return;
    };
    if next >= count {
        return;
    }
    event.prevent_default();
    let script = document::eval(MOVE_BETWEEN_ROWS);
    let _ = script.send(step);
}

/// What an endpoint's row shows of the state.
#[derive(Clone, Copy, Debug, PartialEq)]
struct RowLook {
    health: Health,
    totals: DayTotals,
    is_selected: bool,
}

fn row_look_of(state: &WebhookState, endpoint: &Endpoint) -> RowLook {
    let health = health_of(state, &endpoint.id);
    let hours = hours_of(state, endpoint);
    let totals = totals_of(&hours);
    let is_selected = state.selected_id == endpoint.id;
    RowLook {
        health,
        totals,
        is_selected,
    }
}

fn created_secret_of(form: &FormState) -> Option<&'static str> {
    if form.phase != FormPhase::Created {
        return None;
    }
    form.secret
}

fn endpoint_id_of(endpoint: &Endpoint) -> String {
    endpoint.id.clone()
}

#[component]
fn EndpointItem(
    endpoint: Endpoint,
    index: usize,
    count: usize,
    presence: PresenceRow,
    motion: PresenceMotion,
    state: WebhookState,
    #[props(!optional)] pressed: Option<&'static str>,
    on_select: EventHandler<String>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let look = row_look_of(&state, &endpoint);
    let id = endpoint.id.clone();
    let selected_id = id.clone();
    let control = format!("endpoint-{id}");
    let is_pressed = pressed == Some(control.as_str());
    let tone = row_tone_of(look.is_selected);
    let row_class = cn(&[ROW, tone, pressed_quiet_of(is_pressed)]);
    let dot_class = cn(&[DOT, health_dot_of(look.health)]);
    let health_word = health_word_of(look.health);
    let short_url = short_url_of(&endpoint.url);
    let total = look.totals.ok + look.totals.failed;
    let has_traffic = total > 0;
    let rate = rate_text_of(look.totals.rate);

    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            button {
                r#type: "button",
                "data-row": "true",
                "data-endpoint": "{id}",
                "aria-pressed": "{look.is_selected}",
                onclick: move |_| on_select.call(selected_id.clone()),
                onkeydown: move |event| move_between_rows(event, index, count),
                class: row_class,
                span { class: "flex items-center gap-2",
                    span { "aria-hidden": "true", class: dot_class }
                    code { class: "min-w-0 flex-1 truncate font-mono text-xs", "{short_url}" }
                    span { class: "sr-only", "{health_word}" }
                    if has_traffic {
                        span { class: "text-muted-foreground shrink-0 text-xs tabular-nums",
                            "{rate}"
                        }
                    } else {
                        span { class: "text-muted-foreground shrink-0 text-xs", "No delivery yet" }
                    }
                }
                span { class: "flex flex-wrap gap-1 ps-4",
                    for event in endpoint.events.iter() {
                        Badge {
                            key: "{event.name()}",
                            variant: BadgeVariant::Secondary,
                            class: "font-mono text-[11px]",
                            "{event.name()}"
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn EventToggle(event: EventName, is_on: bool, on_action: EventHandler<WebhookAction>) -> Element {
    rsx! {
        Toggle {
            size: ToggleSize::Sm,
            variant: ToggleVariant::Outline,
            pressed: is_on,
            on_pressed_change: move |_: bool| on_action.call(WebhookAction::EventToggled(event)),
            class: "gap-1 rounded-full px-2.5 font-mono text-xs",
            if is_on {
                CheckIcon { class: "size-3" }
            }
            "{event.name()}"
        }
    }
}

#[component]
fn EndpointForm(
    form: FormState,
    #[props(!optional)] pressed: Option<&'static str>,
    on_action: EventHandler<WebhookAction>,
    on_close: EventHandler<()>,
) -> Element {
    let url_id = use_id();
    let url_for = url_id.clone();
    let error_id = use_id();
    let described_by = error_id.clone();
    let is_invalid = form.error.is_some();
    let is_create_pressed = pressed == Some("create");
    let create_class = pressed_solid_of(is_create_pressed);
    let submit = move |event: FormEvent| {
        event.prevent_default();
        on_action.call(WebhookAction::Created);
    };

    rsx! {
        form {
            novalidate: true,
            onsubmit: submit,
            class: "flex flex-col gap-3",
            div { class: "flex flex-col gap-1.5",
                Label { r#for: url_for, "Endpoint URL" }
                Input {
                    id: url_id,
                    "data-form-first": "true",
                    r#type: "url",
                    inputmode: "url",
                    autocomplete: "off",
                    autocapitalize: "off",
                    "spellcheck": "false",
                    placeholder: "https://example.com/hooks",
                    aria_invalid: "{is_invalid}",
                    aria_describedby: described_by,
                    value: form.url.clone(),
                    on_value_change: move |text: String| on_action.call(WebhookAction::UrlTyped(text)),
                    class: "font-mono",
                }
            }
            div { class: "flex flex-col gap-1.5",
                span { class: "text-[13px] leading-none font-medium", "Events" }
                div {
                    role: "group",
                    aria_label: "Events",
                    class: "flex flex-wrap gap-1",
                    for event in EVENT_NAMES {
                        EventToggle {
                            key: "{event.name()}",
                            event,
                            is_on: form.events.contains(&event),
                            on_action,
                        }
                    }
                }
            }
            p { id: error_id, "aria-live": "polite", class: "empty:hidden",
                if let Some(error) = form.error {
                    span { class: "text-destructive-ink text-xs", "{error}" }
                }
            }
            div { class: "flex items-center justify-end gap-2",
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    onclick: move |_| on_close.call(()),
                    "Cancel"
                }
                Button {
                    r#type: "submit",
                    size: ButtonSize::Sm,
                    class: create_class,
                    "Create endpoint"
                }
            }
        }
    }
}

/// The one time the secret of a new endpoint is on screen.
#[component]
fn CreatedNotice(secret: &'static str, on_done: EventHandler<()>) -> Element {
    rsx! {
        div { class: "flex flex-col gap-2.5 transition-opacity duration-300 starting:opacity-0",
            p { class: "flex items-center gap-1.5 text-[13px] font-medium",
                CheckIcon { class: "text-success-foreground size-4 shrink-0" }
                "Endpoint created"
            }
            p { class: "text-muted-foreground text-xs",
                "Its signing secret is shown once. Copy it before you close this."
            }
            div { class: SECRET_BOX,
                code { class: "min-w-0 flex-1 truncate font-mono text-xs", "{secret}" }
                CopyButton { text: secret, label: "Copy the signing secret" }
            }
            Button {
                r#type: "button",
                variant: ButtonVariant::Outline,
                size: ButtonSize::Sm,
                onclick: move |_| on_done.call(()),
                class: "self-end",
                "Done"
            }
        }
    }
}

/// The endpoints with their health and success rate, and the form that
/// adds one.
#[component]
pub fn EndpointList(
    state: WebhookState,
    #[props(!optional)] pressed: Option<&'static str>,
    on_action: EventHandler<WebhookAction>,
    on_select: EventHandler<String>,
    on_open_form: EventHandler<()>,
    on_close_form: EventHandler<()>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_presence_of(should_reduce_motion());
    let list = use_presence_list(&state.endpoints, endpoint_id_of, PresenceMode::Sync);
    let rows = list.rows();
    let count = rows.len();
    let is_form_open = state.form.phase != FormPhase::Closed;
    let created_secret = created_secret_of(&state.form);
    let is_add_pressed = pressed == Some("add");
    let add_class = pressed_solid_of(is_add_pressed);

    rsx! {
        section { aria_label: "Endpoints", class: "flex flex-col gap-3",
            header { class: "flex flex-wrap items-center gap-x-3 gap-y-2",
                div { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                    h1 { class: "text-lg font-semibold text-balance", "Webhooks" }
                    p { class: "text-muted-foreground text-xs", "Where agent events are sent" }
                }
                Button {
                    r#type: "button",
                    size: ButtonSize::Sm,
                    "data-add-endpoint": "true",
                    aria_expanded: "{is_form_open}",
                    disabled: is_form_open,
                    onclick: move |_| on_open_form.call(()),
                    class: add_class,
                    PlusIcon {}
                    "Add endpoint"
                }
            }

            Fold { open: is_form_open,
                div { class: "bg-foreground/[0.03] dark:bg-foreground/[0.05] rounded-xl p-3",
                    if let Some(secret) = created_secret {
                        CreatedNotice { secret, on_done: on_close_form }
                    } else {
                        EndpointForm {
                            form: state.form.clone(),
                            pressed,
                            on_action,
                            on_close: on_close_form,
                        }
                    }
                }
            }

            div { class: LIST_CARD,
                ul { class: "flex flex-col gap-0.5",
                    for (index, row) in rows.into_iter().enumerate() {
                        EndpointItem {
                            key: "{row.key}",
                            endpoint: row.item,
                            index,
                            count,
                            presence: row.presence,
                            motion,
                            state: state.clone(),
                            pressed,
                            on_select,
                        }
                    }
                }
            }
        }
    }
}
