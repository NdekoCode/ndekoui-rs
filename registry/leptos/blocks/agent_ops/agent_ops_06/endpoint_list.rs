use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, HtmlElement, NodeList};
use ndekoui_leptos::icons::{CheckIcon, PlusIcon};
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_leptos::number_format::{NumberFormat, NumberFormatOptions, NumberLocale};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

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

const ROW_SELECTOR: &str = "[data-row]";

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

fn step_of(key: &str) -> i64 {
    if key == "ArrowDown" {
        return 1;
    }
    if key == "ArrowUp" {
        return -1;
    }
    0
}

/// The place of the focused row among `rows`, if a row has the focus.
fn index_of_active(rows: &NodeList, active: &Element) -> Option<u32> {
    for index in 0..rows.length() {
        let Some(row) = rows.item(index) else {
            continue;
        };
        if row.is_same_node(Some(active)) {
            return Some(index);
        }
    }
    None
}

/// The arrow keys walk the rows of a list.
pub fn move_between_rows(event: ev::KeyboardEvent) {
    let key = event.key();
    let step = step_of(&key);
    if step == 0 {
        return;
    }
    let Some(target) = event.current_target() else {
        return;
    };
    let Ok(list) = target.dyn_into::<Element>() else {
        return;
    };
    let Ok(rows) = list.query_selector_all(ROW_SELECTOR) else {
        return;
    };
    let Some(active) = document().active_element() else {
        return;
    };
    let Some(current) = index_of_active(&rows, &active) else {
        return;
    };
    let next = i64::from(current) + step;
    let Ok(next) = u32::try_from(next) else {
        return;
    };
    let Some(row) = rows.item(next) else {
        return;
    };
    let Ok(row) = row.dyn_into::<HtmlElement>() else {
        return;
    };
    event.prevent_default();
    let _ = row.focus();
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

fn traffic_of(totals: DayTotals) -> AnyView {
    let has_traffic = totals.ok + totals.failed > 0;
    if has_traffic {
        let rate = rate_text_of(totals.rate);
        return view! {
            <span class="text-muted-foreground shrink-0 text-xs tabular-nums">{rate}</span>
        }
        .into_any();
    }
    view! { <span class="text-muted-foreground shrink-0 text-xs">"No delivery yet"</span> }
        .into_any()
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
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    state: Signal<WebhookState>,
    pressed: Signal<Option<&'static str>>,
    on_select: Callback<String>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let id = endpoint.id.clone();
    let selected_id = id.clone();
    let control = format!("endpoint-{id}");
    let short_url = short_url_of(&endpoint.url);
    let events = endpoint.events.iter();
    let events = events.copied();
    let badges = events.map(|event| {
        view! {
            <Badge variant=BadgeVariant::Secondary class="font-mono text-[11px]">
                {event.name()}
            </Badge>
        }
    });
    let badges = badges.collect_view();
    let look = Memo::new(move |_| state.with(|state| row_look_of(state, &endpoint)));
    let aria_pressed = move || look.get().is_selected.to_string();
    let row_class = move || {
        let current = look.get();
        let held = pressed.get();
        let is_pressed = held == Some(control.as_str());
        let tone = row_tone_of(current.is_selected);
        cn(&[ROW, tone, pressed_quiet_of(is_pressed)])
    };
    let dot_class = move || cn(&[DOT, health_dot_of(look.get().health)]);
    let health_word = move || health_word_of(look.get().health);
    let traffic = move || traffic_of(look.get().totals);

    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <button
                type="button"
                data-row="true"
                data-endpoint=id
                aria-pressed=aria_pressed
                on:click=move |_| on_select.run(selected_id.clone())
                class=row_class
            >
                <span class="flex items-center gap-2">
                    <span aria-hidden="true" class=dot_class></span>
                    <code class="min-w-0 flex-1 truncate font-mono text-xs">{short_url}</code>
                    <span class="sr-only">{health_word}</span>
                    {traffic}
                </span>
                <span class="flex flex-wrap gap-1 ps-4">{badges}</span>
            </button>
        </li>
    }
}

#[component]
fn EventToggle(
    event: EventName,
    #[prop(into)] form: Signal<FormState>,
    on_action: Callback<WebhookAction>,
) -> impl IntoView {
    let is_on = Signal::derive(move || form.with(|form| form.events.contains(&event)));
    let toggle = Callback::new(move |_: bool| on_action.run(WebhookAction::EventToggled(event)));
    let check = move || is_on.get().then(|| view! { <CheckIcon class="size-3" /> });

    view! {
        <Toggle
            size=ToggleSize::Sm
            variant=ToggleVariant::Outline
            pressed=is_on
            on_pressed_change=toggle
            class="gap-1 rounded-full px-2.5 font-mono text-xs"
        >
            {check}
            {event.name()}
        </Toggle>
    }
}

