pub mod create_key;
pub mod data;
pub mod hold_button;
pub mod key_rows;
pub mod session;
pub mod settings_frame;

use dioxus::prelude::*;
use ndekoui_dioxus::clipboard::write_text;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{KeyIcon, PlusIcon};

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::{pressed_solid_of, spoken_unless};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::Button;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use self::create_key::CreateSlot;
use self::data::{ApiKey, IDLE_AFTER_DAYS, WORKSPACE_NAME};
use self::key_rows::{KeyList, MONEY_FORMAT};
use self::session::{
    CREATE_MS, CreateStatus, KeysAction, KeysState, LOOP_AFTER_MS, initial, reducer, resting,
    script,
};
use self::settings_frame::{SURFACE, SettingsFrame, SettingsSection};

const KEY_NAME: &str = "[data-key-name]";

const CREATE_KEY: &str = "[data-create-key]";

const SECRET_COPY: &str = "[data-secret-copy]";

/// Where the script below takes the block's autoplay mark.
const MARK_SLOT: &str = "__MARK__";

/// Where the script below takes the selector of what it focuses.
const SELECTOR_SLOT: &str = "__SELECTOR__";

/// Focuses what the selector finds in the block once the page has drawn it. A script moves the
/// focus, since Dioxus desktop and mobile run Rust outside the page.
const FOCUS_LATER: &str = r#"
requestAnimationFrame(() => {
  const target = document.querySelector(`[data-ndekoui-autoplay="${__MARK__}"] ${__SELECTOR__}`);
  target?.focus();
});
"#;

fn focus_later(mark: Option<String>, selector: &str) {
    let Some(mark) = mark else {
        return;
    };
    let mark = format!("{mark:?}");
    let selector = format!("{selector:?}");
    let source = FOCUS_LATER.replace(MARK_SLOT, &mark);
    let source = source.replace(SELECTOR_SLOT, &selector);
    let _ = document::eval(&source);
}

fn total_spend_of(keys: &[ApiKey]) -> f64 {
    let cents: u32 = keys.iter().map(|key| key.spend_cents).sum();
    let total = f64::from(cents);
    total / 100.0
}

fn keys_word_of(count: usize) -> &'static str {
    if count == 1 {
        return "key";
    }
    "keys"
}

/// The fill of a held Revoke belongs to the demonstration only while it plays.
fn demo_hold_of(is_autoplaying: bool, holding_id: &Option<String>) -> Option<String> {
    if is_autoplaying {
        return holding_id.clone();
    }
    None
}

fn row_toggle_of(id: &str) -> String {
    format!("[data-row-toggle=\"{id}\"]")
}

/// The row after the revoked one, or the one before it.
fn neighbour_of<'a>(keys: &'a [ApiKey], id: &str) -> Option<&'a ApiKey> {
    let Some(index) = keys.iter().position(|key| key.id == id) else {
        return keys.first();
    };
    let after = keys.get(index + 1);
    if after.is_some() {
        return after;
    }
    let before_index = index.checked_sub(1)?;
    keys.get(before_index)
}

/// A revoked row takes its button with it: the focus goes to the row after it, or before it.
fn focus_after_revoke_of(keys: &[ApiKey], id: &str) -> String {
    let Some(neighbour) = neighbour_of(keys, id) else {
        return CREATE_KEY.to_string();
    };
    row_toggle_of(&neighbour.id)
}

fn secret_value_of(state: &KeysState) -> Option<String> {
    let secret = state.secret.as_ref()?;
    if secret.value.is_empty() {
        return None;
    }
    Some(secret.value.clone())
}

fn secret_key_id_of(state: &KeysState) -> Option<String> {
    let secret = state.secret.as_ref()?;
    Some(secret.key_id.clone())
}

#[component]
fn EmptyKeys() -> Element {
    rsx! {
        div { class: "flex flex-col items-center gap-2 px-4 py-10 text-center",
            span { class: "keycap-3d text-muted-foreground flex size-10 items-center justify-center rounded-lg",
                KeyIcon { class: "size-5" }
            }
            p { class: "text-[13px] font-medium", "No API keys" }
            p { class: "text-muted-foreground max-w-xs text-xs text-pretty",
                "Create a key to call the Tidewell API from your own servers"
            }
        }
    }
}

