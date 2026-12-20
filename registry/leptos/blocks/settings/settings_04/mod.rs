pub mod create_key;
pub mod data;
pub mod hold_button;
pub mod key_rows;
pub mod session;
pub mod settings_frame;

use leptos::html::Div;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::clipboard::write_text;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{KeyIcon, PlusIcon};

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

fn focus_in(root: NodeRef<Div>, selector: &str) {
    let Some(root) = root.get_untracked() else {
        return;
    };
    let Ok(Some(target)) = root.query_selector(selector) else {
        return;
    };
    let Ok(target) = target.dyn_into::<HtmlElement>() else {
        return;
    };
    let _ = target.focus();
}

/// Focuses what `selector` finds in the block once the page has drawn it.
fn focus_later(root: NodeRef<Div>, selector: String) {
    request_animation_frame(move || focus_in(root, &selector));
}

#[component]
fn EmptyKeys() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-2 px-4 py-10 text-center">
            <span class="keycap-3d text-muted-foreground flex size-10 items-center justify-center rounded-lg">
                <KeyIcon class="size-5" />
            </span>
            <p class="text-[13px] font-medium">"No API keys"</p>
            <p class="text-muted-foreground max-w-xs text-xs text-pretty">
                "Create a key to call the Tidewell API from your own servers"
            </p>
        </div>
    }
}

/// API keys for the workspace: a key is made in the card, its secret shown once, and a key
/// revoked only after a two-second hold.
#[component]
pub fn Settings04() -> impl IntoView {
    let config = SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS);
    let session = use_session::<Div, _, _>(config);
    let root = session.node_ref;
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let restart = session.restart;
    let timeouts = use_timeouts();
    let keys = Signal::derive(move || state.with(|state| state.keys.clone()));
    let count = Memo::new(move |_| state.with(|state| state.keys.len()));
    let is_slot_closed =
        Signal::derive(move || state.with(|state| state.status == CreateStatus::Closed));
    let shows_empty = Signal::derive(move || {
        let is_empty = count.get() == 0;
        let is_closed = is_slot_closed.get();
        is_empty && is_closed
    });
    let count_value = Signal::derive(move || count.get() as f64);
    let keys_word = move || keys_word_of(count.get());
    let total_spend = Signal::derive(move || state.with(|state| total_spend_of(&state.keys)));
    let open_id = Signal::derive(move || state.with(|state| state.open_id.clone()));
    let demo_holding_id = Signal::derive(move || {
        let autoplaying = is_autoplaying.get();
        state.with(|state| demo_hold_of(autoplaying, &state.holding_id))
    });
    let message = Signal::derive(move || {
        let spoken = state.with(|state| state.spoken.clone());
        let is_demonstrating = is_autoplaying.get();
        spoken_unless(is_demonstrating, &spoken).to_string()
    });
    let can_replay = Signal::derive(move || {
        let finished = is_finished.get();
        let autoplaying = is_autoplaying.get();
        finished && !autoplaying
    });
    let create_disabled = Signal::derive(move || !is_slot_closed.get());
    let create_class = Signal::derive(move || {
        let is_create_pressed = pressed.get() == Some("create");
        pressed_solid_of(is_create_pressed).to_string()
    });
    let surface_class = cn(&[SURFACE, "overflow-hidden"]);
    let frame_line = format!(
        "Keys let your own servers call the Tidewell API for {WORKSPACE_NAME}. Each one reaches only what its access allows."
    );
    let footnote = format!(
        "Keys that make no request for {IDLE_AFTER_DAYS} days are flagged as idle. Revoking asks for a two-second hold, so it never happens by accident."
    );
    let after_of = move |action: KeysAction| state.with_untracked(|state| reducer(state, &action));

    let open_create = Callback::new(move |_: leptos::ev::MouseEvent| {
        act.run(KeysAction::CreateOpened);
        focus_later(root, KEY_NAME.to_string());
    });

    let close_create = Callback::new(move |()| {
        let is_editing = state.with_untracked(|state| state.status == CreateStatus::Editing);
        if !is_editing {
            return;
        }
        act.run(KeysAction::CreateClosed);
        focus_later(root, CREATE_KEY.to_string());
    });

    let reveal_created = move || {
        act.run(KeysAction::KeyCreated);
        focus_later(root, SECRET_COPY.to_string());
    };

    let submit = Callback::new(move |()| {
        let after = after_of(KeysAction::CreateSubmitted);
        act.run(KeysAction::CreateSubmitted);
        if after.status != CreateStatus::Creating {
            focus_later(root, KEY_NAME.to_string());
            return;
        }
        timeouts.schedule(reveal_created, CREATE_MS);
    });

    let copy = Callback::new(move |()| {
        let value = state.with_untracked(secret_value_of);
        let Some(value) = value else {
            return;
        };
        spawn_local(async move {
            let has_written = write_text(&value).await;
            if !has_written {
                act.run(KeysAction::CopyFailed);
                return;
            }
            act.run(KeysAction::SecretCopied);
        });
    });

    let hide = Callback::new(move |()| {
        let key_id = state.with_untracked(secret_key_id_of);
        act.run(KeysAction::SecretHidden);
        if let Some(key_id) = key_id {
            focus_later(root, row_toggle_of(&key_id));
        }
    });

    let toggle = Callback::new(move |id: String| act.run(KeysAction::RowToggled { id }));

    let revoke = Callback::new(move |id: String| {
        let target = state.with_untracked(|state| focus_after_revoke_of(&state.keys, &id));
        act.run(KeysAction::Revoked { id });
        focus_later(root, target);
    });

    // A key on its way belongs to the round it was asked for in.
    let replay = Callback::new(move |()| {
        timeouts.clear_all();
        restart.run(());
    });

    let section_line = move || {
        view! {
            <span class="flex flex-wrap items-center gap-x-1.5 gap-y-1 tabular-nums">
                <span>
                    <MotionNumber value=count_value />
                    " "
                    {keys_word}
                </span>
                <span aria-hidden="true">"·"</span>
                <span>
                    <MotionNumber value=total_spend format=MONEY_FORMAT />
                    " this month"
                </span>
                <Badge variant=BadgeVariant::Secondary>"Illustrative"</Badge>
            </span>
        }
        .into_any()
    };

    let create_button = move || {
        view! {
            <Button
                r#type="button"
                attr:data-create-key="true"
                disabled=create_disabled
                focusable_when_disabled=true
                on_click=open_create
                class=create_class
            >
                <PlusIcon />
                "Create key"
            </Button>
        }
        .into_any()
    };

    view! {
        <ClockGate is_active=session.is_in_view>
            <SettingsFrame
                node_ref=root
                title="API keys"
                line=frame_line
                aside=move || view! { <ReplayButton is_shown=can_replay on_replay=replay label="Replay" /> }
            >
                <SettingsSection title="Keys" line=section_line action=create_button>
                    <div class=surface_class>
                        <CreateSlot
                            state=state
                            pressed=pressed
                            on_action=act
                            on_submit=submit
                            on_close=close_create
                            on_copy=copy
                            on_hide=hide
                        />
                        <KeyList
                            keys=keys
                            open_id=open_id
                            pressed=pressed
                            demo_holding_id=demo_holding_id
                            on_toggle=toggle
                            on_revoke=revoke
                        />
                        <Show when=move || shows_empty.get()>
                            <EmptyKeys />
                        </Show>
                    </div>
                </SettingsSection>
                <p class="text-muted-foreground text-xs text-pretty">{footnote}</p>
                <LiveRegion message=message />
            </SettingsFrame>
        </ClockGate>
    }
}