#[component]
fn EndpointForm(
    #[prop(into)] form: Signal<FormState>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    on_action: Callback<WebhookAction>,
    on_close: Callback<()>,
) -> impl IntoView {
    let url_id = use_id();
    let url_for = url_id.clone();
    let error_id = use_id();
    let described_by = error_id.clone();
    let url = Signal::derive(move || form.with(|form| form.url.clone()));
    let error = Memo::new(move |_| form.with(|form| form.error));
    let is_invalid = move || error.get().is_some().to_string();
    let create_class = Signal::derive(move || {
        let is_create_pressed = pressed.get() == Some("create");
        pressed_solid_of(is_create_pressed).to_string()
    });
    let type_url = Callback::new(move |text: String| on_action.run(WebhookAction::UrlTyped(text)));
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        on_action.run(WebhookAction::Created);
    };
    let toggles = move || {
        let toggles = EVENT_NAMES.iter().map(|event| {
            view! { <EventToggle event=*event form=form on_action=on_action /> }
        });
        toggles.collect_view()
    };
    let error_line = move || {
        let error = error.get();
        error.map(|error| view! { <span class="text-destructive-ink text-xs">{error}</span> })
    };

    view! {
        <form novalidate=true on:submit=submit class="flex flex-col gap-3">
            <div class="flex flex-col gap-1.5">
                <Label attr:r#for=url_for>"Endpoint URL"</Label>
                <Input
                    id=url_id
                    attr:data-form-first="true"
                    attr:r#type="url"
                    attr:inputmode="url"
                    attr:autocomplete="off"
                    attr:autocapitalize="off"
                    attr:spellcheck="false"
                    attr:placeholder="https://example.com/hooks"
                    attr:aria-invalid=is_invalid
                    aria_describedby=described_by
                    value=url
                    on_value_change=type_url
                    class="font-mono"
                />
            </div>
            <div class="flex flex-col gap-1.5">
                <span class="text-[13px] leading-none font-medium">"Events"</span>
                <div role="group" aria-label="Events" class="flex flex-wrap gap-1">
                    {toggles}
                </div>
            </div>
            <p id=error_id aria-live="polite" class="empty:hidden">
                {error_line}
            </p>
            <div class="flex items-center justify-end gap-2">
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    on_click=move |_| on_close.run(())
                >
                    "Cancel"
                </Button>
                <Button r#type="submit" size=ButtonSize::Sm class=create_class>
                    "Create endpoint"
                </Button>
            </div>
        </form>
    }
}

/// The one time the secret of a new endpoint is on screen.
#[component]
fn CreatedNotice(secret: &'static str, on_done: Callback<()>) -> impl IntoView {
    view! {
        <div class="flex flex-col gap-2.5 transition-opacity duration-300 starting:opacity-0">
            <p class="flex items-center gap-1.5 text-[13px] font-medium">
                <CheckIcon class="text-success-foreground size-4 shrink-0" />
                "Endpoint created"
            </p>
            <p class="text-muted-foreground text-xs">
                "Its signing secret is shown once. Copy it before you close this."
            </p>
            <div class=SECRET_BOX>
                <code class="min-w-0 flex-1 truncate font-mono text-xs">{secret}</code>
                <CopyButton text=secret label="Copy the signing secret" />
            </div>
            <Button
                r#type="button"
                variant=ButtonVariant::Outline
                size=ButtonSize::Sm
                on_click=move |_| on_done.run(())
                class="self-end"
            >
                "Done"
            </Button>
        </div>
    }
}

/// The endpoints with their health and success rate, and the form that
/// adds one.
#[component]
pub fn EndpointList(
    #[prop(into)] state: Signal<WebhookState>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    on_action: Callback<WebhookAction>,
    on_select: Callback<String>,
    on_open_form: Callback<()>,
    on_close_form: Callback<()>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let form = Memo::new(move |_| state.with(|state| state.form.clone()));
    let is_form_open = Signal::derive(move || form.with(|form| form.phase != FormPhase::Closed));
    let created_secret = Memo::new(move |_| form.with(created_secret_of));
    let endpoints = Memo::new(move |_| state.with(|state| state.endpoints.clone()));
    let list = use_presence_list(endpoints, endpoint_id_of, PresenceMode::Sync);
    let aria_expanded = move || is_form_open.get().to_string();
    let add_class = Signal::derive(move || {
        let is_add_pressed = pressed.get() == Some("add");
        pressed_solid_of(is_add_pressed).to_string()
    });
    let form_body = move || {
        let Some(secret) = created_secret.get() else {
            return view! {
                <EndpointForm
                    form=form
                    pressed=pressed
                    on_action=on_action
                    on_close=on_close_form
                />
            }
            .into_any();
        };
        view! { <CreatedNotice secret=secret on_done=on_close_form /> }.into_any()
    };

    view! {
        <section aria-label="Endpoints" class="flex flex-col gap-3">
            <header class="flex flex-wrap items-center gap-x-3 gap-y-2">
                <div class="flex min-w-0 flex-1 flex-col gap-0.5">
                    <h1 class="text-lg font-semibold text-balance">"Webhooks"</h1>
                    <p class="text-muted-foreground text-xs">"Where agent events are sent"</p>
                </div>
                <Button
                    r#type="button"
                    size=ButtonSize::Sm
                    attr:data-add-endpoint="true"
                    attr:aria-expanded=aria_expanded
                    disabled=is_form_open
                    on_click=move |_| on_open_form.run(())
                    class=add_class
                >
                    <PlusIcon />
                    "Add endpoint"
                </Button>
            </header>

            <Fold open=is_form_open>
                <div class="bg-foreground/[0.03] dark:bg-foreground/[0.05] rounded-xl p-3">
                    {form_body}
                </div>
            </Fold>

            <div class=LIST_CARD>
                <ul class="flex flex-col gap-0.5" on:keydown=move_between_rows>
                    <For each=move || list.rows() key=|row| row.key.clone() let:row>
                        <EndpointItem
                            endpoint=row.item
                            presence=row.presence
                            motion=motion
                            state=state
                            pressed=pressed
                            on_select=on_select
                        />
                    </For>
                </ul>
            </div>
        </section>
    }
}
