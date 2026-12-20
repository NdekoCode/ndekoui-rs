use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronDownIcon, HourglassIcon, KeyIcon};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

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

fn is_id(current: &Option<String>, id: &str) -> bool {
    current.as_deref() == Some(id)
}

fn key_id_of(key: &ApiKey) -> String {
    key.id.clone()
}

#[component]
fn UsageBars(requests: [u32; 14]) -> Element {
    let highest = highest_of(&requests);
    let total = total_of(&requests);
    let has_requests = highest > 0;
    if !has_requests {
        return rsx! {
            p { class: "bg-foreground/[0.03] text-muted-foreground flex h-10 items-center justify-center rounded-md text-xs",
                "No requests in the last 14 days"
            }
        };
    }
    let total_line = requests_line_of(total);
    let busiest = count_text_of(highest);
    let summary = format!("{total_line} over the last 14 days, {busiest} on the busiest day");
    rsx! {
        div {
            role: "img",
            "aria-label": summary,
            class: "flex h-10 items-end gap-1",
            for (index, count) in requests.iter().enumerate() {
                span {
                    key: "day-{index}",
                    style: bar_style_of(*count, highest, index),
                    class: BAR,
                }
            }
        }
    }
}

#[component]
fn KeyDetails(api_key: ApiKey, is_demo_holding: bool, on_revoke: EventHandler<String>) -> Element {
    let scopes = api_key.access.scopes();
    let total = total_of(&api_key.requests);
    let requests_line = requests_line_of(total);
    let idle_note = idle_note_of(&api_key);
    let created_line = format!("{}, {}", api_key.created_by, api_key.created_on);
    let hint = format!("Press and hold for two seconds to revoke {}", api_key.name);
    let key_id = api_key.id.clone();
    rsx! {
        div { class: "flex flex-col gap-4 px-4 pt-1 pb-4 @xl:ps-[3.75rem]",
            dl { class: "grid gap-x-6 gap-y-3 @xl:grid-cols-2",
                div { class: "flex flex-col gap-1.5",
                    dt { class: "text-muted-foreground text-xs", "Scopes" }
                    dd { class: "flex flex-wrap gap-1",
                        for scope in scopes.iter() {
                            Badge {
                                key: "{scope}",
                                variant: BadgeVariant::Secondary,
                                class: "font-mono text-[11px] font-normal",
                                "{scope}"
                            }
                        }
                    }
                }
                div { class: "flex flex-col gap-1.5",
                    dt { class: "text-muted-foreground text-xs", "Created" }
                    dd { class: "flex min-w-0 items-center gap-2 text-[13px]",
                        Avatar { seed: api_key.created_by, class: "size-5" }
                        span { class: "truncate", "{created_line}" }
                    }
                }
            }
            div { class: "flex flex-col gap-2",
                p { class: "text-muted-foreground flex items-baseline justify-between gap-3 text-xs",
                    span { "Requests, last 14 days" }
                    span { class: "tabular-nums", "{requests_line}" }
                }
                UsageBars { requests: api_key.requests }
            }
            if let Some(note) = idle_note {
                p { class: "text-warning-foreground text-xs text-pretty", "{note}" }
            }
            div { class: "flex flex-wrap items-center justify-between gap-x-4 gap-y-2",
                p { class: "text-muted-foreground min-w-0 flex-1 basis-48 text-xs text-pretty",
                    "Apps that use this key stop working at once"
                }
                HoldButton {
                    label: "Hold to revoke",
                    hint,
                    is_demo_holding,
                    on_complete: move |_| on_revoke.call(key_id.clone()),
                }
            }
        }
    }
}