/// API keys for the workspace: a key is made in the card, its secret shown once, and a key
/// revoked only after a two-second hold.
#[component]
pub fn Settings04() -> Element {
    let session = use_session(SessionConfig::new(
        reducer,
        initial(),
        resting(),
        script(),
        LOOP_AFTER_MS,
    ));
    let timeouts = use_timeouts();
    let state = session.state();
    let pressed = session.pressed();
    let is_autoplaying = session.is_autoplaying();
    let count = state.keys.len();
    let is_empty = count == 0;
    let is_slot_closed = state.status == CreateStatus::Closed;
    let shows_empty = is_empty && is_slot_closed;
    let is_create_disabled = !is_slot_closed;
    let count_value = count as f64;
    let keys_word = keys_word_of(count);
    let total_spend = total_spend_of(&state.keys);
    let demo_holding_id = demo_hold_of(is_autoplaying, &state.holding_id);
    let message = spoken_unless(is_autoplaying, &state.spoken).to_string();
    let is_finished = session.is_finished();
    let can_replay = is_finished && !is_autoplaying;
    let is_create_pressed = pressed == Some("create");
    let create_class = pressed_solid_of(is_create_pressed);
    let surface_class = cn(&[SURFACE, "overflow-hidden"]);
    let frame_line = format!(
        "Keys let your own servers call the Tidewell API for {WORKSPACE_NAME}. Each one reaches only what its access allows."
    );
    let footnote = format!(
        "Keys that make no request for {IDLE_AFTER_DAYS} days are flagged as idle. Revoking asks for a two-second hold, so it never happens by accident."
    );

    let open_create = move |_: MouseEvent| {
        session.act(KeysAction::CreateOpened);
        focus_later(session.mark(), KEY_NAME);
    };

    let close_create = move |_: ()| {
        let is_editing = session.state().status == CreateStatus::Editing;
        if !is_editing {
            return;
        }
        session.act(KeysAction::CreateClosed);
        focus_later(session.mark(), CREATE_KEY);
    };

    let reveal_created = move || {
        session.act(KeysAction::KeyCreated);
        focus_later(session.mark(), SECRET_COPY);
    };

    let submit = move |_: ()| {
        let current = session.state();
        let after = reducer(&current, &KeysAction::CreateSubmitted);
        session.act(KeysAction::CreateSubmitted);
        if after.status != CreateStatus::Creating {
            focus_later(session.mark(), KEY_NAME);
            return;
        }
        timeouts.schedule(reveal_created, CREATE_MS);
    };

    let copy = move |_: ()| {
        let current = session.state();
        let Some(value) = secret_value_of(&current) else {
            return;
        };
        spawn(async move {
            let has_written = write_text(value).await;
            if !has_written {
                session.act(KeysAction::CopyFailed);
                return;
            }
            session.act(KeysAction::SecretCopied);
        });
    };

    let hide = move |_: ()| {
        let current = session.state();
        let key_id = secret_key_id_of(&current);
        session.act(KeysAction::SecretHidden);
        if let Some(key_id) = key_id {
            let selector = row_toggle_of(&key_id);
            focus_later(session.mark(), &selector);
        }
    };

    let toggle = move |id: String| session.act(KeysAction::RowToggled { id });

    let revoke = move |id: String| {
        let current = session.state();
        let target = focus_after_revoke_of(&current.keys, &id);
        session.act(KeysAction::Revoked { id });
        focus_later(session.mark(), &target);
    };

    // A key on its way belongs to the round it was asked for in.
    let replay = move |_: ()| {
        timeouts.clear_all();
        session.restart();
    };

    rsx! {
        ClockGate { is_active: session.is_in_view(),
            SettingsFrame {
                mark: session.mark(),
                on_mounted: move |event| session.on_mounted(event),
                title: "API keys",
                line: frame_line,
                aside: rsx! {
                    ReplayButton { is_shown: can_replay, on_replay: replay, label: "Replay" }
                },
                SettingsSection {
                    title: "Keys",
                    line: rsx! {
                        span { class: "flex flex-wrap items-center gap-x-1.5 gap-y-1 tabular-nums",
                            span {
                                MotionNumber { value: count_value }
                                " {keys_word}"
                            }
                            span { "aria-hidden": "true", "·" }
                            span {
                                MotionNumber { value: total_spend, format: MONEY_FORMAT }
                                " this month"
                            }
                            Badge { variant: BadgeVariant::Secondary, "Illustrative" }
                        }
                    },
                    action: rsx! {
                        Button {
                            r#type: "button",
                            "data-create-key": "true",
                            disabled: is_create_disabled,
                            focusable_when_disabled: true,
                            onclick: open_create,
                            class: create_class,
                            PlusIcon {}
                            "Create key"
                        }
                    },
                    div { class: surface_class,
                        CreateSlot {
                            state: state.clone(),
                            pressed,
                            on_action: move |action: KeysAction| session.act(action),
                            on_submit: submit,
                            on_close: close_create,
                            on_copy: copy,
                            on_hide: hide,
                        }
                        KeyList {
                            keys: state.keys.clone(),
                            open_id: state.open_id.clone(),
                            pressed,
                            demo_holding_id,
                            on_toggle: toggle,
                            on_revoke: revoke,
                        }
                        if shows_empty {
                            EmptyKeys {}
                        }
                    }
                }
                p { class: "text-muted-foreground text-xs text-pretty", "{footnote}" }
                LiveRegion { message }
            }
        }
    }
}
