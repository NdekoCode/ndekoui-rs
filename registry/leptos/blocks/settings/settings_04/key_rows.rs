use leptos::prelude::*;
use ndekoui_leptos::icons::{ChevronDownIcon, HourglassIcon, KeyIcon};
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_leptos::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chip::Chip;

use super::data::{ApiKey, Environment, IDLE_AFTER_DAYS};
use super::hold_button::HoldButton;
use super::session::masked_key_of;

pub const MONEY_FORMAT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    ..NumberFormatOptions::new()
};

const COUNT_FORMAT: NumberFormatOptions = NumberFormatOptions::new();

const ROW_TOGGLE: &str = "hover:bg-foreground/[0.025] focus-visible:ring-ring/25 grid w-full cursor-pointer grid-cols-[auto_minmax(0,1fr)_auto] items-start gap-x-3 px-4 py-3 text-start transition-colors duration-150 outline-none focus-visible:ring-[3px] focus-visible:ring-inset";

const CHEVRON_BOX: &str = "flex size-7 items-center justify-center rounded-md transition-[background-color,scale] duration-150 ease-(--ease-out-strong)";

const CHEVRON: &str =
    "text-muted-foreground size-4 transition-[rotate] duration-200 ease-(--ease-out-strong)";

const BAR: &str = "bg-primary w-full max-w-4 origin-bottom scale-y-100 rounded-t-[3px] transition-[scale] duration-300 ease-(--ease-out-strong) starting:scale-y-0";

/// A day without requests keeps a sliver, so the fourteen days stay countable.
const LOWEST_BAR_PERCENT: f64 = 6.0;

const BAR_STAGGER_MS: usize = 18;

fn count_text_of(value: u32) -> String {
    let format = NumberFormat::new(NumberLocale::EnUs, &COUNT_FORMAT);
    let Ok(format) = format else {
        return value.to_string();
    };
    format.format(f64::from(value))
}

fn environment_color_of(environment: Environment) -> &'static str {
    match environment {
        Environment::Live => "var(--success)",
        Environment::Test => "var(--info)",
    }
}

fn is_idle(key: &ApiKey) -> bool {
    key.idle_days.is_some_and(|days| days >= IDLE_AFTER_DAYS)
}

fn controls_of(is_open: bool, id: &str) -> Option<String> {
    if is_open {
        return Some(id.to_string());
    }
    None
}

fn chevron_turn_of(is_open: bool) -> &'static str {
    if is_open {
        return "rotate-180";
    }
    ""
}

fn total_of(values: &[u32]) -> u32 {
    values.iter().sum()
}

fn highest_of(values: &[u32]) -> u32 {
    let highest = values.iter().max();
    highest.copied().unwrap_or(0)
}

fn requests_line_of(total: u32) -> String {
    if total == 1 {
        return "1 request".to_string();
    }
    let count = count_text_of(total);
    format!("{count} requests")
}

fn spend_of(key: &ApiKey) -> f64 {
    let cents = f64::from(key.spend_cents);
    cents / 100.0
}

fn idle_badge_text_of(key: &ApiKey) -> Option<String> {
    if !is_idle(key) {
        return None;
    }
    let days = key.idle_days?;
    Some(format!("Idle for {days} days"))
}

fn idle_note_of(key: &ApiKey) -> Option<String> {
    if !is_idle(key) {
        return None;
    }
    let last_used = key.last_used;
    Some(format!(
        "No request since {last_used}. If nothing needs it any more, revoke it."
    ))
}

/// Each bar grows from the floor when the row opens, a beat after the one before it.
fn bar_style_of(count: u32, highest: u32, index: usize) -> String {
    let share = f64::from(count) / f64::from(highest);
    let share_percent = share * 100.0;
    let percent = share_percent.max(LOWEST_BAR_PERCENT);
    let delay = index * BAR_STAGGER_MS;
    format!("height:{percent}%;transition-delay:{delay}ms")
}

/// The key as the list holds it now, or as the row first drew it once it has left the list.
fn live_key_of(keys: &[ApiKey], id: &str) -> Option<ApiKey> {
    let found = keys.iter().find(|key| key.id == id);
    found.cloned()
}

fn key_id_of(key: &ApiKey) -> String {
    key.id.clone()
}