/// One key in the list: the row that opens it, and its details while it is open.
#[component]
fn KeyRow(
    api_key: ApiKey,
    is_open: bool,
    #[props(!optional)] pressed: Option<&'static str>,
    is_demo_holding: bool,
    on_toggle: EventHandler<String>,
    on_revoke: EventHandler<String>,
    presence: PresenceRow,
    motion: PresenceMotion,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let details = use_presence(is_open, motion);
    let details_id = use_id();
    let row_control = format!("row-{}", api_key.id);
    let is_pressed = pressed.is_some_and(|control| control == row_control);
    let masked = masked_key_of(api_key.environment, api_key.tail);
    let idle_badge = idle_badge_text_of(&api_key);
    let spend = spend_of(&api_key);
    let controls = controls_of(is_open, &details_id);
    let press = pressed_quiet_of(is_pressed);
    let chevron_box_class = cn(&[CHEVRON_BOX, press]);
    let turn = chevron_turn_of(is_open);
    let chevron_class = cn(&[CHEVRON, turn]);
    let color = environment_color_of(api_key.environment);
    let environment_label = api_key.environment.label();
    let toggled_id = api_key.id.clone();
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "flex flex-col",
                button {
                    r#type: "button",
                    "data-row-toggle": "{api_key.id}",
                    "aria-expanded": "{is_open}",
                    "aria-controls": controls,
                    onclick: move |_| on_toggle.call(toggled_id.clone()),
                    class: ROW_TOGGLE,
                    span { class: "keycap-3d text-muted-foreground flex size-8 items-center justify-center rounded-lg",
                        KeyIcon { class: "size-4" }
                    }
                    span { class: "flex min-w-0 flex-col gap-1",
                        span { class: "flex min-w-0 flex-wrap items-center gap-x-2 gap-y-1",
                            span { class: "min-w-0 truncate text-[13px] font-medium",
                                "{api_key.name}"
                            }
                            Chip { color, "{environment_label}" }
                            if let Some(text) = idle_badge {
                                Badge { variant: BadgeVariant::Warning,
                                    HourglassIcon {}
                                    "{text}"
                                }
                            }
                        }
                        span { class: "text-muted-foreground flex flex-wrap items-center gap-x-2 gap-y-0.5 text-xs",
                            code { class: "font-mono", "{masked}" }
                            span { "aria-hidden": "true", "·" }
                            span { "Created {api_key.created_on}" }
                            span { "aria-hidden": "true", "·" }
                            span { "Last used {api_key.last_used}" }
                        }
                    }
                    span { class: "flex items-center gap-2",
                        span { class: "flex flex-col items-end",
                            MotionNumber {
                                value: spend,
                                format: MONEY_FORMAT,
                                class: "text-[13px] font-medium",
                            }
                            span { class: "text-muted-foreground text-xs", "this month" }
                        }
                        span { class: chevron_box_class,
                            ChevronDownIcon { class: chevron_class }
                        }
                    }
                }
                if details.is_mounted() {
                    div {
                        id: "{details_id}",
                        class: "overflow-hidden",
                        style: details.style(),
                        "data-ndekoui-presence": details.mark(),
                        onmounted: move |event| details.on_mounted(event),
                        KeyDetails {
                            api_key: api_key.clone(),
                            is_demo_holding,
                            on_revoke,
                        }
                    }
                }
            }
        }
    }
}

/// A key made here grows in at the top; a revoked one folds away faster than it came.
/// `demo_holding_id` is the key whose Revoke the demonstration holds, while it plays.
#[component]
pub fn KeyList(
    keys: Vec<ApiKey>,
    #[props(!optional)] open_id: Option<String>,
    #[props(!optional)] pressed: Option<&'static str>,
    #[props(!optional)] demo_holding_id: Option<String>,
    on_toggle: EventHandler<String>,
    on_revoke: EventHandler<String>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_presence_of(should_reduce_motion());
    let list = use_presence_list(&keys, key_id_of, PresenceMode::Sync);
    let rows = list.rows();
    rsx! {
        ul { class: "hairline-divide-y divide-border flex flex-col",
            for row in rows {
                KeyRow {
                    key: "{row.key}",
                    api_key: row.item.clone(),
                    is_open: is_id(&open_id, &row.key),
                    pressed,
                    is_demo_holding: is_id(&demo_holding_id, &row.key),
                    on_toggle,
                    on_revoke,
                    presence: row.presence,
                    motion,
                }
            }
        }
    }
}