#[component]
fn UsageBars(requests: [u32; 14]) -> impl IntoView {
    let highest = highest_of(&requests);
    let total = total_of(&requests);
    let has_requests = highest > 0;
    if !has_requests {
        return view! {
            <p class="bg-foreground/[0.03] text-muted-foreground flex h-10 items-center justify-center rounded-md text-xs">
                "No requests in the last 14 days"
            </p>
        }
        .into_any();
    }
    let total_line = requests_line_of(total);
    let busiest = count_text_of(highest);
    let summary = format!("{total_line} over the last 14 days, {busiest} on the busiest day");
    let bars = requests
        .iter()
        .enumerate()
        .map(|(index, count)| view! { <span style=bar_style_of(*count, highest, index) class=BAR /> })
        .collect_view();
    view! {
        <div role="img" aria-label=summary class="flex h-10 items-end gap-1">
            {bars}
        </div>
    }
    .into_any()
}

#[component]
fn KeyDetails(
    api_key: ApiKey,
    is_demo_holding: Signal<bool>,
    on_revoke: Callback<String>,
) -> impl IntoView {
    let scopes = api_key.access.scopes();
    let total = total_of(&api_key.requests);
    let requests_line = requests_line_of(total);
    let idle_note = idle_note_of(&api_key);
    let created_line = format!("{}, {}", api_key.created_by, api_key.created_on);
    let hint = format!("Press and hold for two seconds to revoke {}", api_key.name);
    let key_id = api_key.id.clone();
    let revoke = Callback::new(move |()| on_revoke.run(key_id.clone()));
    let scope_badges = scopes
        .iter()
        .map(|scope| {
            view! {
                <Badge variant=BadgeVariant::Secondary class="font-mono text-[11px] font-normal">
                    {*scope}
                </Badge>
            }
        })
        .collect_view();
    view! {
        <div class="flex flex-col gap-4 px-4 pt-1 pb-4 @xl:ps-[3.75rem]">
            <dl class="grid gap-x-6 gap-y-3 @xl:grid-cols-2">
                <div class="flex flex-col gap-1.5">
                    <dt class="text-muted-foreground text-xs">"Scopes"</dt>
                    <dd class="flex flex-wrap gap-1">{scope_badges}</dd>
                </div>
                <div class="flex flex-col gap-1.5">
                    <dt class="text-muted-foreground text-xs">"Created"</dt>
                    <dd class="flex min-w-0 items-center gap-2 text-[13px]">
                        <Avatar seed=api_key.created_by class="size-5" />
                        <span class="truncate">{created_line}</span>
                    </dd>
                </div>
            </dl>
            <div class="flex flex-col gap-2">
                <p class="text-muted-foreground flex items-baseline justify-between gap-3 text-xs">
                    <span>"Requests, last 14 days"</span>
                    <span class="tabular-nums">{requests_line}</span>
                </p>
                <UsageBars requests=api_key.requests />
            </div>
            {idle_note
                .map(|note| {
                    view! { <p class="text-warning-foreground text-xs text-pretty">{note}</p> }
                })}
            <div class="flex flex-wrap items-center justify-between gap-x-4 gap-y-2">
                <p class="text-muted-foreground min-w-0 flex-1 basis-48 text-xs text-pretty">
                    "Apps that use this key stop working at once"
                </p>
                <HoldButton
                    label="Hold to revoke"
                    hint=hint
                    is_demo_holding=is_demo_holding
                    on_complete=revoke
                />
            </div>
        </div>
    }
}

/// One key in the list: the row that opens it, and its details while it is open. The row reads
/// the key from the list, so its spend and last use follow the requests made while it shows.
#[component]
fn KeyRow(
    item: ApiKey,
    keys: Signal<Vec<ApiKey>>,
    open_id: Signal<Option<String>>,
    pressed: Signal<Option<&'static str>>,
    demo_holding_id: Signal<Option<String>>,
    on_toggle: Callback<String>,
    on_revoke: Callback<String>,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let details_id = StoredValue::new(use_id());
    let row_id = StoredValue::new(item.id.clone());
    let fallback = StoredValue::new(item.clone());
    let api_key = Memo::new(move |_| {
        let live = row_id.with_value(|id| keys.with(|keys| live_key_of(keys, id)));
        live.unwrap_or_else(|| fallback.get_value())
    });
    let is_open = Signal::derive(move || {
        row_id.with_value(|id| open_id.with(|open| open.as_deref() == Some(id.as_str())))
    });
    let row_control = format!("row-{}", item.id);
    let is_pressed =
        Signal::derive(move || pressed.get().is_some_and(|control| control == row_control));
    let is_demo_holding = Signal::derive(move || {
        row_id.with_value(|id| {
            demo_holding_id.with(|holding| holding.as_deref() == Some(id.as_str()))
        })
    });
    let details = use_presence(is_open, motion);
    let masked = masked_key_of(item.environment, item.tail);
    let idle_badge = idle_badge_text_of(&item);
    let spend = Signal::derive(move || api_key.with(spend_of));
    let last_used = move || api_key.with(|key| key.last_used);
    let expanded = move || is_open.get().to_string();
    let controls = move || details_id.with_value(|id| controls_of(is_open.get(), id));
    let chevron_box_class = move || {
        let press = pressed_quiet_of(is_pressed.get());
        cn(&[CHEVRON_BOX, press])
    };
    let chevron_class = Signal::derive(move || {
        let turn = chevron_turn_of(is_open.get());
        cn(&[CHEVRON, turn])
    });
    let toggle = move |_| on_toggle.run(row_id.get_value());
    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <div class="flex flex-col">
                <button
                    type="button"
                    data-row-toggle=item.id
                    aria-expanded=expanded
                    aria-controls=controls
                    on:click=toggle
                    class=ROW_TOGGLE
                >
                    <span class="keycap-3d text-muted-foreground flex size-8 items-center justify-center rounded-lg">
                        <KeyIcon class="size-4" />
                    </span>
                    <span class="flex min-w-0 flex-col gap-1">
                        <span class="flex min-w-0 flex-wrap items-center gap-x-2 gap-y-1">
                            <span class="min-w-0 truncate text-[13px] font-medium">
                                {item.name}
                            </span>
                            <Chip color=environment_color_of(item.environment)>
                                {item.environment.label()}
                            </Chip>
                            {idle_badge
                                .map(|text| {
                                    view! {
                                        <Badge variant=BadgeVariant::Warning>
                                            <HourglassIcon />
                                            {text}
                                        </Badge>
                                    }
                                })}
                        </span>
                        <span class="text-muted-foreground flex flex-wrap items-center gap-x-2 gap-y-0.5 text-xs">
                            <code class="font-mono">{masked}</code>
                            <span aria-hidden="true">"·"</span>
                            <span>"Created " {item.created_on}</span>
                            <span aria-hidden="true">"·"</span>
                            <span>"Last used " {last_used}</span>
                        </span>
                    </span>
                    <span class="flex items-center gap-2">
                        <span class="flex flex-col items-end">
                            <MotionNumber
                                value=spend
                                format=MONEY_FORMAT
                                class="text-[13px] font-medium"
                            />
                            <span class="text-muted-foreground text-xs">"this month"</span>
                        </span>
                        <span class=chevron_box_class>
                            <ChevronDownIcon class=chevron_class />
                        </span>
                    </span>
                </button>
                <Show when=move || details.is_mounted()>
                    <div
                        id=details_id.get_value()
                        class="overflow-hidden"
                        style=move || details.style()
                        node_ref=details.node()
                    >
                        <KeyDetails
                            api_key=api_key.get_untracked()
                            is_demo_holding=is_demo_holding
                            on_revoke=on_revoke
                        />
                    </div>
                </Show>
            </div>
        </li>
    }
}

/// A key made here grows in at the top; a revoked one folds away faster than it came.
/// `demo_holding_id` is the key whose Revoke the demonstration holds, while it plays.
#[component]
pub fn KeyList(
    #[prop(into)] keys: Signal<Vec<ApiKey>>,
    #[prop(into)] open_id: Signal<Option<String>>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    #[prop(into)] demo_holding_id: Signal<Option<String>>,
    #[prop(into)] on_toggle: Callback<String>,
    #[prop(into)] on_revoke: Callback<String>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let rows = use_presence_list(keys, key_id_of, PresenceMode::Sync);
    view! {
        <ul class="hairline-divide-y divide-border flex flex-col">
            <For each=move || rows.rows() key=|row| row.key.clone() let:row>
                <KeyRow
                    item=row.item
                    keys=keys
                    open_id=open_id
                    pressed=pressed
                    demo_holding_id=demo_holding_id
                    on_toggle=on_toggle
                    on_revoke=on_revoke
                    presence=row.presence
                    motion=motion
                />
            </For>
        </ul>
    }
}
